//! The committed spell baseline table: SRD spell lift at every row (ADR 0020, ADR 0033).
//!
//! Every modeled SRD spell is run through `spell_lift::run` against the committed spell panel, and
//! its rows are committed in `data/baseline/spell-lift.json`. Each row carries the row fingerprint
//! of the inputs that produced it, and is stale only when its own inputs have moved. A homebrew run
//! fights only its own spell and the control, and reads the SRD rows from this table. The table and
//! its freshness checks live here; `generate` builds it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::row::{ControlRow, Row};
use crate::baseline::{self, Provenance};
use crate::batch::{BatchError, Party};
use crate::effect::Lighting;
use crate::row_fingerprint::{Knobs, Recipe, RowKey, Rows, RULES, RULES_EPOCH};
use crate::spell::SpellEffect;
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
        rules: RULES,
        curve_base_seed: baseline::DEFAULT_BASE_SEED,
        panel_base_seed: panel.base_seed,
        curve: own(fights, max_rounds),
        panel: own(panel.fights, panel.max_rounds),
        lift: Knobs { fights, max_rounds, lighting },
    })
}

/// The fingerprint of every control run a run at `fights`, `max_rounds` and `lighting` could read.
pub fn control_fingerprints(party: &Party, panel: &SpellPanel, fights: u32, max_rounds: u32, lighting: Lighting) -> Result<BTreeMap<RowKey, String>, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells()?, PolicyConstants::default());
    let now = rows_lit(&fixtures, party, &spells, &constants, panel, fights, max_rounds, lighting);
    now.keys().into_iter().filter(|k| matches!(k, RowKey::Control { .. })).map(|k| now.fingerprint(&k).map(|f| (k, f))).collect()
}

pub(super) fn lift_key(spell_id: &str, row: &Row) -> RowKey {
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

    pub(super) fn committed(&self) -> BTreeMap<RowKey, &Row> {
        self.spells.iter().flat_map(|s| s.rows.iter().map(move |r| (lift_key(&s.id, r), r))).collect()
    }

    pub(super) fn judge(rows: &Rows, key: &RowKey, row: Option<&Row>) -> Option<StaleSpellRow> {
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
    pub(super) fn current_control(&self, rows: &Rows, key: &RowKey) -> bool {
        self.controls.iter().any(|c| &c.key() == key && rows.fingerprint(key).is_ok_and(|now| now == c.fingerprint))
    }

    /// Every stored control run against the control runs the recipe asks for.
    pub(super) fn control_status(&self, rows: &Rows) -> SpellRowStatus {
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

/// The party levels of `panel` whose cells are not the ones their inputs give now, each with why.
pub fn stale_panel_levels(panel: &SpellPanel, party: &Party) -> Result<Vec<(u8, String)>, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells()?, PolicyConstants::default());
    Ok(panel.stale_levels(&panel_side(panel, &fixtures, party, &spells, &constants)))
}

/// The committed rows named in `reads`, against the fingerprints their inputs give at `fights` and `max_rounds`.
pub fn read_rows_status(table: &SpellBaseline, party: &Party, panel: &SpellPanel, fights: u32, max_rounds: u32, reads: &[RowKey]) -> Result<SpellRowStatus, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells()?, PolicyConstants::default());
    Ok(table.read_status(&rows(&fixtures, party, &spells, &constants, panel, fights, max_rounds), reads))
}

/// Every committed row of `table` against the inputs a regen would use now, at the default fights and rounds.
pub fn table_status(table: &SpellBaseline, party: &Party, panel: &SpellPanel) -> Result<SpellRowStatus, BatchError> {
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells()?, PolicyConstants::default());
    Ok(table.row_status(&rows(&fixtures, party, &spells, &constants, panel, crate::batch::DEFAULT_FIGHTS, crate::batch::DEFAULT_MAX_ROUNDS)))
}

pub(super) fn panel_side<'a>(panel: &'a SpellPanel, fixtures: &'a [StatBlock], party: &'a Party, spells: &'a [SpellEffect], constants: &'a PolicyConstants) -> Rows<'a> {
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
    let (fixtures, spells, constants) = (baseline::embedded_fixtures()?, baseline::embedded_spells()?, PolicyConstants::default());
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
