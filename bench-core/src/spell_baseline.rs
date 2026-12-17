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
use crate::spell_lift::{self, LiftRun, LiftSpec, Paired, Row, INTERVAL_METHOD};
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
        lift: own(fights, max_rounds),
    })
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

/// Run every modeled SRD spell through the lift runner. A party level whose panel cells are stale
/// is left out and named in `left_out`, because its rows would be stale at birth. `progress` gets
/// `(done, total, spell id)` as each spell finishes.
pub fn generate(spec: &GenerateSpec, progress: &(dyn Fn(usize, usize, &str) + Sync)) -> Result<SpellBaseline, BatchError> {
    Ok(generate_journaled(spec, &Regen::full(), progress, None)?.table)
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

/// What `generate_journaled` would run under `regen`, without fighting. Each unit is one spell's
/// panel-member job, and the fights are those jobs' spell fights and each distinct control run once.
pub fn plan(spec: &GenerateSpec, regen: &Regen<SpellBaseline>) -> Result<Plan, BatchError> {
    let Split { skip_levels, kept, to_run, .. } = split(spec, regen, &Inputs::read()?)?;
    let (mut units, mut spell_fights, mut controls) = (Vec::new(), 0, BTreeSet::new());
    for entry in &to_run {
        let run = LiftRun::prepare(&lift_spec(spec, &entry.id, &skip_levels))?;
        units.extend(run.job_labels().map(|label| format!("{}: {label}", entry.id)));
        spell_fights += run.jobs().len() as u64 * u64::from(spec.fights);
        controls.extend(run.control_keys());
    }
    Ok(Plan { units, reused: kept.len(), fights: spell_fights + controls.len() as u64 * u64::from(spec.fights), note: None })
}

struct Slot {
    paired: Mutex<Vec<Option<Paired>>>,
    left: AtomicUsize,
}

/// Build the table from the spells of `regen.prior` whose rows are current and a lift run for every
/// spell whose rows are missing or stale. Every panel-member job of every spell that runs goes into one
/// pool, and a spell is journaled when its last job finishes. `progress` counts those jobs.
pub fn generate_journaled(spec: &GenerateSpec, regen: &Regen<SpellBaseline>, progress: &(dyn Fn(usize, usize, &str) + Sync), journal: Option<&Journal>) -> Result<Generated<SpellBaseline>, BatchError> {
    let inputs = Inputs::read()?;
    let now = inputs.rows(spec);
    let Split { skip_levels, left_out, entries, kept, to_run } = split(spec, regen, &inputs)?;
    let reused = kept.iter().map(|s| s.rows.len()).sum();
    let controls = spell_lift::ControlCache::default();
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
        left_out,
    };
    Ok(Generated { table, reused, ran })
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
        level.fingerprint = spell_panel::level_fingerprint(rows, level)?;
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

    /// The committed panel cut to its single members and one group member a level, stamped for the
    /// cut, so a stale panel level does not decide these tests.
    fn panel() -> SpellPanel {
        let mut panel = spell_panel::embedded().expect("the spell panel is committed").expect("the panel parses");
        for level in &mut panel.levels {
            level.group.truncate(1);
        }
        let party = batch::standard_party().unwrap();
        let (fixtures, spells, constants) = (baseline::embedded_fixtures().unwrap(), baseline::embedded_spells(), PolicyConstants::default());
        let side = panel_side(&panel, &fixtures, &party, &spells, &constants);
        let stamps: Vec<String> = panel.levels.iter().map(|l| spell_panel::level_fingerprint(&side, l).unwrap()).collect();
        for (level, stamp) in panel.levels.iter_mut().zip(stamps) {
            level.fingerprint = stamp;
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
        let (panel, party) = (panel(), batch::standard_party().unwrap());
        let table = generate(&spec(&party, &panel, &["sleep"]), &|_, _, _| {}).unwrap();
        assert!(table.spells[0].rows.iter().all(|r| r.fingerprint.is_some() && r.provenance == Some(Provenance::Generated)));
        assert!(committed_status(&table, &party, &panel, 1).stale.is_empty());
        let at_default = table_status(&table, &party, &panel).unwrap();
        assert_eq!(at_default.stale.len(), at_default.total, "a table fought at 1 fight is stale against the default fights a regen uses");
        assert_eq!(committed_status(&table, &party, &panel, 40).stale.len(), table.spells[0].rows.len(), "a different fight count moves every row");
    }

    #[test]
    fn generate_gives_a_spell_its_rows_without_member_detail_and_a_row_matches_a_direct_run() {
        let (panel, party) = (panel(), batch::standard_party().unwrap());
        let table = generate(&spec(&party, &panel, &["sleep"]), &|_, _, _| {}).unwrap();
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
        let (panel, party) = (panel(), batch::standard_party().unwrap());
        let both = spec(&party, &panel, &["sleep", "magic-missile"]);
        let json = |t: &SpellBaseline| serde_json::to_value(t).unwrap();
        let first = generate_journaled(&both, &Regen::full(), &|_, _, _| {}, None).unwrap();
        assert_eq!(first.reused, 0);
        let again = generate_journaled(&both, &Regen::incremental(Some(&first.table)), &|_, _, _| {}, None).unwrap();
        assert_eq!((again.reused, again.ran), (first.ran, 0));
        assert_eq!(json(&again.table), json(&first.table));

        let mut prior = first.table.clone();
        prior.spells.iter_mut().find(|s| s.id == "sleep").unwrap().rows[0].fingerprint = Some("stale".into());
        let sleep_rows = prior.spell("sleep").unwrap().rows.len();
        let ran_ids = std::sync::Mutex::new(Vec::new());
        let repaired = generate_journaled(&both, &Regen::incremental(Some(&prior)), &|_, _, id| ran_ids.lock().unwrap().push(id.to_string()), None).unwrap();
        let ran_ids = ran_ids.into_inner().unwrap();
        assert!(!ran_ids.is_empty() && ran_ids.iter().all(|label| label.starts_with("sleep: ")), "{ran_ids:?}");
        assert_eq!(repaired.ran, sleep_rows);
        assert_eq!(json(&repaired.table), json(&first.table));

        let alone = generate(&spec(&party, &panel, &["sleep"]), &|_, _, _| {}).unwrap();
        let as_value = |s: &SpellRows| serde_json::to_value(s).unwrap();
        assert_eq!(as_value(&alone.spells[0]), as_value(first.table.spell("sleep").unwrap()), "a spell run alone gives the row of a full run");
    }

    #[test]
    fn generate_leaves_out_a_stale_panel_level_and_refuses_an_unknown_spell() {
        let (mut panel, party) = (panel(), batch::standard_party().unwrap());
        let err = generate(&spec(&party, &panel, &["nonesuch"]), &|_, _, _| {}).unwrap_err();
        assert!(err.to_string().contains("nonesuch"), "{err}");
        panel.levels[1].fingerprint = "stale".into();
        let left = panel.levels[1].party_level;
        let table = generate(&spec(&party, &panel, &["magic-missile"]), &|_, _, _| {}).unwrap();
        assert_eq!(table.left_out.iter().map(|(l, _)| *l).collect::<Vec<_>>(), vec![left]);
        assert!(table.spells[0].rows.iter().all(|r| r.plan.party_level != left));
        assert!(!table.spells[0].rows.is_empty());
    }
}
