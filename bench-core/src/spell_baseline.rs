//! The committed spell baseline: SRD spell lift at every row (ADR 0020, ADR 0033).
//!
//! Every modeled SRD spell is run through `spell_lift::run` against the committed spell panel, and
//! its rows are committed in `data/baseline/spell-lift.json`. Each row carries the row fingerprint
//! of the inputs that produced it, and is stale only when its own inputs have moved. A homebrew run
//! fights only its own spell and the control, and reads the SRD rows from this table.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::baseline::{self, Provenance};
use crate::batch::{BatchError, Party};
use crate::effect::Lighting;
use crate::journal::Journal;
use crate::regen::{Committed, Fate, Generated, Plan, Regen};
use crate::row_fingerprint::{Knobs, Recipe, RowKey, Rows, RULES_EPOCH};
use crate::spell::{SpellBook, SpellEffect};
use crate::spell_lift::{self, ControlRow, LiftRun, LiftSpec, Paired, Row, INTERVAL_METHOD};
use crate::spell_panel::{self, SpellPanel};
use crate::stat_block::StatBlock;
use crate::tactics::PolicyConstants;

pub const TABLE_VERSION: u32 = 2;

/// One SRD spell's rows. A row's per-member detail is left out of the table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellRows {
    pub id: String,
    pub name: String,
    pub level: u8,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellBaseline {
    pub version: u32,
    pub fights_per_member: u32,
    pub max_rounds: u32,
    pub party: String,
    /// How each row's interval is stated.
    pub interval: String,
    pub spells: Vec<SpellRows>,
    /// The control runs the rows were measured against, one per control and panel member, so a spell
    /// test and a regen run only the spell half (ADR 0020).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<ControlRow>,
    /// Party levels `generate` left out because their panel cells were stale, each with why.
    #[serde(skip)]
    pub left_out: Vec<(u8, String)>,
}

/// A committed lift row whose fingerprint is not the one its inputs give now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StaleSpellRow {
    pub row: String,
    pub reasons: Vec<String>,
}

/// How many lift rows were checked and which of them are stale.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct SpellRowStatus {
    pub total: usize,
    pub stale: Vec<StaleSpellRow>,
}

impl SpellRowStatus {
    /// One warning line for a report, or `None` when every row it reads is current (ADR 0033).
    pub fn summary(&self, subject: &str) -> Option<String> {
        if self.stale.is_empty() {
            return None;
        }
        let mut reasons: Vec<&str> = Vec::new();
        for reason in self.stale.iter().flat_map(|r| &r.reasons) {
            if !reasons.contains(&reason.as_str()) {
                reasons.push(reason);
            }
        }
        let mut out = format!("{} of {} spell rows {subject} are stale ({}): ", self.stale.len(), self.total, reasons.join(", "));
        out.push_str(&self.stale.iter().take(3).map(|r| r.row.as_str()).collect::<Vec<_>>().join(", "));
        if self.stale.len() > 3 {
            out.push_str(", and others");
        }
        Some(out)
    }
}

/// The rows of the spell side as the inputs in hand give them: control runs and lift rows at
/// `fights` and `max_rounds`, the panel at its own seed and knobs.
pub fn rows<'a>(
    fixtures: &'a [StatBlock],
    party: &'a Party,
    spells: &'a [SpellEffect],
    constants: &'a PolicyConstants,
    panel: &'a SpellPanel,
    fights: u32,
    max_rounds: u32,
) -> Rows<'a> {
    rows_lit(fixtures, party, spells, constants, panel, fights, max_rounds, Lighting::Unspecified)
}

#[allow(clippy::too_many_arguments)]
fn rows_lit<'a>(
    fixtures: &'a [StatBlock],
    party: &'a Party,
    spells: &'a [SpellEffect],
    constants: &'a PolicyConstants,
    panel: &'a SpellPanel,
    fights: u32,
    max_rounds: u32,
    lighting: Lighting,
) -> Rows<'a> {
    let own = |fights, max_rounds| Knobs { fights, max_rounds, lighting: Lighting::Unspecified };
    Rows::new(Recipe {
        fixtures,
        party,
        spells,
        constants,
        panel_levels: &panel.levels,
        rules_epoch: RULES_EPOCH,
        curve_base_seed: baseline::DEFAULT_BASE_SEED,
        panel_base_seed: panel.base_seed,
        curve: own(fights, max_rounds),
        panel: own(panel.fights, panel.max_rounds),
        lift: Knobs { fights, max_rounds, lighting },
    })
}

/// The fingerprint of every control run a run at `fights`, `max_rounds` and `lighting` could read.
pub fn control_fingerprints(party: &Party, panel: &SpellPanel, fights: u32, max_rounds: u32, lighting: Lighting) -> Result<BTreeMap<RowKey, String>, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
    let now = rows_lit(&fixtures, party, &spells, &constants, panel, fights, max_rounds, lighting);
    now.keys().into_iter().filter(|k| matches!(k, RowKey::Control { .. })).map(|k| now.fingerprint(&k).map(|f| (k, f))).collect()
}

fn lift_key(spell_id: &str, row: &Row) -> RowKey {
    RowKey::Lift { spell: spell_id.to_string(), party_level: row.plan.party_level, cast_level: row.plan.cast_level }
}

impl SpellBaseline {
    pub fn spell(&self, id: &str) -> Option<&SpellRows> {
        self.spells.iter().find(|s| s.id == id)
    }

    /// The row of `id` at one party level and cast level; a cantrip has no cast level.
    pub fn row(&self, id: &str, party_level: u8, cast_level: Option<u8>) -> Option<&Row> {
        self.spell(id)?.rows.iter().find(|r| r.plan.party_level == party_level && r.plan.cast_level == cast_level)
    }

    fn committed(&self) -> BTreeMap<RowKey, &Row> {
        self.spells.iter().flat_map(|s| s.rows.iter().map(move |r| (lift_key(&s.id, r), r))).collect()
    }

    fn judge(rows: &Rows, key: &RowKey, row: Option<&Row>) -> Option<StaleSpellRow> {
        let stale = |reason: String| Some(StaleSpellRow { row: key.to_string(), reasons: vec![reason] });
        let Some(row) = row else { return stale("the table has no committed row".into()) };
        let Some(stamp) = &row.fingerprint else { return stale("the row carries no fingerprint, so it was never checked against its inputs".into()) };
        match rows.fingerprint(key) {
            Err(e) => stale(format!("its inputs cannot be read: {e}")),
            Ok(now) if &now != stamp => stale("an input of the row changed since it was stamped".into()),
            Ok(_) => None,
        }
    }

    /// Every committed row against the fingerprint its inputs give now. A missing row and a row
    /// nothing asks for now both count as stale.
    pub fn row_status(&self, rows: &Rows) -> SpellRowStatus {
        let committed = self.committed();
        let asked: BTreeSet<RowKey> = rows.keys().into_iter().filter(|k| matches!(k, RowKey::Lift { .. })).collect();
        let mut stale: Vec<StaleSpellRow> = asked.iter().filter_map(|key| Self::judge(rows, key, committed.get(key).copied())).collect();
        let orphans: Vec<&RowKey> = committed.keys().filter(|k| !asked.contains(*k)).collect();
        stale.extend(orphans.iter().map(|k| StaleSpellRow { row: k.to_string(), reasons: vec!["nothing asks for this row now: its spell is gone or has no row there".into()] }));
        let controls = self.control_status(rows);
        stale.extend(controls.stale);
        SpellRowStatus { total: asked.len() + orphans.len() + controls.total, stale }
    }

    /// The stored control run for `key` when its fingerprint is the one its inputs give now.
    fn current_control(&self, rows: &Rows, key: &RowKey) -> bool {
        self.controls.iter().any(|c| &c.key() == key && rows.fingerprint(key).is_ok_and(|now| now == c.fingerprint))
    }

    /// Every stored control run against the control runs the recipe asks for.
    fn control_status(&self, rows: &Rows) -> SpellRowStatus {
        let held: BTreeMap<RowKey, &ControlRow> = self.controls.iter().map(|c| (c.key(), c)).collect();
        let asked: BTreeSet<RowKey> = rows.keys().into_iter().filter(|k| matches!(k, RowKey::Control { .. })).collect();
        let stale_row = |key: &RowKey, reason: &str| StaleSpellRow { row: key.to_string(), reasons: vec![reason.into()] };
        let mut stale: Vec<StaleSpellRow> = asked
            .iter()
            .filter_map(|key| match held.get(key) {
                None => Some(stale_row(key, "the table has no stored control run")),
                Some(c) if rows.fingerprint(key).ok().as_ref() != Some(&c.fingerprint) => Some(stale_row(key, "an input of the control run changed since it was stored")),
                Some(_) => None,
            })
            .collect();
        let orphans: Vec<&RowKey> = held.keys().filter(|k| !asked.contains(*k)).collect();
        stale.extend(orphans.iter().map(|k| stale_row(k, "nothing asks for this control run now")));
        SpellRowStatus { total: asked.len() + orphans.len(), stale }
    }

    /// The keys of the committed rows of the other spells of `level` at one party and cast level,
    /// the rows a placement reads.
    pub fn peer_keys(&self, level: u8, own_id: &str, party_level: u8, cast_level: Option<u8>) -> Vec<RowKey> {
        let key = |s: &SpellRows| RowKey::Lift { spell: s.id.clone(), party_level, cast_level };
        self.spells
            .iter()
            .filter(|s| s.level == level && s.id != own_id && s.rows.iter().any(|r| r.plan.party_level == party_level && r.plan.cast_level == cast_level))
            .map(key)
            .collect()
    }

    /// Only the committed rows named in `reads`.
    pub fn read_status(&self, rows: &Rows, reads: &[RowKey]) -> SpellRowStatus {
        let committed = self.committed();
        let reads: BTreeSet<&RowKey> = reads.iter().collect();
        let stale = reads.iter().filter_map(|key| Self::judge(rows, key, committed.get(*key).copied())).collect();
        SpellRowStatus { total: reads.len(), stale }
    }
}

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
/// pool, and a spell is journaled when its last job finishes. `progress` counts those jobs.
pub fn generate(spec: &GenerateSpec, regen: &Regen<SpellBaseline>, progress: &(dyn Fn(usize, usize, &str) + Sync), journal: Option<&Journal>) -> Result<Generated<SpellBaseline>, BatchError> {
    let inputs = Inputs::read()?;
    let now = inputs.rows(spec);
    let Split { skip_levels, left_out, entries, kept, to_run } = split(spec, regen, &inputs)?;
    let reused = kept.iter().map(|s| s.rows.len()).sum();
    let controls = spell_lift::ControlCache::with_stored(reusable(regen).map_or(&[], |prior| &prior.controls));
    let mut spells: Vec<SpellRows> = Vec::new();
    let mut pooled: Vec<(&SpellEffect, LiftSpec, LiftRun)> = Vec::new();
    for entry in to_run {
        if let Some(done) = journal.and_then(|j| j.take::<SpellRows>(&format!("spell/{}", entry.id))) {
            spells.push(done);
            continue;
        }
        let lift = lift_spec(spec, &entry.id, &skip_levels);
        let run = LiftRun::prepare(&lift)?;
        pooled.push((entry, lift, run));
    }
    let slots: Vec<Slot> = pooled.iter().map(|(_, _, run)| Slot { paired: Mutex::new((0..run.jobs().len()).map(|_| None).collect()), left: AtomicUsize::new(run.jobs().len()) }).collect();
    let spell_rows = |k: usize, done: Vec<Paired>| -> Result<SpellRows, BatchError> {
        let (entry, lift, run) = &pooled[k];
        let report = run.finish(lift, false, done)?;
        let rows = report.rows.into_iter().map(|row| Row { members: vec![], ..row }).collect();
        let finished = SpellRows { id: entry.id.clone(), name: entry.name.clone(), level: entry.level, rows };
        if let Some(journal) = journal {
            journal.record(&format!("spell/{}", entry.id), &finished)?;
        }
        Ok(finished)
    };
    for (k, (_, _, run)) in pooled.iter().enumerate() {
        if run.jobs().is_empty() {
            spells.push(spell_rows(k, vec![])?);
        }
    }
    struct PoolJob {
        spell: usize,
        job: usize,
        label: String,
    }
    let jobs: Vec<PoolJob> = pooled
        .iter()
        .enumerate()
        .flat_map(|(k, (entry, _, run))| run.job_labels().enumerate().map(move |(job, label)| PoolJob { spell: k, job, label: format!("{}: {label}", entry.id) }))
        .collect();
    let finished = baseline::run_parallel(
        &jobs,
        spec.threads,
        |j| &j.label,
        |j| {
            let (_, lift, run) = &pooled[j.spell];
            let paired = LiftRun::pair(lift, &controls, &run.jobs()[j.job])?;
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
    controls: &spell_lift::ControlCache,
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

/// The party levels of `panel` whose cells are not the ones their inputs give now, each with why.
pub fn stale_panel_levels(panel: &SpellPanel, party: &Party) -> Result<Vec<(u8, String)>, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
    Ok(panel.stale_levels(&panel_side(panel, &fixtures, party, &spells, &constants)))
}

/// The committed rows named in `reads`, against the fingerprints a run at `fights` and `max_rounds` gives them.
pub fn read_rows_status(table: &SpellBaseline, party: &Party, panel: &SpellPanel, fights: u32, max_rounds: u32, reads: &[RowKey]) -> Result<SpellRowStatus, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
    Ok(table.read_status(&rows(&fixtures, party, &spells, &constants, panel, fights, max_rounds), reads))
}

/// Every committed row of `table` against the inputs a regen would use now, at the default fights and rounds.
pub fn table_status(table: &SpellBaseline, party: &Party, panel: &SpellPanel) -> Result<SpellRowStatus, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
    Ok(table.row_status(&rows(&fixtures, party, &spells, &constants, panel, crate::batch::DEFAULT_FIGHTS, crate::batch::DEFAULT_MAX_ROUNDS)))
}

fn panel_side<'a>(panel: &'a SpellPanel, fixtures: &'a [StatBlock], party: &'a Party, spells: &'a [SpellEffect], constants: &'a PolicyConstants) -> Rows<'a> {
    spell_panel::panel_rows(fixtures, party, spells, constants, panel.base_seed, panel.fights, panel.max_rounds)
}

/// Dev only. Give the named SRD spells' committed rows the fingerprints their inputs give now,
/// without fighting, and record them as adopted. Returns one line per row saying what was stamped
/// and why, for the command to print.
pub fn stamp_rows(table: &mut SpellBaseline, rows: &Rows, spell_ids: &[String], because: &str) -> Result<Vec<String>, BatchError> {
    let mut out = Vec::new();
    for id in spell_ids {
        let spell = table.spells.iter_mut().find(|s| &s.id == id).ok_or_else(|| BatchError::NotFound(format!("`{id}` has no rows in the spell baseline")))?;
        for row in &mut spell.rows {
            let key = RowKey::Lift { spell: id.clone(), party_level: row.plan.party_level, cast_level: row.plan.cast_level };
            row.fingerprint = Some(rows.fingerprint(&key)?);
            row.provenance = Some(Provenance::Adopted);
            out.push(format!("stamped {key}: adopted without fighting, because {because}"));
        }
    }
    Ok(out)
}

/// Dev only. Stamp the panel, one level at a time, with the fingerprints its cells have now.
pub fn stamp_panel(panel: &mut SpellPanel, rows: &Rows, because: &str) -> Result<Vec<String>, BatchError> {
    let mut out = Vec::new();
    for level in &mut panel.levels {
        level.stamp(rows)?;
        out.push(format!("stamped the panel at party level {}: adopted without fighting, because {because}", level.party_level));
    }
    Ok(out)
}

/// Dev only. `stamp_panel` and `stamp_rows` on the files at `panel_path` and `table_path`, writing
/// back whatever changed. Returns the lines they print.
pub fn stamp_files(panel_path: &std::path::Path, table_path: &std::path::Path, panel: bool, lift_ids: &[String], because: &str, party: &Party) -> Result<Vec<String>, BatchError> {
    let read = |path: &std::path::Path| std::fs::read_to_string(path).map_err(|e| BatchError::Invalid(format!("cannot read {}: {e}", path.display())));
    let write = |path: &std::path::Path, text: String| crate::journal::write_atomic(path, (text + "\n").as_bytes()).map_err(|e| BatchError::Invalid(e.to_string()));
    let parse = |e: serde_json::Error, path: &std::path::Path| BatchError::Invalid(format!("{}: {e}", path.display()));
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
    let mut out = Vec::new();
    let mut panel_file: SpellPanel = serde_json::from_str(&read(panel_path)?).map_err(|e| parse(e, panel_path))?;
    if panel {
        let reference = panel_file.clone();
        let side = panel_side(&reference, &fixtures, party, &spells, &constants);
        out.extend(stamp_panel(&mut panel_file, &side, because)?);
        write(panel_path, serde_json::to_string_pretty(&panel_file).map_err(|e| BatchError::Invalid(e.to_string()))?)?;
    }
    if !lift_ids.is_empty() {
        let mut table: SpellBaseline = serde_json::from_str(&read(table_path)?).map_err(|e| parse(e, table_path))?;
        let now = rows(&fixtures, party, &spells, &constants, &panel_file, table.fights_per_member, table.max_rounds);
        out.extend(stamp_rows(&mut table, &now, lift_ids, because)?);
        write(table_path, serde_json::to_string_pretty(&table).map_err(|e| BatchError::Invalid(e.to_string()))?)?;
    }
    Ok(out)
}

/// The committed table embedded at build time, if there was one.
pub fn embedded() -> Option<Result<SpellBaseline, BatchError>> {
    crate::embedded::spell_lift_json()
        .map(|text| serde_json::from_str(text).map_err(|e| BatchError::Invalid(format!("embedded spell baseline is invalid: {e}"))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::batch;
    use crate::spell_lift::RowStatus;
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
