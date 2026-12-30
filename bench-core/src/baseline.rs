//! The empirical CR baseline curve (ADR 0011).
//!
//! Every graduated SRD fixture fights the standard party at levels 1 to 20
//! under the batch tactics policy. Per-fixture results are committed in
//! `data/baseline/curve.json` together with per-`(CR, level)` cells. Every
//! fixture cell carries the row fingerprint of the inputs that produced it
//! (ADR 0033), so a row is stale on its own. A report compares a monster
//! against the cells and warns when the rows it reads are stale or its own
//! inputs differ from the baseline's.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::encounter::StandingAssumption;
use crate::effect::Lighting;
use crate::batch::fight::run_fights;
use crate::batch::{self, Band, BatchError, BatchSpec, Cell, Party, Spread};
use crate::journal::Journal;
use crate::regen::{Committed, Fate, Generated, Plan, Regen};
use crate::row_fingerprint::{Knobs, Parts, Recipe, RowKey, Rows, Feature, RULES, RULES_EPOCH};
use crate::spell::{SpellBook, SpellEffect};
use crate::stat_block::StatBlock;
use crate::tactics::{self, PolicyConstants};

pub const BASELINE_VERSION: u32 = 1;
/// Master seed the committed curve is generated from. Each fixture derives its own from this and its id.
pub const DEFAULT_BASE_SEED: u64 = 20_261_102;
/// Fewest fixtures a `(CR, level)` cell may rest on before it is labeled thin.
pub const MIN_FIXTURES: usize = 3;
/// Challenge ratings in ladder order. Pooling reaches one step either way.
pub const CR_LADDER: [f64; 34] = [
    0.0, 0.125, 0.25, 0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0,
    18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0,
];

/// The inputs a baseline was computed from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprints {
    pub fixture_set: String,
    pub party: String,
    pub policy_id: String,
    pub policy_version: u32,
    pub policy: String,
    pub engine_version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Range3 {
    pub p10: f64,
    pub median: f64,
    pub p90: f64,
}

impl From<&Spread> for Range3 {
    fn from(s: &Spread) -> Self {
        Self { p10: s.p10, median: s.median, p90: s.p90 }
    }
}

/// How a committed row got its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Fought by the engine that wrote its fingerprint, at the committed fight count.
    Generated,
    /// Fought by an earlier engine. A differential run against that engine showed the row unchanged under the current inputs (ADR 0033).
    Adopted,
}

/// The newest inputs the curve was stamped under, and the party and policy a run is compared with.
/// Staleness is each row's fingerprint and its reasons come from the row's own `CellInputs`, so a
/// file of rows from different moments still names the right input for each. `engine_version` is
/// provenance and never read for staleness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurveInputs {
    pub rules_epoch: u32,
    pub policy_id: String,
    pub policy_version: u32,
    pub policy: String,
    /// Hash of the whole party table.
    pub party: String,
    /// Hash of the party's blocks at each level.
    pub party_levels: BTreeMap<u8, String>,
    pub engine_version: String,
    /// The commit whose engine fought rows that are `adopted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adopted_from: Option<String>,
}

impl CurveInputs {
    pub fn now(party: &Party, constants: &PolicyConstants) -> Self {
        Self {
            rules_epoch: RULES_EPOCH,
            policy_id: tactics::POLICY_ID.into(),
            policy_version: tactics::POLICY_VERSION,
            policy: tactics::fingerprint(constants),
            party: party_hash(party),
            party_levels: party.iter().map(|(&level, blocks)| (level, hash_json(blocks))).collect(),
            engine_version: crate::ENGINE_VERSION.into(),
            adopted_from: None,
        }
    }
}

/// The facts one committed cell was stamped under, kept on the cell so a stale row can name the
/// input that moved for it alone. The cell's own `fights` and its row's `fixture` hash are the
/// other two pieces. The file's `inputs` block names only the newest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellInputs {
    pub rules_epoch: u32,
    /// As [`Parts::features`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub features: BTreeMap<Feature, u32>,
    pub policy: String,
    /// Hash of the party's blocks at this cell's level.
    pub party: String,
    pub base_seed: u64,
    pub max_rounds: u32,
}

/// One fixture at one party level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixtureCell {
    pub level: u8,
    pub fights: u32,
    pub wins: u32,
    pub deaths: u32,
    pub stalemates: u32,
    pub rounds_median: f64,
    pub dpr_median: f64,
    /// The row fingerprint of the inputs this cell was fought from.
    pub fingerprint: String,
    pub provenance: Provenance,
    pub inputs: CellInputs,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixtureRow {
    pub id: String,
    pub cr: f64,
    /// Hash of the fixture's stat block, so a stale row can say its fixture changed.
    pub fixture: String,
    /// Spell ids the fixture casts that the effects file lacks; those casts do nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing_spells: Vec<String>,
    /// Abilities with unmodeled parts or agent clauses; the fixture fought with them left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ignored_abilities: Vec<String>,
    pub cells: Vec<FixtureCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Excluded {
    pub id: String,
    pub reason: String,
}

/// All fixtures of one CR, or of the CR and its ladder neighbours, at one level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrCell {
    pub cr: f64,
    pub level: u8,
    pub fixtures: u32,
    /// CRs whose fixtures fill this cell; more than one means pooling.
    pub pooled_crs: Vec<f64>,
    pub thin: bool,
    pub fights: u32,
    pub wins: u32,
    pub deaths: u32,
    pub win_rate: f64,
    pub death_rate: f64,
    pub band: Band,
    /// Spread of the per-fixture median rounds.
    pub rounds: Range3,
    /// Spread of the per-fixture median monster damage per round.
    pub dpr: Range3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub version: u32,
    pub base_seed: u64,
    pub fights_per_cell: u32,
    pub max_rounds: u32,
    pub party: String,
    pub inputs: CurveInputs,
    pub excluded: Vec<Excluded>,
    pub fixtures: Vec<FixtureRow>,
    /// Pooled CR cells, rebuilt from `fixtures` by `build_cells` and never edited.
    pub cells: Vec<CrCell>,
}

/// Hex SHA-256 of a value's JSON. The value goes through `serde_json::Value`
/// first so hash-map fields come out in key order and the hash is stable.
pub fn hash_json<T: Serialize>(value: &T) -> String {
    let bytes = serde_json::to_value(value).and_then(|v| serde_json::to_vec(&v)).expect("stat blocks and parties serialize");
    hex::encode(Sha256::digest(bytes))
}

/// Hash of a fixture set, independent of order and file formatting.
pub fn fixture_set_hash(blocks: &[StatBlock]) -> String {
    let mut sorted: Vec<&StatBlock> = blocks.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    hash_json(&sorted)
}

/// Hash of a party table.
pub fn party_hash(party: &Party) -> String {
    hash_json(party)
}

/// Every embedded SRD fixture, parsed.
pub fn embedded_fixtures() -> Result<Vec<StatBlock>, BatchError> {
    parse_fixtures(crate::embedded::fixtures())
}

fn parse_fixtures<'a>(files: impl IntoIterator<Item = &'a (&'a str, &'a str)>) -> Result<Vec<StatBlock>, BatchError> {
    files
        .into_iter()
        .map(|(path, text)| serde_json::from_str(text).map_err(|e| BatchError::Invalid(format!("embedded fixture {path}: {e}"))))
        .collect()
}

fn embedded_fixture_set_hash() -> Result<&'static str, BatchError> {
    static HASH: OnceLock<Result<String, BatchError>> = OnceLock::new();
    HASH.get_or_init(|| embedded_fixtures().map(|fixtures| fixture_set_hash(&fixtures))).as_deref().map_err(Clone::clone)
}

/// Fingerprints for a run's inputs. The fixture set is always the embedded one.
pub fn fingerprints_for(party: &Party, constants: &PolicyConstants) -> Result<Fingerprints, BatchError> {
    Ok(Fingerprints {
        fixture_set: embedded_fixture_set_hash()?.to_string(),
        party: party_hash(party),
        policy_id: tactics::POLICY_ID.into(),
        policy_version: tactics::POLICY_VERSION,
        policy: tactics::fingerprint(constants),
        engine_version: crate::ENGINE_VERSION.into(),
    })
}

/// The committed baseline embedded at build time, if there was one.
pub fn embedded() -> Option<Result<Baseline, BatchError>> {
    crate::embedded::baseline_json()
        .map(|text| serde_json::from_str(text).map_err(|e| BatchError::Invalid(format!("embedded baseline is invalid: {e}"))))
}

fn same_cr(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

pub fn cr_word(cr: f64) -> String {
    match cr {
        c if same_cr(c, 0.125) => "1/8".into(),
        c if same_cr(c, 0.25) => "1/4".into(),
        c if same_cr(c, 0.5) => "1/2".into(),
        c => format!("{c}"),
    }
}

fn band_rank(band: Band) -> u8 {
    match band {
        Band::Low => 0,
        Band::Moderate => 1,
        Band::High => 2,
    }
}

impl Baseline {
    /// A curve from its rows. The pooled CR cells are rebuilt from the rows and never carried over.
    pub fn assemble(base_seed: u64, fights_per_cell: u32, max_rounds: u32, party: String, inputs: CurveInputs, excluded: Vec<Excluded>, fixtures: Vec<FixtureRow>) -> Self {
        let cells = build_cells(&fixtures);
        Self { version: BASELINE_VERSION, base_seed, fights_per_cell, max_rounds, party, inputs, excluded, fixtures, cells }
    }

    pub fn cell(&self, cr: f64, level: u8) -> Option<&CrCell> {
        self.cells.iter().find(|c| same_cr(c.cr, cr) && c.level == level)
    }

    /// Ways the party or policy of a run differ from the ones the curve was fought with. Whether the
    /// committed rows themselves are current is `row_status`.
    pub fn run_input_reasons(&self, run: &Fingerprints) -> Vec<String> {
        let mut out = Vec::new();
        if self.inputs.party != run.party {
            out.push(format!("the party differs from the `{}` party the curve was computed against", self.party));
        }
        if self.inputs.policy_id != run.policy_id || self.inputs.policy_version != run.policy_version {
            out.push(format!(
                "the tactics policy is {} v{} and the curve used {} v{}",
                run.policy_id, run.policy_version, self.inputs.policy_id, self.inputs.policy_version
            ));
        } else if self.inputs.policy != run.policy {
            out.push("the tactics policy constants differ from the curve's".to_string());
        }
        out
    }

    /// Every committed row against the fingerprint its inputs give now, for the rows at `levels`
    /// (all of them when `None`). A missing row and a row nothing asks for now both count as stale.
    pub fn row_status(&self, now: &CurveNow, levels: Option<&[u8]>) -> RowStatus {
        let wanted = |level: u8| levels.is_none_or(|l| l.contains(&level));
        let committed: BTreeMap<(&str, u8), (&FixtureRow, &FixtureCell)> =
            self.fixtures.iter().flat_map(|f| f.cells.iter().filter(|c| wanted(c.level)).map(move |c| ((f.id.as_str(), c.level), (f, c)))).collect();
        let keys: Vec<RowKey> = now.rows.keys().into_iter().filter(|k| matches!(k, RowKey::Curve { party_level, .. } if wanted(*party_level))).collect();
        let mut stale = Vec::new();
        for key in &keys {
            let RowKey::Curve { fixture, party_level } = key else { continue };
            let Some((row, cell)) = committed.get(&(fixture.as_str(), *party_level)) else {
                stale.push(StaleRow { row: key.to_string(), reasons: vec!["the curve has no committed row".into()], key: key.clone() });
                continue;
            };
            let parts = now.rows.parts(key).expect("every listed row has parts");
            if cell.fingerprint != hash_json(&parts) {
                stale.push(StaleRow { row: key.to_string(), reasons: Self::moved_inputs(row, cell, &parts, now), key: key.clone() });
            }
        }
        let asked: std::collections::BTreeSet<(&str, u8)> = keys.iter().filter_map(|k| if let RowKey::Curve { fixture, party_level } = k { Some((fixture.as_str(), *party_level)) } else { None }).collect();
        let mut extra = 0;
        for &(fixture, party_level) in committed.keys().filter(|k| !asked.contains(*k)) {
            extra += 1;
            let key = RowKey::Curve { fixture: fixture.into(), party_level };
            stale.push(StaleRow { row: key.to_string(), reasons: vec!["nothing asks for this row now: its fixture is gone or has no challenge rating".into()], key });
        }
        RowStatus { total: keys.len() + extra, stale }
    }

    /// Which inputs of one stale row moved, as far as the row's own stamp can tell. What is left is
    /// the spell closure: the one input the row does not record.
    fn moved_inputs(row: &FixtureRow, cell: &FixtureCell, parts: &Parts, now: &CurveNow) -> Vec<String> {
        let stamped = &cell.inputs;
        let mut out = Vec::new();
        if stamped.rules_epoch != parts.rules_epoch {
            out.push(format!("the rules epoch is {} and the row was stamped at {}", parts.rules_epoch, stamped.rules_epoch));
        }
        let moved: std::collections::BTreeSet<&Feature> = stamped.features.keys().chain(parts.features.keys()).filter(|f| stamped.features.get(f) != parts.features.get(f)).collect();
        for feature in moved {
            let epoch = |of: &BTreeMap<Feature, u32>| of.get(feature).copied().unwrap_or(0);
            out.push(format!("the {} epoch is {} and the row was stamped at {}", feature.word(), epoch(&parts.features), epoch(&stamped.features)));
        }
        if stamped.policy != parts.policy {
            out.push("the tactics policy or its constants changed".to_string());
        }
        if parts.fixture.as_deref() != Some(row.fixture.as_str()) {
            out.push("the fixture changed".to_string());
        }
        if stamped.party != parts.party {
            out.push(format!("the party at level {} changed", cell.level));
        }
        if (stamped.base_seed, cell.fights, stamped.max_rounds) != (now.base_seed, now.fights, now.max_rounds) {
            out.push("the generation knobs (seed, fights or max rounds) changed".to_string());
        }
        if out.is_empty() {
            out.push("a spell the row's fights can cast changed".to_string());
        }
        out
    }
}

/// A committed curve row whose fingerprint is not the one its inputs give now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StaleRow {
    #[serde(skip)]
    pub key: RowKey,
    /// The row's name, for example `curve ogre level 5`.
    pub row: String,
    pub reasons: Vec<String>,
}

/// How many curve rows were checked and which of them are stale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RowStatus {
    pub total: usize,
    pub stale: Vec<StaleRow>,
}

impl RowStatus {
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
        let mut out = format!("{} of {} curve rows {subject} are stale", self.stale.len(), self.total);
        let _ = write!(out, " ({}): ", reasons.join(", "));
        out.push_str(&self.stale.iter().take(3).map(|r| r.row.as_str()).collect::<Vec<_>>().join(", "));
        if self.stale.len() > 3 {
            out.push_str(", and others");
        }
        Some(out)
    }
}

/// What the curve's rows should be stamped with from the inputs in hand now.
pub struct CurveNow<'a> {
    rows: Rows<'a>,
    inputs: CurveInputs,
    base_seed: u64,
    fights: u32,
    max_rounds: u32,
}

impl<'a> CurveNow<'a> {
    pub fn new(fixtures: &'a [StatBlock], party: &'a Party, spells: &'a [SpellEffect], constants: &'a PolicyConstants, base_seed: u64, fights: u32, max_rounds: u32) -> Self {
        Self::at_epoch(RULES_EPOCH, fixtures, party, spells, constants, base_seed, fights, max_rounds)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn at_epoch(rules_epoch: u32, fixtures: &'a [StatBlock], party: &'a Party, spells: &'a [SpellEffect], constants: &'a PolicyConstants, base_seed: u64, fights: u32, max_rounds: u32) -> Self {
        let knobs = Knobs { fights, max_rounds, lighting: Lighting::Unspecified };
        let recipe = Recipe {
            fixtures,
            party,
            spells,
            constants,
            panel_levels: &[],
            rules_epoch,
            rules: RULES,
            curve_base_seed: base_seed,
            panel_base_seed: 0,
            curve: knobs,
            panel: knobs,
            lift: knobs,
        };
        Self { rows: Rows::new(recipe), inputs: CurveInputs { rules_epoch, ..CurveInputs::now(party, constants) }, base_seed, fights, max_rounds }
    }

    pub fn inputs(&self) -> &CurveInputs {
        &self.inputs
    }

    /// The facts a cell at `party_level` is stamped under when fought from these inputs.
    pub fn cell_inputs(&self, fixture: &str, party_level: u8) -> Result<CellInputs, BatchError> {
        Ok(CellInputs {
            features: self.rows.parts(&RowKey::Curve { fixture: fixture.into(), party_level })?.features,
            rules_epoch: self.inputs.rules_epoch,
            policy: self.inputs.policy.clone(),
            party: self.inputs.party_levels.get(&party_level).expect("the party has every level a cell is stamped at").clone(),
            base_seed: self.base_seed,
            max_rounds: self.max_rounds,
        })
    }

    pub fn fingerprint(&self, fixture: &str, party_level: u8) -> Result<String, BatchError> {
        self.rows.fingerprint(&RowKey::Curve { fixture: fixture.into(), party_level })
    }

    /// Every curve row the inputs give, with its fingerprint.
    pub fn fingerprints(&self) -> BTreeMap<RowKey, String> {
        self.rows
            .keys()
            .into_iter()
            .filter(|k| matches!(k, RowKey::Curve { .. }))
            .map(|k| {
                let fingerprint = self.rows.fingerprint(&k).expect("every listed row has a fingerprint");
                (k, fingerprint)
            })
            .collect()
    }
}

struct EmbeddedInputs {
    fixtures: Vec<StatBlock>,
    party: Party,
    spells: Vec<SpellEffect>,
    constants: PolicyConstants,
}

/// The curve's rows stamped from the embedded fixtures, party and spells at the default knobs.
pub fn current_curve() -> Result<&'static CurveNow<'static>, BatchError> {
    static INPUTS: OnceLock<Result<EmbeddedInputs, BatchError>> = OnceLock::new();
    static NOW: OnceLock<Result<CurveNow<'static>, BatchError>> = OnceLock::new();
    NOW.get_or_init(|| {
        let inputs = INPUTS
            .get_or_init(|| {
                Ok(EmbeddedInputs {
                    fixtures: embedded_fixtures()?,
                    party: batch::standard_party()?,
                    spells: embedded_spells()?,
                    constants: PolicyConstants::default(),
                })
            })
            .as_ref()
            .map_err(Clone::clone)?;
        Ok(CurveNow::new(&inputs.fixtures, &inputs.party, &inputs.spells, &inputs.constants, DEFAULT_BASE_SEED, batch::DEFAULT_FIGHTS, batch::DEFAULT_MAX_ROUNDS))
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// The SRD effects entries, as the engine reads them.
pub fn embedded_spells() -> Result<Vec<SpellEffect>, BatchError> {
    srd_spells(SpellBook::srd())
}

fn srd_spells(book: Result<SpellBook<'static>, &str>) -> Result<Vec<SpellEffect>, BatchError> {
    Ok(book.map_err(|e| BatchError::Invalid(e.into()))?.srd_entries().into_iter().cloned().collect())
}

/// Ways `run` differs from `base`, the inputs of committed reference data called `what`.
pub(crate) fn stale_reasons(base: &Fingerprints, run: &Fingerprints, party: &str, what: &str) -> Vec<String> {
    let mut out = Vec::new();
    if base.fixture_set != run.fixture_set {
        out.push("the embedded fixture set changed".to_string());
    }
    if base.party != run.party {
        out.push(format!("the party differs from the `{party}` party the {what} was computed against"));
    }
    if base.policy_id != run.policy_id || base.policy_version != run.policy_version {
        out.push(format!(
            "the tactics policy is {} v{} and the {what} used {} v{}",
            run.policy_id, run.policy_version, base.policy_id, base.policy_version
        ));
    } else if base.policy != run.policy {
        out.push(format!("the tactics policy constants differ from the {what}'s"));
    }
    if base.engine_version != run.engine_version {
        out.push(format!("the engine is {} and the {what} used {}", run.engine_version, base.engine_version));
    }
    out
}

/// How a run reads against the baseline, in four neutral parts plus the SRD facts kept in the summary.
#[derive(Debug, Clone, Serialize)]
pub struct Comparison {
    /// `matches`, `harder`, `easier`, `no_threat` or `unavailable`.
    pub verdict_kind: String,
    pub verdict: String,
    /// Set when new dice alone could change the direction of the verdict.
    pub band_edge_note: Option<String>,
    pub effective_cr: String,
    pub anomalies: Vec<String>,
    /// Baseline cells the comparison used that rest on thin data.
    pub thin_cells: Vec<String>,
    pub basis: String,
    pub stale: Vec<String>,
}

/// Inputs to `compare` from a finished run.
pub struct RunReading<'a> {
    pub claimed_cr: Option<f64>,
    pub cells: &'a [Cell],
    pub representative_level: Option<u8>,
    pub effective_cr: &'a str,
    pub fingerprints: &'a Fingerprints,
    pub now: &'a CurveNow<'a>,
}

pub fn compare(baseline: &Baseline, run: &RunReading) -> Comparison {
    let mut stale = baseline.run_input_reasons(run.fingerprints);
    let levels: Vec<u8> = run.cells.iter().map(|c| c.level).collect();
    stale.extend(baseline.row_status(run.now, Some(&levels)).summary("this report reads"));
    let mut out = Comparison {
        verdict_kind: "unavailable".into(),
        verdict: String::new(),
        band_edge_note: None,
        effective_cr: run.effective_cr.to_string(),
        anomalies: vec![],
        thin_cells: vec![],
        basis: String::new(),
        stale,
    };
    let Some(cr) = run.claimed_cr else {
        out.verdict = "The stat block states no challenge rating, so there is no claimed-CR verdict.".into();
        out.basis = basis_line(baseline, None);
        return out;
    };
    let name = cr_word(cr);
    let rep = run.representative_level.and_then(|l| run.cells.iter().find(|c| c.level == l));
    let reference = rep.and_then(|c| baseline.cell(cr, c.level).map(|b| (c, b)));
    match reference {
        None => {
            out.verdict = format!("The baseline has no fixtures near CR {name}, so there is no claimed-CR verdict.");
        }
        Some((mine, base)) => {
            let (kind, text) = verdict(mine, base, &name);
            out.verdict_kind = kind.into();
            out.verdict = text;
            out.band_edge_note = band_edge_note(mine, base.band);
            if base.thin {
                out.thin_cells.push(thin_label(base));
            }
        }
    }
    for c in run.cells {
        let Some(base) = baseline.cell(cr, c.level) else { continue };
        let before = out.anomalies.len();
        out.anomalies.extend(anomaly("rounds", c.level, c.rounds.median, base.rounds, base, &name));
        out.anomalies.extend(anomaly("monster damage per round", c.level, c.monster_dpr.median, base.dpr, base, &name));
        if base.thin && out.anomalies.len() > before {
            let label = thin_label(base);
            if !out.thin_cells.contains(&label) {
                out.thin_cells.push(label);
            }
        }
    }
    out.basis = basis_line(baseline, Some(cr));
    out
}

fn thin_label(base: &CrCell) -> String {
    format!("CR {} at level {} ({} {})", cr_word(base.cr), base.level, base.fixtures, if base.fixtures == 1 { "fixture" } else { "fixtures" })
}

fn verdict(mine: &Cell, base: &CrCell, name: &str) -> (&'static str, String) {
    // One decimal, because a fixture death rate often sits within half a point of a band edge.
    let pct = |x: f64| format!("{:.1}%", x * 100.0);
    let facts = format!(
        "win rate {} and PC deaths in {} of fights for this monster, against {} and {} for the fixtures",
        // From the counts: `Cell::win_rate` is rounded to a whole percent.
        pct(f64::from(mine.wins) / f64::from(mine.fights.max(1))),
        pct(f64::from(mine.deaths) / f64::from(mine.fights.max(1))),
        pct(base.win_rate),
        pct(base.death_rate)
    );
    let level = mine.level;
    let (a, b) = (band_rank(mine.band), band_rank(base.band));
    if a == b {
        ("matches", format!("At party level {level} this monster reads {}, the same band as SRD fixtures of CR {name} ({facts}).", mine.band.word()))
    } else if a > b {
        ("harder", format!("At party level {level} this monster reads {}, above the {} band of SRD fixtures of CR {name} ({facts}).", mine.band.word(), base.band.word()))
    } else if mine.wins == mine.fights && mine.deaths == 0 {
        ("no_threat", format!("At party level {level} this monster is no threat: the party won every fight with no PC death, where SRD fixtures of CR {name} read {} ({facts}).", base.band.word()))
    } else {
        ("easier", format!("At party level {level} this monster reads {}, below the {} band of SRD fixtures of CR {name} ({facts}).", mine.band.word(), base.band.word()))
    }
}

/// A tuning value (ADR 0011), an 80% interval, not the chance that a verdict is right.
const BAND_EDGE_Z: f64 = 1.28;

fn band_edge_note(mine: &Cell, fixtures: Band) -> Option<String> {
    let wins = wilson(mine.wins, mine.fights, BAND_EDGE_Z);
    let deaths = wilson(mine.deaths, mine.fights, BAND_EDGE_Z);
    let direction = |win_rate, death_rate| band_rank(Band::of(win_rate, death_rate)).cmp(&band_rank(fixtures));
    if direction(wins.1, deaths.0) == direction(wins.0, deaths.1) {
        return None;
    }
    let mut note = "Close to a band edge: new dice alone could change this verdict.".to_string();
    if mine.fights < STEADY_FIGHTS {
        let level = mine.level;
        note.push_str(&format!(" For a steadier reading at party level {level}, run the same command with a new seed and `--levels {level} --fights {STEADY_FIGHTS}`, and keep the effective CR from this report."));
    }
    Some(note)
}

/// Fights beyond which the note stops offering a longer run.
const STEADY_FIGHTS: u32 = 1000;

/// Wilson score interval of `hits` in `fights`, as (low, high).
pub(crate) fn wilson(hits: u32, fights: u32, z: f64) -> (f64, f64) {
    let n = f64::from(fights);
    let p = f64::from(hits) / n;
    let scale = 1.0 + z * z / n;
    let centre = (p + z * z / (2.0 * n)) / scale;
    let half = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt() / scale;
    (centre - half, centre + half)
}

fn anomaly(what: &str, level: u8, value: f64, spread: Range3, base: &CrCell, name: &str) -> Option<String> {
    // One fixture has no spread, so any difference would read as an anomaly.
    if base.fixtures < 2 {
        return None;
    }
    let direction = if value < spread.p10 {
        "below"
    } else if value > spread.p90 {
        "above"
    } else {
        return None;
    };
    let thin = if base.thin { format!("; thin data, {} fixtures", base.fixtures) } else { String::new() };
    Some(format!(
        "Level {level}: median {what} {value:.1} is {direction} the P10 to P90 spread {:.1} to {:.1} of SRD fixtures of CR {name}{thin}.",
        spread.p10, spread.p90
    ))
}

fn basis_line(baseline: &Baseline, cr: Option<f64>) -> String {
    let fixtures = match cr {
        Some(cr) => {
            let any = baseline.cells.iter().find(|c| same_cr(c.cr, cr));
            match any {
                Some(c) if c.pooled_crs.len() > 1 => {
                    let list: Vec<String> = c.pooled_crs.iter().map(|x| cr_word(*x)).collect();
                    format!("the SRD fixtures of CR {} pooled with their neighbours (CR {})", cr_word(cr), list.join(", "))
                }
                Some(_) => format!("the SRD fixtures of CR {}", cr_word(cr)),
                None => "the SRD fixtures".into(),
            }
        }
        None => "the SRD fixtures".into(),
    };
    format!(
        "Basis: {fixtures}, each fought {} times per party level by the {} party under {} v{}; the bands are Homebrew Bench calibration, not SRD tables.",
        baseline.fights_per_cell, baseline.party, baseline.inputs.policy_id, baseline.inputs.policy_version
    )
}

/// Everything `generate` needs.
pub struct GenerateSpec<'a> {
    pub fixtures: Vec<StatBlock>,
    pub party_name: String,
    pub party: &'a Party,
    pub base_seed: u64,
    pub fights: u32,
    pub max_rounds: u32,
    pub threads: usize,
}

pub(crate) fn fixture_seed(base: u64, id: &str) -> u64 {
    let digest = Sha256::digest(format!("{base}:{id}"));
    u64::from_le_bytes(digest[..8].try_into().expect("digest has 32 bytes"))
}

#[derive(Serialize, Deserialize)]
enum Done {
    Row(FixtureRow),
    Excluded(Excluded),
}

/// Ids of the abilities only an agent could resolve, with the standing assumptions that leave them
/// out. The curve is the monster as the engine plays it, the same as `--assume abilities.<id>=ignored`.
pub fn ignoring_unresolved(block: &StatBlock) -> (Vec<String>, Vec<StandingAssumption>) {
    let ids = batch::unresolved(block, &BTreeMap::new());
    let assumptions = ids
        .iter()
        .map(|id| StandingAssumption {
            path: format!("abilities.{id}"),
            value: "ignored".into(),
            reason: "baseline fixtures leave out what only an agent could resolve".into(),
        })
        .collect();
    (ids, assumptions)
}

fn run_fixture(spec: &GenerateSpec, now: &CurveNow, block: &StatBlock) -> Result<Done, BatchError> {
    let exclude = |reason: String| Ok(Done::Excluded(Excluded { id: block.id.clone(), reason }));
    let Some(cr) = block.challenge_rating else { return exclude("no challenge rating".into()) };
    let (ignored_abilities, assumptions) = ignoring_unresolved(block);
    let run = BatchSpec {
        monster: block.clone(),
        monster_copies: 1,
        party_name: spec.party_name.clone(),
        party: spec.party.clone(),
        levels: (1..=20).collect(),
        fights: spec.fights,
        max_rounds: spec.max_rounds,
        master_seed: fixture_seed(spec.base_seed, &block.id),
        assumptions,
        lighting: Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![],
        pre_cast: None,
    };
    let results = run_fights(&run)?;
    let cells = run
        .levels
        .iter()
        .map(|&level| {
            let c = batch::cell(level, &results.iter().filter(|r| r.level == level).collect::<Vec<_>>());
            Ok(FixtureCell {
                level,
                fights: c.fights,
                wins: c.wins,
                deaths: c.deaths,
                stalemates: c.stalemates,
                rounds_median: c.rounds.median,
                dpr_median: c.monster_dpr.median,
                fingerprint: now.fingerprint(&block.id, level)?,
                provenance: Provenance::Generated,
                inputs: now.cell_inputs(&block.id, level)?,
            })
        })
        .collect::<Result<Vec<_>, BatchError>>()?;
    Ok(Done::Row(FixtureRow { id: block.id.clone(), cr, fixture: hash_json(block), missing_spells: missing_spells_of(block), ignored_abilities, cells }))
}

fn missing_spells_of(block: &StatBlock) -> Vec<String> {
    crate::spell::SpellBook::srd().map(|b| crate::engine::missing_spells(block, &b)).unwrap_or_default()
}

/// How the committed curve stands on `block`: its row holds a cell at every level, each fingerprinted
/// from the inputs `now` gives, and the notes the row carries are the ones the fixture gives.
fn committed_fixture(prior: &Baseline, now: &CurveNow, block: &StatBlock) -> Result<Committed, BatchError> {
    let Some(row) = prior.fixtures.iter().find(|f| f.id == block.id) else { return Ok(Committed::Absent) };
    let (ignored, _) = ignoring_unresolved(block);
    let notes_current = row.fixture == hash_json(block) && row.ignored_abilities == ignored && row.missing_spells == missing_spells_of(block);
    let mut levels: Vec<u8> = row.cells.iter().map(|c| c.level).collect();
    levels.sort_unstable();
    if !notes_current || levels != (1..=20).collect::<Vec<u8>>() {
        return Ok(Committed::Stale);
    }
    for cell in &row.cells {
        if cell.fingerprint != now.fingerprint(&block.id, cell.level)? {
            return Ok(Committed::Stale);
        }
    }
    Ok(Committed::Current)
}

/// `work` on every item across `threads` workers, stopping at the first error. Results come back in
/// item order. `progress` gets `(done, total, label)` as each item finishes. A one-thread call made
/// from a worker runs on that worker instead of starting another.
pub(crate) fn run_parallel<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    label: impl Fn(&T) -> &str + Sync,
    work: impl Fn(&T) -> Result<R, BatchError> + Sync,
    progress: &(dyn Fn(usize, usize, &str) + Sync),
) -> Result<Vec<R>, BatchError> {
    let total = items.len();
    let next = AtomicUsize::new(0);
    let finished = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    let failure: Mutex<Option<BatchError>> = Mutex::new(None);
    let drain = || loop {
        let i = next.fetch_add(1, Ordering::SeqCst);
        let Some(item) = items.get(i) else { break };
        if failure.lock().expect("lock").is_some() {
            break;
        }
        match work(item) {
            Ok(r) => done.lock().expect("lock").push((i, r)),
            Err(e) => {
                *failure.lock().expect("lock") = Some(e);
                break;
            }
        }
        progress(finished.fetch_add(1, Ordering::SeqCst) + 1, total, label(item));
    };
    if threads <= 1 && ON_WORKER.get() {
        drain();
    } else {
        std::thread::scope(|scope| {
            for _ in 0..threads.max(1) {
                // Fights recurse deeply enough to overflow the 2 MiB default thread stack.
                let worker = std::thread::Builder::new().stack_size(256 << 20);
                let spawned = worker.spawn_scoped(scope, || {
                    ON_WORKER.set(true);
                    drain();
                });
                if let Err(e) = spawned {
                    *failure.lock().expect("lock") = Some(BatchError::Invalid(format!("cannot start a worker thread: {e}")));
                    break;
                }
            }
        });
    }
    if let Some(e) = failure.into_inner().expect("lock") {
        return Err(e);
    }
    let mut done = done.into_inner().expect("lock");
    done.sort_by_key(|(i, _)| *i);
    Ok(done.into_iter().map(|(_, r)| r).collect())
}

thread_local! {
    /// Set on `run_parallel`'s workers, which have the deep stack fights need.
    static ON_WORKER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `run_parallel` with each finished row journaled under `phase/label` and every row the journal
/// already holds reused instead of run. Row labels must be unique within a phase. The journal is flushed to disk
/// when the phase ends, finished or stopped.
pub(crate) fn run_journaled<T: Sync, R: Send + Serialize + DeserializeOwned>(
    items: &[T],
    threads: usize,
    label: impl Fn(&T) -> &str + Sync,
    work: impl Fn(&T) -> Result<R, BatchError> + Sync,
    progress: &(dyn Fn(usize, usize, &str) + Sync),
    journal: Option<&Journal>,
    phase: &str,
) -> Result<Vec<R>, BatchError> {
    let row = |item: &T| {
        let id = format!("{phase}/{}", label(item));
        if let Some(done) = journal.and_then(|j| j.take(&id)) {
            return Ok(done);
        }
        let done = work(item)?;
        if let Some(journal) = journal {
            journal.record(&id, &done)?;
        }
        Ok(done)
    };
    let rows = run_parallel(items, threads, &label, row, progress);
    if let Some(journal) = journal {
        journal.sync()?;
    }
    rows
}

impl GenerateSpec<'_> {
    /// What a journaled row of this run must have been computed from.
    pub fn journal_digest(&self) -> Result<String, BatchError> {
        Ok(curve_journal_digest(&self.curve_now(&embedded_spells()?, &PolicyConstants::default())))
    }

    fn curve_now<'a>(&'a self, spells: &'a [SpellEffect], constants: &'a PolicyConstants) -> CurveNow<'a> {
        CurveNow::new(&self.fixtures, self.party, spells, constants, self.base_seed, self.fights, self.max_rounds)
    }
}

/// What a journaled curve row must have been computed from: every row fingerprint the run's inputs give.
pub(crate) fn curve_journal_digest(now: &CurveNow) -> String {
    let rows: BTreeMap<String, String> = now.fingerprints().into_iter().map(|(key, fingerprint)| (key.to_string(), fingerprint)).collect();
    hash_json(&("curve", rows))
}

/// The curve's fixtures split by `regen`: rows kept from the table on disk, fixtures with no rating,
/// and fixtures to fight.
struct Split<'a> {
    kept: Vec<FixtureRow>,
    excluded: Vec<Excluded>,
    to_run: Vec<&'a StatBlock>,
    reused: usize,
}

fn split<'a>(spec: &'a GenerateSpec, regen: &Regen<Baseline>, now: &CurveNow) -> Result<Split<'a>, BatchError> {
    if let Some(unknown) = regen.selector.unknown(spec.fixtures.iter().map(|b| b.id.as_str())) {
        return Err(BatchError::NotFound(format!("`{unknown}` is not an embedded fixture")));
    }
    let mut split = Split { kept: Vec::new(), excluded: Vec::new(), to_run: Vec::new(), reused: 0 };
    for block in &spec.fixtures {
        if block.challenge_rating.is_none() {
            split.excluded.push(Excluded { id: block.id.clone(), reason: "no challenge rating".into() });
            continue;
        }
        let committed = match regen.prior {
            Some(prior) => committed_fixture(prior, now, block)?,
            None => Committed::Absent,
        };
        match (regen.fate(&block.id, committed), regen.prior.and_then(|p| p.fixtures.iter().find(|f| f.id == block.id))) {
            (Fate::Reuse, Some(row)) => {
                split.reused += row.cells.len();
                split.kept.push(row.clone());
            }
            _ => split.to_run.push(block),
        }
    }
    Ok(split)
}

/// What `generate` would run under `regen`, without fighting.
pub fn plan(spec: &GenerateSpec, regen: &Regen<Baseline>) -> Result<Plan, BatchError> {
    let spells = embedded_spells()?;
    let constants = PolicyConstants::default();
    let now = spec.curve_now(&spells, &constants);
    let split = split(spec, regen, &now)?;
    Ok(Plan { units: split.to_run.iter().map(|b| b.id.clone()).collect(), reused: split.kept.len(), fights: split.to_run.len() as u64 * 20 * u64::from(spec.fights), note: None })
}

/// Build the curve from the rows of `regen.prior` that are current and a fight for every fixture
/// whose row is missing or stale, journaling each fixture that runs and reusing those already in
/// `journal`. `progress` counts only the fixtures that run.
pub fn generate(spec: &GenerateSpec, regen: &Regen<Baseline>, progress: &(dyn Fn(usize, usize, &str) + Sync), journal: Option<&Journal>) -> Result<Generated<Baseline>, BatchError> {
    let spells = embedded_spells()?;
    let constants = PolicyConstants::default();
    let now = spec.curve_now(&spells, &constants);
    let Split { kept: mut fixtures, mut excluded, to_run, reused } = split(spec, regen, &now)?;
    let ran = to_run.len() * 20;
    for done in run_journaled(&to_run, spec.threads, |b| &b.id, |b| run_fixture(spec, &now, b), progress, journal, "fixture")? {
        match done {
            Done::Row(r) => fixtures.push(r),
            Done::Excluded(e) => excluded.push(e),
        }
    }
    fixtures.sort_by(|a, b| a.id.cmp(&b.id));
    excluded.sort_by(|a, b| a.id.cmp(&b.id));
    let inputs = match regen.prior {
        Some(prior) if ran == 0 => prior.inputs.clone(),
        _ => now.inputs().clone(),
    };
    let table = Baseline::assemble(spec.base_seed, spec.fights, spec.max_rounds, spec.party_name.clone(), inputs, excluded, fixtures);
    Ok(Generated { table, reused, ran })
}

/// Per-`(CR, level)` cells. A CR with fewer than `MIN_FIXTURES` fixtures
/// pools the CRs one ladder step either side; a cell still short of that is thin.
pub fn build_cells(fixtures: &[FixtureRow]) -> Vec<CrCell> {
    let mut cells = Vec::new();
    for (i, &cr) in CR_LADDER.iter().enumerate() {
        let at = |j: usize| fixtures.iter().filter(move |f| same_cr(f.cr, CR_LADDER[j]));
        let own = at(i).count();
        let reach = if own >= MIN_FIXTURES { i..=i } else { i.saturating_sub(1)..=(i + 1).min(CR_LADDER.len() - 1) };
        let pooled_crs: Vec<f64> = reach.clone().filter(|&j| at(j).next().is_some()).map(|j| CR_LADDER[j]).collect();
        let members: Vec<&FixtureRow> = reach.flat_map(|j| at(j)).collect();
        if members.is_empty() {
            continue;
        }
        for level in 1..=20u8 {
            let rows: Vec<&FixtureCell> = members.iter().filter_map(|f| f.cells.iter().find(|c| c.level == level)).collect();
            if rows.is_empty() {
                continue;
            }
            let fights: u32 = rows.iter().map(|c| c.fights).sum();
            let wins: u32 = rows.iter().map(|c| c.wins).sum();
            let deaths: u32 = rows.iter().map(|c| c.deaths).sum();
            let win_rate = f64::from(wins) / f64::from(fights.max(1));
            let death_rate = f64::from(deaths) / f64::from(fights.max(1));
            let rounds = Spread::of(&rows.iter().map(|c| c.rounds_median).collect::<Vec<_>>());
            let dpr = Spread::of(&rows.iter().map(|c| c.dpr_median).collect::<Vec<_>>());
            cells.push(CrCell {
                cr,
                level,
                fixtures: rows.len() as u32,
                thin: rows.len() < MIN_FIXTURES,
                pooled_crs: pooled_crs.clone(),
                fights,
                wins,
                deaths,
                win_rate: (win_rate * 10_000.0).round() / 10_000.0,
                death_rate: (death_rate * 10_000.0).round() / 10_000.0,
                band: Band::of(win_rate, death_rate),
                rounds: Range3::from(&rounds),
                dpr: Range3::from(&dpr),
            });
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, cr: f64, wins: u32, deaths: u32, rounds: f64) -> FixtureRow {
        FixtureRow {
            id: id.into(),
            cr,
            fixture: String::new(),
            missing_spells: vec![],
            ignored_abilities: vec![],
            cells: vec![FixtureCell {
                level: 1,
                fights: 100,
                wins,
                deaths,
                stalemates: 0,
                rounds_median: rounds,
                dpr_median: rounds * 2.0,
                fingerprint: String::new(),
                provenance: Provenance::Generated,
                inputs: CellInputs { rules_epoch: 1, features: BTreeMap::new(), policy: String::new(), party: String::new(), base_seed: 1, max_rounds: 20 },
            }],
        }
    }

    #[test]
    fn well_covered_cr_does_not_pool() {
        let rows = vec![row("a", 2.0, 100, 0, 3.0), row("b", 2.0, 100, 0, 4.0), row("c", 2.0, 100, 0, 5.0), row("d", 3.0, 0, 90, 9.0)];
        let cells = build_cells(&rows);
        let c = cells.iter().find(|c| same_cr(c.cr, 2.0) && c.level == 1).unwrap();
        assert_eq!((c.fixtures, c.thin, c.pooled_crs.clone()), (3, false, vec![2.0]));
        assert_eq!(c.band, Band::Low);
        assert_eq!(c.rounds.median, 4.0);
    }

    #[test]
    fn short_cr_pools_one_ladder_step_either_way_and_stays_thin_when_short() {
        let rows = vec![row("a", 11.0, 100, 0, 3.0), row("b", 12.0, 60, 40, 5.0), row("c", 13.0, 60, 40, 6.0)];
        let cells = build_cells(&rows);
        let c = cells.iter().find(|c| same_cr(c.cr, 12.0) && c.level == 1).unwrap();
        assert_eq!((c.fixtures, c.thin, c.pooled_crs.clone()), (3, false, vec![11.0, 12.0, 13.0]));
        assert_eq!(c.band, Band::High);
        let ends = cells.iter().find(|c| same_cr(c.cr, 11.0) && c.level == 1).unwrap();
        assert_eq!(ends.pooled_crs, vec![11.0, 12.0]);
        assert!(ends.thin, "two fixtures after pooling stay thin");
        assert!(cells.iter().all(|c| !same_cr(c.cr, 25.0)), "no fixtures near CR 25 means no cell");
    }

    #[test]
    fn fractional_crs_pool_along_the_ladder() {
        let rows = vec![row("a", 0.125, 100, 0, 2.0), row("b", 0.5, 100, 0, 2.0)];
        let cells = build_cells(&rows);
        let c = cells.iter().find(|c| same_cr(c.cr, 0.25) && c.level == 1).unwrap();
        assert_eq!(c.pooled_crs, vec![0.125, 0.5]);
        assert!(c.thin);
    }

    fn mine(level: u8, band_wins: u32, deaths: u32, rounds: f64, dpr: f64) -> Cell {
        let spread = |m: f64| Spread { median: m, mean: m, p10: m, p90: m };
        Cell {
            level,
            fights: 100,
            wins: band_wins,
            losses: 100 - band_wins,
            stalemates: 0,
            deaths,
            win_rate: f64::from(band_wins) / 100.0,
            rounds: spread(rounds),
            monster_dpr: spread(dpr),
            band: Band::of(f64::from(band_wins) / 100.0, f64::from(deaths) / 100.0),
            flags: vec![],
        }
    }

    fn curve(fixtures: usize) -> Baseline {
        let rows: Vec<FixtureRow> = (0..fixtures).map(|i| row(&format!("f{i}"), 1.0, 80, 10, 4.0 + i as f64)).collect();
        let party = batch::standard_party().unwrap();
        Baseline {
            version: BASELINE_VERSION,
            base_seed: 1,
            fights_per_cell: 100,
            max_rounds: 20,
            party: "standard".into(),
            inputs: CurveInputs::now(&party, &PolicyConstants::default()),
            excluded: vec![],
            cells: build_cells(&rows),
            fixtures: rows,
        }
    }

    fn reading<'a>(cells: &'a [Cell], fp: &'a Fingerprints, cr: Option<f64>) -> RunReading<'a> {
        RunReading { claimed_cr: cr, cells, representative_level: Some(1), effective_cr: "1", fingerprints: fp, now: current_curve().unwrap() }
    }

    #[test]
    fn verdicts_read_both_directions_and_no_threat() {
        let b = curve(3);
        let fp = run_fingerprints(&b);
        let kind = |cell: Cell| compare(&b, &reading(&[cell], &fp, Some(1.0))).verdict_kind;
        assert_eq!(b.cell(1.0, 1).unwrap().band, Band::Moderate);
        assert_eq!(kind(mine(1, 80, 10, 5.0, 10.0)), "matches");
        assert_eq!(kind(mine(1, 50, 60, 5.0, 10.0)), "harder");
        assert_eq!(kind(mine(1, 99, 0, 5.0, 10.0)), "easier");
        assert_eq!(kind(mine(1, 100, 0, 5.0, 10.0)), "no_threat");
    }

    fn note(band: Band, fights: u32, deaths: u32) -> Option<String> {
        let mut b = curve(3);
        b.cells.iter_mut().for_each(|c| c.band = band);
        let fp = run_fingerprints(&b);
        let cell = Cell { fights, wins: fights, deaths, win_rate: 1.0, band: Band::of(1.0, f64::from(deaths) / f64::from(fights)), ..mine(1, 100, 0, 5.0, 10.0) };
        compare(&b, &reading(&[cell], &fp, Some(1.0))).band_edge_note
    }

    #[test]
    fn the_verdict_prints_the_win_rate_from_the_fight_counts() {
        let b = curve(3);
        let fp = run_fingerprints(&b);
        // `Cell::win_rate` is rounded to two places, so 946 of 1000 is stored as 0.95.
        let cell = Cell { fights: 1000, wins: 946, deaths: 5, win_rate: 0.95, ..mine(1, 95, 0, 5.0, 10.0) };
        let verdict = compare(&b, &reading(&[cell], &fp, Some(1.0))).verdict;
        assert!(verdict.contains("win rate 94.6% and PC deaths in 0.5% of fights for this monster, against 80.0% and 10.0%"), "{verdict}");
    }

    #[test]
    fn a_verdict_near_a_band_edge_is_noted() {
        for (deaths, near) in [(0, false), (1, true), (3, true), (4, false)] {
            assert_eq!(note(Band::Moderate, 100, deaths).is_some(), near, "Moderate, {deaths} deaths");
            assert_eq!(note(Band::Low, 100, deaths).is_some(), near, "Low, {deaths} deaths");
            assert_eq!(note(Band::High, 100, deaths), None, "High, {deaths} deaths");
        }
        for band in [Band::Low, Band::Moderate] {
            assert!(note(band, 80, 0).is_some(), "{band:?} at 80 fights");
            assert_eq!(note(band, 81, 0), None, "{band:?} at 81 fights");
        }
        assert_eq!(note(Band::High, 80, 0), None);
    }

    #[test]
    fn the_band_edge_note_offers_a_longer_run_only_below_1000_fights() {
        let short = "Close to a band edge: new dice alone could change this verdict.";
        assert_eq!(
            note(Band::Moderate, 100, 2).unwrap(),
            format!("{short} For a steadier reading at party level 1, run the same command with a new seed and `--levels 1 --fights 1000`, and keep the effective CR from this report.")
        );
        assert_eq!(note(Band::Moderate, 1000, 20).unwrap(), short);
    }

    #[test]
    fn anomalies_name_thin_cells_and_missing_claims_are_unavailable() {
        let b = curve(2);
        let fp = run_fingerprints(&b);
        let c = compare(&b, &reading(&[mine(1, 80, 10, 40.0, 1.0)], &fp, Some(1.0)));
        assert_eq!(c.anomalies.len(), 2, "{:?}", c.anomalies);
        assert!(c.anomalies[0].contains("above") && c.anomalies[1].contains("below"));
        assert_eq!(c.thin_cells, vec!["CR 1 at level 1 (2 fixtures)".to_string()]);
        assert!(c.basis.starts_with("Basis: ") && c.basis.contains("not SRD tables"));
        for claim in [None, Some(25.0)] {
            let unavailable = compare(&b, &reading(&[mine(1, 95, 2, 4.0, 8.0)], &fp, claim));
            assert_eq!((unavailable.verdict_kind.as_str(), unavailable.band_edge_note), ("unavailable", None));
        }
    }

    fn run_fingerprints(b: &Baseline) -> Fingerprints {
        Fingerprints {
            fixture_set: String::new(),
            party: b.inputs.party.clone(),
            policy_id: b.inputs.policy_id.clone(),
            policy_version: b.inputs.policy_version,
            policy: b.inputs.policy.clone(),
            engine_version: b.inputs.engine_version.clone(),
        }
    }

    #[test]
    fn a_run_names_the_party_and_policy_it_differs_in() {
        let b = curve(3);
        let mut run = run_fingerprints(&b);
        assert!(b.run_input_reasons(&run).is_empty());
        run.party = "x".into();
        run.policy = "x".into();
        run.engine_version = "9.9.9".into();
        assert_eq!(b.run_input_reasons(&run).len(), 2, "the engine version is not an input");
        run.policy_version = 99;
        assert!(b.run_input_reasons(&run).iter().any(|r| r.contains("v99")));
    }

    fn rated(count: usize) -> Vec<StatBlock> {
        embedded_fixtures().unwrap().into_iter().filter(|b| b.challenge_rating.is_some()).take(count).collect()
    }

    /// A curve whose rows are stamped from `now`, with placeholder numbers.
    fn stamped(now: &CurveNow, fixtures: &[StatBlock], party: &Party) -> Baseline {
        let rows = fixtures
            .iter()
            .map(|block| {
                let mut row = row(&block.id, block.challenge_rating.unwrap(), 80, 10, 4.0);
                row.fixture = hash_json(block);
                row.cells = party
                    .keys()
                    .map(|&level| FixtureCell { level, fights: 10, fingerprint: now.fingerprint(&block.id, level).unwrap(), inputs: now.cell_inputs(&block.id, level).unwrap(), ..row_cell() })
                    .collect();
                row
            })
            .collect();
        Baseline::assemble(1, 10, 20, "standard".into(), now.inputs().clone(), vec![], rows)
    }

    fn row_cell() -> FixtureCell {
        row("x", 1.0, 80, 10, 4.0).cells.remove(0)
    }

    fn now_for<'a>(fixtures: &'a [StatBlock], party: &'a Party, spells: &'a [SpellEffect], constants: &'a PolicyConstants) -> CurveNow<'a> {
        CurveNow::new(fixtures, party, spells, constants, 1, 10, 20)
    }

    #[test]
    fn a_fixture_edit_stales_only_that_fixtures_rows() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(2);
        let committed = stamped(&now_for(&fixtures, &party, &spells, &constants), &fixtures, &party);
        assert!(committed.row_status(&now_for(&fixtures, &party, &spells, &constants), None).stale.is_empty());

        let mut edited = fixtures.clone();
        edited[0].name.push('!');
        let status = committed.row_status(&now_for(&edited, &party, &spells, &constants), None);
        assert_eq!(status.total, 2 * party.len());
        assert_eq!(status.stale.len(), party.len());
        assert!(status.stale.iter().all(|r| r.row.contains(&fixtures[0].id) && r.reasons == vec!["the fixture changed".to_string()]), "{:?}", status.stale);
    }

    #[test]
    fn a_party_edit_at_one_level_stales_exactly_that_row() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(1);
        let committed = stamped(&now_for(&fixtures, &party, &spells, &constants), &fixtures, &party);
        let mut edited = party.clone();
        edited.get_mut(&5).unwrap()[0].name.push('!');
        let status = committed.row_status(&now_for(&fixtures, &edited, &spells, &constants), None);
        let names: Vec<&str> = status.stale.iter().map(|r| r.row.as_str()).collect();
        assert_eq!(names, vec![format!("curve {} level 5", fixtures[0].id)]);
        assert_eq!(status.stale[0].reasons, vec!["the party at level 5 changed".to_string()]);
        assert!(status.summary("read").unwrap().starts_with("1 of "));
    }

    #[test]
    fn a_row_stamped_at_another_feature_epoch_names_the_feature() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(1);
        let now = CurveNow::at_epoch(RULES_EPOCH, &fixtures, &party, &spells, &constants, 1, 10, 20);
        let mut committed = stamped(&now, &fixtures, &party);
        let cell = committed.fixtures[0].cells.iter_mut().find(|c| c.level == 1).unwrap();
        cell.inputs.features.insert(Feature::RepeatSaves, 7);
        cell.fingerprint.clear();

        let status = committed.row_status(&now, None);
        assert_eq!(status.stale.len(), 1);
        assert_eq!(status.stale[0].reasons, vec!["the repeat saves epoch is 0 and the row was stamped at 7".to_string()]);
    }

    #[test]
    fn each_row_names_the_input_that_moved_for_it() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(2);
        let early = CurveNow::at_epoch(RULES_EPOCH, &fixtures, &party, &spells, &constants, 1, 10, 20);
        let mut committed = stamped(&early, &fixtures, &party);
        let later = CurveNow::at_epoch(RULES_EPOCH + 1, &fixtures, &party, &spells, &constants, 1, 10, 20);
        let restamped = stamped(&later, &fixtures, &party);
        committed.fixtures[1] = restamped.fixtures[1].clone();
        let mut edited = party.clone();
        edited.get_mut(&5).unwrap()[0].name.push('!');
        let edited_now = CurveNow::at_epoch(RULES_EPOCH + 1, &fixtures, &edited, &spells, &constants, 1, 10, 20);
        let cell = committed.fixtures[0].cells.iter_mut().find(|c| c.level == 5).unwrap();
        cell.inputs = edited_now.cell_inputs(&fixtures[0].id, 5).unwrap();
        cell.fingerprint = edited_now.fingerprint(&fixtures[0].id, 5).unwrap();
        committed.inputs = later.inputs().clone();

        let status = committed.row_status(&later, None);
        let reasons = |name: &str| status.stale.iter().find(|r| r.row == name).map(|r| r.reasons.clone());
        let epoch = format!("the rules epoch is {} and the row was stamped at {}", RULES_EPOCH + 1, RULES_EPOCH);
        assert_eq!(reasons(&format!("curve {} level 1", fixtures[0].id)), Some(vec![epoch.clone()]));
        assert_eq!(reasons(&format!("curve {} level 5", fixtures[0].id)), Some(vec!["the party at level 5 changed".to_string()]));
        assert_eq!(status.stale.len(), party.len());
        assert_eq!(reasons(&format!("curve {} level 1", fixtures[1].id)), None);
        let summary = status.summary("read").unwrap();
        assert!(summary.contains(&epoch) && summary.contains("the party at level 5 changed"), "{summary}");
    }

    #[test]
    fn a_subset_check_reads_only_the_levels_it_asks_for() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(2);
        let committed = stamped(&now_for(&fixtures, &party, &spells, &constants), &fixtures, &party);
        let later = CurveNow::at_epoch(RULES_EPOCH + 1, &fixtures, &party, &spells, &constants, 1, 10, 20);
        let status = committed.row_status(&later, Some(&[5]));
        assert_eq!(status.total, fixtures.len());
        assert_eq!(status.stale.len(), fixtures.len());
        assert!(status.stale.iter().all(|r| r.row.ends_with("level 5")), "{:?}", status.stale);

        let mut edited = party.clone();
        edited.get_mut(&5).unwrap()[0].name.push('!');
        let edited_now = now_for(&fixtures, &edited, &spells, &constants);
        assert!(committed.row_status(&edited_now, Some(&[1])).stale.is_empty());
        assert_eq!(committed.row_status(&edited_now, Some(&[5])).stale.len(), fixtures.len());
    }

    #[test]
    fn a_version_bump_stales_nothing() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(2);
        let mut committed = stamped(&now_for(&fixtures, &party, &spells, &constants), &fixtures, &party);
        committed.inputs.engine_version = "0.0.1".into();
        assert_ne!(committed.inputs.engine_version, crate::ENGINE_VERSION);
        assert!(committed.row_status(&now_for(&fixtures, &party, &spells, &constants), None).stale.is_empty());
    }

    #[test]
    fn a_rules_epoch_bump_stales_every_row_and_orphans_the_journal() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(1);
        let committed = stamped(&now_for(&fixtures, &party, &spells, &constants), &fixtures, &party);
        let later = CurveNow::at_epoch(RULES_EPOCH + 1, &fixtures, &party, &spells, &constants, 1, 10, 20);
        let status = committed.row_status(&later, None);
        assert_eq!(status.stale.len(), status.total);
        assert!(status.stale[0].reasons[0].starts_with("the rules epoch is"));

        let dir = crate::testing::TempDir::new("curve-epoch");
        let out = dir.path().join("curve.json");
        let old = Journal::open(&out, curve_journal_digest(&now_for(&fixtures, &party, &spells, &constants)), false).unwrap();
        old.record("fixture/a", &1u32).unwrap();
        drop(old);
        let next = Journal::open(&out, curve_journal_digest(&later), false).unwrap();
        assert_eq!(next.take::<u32>("fixture/a"), None);
    }

    #[test]
    fn a_corrupt_effects_file_is_an_error() {
        let parse = crate::spell::parse_catalog("{not json").unwrap_err();
        let err = srd_spells(Err(&parse)).unwrap_err();
        assert!(matches!(&err, BatchError::Invalid(m) if m.starts_with("invalid spell effects json:")), "{err:?}");
    }

    #[test]
    fn a_corrupt_fixture_file_is_an_error() {
        let err = parse_fixtures(&[("srd/broken.json", "{not json")]).unwrap_err();
        assert!(matches!(&err, BatchError::Invalid(m) if m.starts_with("embedded fixture srd/broken.json:")), "{err:?}");
    }

    #[test]
    fn the_committed_curve_is_stamped_from_current_inputs() {
        let committed = embedded().expect("the curve is embedded").unwrap();
        let now = current_curve().unwrap();
        let status = committed.row_status(now, None);
        assert!(status.stale.is_empty(), "{:?}", status.stale.iter().take(5).collect::<Vec<_>>());
        let stamped: BTreeMap<RowKey, String> = committed
            .fixtures
            .iter()
            .flat_map(|f| f.cells.iter().map(move |c| (RowKey::Curve { fixture: f.id.clone(), party_level: c.level }, c.fingerprint.clone())))
            .collect();
        assert_eq!(stamped, now.fingerprints());
        assert!(committed.fixtures.iter().all(|f| f.cells.iter().all(|c| c.inputs == now.cell_inputs(&f.id, c.level).unwrap())));
        let rebuilt = serde_json::to_value(build_cells(&committed.fixtures)).unwrap();
        assert_eq!(serde_json::to_value(&committed.cells).unwrap(), rebuilt);
    }

    #[test]
    fn hashes_do_not_depend_on_hash_map_order() {
        // Each parse builds its own hash maps, so their iteration order differs between the copies.
        let (fixtures_a, party_a) = (embedded_fixtures().unwrap(), batch::standard_party().unwrap());
        let (fixtures_b, party_b) = (embedded_fixtures().unwrap(), batch::standard_party().unwrap());
        assert_eq!(fixture_set_hash(&fixtures_a), fixture_set_hash(&fixtures_b));
        assert_eq!(party_hash(&party_a), party_hash(&party_b));
    }

    #[test]
    fn fingerprints_ignore_nothing_that_changes_inputs() {
        let party = batch::standard_party().unwrap();
        let a = fingerprints_for(&party, &PolicyConstants::default()).unwrap();
        assert_eq!(a, fingerprints_for(&party, &PolicyConstants::default()).unwrap());
        let mut changed = party.clone();
        changed.get_mut(&1).unwrap()[0].name.push('!');
        assert_ne!(a.party, fingerprints_for(&changed, &PolicyConstants::default()).unwrap().party);
    }

    fn spec_of<'a>(fixtures: Vec<StatBlock>, party: &'a Party, threads: usize) -> GenerateSpec<'a> {
        GenerateSpec { fixtures, party_name: "standard".into(), party, base_seed: 7, fights: 1, max_rounds: batch::DEFAULT_MAX_ROUNDS, threads }
    }

    fn as_json<T: Serialize>(value: &T) -> serde_json::Value {
        serde_json::to_value(value).unwrap()
    }

    #[test]
    fn an_edited_fixture_reruns_only_its_rows_and_the_pooled_cells_follow() {
        let party = batch::standard_party().unwrap();
        let mut fixtures = rated(2);
        let first = generate(&spec_of(fixtures.clone(), &party, 2), &Regen::full(), &|_, _, _| {}, None).unwrap();
        assert_eq!((first.reused, first.ran), (0, 40));

        let unchanged = generate(&spec_of(fixtures.clone(), &party, 2), &Regen::incremental(Some(&first.table)), &|_, _, _| {}, None).unwrap();
        assert_eq!((unchanged.reused, unchanged.ran), (40, 0));
        assert_eq!(as_json(&unchanged.table), as_json(&first.table));

        fixtures[0].hit_points.average += 40;
        let edited = spec_of(fixtures.clone(), &party, 1);
        let ran_ids = std::sync::Mutex::new(Vec::new());
        let second = generate(&edited, &Regen::incremental(Some(&first.table)), &|_, _, id| ran_ids.lock().unwrap().push(id.to_string()), None).unwrap();
        assert_eq!(ran_ids.into_inner().unwrap(), vec![fixtures[0].id.clone()]);
        assert_eq!((second.reused, second.ran), (20, 20));
        assert_eq!(as_json(&second.table.cells), as_json(&build_cells(&second.table.fixtures)));
        assert_eq!(as_json(&second.table), as_json(&generate(&edited, &Regen::full(), &|_, _, _| {}, None).unwrap().table));
        let untouched = |table: &Baseline| as_json(table.fixtures.iter().find(|f| f.id == fixtures[1].id).unwrap());
        assert_eq!(untouched(&second.table), untouched(&first.table));
        let row = second.table.fixtures.iter().find(|f| f.id == fixtures[0].id).unwrap();
        assert_eq!(row.fixture, hash_json(&fixtures[0]), "the row's fixture hash is restamped with its cells");
    }

    #[test]
    fn a_row_run_alone_equals_the_row_of_a_full_run_at_any_thread_count() {
        let party = batch::standard_party().unwrap();
        let fixtures = rated(2);
        let wide = generate(&spec_of(fixtures.clone(), &party, 3), &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        let narrow = generate(&spec_of(fixtures.clone(), &party, 1), &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        assert_eq!(as_json(&wide), as_json(&narrow));
        let spec = spec_of(fixtures.clone(), &party, 1);
        let (spells, constants) = (embedded_spells().unwrap(), PolicyConstants::default());
        let now = spec.curve_now(&spells, &constants);
        let Done::Row(alone) = run_fixture(&spec, &now, &fixtures[1]).unwrap() else { panic!("a rated fixture gives a row") };
        assert_eq!(as_json(&alone), as_json(wide.fixtures.iter().find(|f| f.id == fixtures[1].id).unwrap()));
    }

    fn unrated(id: &str) -> StatBlock {
        crate::testing::test_stat_block(id, id, 10, 10)
    }

    #[test]
    fn a_fixture_with_no_challenge_rating_is_left_out_of_the_curve() {
        let party = batch::standard_party().unwrap();
        let made = generate(&spec_of(vec![unrated("zz-unrated"), unrated("aa-unrated")], &party, 1), &Regen::full(), &|_, _, _| {}, None).unwrap();
        assert_eq!((made.reused, made.ran), (0, 0));
        assert!(made.table.fixtures.is_empty() && made.table.cells.is_empty());
        let excluded: Vec<(&str, &str)> = made.table.excluded.iter().map(|e| (e.id.as_str(), e.reason.as_str())).collect();
        assert_eq!(excluded, [("aa-unrated", "no challenge rating"), ("zz-unrated", "no challenge rating")]);

        let (spells, constants) = (embedded_spells().unwrap(), PolicyConstants::default());
        let mut fixtures = rated(1);
        fixtures.push(unrated("aa-unrated"));
        let now = now_for(&fixtures, &party, &spells, &constants);
        assert!(now.fingerprints().keys().all(|k| matches!(k, RowKey::Curve { fixture, .. } if *fixture == fixtures[0].id)));
        assert_eq!(now.fingerprints().len(), party.len());
    }

    #[test]
    fn a_committed_row_whose_fixture_lost_its_rating_is_stale() {
        let (party, spells, constants) = (batch::standard_party().unwrap(), embedded_spells().unwrap(), PolicyConstants::default());
        let fixtures = rated(1);
        let committed = stamped(&now_for(&fixtures, &party, &spells, &constants), &fixtures, &party);
        let mut unrated_now = fixtures.clone();
        unrated_now[0].challenge_rating = None;
        let status = committed.row_status(&now_for(&unrated_now, &party, &spells, &constants), None);
        assert_eq!((status.total, status.stale.len()), (party.len(), party.len()));
        assert!(status.stale.iter().all(|r| r.reasons[0].starts_with("nothing asks for this row now")), "{:?}", status.stale);
    }

    #[test]
    fn a_fixtures_content_hash_changes_when_its_content_changes() {
        let a = rated(2);
        let mut edited = a[0].clone();
        assert_eq!(hash_json(&a[0]), hash_json(&edited));
        edited.hit_points.average += 1;
        assert_ne!(hash_json(&a[0]), hash_json(&edited));
        let mut swapped = vec![edited, a[1].clone()];
        assert_ne!(fixture_set_hash(&a), fixture_set_hash(&swapped), "an edit moves the set hash");
        swapped[0] = a[0].clone();
        swapped.reverse();
        assert_eq!(fixture_set_hash(&a), fixture_set_hash(&swapped), "the order of the set does not");
    }

    #[test]
    fn the_parallel_runner_returns_results_in_item_order_and_reports_each_item() {
        let items: Vec<u32> = (0..9).collect();
        let seen = Mutex::new(Vec::new());
        let out = run_parallel(&items, 4, |i| if *i % 2 == 0 { "even" } else { "odd" }, |&i| { std::thread::sleep(std::time::Duration::from_millis(u64::from(9 - i))); Ok(i * 10) }, &|done, total, label| seen.lock().unwrap().push((done, total, label.to_string()))).unwrap();
        assert_eq!(out, (0..9).map(|i| i * 10).collect::<Vec<_>>());
        let mut seen = seen.into_inner().unwrap();
        seen.sort();
        assert_eq!(seen.iter().map(|(done, total, _)| (*done, *total)).collect::<Vec<_>>(), (1..=9).map(|d| (d, 9)).collect::<Vec<_>>());
        assert_eq!(seen.iter().filter(|(_, _, l)| l == "even").count(), 5);
    }

    #[test]
    fn a_one_thread_call_from_a_worker_stays_on_that_worker() {
        let here = || std::thread::current().id();
        let nothing = |_: usize, _: usize, _: &str| {};
        let caller = here();
        let out = run_parallel(&[()], 1, |_| "", |_| {
            let outer = here();
            let inner = |threads| run_parallel(&[()], threads, |_| "", |_| Ok(here()), &nothing).map(|ids| ids[0]);
            Ok((outer, inner(1)?, inner(2)?))
        }, &nothing)
        .unwrap();
        let (outer, one, two) = out[0];
        assert_ne!(outer, caller, "a caller with a small stack gets a worker");
        assert_eq!(one, outer);
        assert_ne!(two, outer, "a wider nested call still gets its own workers");
    }

    #[test]
    fn the_parallel_runner_reports_the_first_error_and_starts_no_later_item() {
        let items: Vec<u32> = (0..8).collect();
        let fail_at = |bad: &'static [u32]| move |&i: &u32| if bad.contains(&i) { Err(BatchError::Invalid(format!("item {i}"))) } else { Ok(i) };

        let started = AtomicUsize::new(0);
        let err = run_parallel(&items, 1, |_| "", |i| { started.fetch_add(1, Ordering::SeqCst); fail_at(&[3, 5])(i) }, &|_, _, _| {}).unwrap_err();
        assert!(matches!(&err, BatchError::Invalid(m) if m == "item 3"), "one worker meets item 3 first: {err}");
        assert_eq!(started.load(Ordering::SeqCst), 4, "nothing after the failed item starts");

        let many: Vec<u32> = (0..60).collect();
        let started = AtomicUsize::new(0);
        let slow_but_one = |&i: &u32| {
            started.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(5));
            fail_at(&[1])(&i)
        };
        let err = run_parallel(&many, 4, |_| "", slow_but_one, &|_, _, _| {}).unwrap_err();
        assert!(matches!(&err, BatchError::Invalid(m) if m == "item 1"), "{err}");
        assert!(started.load(Ordering::SeqCst) < 20, "workers stop taking items after a failure: {}", started.load(Ordering::SeqCst));
    }
}
