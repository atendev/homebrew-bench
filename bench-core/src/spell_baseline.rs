//! The committed spell baseline: SRD spell lift at every row (ADR 0020, ADR 0033).
//!
//! Every modeled SRD spell is run through `spell_lift::run` against the committed spell panel, and
//! its rows are committed in `data/baseline/spell-lift.json`. Each row carries the row fingerprint
//! of the inputs that produced it, and is stale only when its own inputs have moved. A homebrew run
//! fights only its own spell and the control, and reads the SRD rows from this table.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::baseline::{self, Provenance};
use crate::batch::{BatchError, Party};
use crate::effect::Lighting;
use crate::journal::Journal;
use crate::row_fingerprint::{Knobs, Recipe, RowKey, Rows, RULES_EPOCH};
use crate::spell::{SpellBook, SpellEffect};
use crate::spell_lift::{self, LiftSpec, Row, INTERVAL_METHOD};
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
        let _ = write!(out, "{}", self.stale.iter().take(3).map(|r| r.row.as_str()).collect::<Vec<_>>().join(", "));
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

fn lift_key(spell: &SpellRows, row: &Row) -> RowKey {
    RowKey::Lift { spell: spell.id.clone(), party_level: row.plan.party_level, cast_level: row.plan.cast_level }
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
        self.spells.iter().flat_map(|s| s.rows.iter().map(move |r| (lift_key(s, r), r))).collect()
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
    generate_journaled(spec, progress, None)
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
        Ok(baseline::hash_json(&("spells", stamps)))
    }
}

/// `generate`, journaling each finished spell and reusing those already in `journal`.
pub fn generate_journaled(spec: &GenerateSpec, progress: &(dyn Fn(usize, usize, &str) + Sync), journal: Option<&Journal>) -> Result<SpellBaseline, BatchError> {
    let (fixtures, now_spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells(), PolicyConstants::default());
    let now = rows(&fixtures, spec.party, &now_spells, &constants, spec.panel, spec.fights, spec.max_rounds);
    let left_out = spec.panel.stale_levels(&panel_side(spec.panel, &fixtures, spec.party, &now_spells, &constants));
    let skip_levels: Vec<u8> = left_out.iter().map(|(level, _)| *level).collect();
    let book = SpellBook::srd().map_err(|e| BatchError::Invalid(e.into()))?;
    let mut entries = book.srd_entries();
    if let Some(unknown) = spec.only.iter().find(|id| !entries.iter().any(|s| &s.id == *id)) {
        return Err(BatchError::NotFound(format!("`{unknown}` is not an SRD spell in the effects file")));
    }
    if !spec.only.is_empty() {
        entries.retain(|s| spec.only.contains(&s.id));
    }
    let controls = spell_lift::ControlCache::default();
    let mut spells = baseline::run_journaled(
        &entries,
        spec.threads,
        |s| &s.id,
        |s| {
            let lift = LiftSpec {
                spell_id: s.id.clone(),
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
                skip_levels: skip_levels.clone(),
            };
            let report = spell_lift::run_shared(&lift, &controls, false, &|_, _, _| {})?;
            let rows = report.rows.into_iter().map(|row| Row { members: vec![], ..row }).collect();
            Ok(SpellRows { id: s.id.clone(), name: s.name.clone(), level: s.level, rows })
        },
        progress,
        journal,
        "spell",
    )?;
    for spell in &mut spells {
        for row in &mut spell.rows {
            row.fingerprint = Some(now.fingerprint(&lift_key(&SpellRows { id: spell.id.clone(), name: String::new(), level: 0, rows: vec![] }, row))?);
            row.provenance = Some(Provenance::Generated);
        }
    }
    Ok(SpellBaseline {
        version: TABLE_VERSION,
        fights_per_member: spec.fights,
        max_rounds: spec.max_rounds,
        party: spec.party_name.clone(),
        interval: INTERVAL_METHOD.into(),
        spells,
        left_out,
    })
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

    /// The committed panel cut to its three single members and one group member a level, with its measuring inputs stamped as this
    /// run's, so the stale-panel refusal in `generate` does not decide these tests.
    fn panel() -> SpellPanel {
        let mut panel = spell_panel::embedded().expect("the spell panel is committed").expect("the panel parses");
        for level in &mut panel.levels {
            level.group.truncate(1);
        }
        panel.inputs = baseline::fingerprints_for(&batch::standard_party().unwrap(), &PolicyConstants::default());
        panel.effects = spell_panel::effects_hash();
        panel.fingerprint = spell_panel::fingerprint(&panel.levels);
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

    fn table() -> SpellBaseline {
        let panel = panel();
        let party = batch::standard_party().unwrap();
        let fingerprints = fingerprints_for(&party, &PolicyConstants::default(), &panel, 100);
        SpellBaseline { version: TABLE_VERSION, fights_per_member: 100, max_rounds: 20, party: "standard".into(), interval: INTERVAL_METHOD.into(), fingerprints, spells: vec![] }
    }

    #[test]
    fn a_table_is_current_against_its_own_inputs_and_names_each_input_that_moved() {
        let table = table();
        let now = table.fingerprints.clone();
        assert!(table.stale_reasons(&now).is_empty());
        let moved = |edit: &dyn Fn(&mut SpellFingerprints)| {
            let mut run = now.clone();
            edit(&mut run);
            table.stale_reasons(&run)
        };
        assert_eq!(moved(&|f| f.effects = "other".into()), vec!["the spell effects file changed"]);
        assert_eq!(moved(&|f| f.panel = "other".into()), vec!["the spell panel differs from the one the spell baseline was computed against"]);
        assert_eq!(moved(&|f| f.fights = 40), vec!["this run fights 40 per panel member and the spell baseline used 100"]);
        assert!(moved(&|f| f.inputs.party = "other".into())[0].contains("spell baseline"));
        assert!(moved(&|f| f.inputs.policy_version += 1)[0].contains("tactics policy"));
        assert!(moved(&|f| f.inputs.engine_version = "0.0.1".into())[0].contains("the engine is 0.0.1"));
        assert!(moved(&|f| f.inputs.fixture_set = "other".into())[0].contains("fixture set"));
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
        assert_eq!(table.fingerprints, fingerprints_for(&party, &PolicyConstants::default(), &panel, 1));
        assert!(table.stale_reasons(&fingerprints_for(&party, &PolicyConstants::default(), &panel, 1)).is_empty());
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
        };
        let direct = spell_lift::run(&lift, &|_, _, _| {}).unwrap();
        assert_eq!(sleep.win_lift, direct.rows[0].win_lift);
        assert_eq!(sleep.control_win_rate, direct.rows[0].control_win_rate);
    }

    #[test]
    fn generate_refuses_a_stale_panel_and_an_unknown_spell() {
        let (mut panel, party) = (panel(), batch::standard_party().unwrap());
        let err = generate(&spec(&party, &panel, &["nonesuch"]), &|_, _, _| {}).unwrap_err();
        assert!(err.to_string().contains("nonesuch"), "{err}");
        panel.inputs.engine_version = "0.0.1".into();
        let err = generate(&spec(&party, &panel, &["sleep"]), &|_, _, _| {}).unwrap_err();
        assert!(err.to_string().contains("bench baseline panel"), "{err}");
    }
}
