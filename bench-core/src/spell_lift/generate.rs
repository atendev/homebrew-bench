//! Builds the spell baseline table: every modeled SRD spell's lift rows, run through `LiftRun` in one
//! pool, journaled a panel-member job at a time and reused row by row when the row's inputs have not moved.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use super::table::{lift_key, rows, stale_panel_levels, panel_side, SpellBaseline, SpellRows, TABLE_VERSION};
use super::{ControlCache, ControlRow, LiftRun, LiftSpec, Paired, Row, INTERVAL_METHOD};
use crate::baseline::{self, Provenance};
use crate::batch::{BatchError, Party};
use crate::effect::Lighting;
use crate::journal::Journal;
use crate::regen::{Committed, Fate, Generated, Plan, Regen};
use crate::row_fingerprint::{RowKey, Rows};
use crate::spell::{SpellBook, SpellEffect};
use crate::spell_panel::SpellPanel;
use crate::stat_block::StatBlock;
use crate::tactics::PolicyConstants;

/// Everything `generate` needs.
pub struct GenerateSpec<'a> {
    pub party_name: String,
    pub party: &'a Party,
    pub panel: &'a SpellPanel,
    /// Fights per panel member in every row.
    pub fights: u32,
    pub max_rounds: u32,
    pub threads: usize,
    /// Only these SRD spell ids, or every modeled spell when empty.
    pub only: Vec<String>,
}

impl GenerateSpec<'_> {
    /// What a journaled row of this run must have been computed from: the fingerprint of every row
    /// it will write.
    pub fn journal_digest(&self) -> Result<String, BatchError> {
        let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
        let rows = rows(&fixtures, self.party, &spells, &constants, self.panel, self.fights, self.max_rounds);
        let stamps: Vec<(String, Option<String>)> = rows
            .keys()
            .into_iter()
            .filter(|k| matches!(k, RowKey::Lift { .. }))
            .map(|k| (k.to_string(), rows.fingerprint(&k).ok()))
            .collect();
        let left_out: Vec<u8> = stale_panel_levels(self.panel, self.party)?.into_iter().map(|(level, _)| level).collect();
        Ok(baseline::hash_json(&("spells", stamps, left_out)))
    }
}

/// How the committed table stands on one spell: it holds exactly the rows this run would write for
/// it, each fingerprinted from the inputs `now` gives.
fn committed_spell(prior: &SpellBaseline, now: &Rows, skip_levels: &[u8], id: &str) -> Committed {
    let Some(spell) = prior.spell(id) else { return Committed::Absent };
    let asked: BTreeSet<RowKey> = now.keys().into_iter().filter(|k| matches!(k, RowKey::Lift { spell, party_level, .. } if spell == id && !skip_levels.contains(party_level))).collect();
    let held: BTreeSet<RowKey> = spell.rows.iter().map(|r| lift_key(id, r)).collect();
    let current = asked == held && spell.rows.iter().all(|r| r.fingerprint.is_some() && r.fingerprint == now.fingerprint(&lift_key(id, r)).ok());
    Committed::of(Some(current))
}

/// The inputs a run reads as they stand now.
struct Inputs {
    fixtures: Vec<StatBlock>,
    spells: Vec<SpellEffect>,
    constants: PolicyConstants,
}

impl Inputs {
    fn read() -> Result<Self, BatchError> {
        Ok(Self { fixtures: baseline::embedded_fixtures()?, spells: baseline::embedded_spells(), constants: PolicyConstants::default() })
    }

    fn rows<'a>(&'a self, spec: &'a GenerateSpec) -> Rows<'a> {
        rows(&self.fixtures, spec.party, &self.spells, &self.constants, spec.panel, spec.fights, spec.max_rounds)
    }

    fn left_out(&self, spec: &GenerateSpec) -> Vec<(u8, String)> {
        spec.panel.stale_levels(&panel_side(spec.panel, &self.fixtures, spec.party, &self.spells, &self.constants))
    }
}

/// The spells split by `regen`: rows kept from the table on disk and spells to run.
struct Split {
    skip_levels: Vec<u8>,
    left_out: Vec<(u8, String)>,
    entries: Vec<&'static SpellEffect>,
    kept: Vec<SpellRows>,
    to_run: Vec<&'static SpellEffect>,
}

fn split(spec: &GenerateSpec, regen: &Regen<SpellBaseline>, inputs: &Inputs) -> Result<Split, BatchError> {
    let now = inputs.rows(spec);
    let left_out = inputs.left_out(spec);
    let skip_levels: Vec<u8> = left_out.iter().map(|(level, _)| *level).collect();
    let book = SpellBook::srd().map_err(|e| BatchError::Invalid(e.into()))?;
    let mut entries = book.srd_entries();
    if let Some(unknown) = spec.only.iter().map(String::as_str).chain(regen.selector.unknown(entries.iter().map(|s| s.id.as_str()))).find(|id| !entries.iter().any(|s| s.id == *id)) {
        return Err(BatchError::NotFound(format!("`{unknown}` is not an SRD spell in the effects file")));
    }
    if !spec.only.is_empty() {
        entries.retain(|s| spec.only.contains(&s.id));
    }
    let mut kept = Vec::new();
    let mut to_run = Vec::new();
    for &entry in &entries {
        let committed = regen.prior.map_or(Committed::Absent, |prior| committed_spell(prior, &now, &skip_levels, &entry.id));
        match (regen.fate(&entry.id, committed), regen.prior.and_then(|p| p.spell(&entry.id))) {
            (Fate::Reuse, Some(spell)) => kept.push(spell.clone()),
            _ => to_run.push(entry),
        }
    }
    Ok(Split { skip_levels, left_out, entries, kept, to_run })
}

fn lift_spec<'a>(spec: &GenerateSpec<'a>, id: &str, skip_levels: &[u8]) -> LiftSpec<'a> {
    LiftSpec {
        spell_id: id.to_owned(),
        homebrew: vec![],
        party_name: spec.party_name.clone(),
        party: spec.party,
        panel: spec.panel,
        fights: spec.fights,
        max_rounds: spec.max_rounds,
        assumptions: vec![],
        lighting: Lighting::Unspecified,
        threads: 1,
        invocation: None,
        baseline: None,
        skip_levels: skip_levels.to_vec(),
    }
}

/// What `generate` would run under `regen`, without fighting. Each unit is one spell's
/// panel-member job, and the fights are those jobs' spell fights and each distinct control run once.
pub fn plan(spec: &GenerateSpec, regen: &Regen<SpellBaseline>) -> Result<Plan, BatchError> {
    let Split { skip_levels, kept, to_run, .. } = split(spec, regen, &Inputs::read()?)?;
    let inputs = Inputs::read()?;
    let now = inputs.rows(spec);
    let (mut units, mut spell_fights, mut needed) = (Vec::new(), 0, BTreeSet::new());
    for entry in &to_run {
        let run = LiftRun::prepare(&lift_spec(spec, &entry.id, &skip_levels))?;
        units.extend(run.job_labels().map(|label| format!("{}: {label}", entry.id)));
        spell_fights += run.jobs().len() as u64 * u64::from(spec.fights);
        needed.extend(run.control_keys());
    }
    let controls = controls_to_run(spec, regen, &now, &skip_levels, &needed);
    units.extend(controls.iter().map(|key| format!("{key}")));
    Ok(Plan { units, reused: kept.len(), fights: spell_fights + controls.len() as u64 * u64::from(spec.fights), note: None })
}

/// The table whose stored control runs a run may reuse: none on a full regen.
fn reusable<'a>(regen: &Regen<'a, SpellBaseline>) -> Option<&'a SpellBaseline> {
    regen.prior.filter(|_| regen.mode == crate::regen::Mode::Incremental)
}

/// The control runs `regen` has to simulate: those a spell that runs reads (`needed`) and, when the
/// whole table is in play, every other one the table lacks a current stored run for.
fn controls_to_run(spec: &GenerateSpec, regen: &Regen<SpellBaseline>, now: &Rows, skip_levels: &[u8], needed: &BTreeSet<RowKey>) -> Vec<RowKey> {
    let all = matches!(regen.selector, crate::regen::Selector::All) && spec.only.is_empty();
    now.keys()
        .into_iter()
        .filter(|k| matches!(k, RowKey::Control { party_level, .. } if !skip_levels.contains(party_level)))
        .filter(|k| (all || needed.contains(k)) && !reusable(regen).is_some_and(|prior| prior.current_control(now, k)))
        .collect()
}

struct Slot {
    paired: Mutex<Vec<Option<Paired>>>,
    left: AtomicUsize,
}

/// Build the table from the spells of `regen.prior` whose rows are current and a lift run for every
/// spell whose rows are missing or stale. Every panel-member job of every spell that runs goes into one
/// pool, and each job is journaled when it finishes, so a stopped pass resumes at the jobs it had not finished. `progress` counts those jobs.
pub fn generate(spec: &GenerateSpec, regen: &Regen<SpellBaseline>, progress: &(dyn Fn(usize, usize, &str) + Sync), journal: Option<&Journal>) -> Result<Generated<SpellBaseline>, BatchError> {
    let inputs = Inputs::read()?;
    let now = inputs.rows(spec);
    let Split { skip_levels, left_out, entries, kept, to_run } = split(spec, regen, &inputs)?;
    let reused = kept.iter().map(|s| s.rows.len()).sum();
    let controls = ControlCache::with_stored(reusable(regen).map_or(&[], |prior| &prior.controls));
    let mut spells: Vec<SpellRows> = Vec::new();
    let mut pooled: Vec<(&SpellEffect, LiftSpec, LiftRun)> = Vec::new();
    for entry in to_run {
        let lift = lift_spec(spec, &entry.id, &skip_levels);
        let run = LiftRun::prepare(&lift)?;
        pooled.push((entry, lift, run));
    }
    let job_id = |spell: &str, job: usize| format!("spell/{spell}/job/{job}");
    let slots: Vec<Slot> = pooled
        .iter()
        .map(|(entry, lift, run)| {
            let stored: Vec<Option<Paired>> = (0..run.jobs().len()).map(|job| journal.and_then(|j| j.take::<Paired>(&job_id(&entry.id, job)))).collect();
            for (job, paired) in run.jobs().iter().zip(&stored) {
                if let Some(paired) = paired {
                    controls.adopt(lift, job, paired);
                }
            }
            let left = stored.iter().filter(|p| p.is_none()).count();
            Slot { paired: Mutex::new(stored), left: AtomicUsize::new(left) }
        })
        .collect();
    let spell_rows = |k: usize, done: Vec<Paired>| -> Result<SpellRows, BatchError> {
        let (entry, lift, run) = &pooled[k];
        let report = run.finish(lift, false, done)?;
        let rows = report.rows.into_iter().map(|row| Row { members: vec![], ..row }).collect();
        Ok(SpellRows { id: entry.id.clone(), name: entry.name.clone(), level: entry.level, rows })
    };
    for (k, slot) in slots.iter().enumerate() {
        if slot.left.load(Ordering::SeqCst) == 0 {
            let done = slot.paired.lock().expect("lock").drain(..).flatten().collect();
            spells.push(spell_rows(k, done)?);
        }
    }
    struct PoolJob {
        spell: usize,
        job: usize,
        label: String,
    }
    let mut jobs: Vec<PoolJob> = Vec::new();
    for (k, ((entry, _, run), slot)) in pooled.iter().zip(&slots).enumerate() {
        let stored = slot.paired.lock().expect("lock");
        let missing = run.job_labels().enumerate().filter(|(job, _)| stored[*job].is_none());
        jobs.extend(missing.map(|(job, label)| PoolJob { spell: k, job, label: format!("{}: {label}", entry.id) }));
    }
    let finished = baseline::run_parallel(
        &jobs,
        spec.threads,
        |j| &j.label,
        |j| {
            let (_, lift, run) = &pooled[j.spell];
            let paired = LiftRun::pair(lift, &controls, &run.jobs()[j.job])?;
            if let Some(journal) = journal {
                journal.record(&job_id(&pooled[j.spell].0.id, j.job), &paired)?;
            }
            let slot = &slots[j.spell];
            slot.paired.lock().expect("lock")[j.job] = Some(paired);
            if slot.left.fetch_sub(1, Ordering::SeqCst) != 1 {
                return Ok(None);
            }
            let done = slot.paired.lock().expect("lock").drain(..).flatten().collect();
            spell_rows(j.spell, done).map(Some)
        },
        progress,
    )?;
    spells.extend(finished.into_iter().flatten());
    let stored = stored_controls(spec, regen, &now, &skip_levels, &controls, entries.first().map(|e| e.id.as_str()), progress)?;
    for spell in &mut spells {
        for row in &mut spell.rows {
            row.fingerprint = Some(now.fingerprint(&lift_key(&spell.id, row))?);
            row.provenance = Some(Provenance::Generated);
        }
    }
    let ran = spells.iter().map(|s| s.rows.len()).sum();
    spells.extend(kept);
    let order: BTreeMap<&str, usize> = entries.iter().enumerate().map(|(i, s)| (s.id.as_str(), i)).collect();
    spells.sort_by_key(|s| order[s.id.as_str()]);
    let table = SpellBaseline {
        version: TABLE_VERSION,
        fights_per_member: spec.fights,
        max_rounds: spec.max_rounds,
        party: spec.party_name.clone(),
        interval: INTERVAL_METHOD.into(),
        spells,
        controls: stored,
        left_out,
    };
    Ok(Generated { table, reused, ran })
}

/// The control rows of the new table: every control run a spell that ran read, and every missing or
/// stale one a whole-table run owes, taken from `controls` or simulated, plus the prior table's
/// rows for the rest.
fn stored_controls(
    spec: &GenerateSpec,
    regen: &Regen<SpellBaseline>,
    now: &Rows,
    skip_levels: &[u8],
    controls: &ControlCache,
    spell_id: Option<&str>,
    progress: &(dyn Fn(usize, usize, &str) + Sync),
) -> Result<Vec<ControlRow>, BatchError> {
    let Some(spell_id) = spell_id else { return Ok(vec![]) };
    let asked: BTreeSet<RowKey> = controls.keys().into_iter().collect();
    let mut refresh: BTreeSet<RowKey> = controls_to_run(spec, regen, now, skip_levels, &asked).into_iter().collect();
    refresh.extend(asked.iter().filter(|k| matches!(k, RowKey::Control { party_level, .. } if !skip_levels.contains(party_level))).cloned());
    let mut out = controls.rows(&lift_spec(spec, spell_id, skip_levels), &refresh.iter().cloned().collect::<Vec<_>>(), progress)?;
    let wanted: BTreeSet<RowKey> = now.keys().into_iter().filter(|k| matches!(k, RowKey::Control { party_level, .. } if !skip_levels.contains(party_level))).collect();
    let fresh: BTreeSet<RowKey> = out.iter().map(ControlRow::key).collect();
    out.extend(regen.prior.into_iter().flat_map(|p| &p.controls).filter(|c| wanted.contains(&c.key()) && !fresh.contains(&c.key())).cloned());
    out.sort_by_key(ControlRow::key);
    Ok(out)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch;
    use crate::spell_lift::{self, RowStatus};
    use crate::spell_lift::table::{read_rows_status, table_status, SpellRowStatus};
    use crate::spell_panel;
    use std::sync::OnceLock;

    fn party() -> &'static Party {
        static PARTY: OnceLock<Party> = OnceLock::new();
        PARTY.get_or_init(|| batch::standard_party().unwrap())
    }

    fn panel() -> &'static SpellPanel {
        static PANEL: OnceLock<SpellPanel> = OnceLock::new();
        PANEL.get_or_init(cut_panel)
    }

    /// One full generate of `sleep` alone, built once for the tests that only read it.
    fn sleep_alone() -> &'static SpellBaseline {
        static TABLE: OnceLock<SpellBaseline> = OnceLock::new();
        TABLE.get_or_init(|| generate(&spec(party(), panel(), &["sleep"]), &Regen::full(), &|_, _, _| {}, None).unwrap().table)
    }

    /// One full generate of `sleep` and `magic-missile`, built once for the tests that only read it.
    fn sleep_and_magic_missile() -> &'static Generated<SpellBaseline> {
        static RUN: OnceLock<Generated<SpellBaseline>> = OnceLock::new();
        RUN.get_or_init(|| generate(&spec(party(), panel(), &["sleep", "magic-missile"]), &Regen::full(), &|_, _, _| {}, None).unwrap())
    }

    /// The committed panel cut to its single members and one group member a level, stamped for the
    /// cut, so a stale panel level does not decide these tests.
    fn cut_panel() -> SpellPanel {
        let mut panel = spell_panel::embedded().expect("the spell panel is committed").expect("the panel parses");
        for level in &mut panel.levels {
            level.group.truncate(1);
        }
        let party = batch::standard_party().unwrap();
        let (fixtures, spells, constants) = (baseline::embedded_fixtures().unwrap(), baseline::embedded_spells(), PolicyConstants::default());
        let reference = panel.clone();
        let side = panel_side(&reference, &fixtures, &party, &spells, &constants);
        for level in &mut panel.levels {
            level.stamp(&side).unwrap();
        }
        panel
    }

    fn spec<'a>(party: &'a Party, panel: &'a SpellPanel, only: &[&str]) -> GenerateSpec<'a> {
        GenerateSpec {
            party_name: "standard".into(),
            party,
            panel,
            fights: 1,
            max_rounds: batch::DEFAULT_MAX_ROUNDS,
            threads: 2,
            only: only.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn committed_status(table: &SpellBaseline, party: &Party, panel: &SpellPanel, fights: u32) -> SpellRowStatus {
        let reads: Vec<RowKey> = table.committed().into_keys().collect();
        read_rows_status(table, party, panel, fights, batch::DEFAULT_MAX_ROUNDS, &reads).unwrap()
    }

    #[test]
    fn generate_stamps_each_row_and_a_row_goes_stale_only_when_its_inputs_move() {
        let (panel, party) = (panel(), party());
        let table = sleep_alone();
        assert!(table.spells[0].rows.iter().all(|r| r.fingerprint.is_some() && r.provenance == Some(Provenance::Generated)));
        assert!(committed_status(&table, &party, &panel, 1).stale.is_empty());
        let at_default = table_status(&table, &party, &panel).unwrap();
        assert_eq!(at_default.stale.len(), at_default.total, "a table fought at 1 fight is stale against the default fights a regen uses");
        assert_eq!(committed_status(&table, &party, &panel, 40).stale.len(), table.spells[0].rows.len(), "a different fight count moves every row");
    }

    #[test]
    fn generate_gives_a_spell_its_rows_without_member_detail_and_a_row_matches_a_direct_run() {
        let (panel, party) = (panel(), party());
        let table = sleep_alone();
        assert_eq!(table.spells.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), vec!["sleep"]);
        let sleep = table.row("sleep", 1, Some(1)).expect("sleep has its headline row");
        assert!(sleep.members.is_empty());
        assert_eq!(sleep.status, RowStatus::Measured);
        assert!(table.row("sleep", 3, Some(2)).is_none(), "sleep has no upcast rule");
        let book = SpellBook::srd().unwrap();
        assert_eq!(spell_lift::plan_rows(book.get("magic-missile").unwrap()).len(), 9, "a spell with an upcast rule keeps one row per cast level");
        assert_eq!(table.fights_per_member, 1);
        let again: SpellBaseline = serde_json::from_str(&serde_json::to_string(&table).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&again).unwrap(), serde_json::to_value(&table).unwrap());
        let lift = LiftSpec {
            spell_id: "sleep".into(),
            homebrew: vec![],
            party_name: "standard".into(),
            party: &party,
            panel: &panel,
            fights: 1,
            max_rounds: batch::DEFAULT_MAX_ROUNDS,
            assumptions: vec![],
            lighting: Lighting::Unspecified,
            threads: 1,
            invocation: None,
            baseline: None,
            skip_levels: vec![],
        };
        let direct = spell_lift::run(&lift, &|_, _, _| {}).unwrap();
        assert_eq!(sleep.win_lift, direct.rows[0].win_lift);
        assert_eq!(sleep.control_win_rate, direct.rows[0].control_win_rate);
    }

    #[test]
    fn only_the_spells_whose_rows_are_stale_run_again() {
        let (panel, party) = (panel(), party());
        let both = spec(&party, &panel, &["sleep", "magic-missile"]);
        let json = |t: &SpellBaseline| serde_json::to_value(t).unwrap();
        let first = sleep_and_magic_missile();
        assert_eq!(first.reused, 0);
        let again = generate(&both, &Regen::incremental(Some(&first.table)), &|_, _, _| {}, None).unwrap();
        assert_eq!((again.reused, again.ran), (first.ran, 0));
        assert_eq!(json(&again.table), json(&first.table));

        let mut prior = first.table.clone();
        prior.spells.iter_mut().find(|s| s.id == "sleep").unwrap().rows[0].fingerprint = Some("stale".into());
        let sleep_rows = prior.spell("sleep").unwrap().rows.len();
        let ran_ids = std::sync::Mutex::new(Vec::new());
        let repaired = generate(&both, &Regen::incremental(Some(&prior)), &|_, _, id| ran_ids.lock().unwrap().push(id.to_string()), None).unwrap();
        let ran_ids = ran_ids.into_inner().unwrap();
        let spell_ids: Vec<_> = ran_ids.iter().filter(|label| !label.starts_with("control ")).collect();
        assert!(!spell_ids.is_empty() && spell_ids.iter().all(|label| label.starts_with("sleep: ")), "{ran_ids:?}");
        assert_eq!(repaired.ran, sleep_rows);
        assert_eq!(json(&repaired.table), json(&first.table));

        let alone = sleep_alone();
        let as_value = |s: &SpellRows| serde_json::to_value(s).unwrap();
        assert_eq!(as_value(&alone.spells[0]), as_value(first.table.spell("sleep").unwrap()), "a spell run alone gives the row of a full run");
    }

    #[test]
    fn a_resumed_spell_pass_skips_the_jobs_the_stopped_pass_finished() {
        let (panel, party) = (panel(), party());
        let one = spec(party, panel, &["sleep"]);
        let out = std::env::temp_dir().join(format!("bench-spell-journal-{}", std::process::id())).join("spell-lift.json");
        let journal = || Journal::open(&out, one.journal_digest().unwrap(), false).unwrap();
        let (first_labels, ran_labels) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()));
        let first = generate(&one, &Regen::full(), &|_, _, label| first_labels.lock().unwrap().push(label.to_owned()), Some(&journal())).unwrap();
        let path = crate::journal::journal_path(&out);
        let lines: Vec<String> = std::fs::read_to_string(&path).unwrap().lines().map(str::to_owned).collect();
        let jobs = first_labels.into_inner().unwrap().iter().filter(|l| l.starts_with("sleep: ")).count();
        assert!(jobs > 2 && lines.len() >= jobs, "{} lines for {jobs} jobs", lines.len());
        let kept = jobs / 2;
        std::fs::write(&path, lines[..kept].iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();

        let resumed_journal = journal();
        assert_eq!(resumed_journal.found(), kept);
        let resumed = generate(&one, &Regen::full(), &|_, _, label| ran_labels.lock().unwrap().push(label.to_owned()), Some(&resumed_journal)).unwrap();
        let ran = ran_labels.into_inner().unwrap().iter().filter(|l| l.starts_with("sleep: ")).count();
        assert_eq!(ran, jobs - kept, "the finished jobs did not run again");
        assert_eq!(resumed_journal.counts().0, kept);
        let bytes = |t: &SpellBaseline| serde_json::to_string_pretty(t).unwrap();
        assert_eq!(bytes(&resumed.table), bytes(&first.table));
        assert_eq!(bytes(&resumed.table), bytes(&sleep_alone()), "the table is that of an uninterrupted run");
        let _ = std::fs::remove_dir_all(out.parent().unwrap());
    }

    #[test]
    fn a_regen_of_one_changed_spell_reads_every_control_from_the_stored_rows() {
        let (panel, party) = (panel(), party());
        let both = spec(&party, &panel, &["sleep", "magic-missile"]);
        let first = &sleep_and_magic_missile().table;
        assert!(!first.controls.is_empty() && first.controls.iter().all(|c| c.outcomes.len() == 1));
        assert!(committed_status(&first, &party, &panel, 1).stale.is_empty());

        let mut prior = first.clone();
        prior.controls.iter_mut().for_each(|c| c.outcomes = "0".into());
        prior.spells.iter_mut().find(|s| s.id == "sleep").unwrap().rows[0].fingerprint = Some("stale".into());
        let regen = Regen::incremental(Some(&prior));
        let plan = plan(&both, &regen).unwrap();
        let fights_of_sleep_only = plan.units.iter().filter(|u| u.starts_with("sleep: ")).count() as u64;
        assert_eq!(plan.fights, fights_of_sleep_only, "no control fight is planned");
        assert!(!plan.units.iter().any(|u| u.starts_with("control ")));

        let repaired = generate(&both, &regen, &|_, _, _| {}, None).unwrap().table;
        assert_eq!(repaired.controls, prior.controls, "the stored controls were kept as they were");
        let sleep = repaired.spell("sleep").unwrap();
        assert!(sleep.rows.iter().filter_map(|r| r.control_win_rate).all(|w| w == 0.0), "the lift read the stored bits, not a new control");
    }

    #[test]
    fn a_missing_or_stale_stored_control_is_run_again_and_counted_in_the_status() {
        let (panel, party) = (panel(), party());
        let one = spec(&party, &panel, &["sleep"]);
        let first = sleep_alone();
        let mut prior = first.clone();
        prior.spells[0].rows[0].fingerprint = Some("stale".into());
        let dropped = prior.controls.remove(0);
        prior.controls[0].fingerprint = "old".into();
        let regen = Regen::incremental(Some(&prior));
        let planned = plan(&one, &regen).unwrap();
        assert_eq!(planned.units.iter().filter(|u| u.starts_with("control ")).count(), 2, "{:?}", planned.units);
        let repaired = generate(&one, &regen, &|_, _, _| {}, None).unwrap().table;
        assert_eq!(serde_json::to_value(&repaired.controls).unwrap(), serde_json::to_value(&first.controls).unwrap());
        assert!(repaired.controls.iter().any(|c| c.key() == dropped.key()));
        let (fixtures, spells, constants) = (baseline::embedded_fixtures().unwrap(), baseline::embedded_spells(), PolicyConstants::default());
        let rows = rows(&fixtures, &party, &spells, &constants, &panel, 1, batch::DEFAULT_MAX_ROUNDS);
        let status = prior.control_status(&rows);
        let reason_of = |key: &RowKey| status.stale.iter().find(|r| r.row == key.to_string()).map(|r| r.reasons[0].clone());
        assert!(reason_of(&dropped.key()).unwrap().contains("no stored control run"));
        assert!(reason_of(&prior.controls[0].key()).unwrap().contains("changed"));
        assert!(reason_of(&first.controls[2].key()).is_none(), "a current control is not stale");
    }

    #[test]
    fn generate_leaves_out_a_stale_panel_level_and_refuses_an_unknown_spell() {
        let (mut panel, party) = (panel().clone(), party());
        let err = generate(&spec(&party, &panel, &["nonesuch"]), &Regen::full(), &|_, _, _| {}, None).unwrap_err();
        assert!(err.to_string().contains("nonesuch"), "{err}");
        panel.levels[1].cells[0].fingerprint = "stale".into();
        let left = panel.levels[1].party_level;
        let table = generate(&spec(&party, &panel, &["magic-missile"]), &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        assert_eq!(table.left_out.iter().map(|(l, _)| *l).collect::<Vec<_>>(), vec![left]);
        assert!(table.spells[0].rows.iter().all(|r| r.plan.party_level != left));
        assert!(!table.spells[0].rows.is_empty());
    }
}
