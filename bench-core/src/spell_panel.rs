//! The control party and the spell panel (ADR 0020).
//!
//! Spell lift compares the standard party with a control party: the same party with the caster
//! role's spells of one level removed. Each party level a spell lift row sits at has a fixed panel
//! of baseline-curve fixtures the control party wins about 40 to 80% of the time, fought alone and
//! as a group. The panel is committed in `data/baseline/spell-panel.json` with a fingerprint of its
//! selection and of the inputs it was measured with, so the spell baseline and homebrew runs share it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::baseline::{self, Excluded, Fingerprints};
use crate::batch::fight::FightChunks;
use crate::batch::{self, BatchError, BatchSpec, Party};
use crate::effect::Lighting;
use crate::journal::Journal;
use crate::regen::{Committed, Fate, Generated, Mode, Plan, Regen};
use crate::row_fingerprint::{Feature, Knobs, Recipe, RowKey, Rows, RULES, RULES_EPOCH};
use crate::spell::SpellBook;
use crate::stat_block::{AbilityEntry, StatBlock};

pub const PANEL_VERSION: u32 = 1;
/// Master seed the committed panel is measured from. Each member derives its own from this, its id and its shape.
pub const DEFAULT_BASE_SEED: u64 = 20_261_111;
/// Party levels with a spell lift row: 2L-1 for spell levels 1 to 9. The cantrip rows at 1, 5, 11 and 17 fall among them.
pub const PANEL_LEVELS: [u8; 9] = [1, 3, 5, 7, 9, 11, 13, 15, 17];
/// Control win rates a fixture must fall within, inclusive.
pub const BAND: (f64, f64) = (0.40, 0.80);
/// The win rate selection prefers: the middle of `BAND`.
pub const BAND_CENTER: f64 = 0.60;
/// Most fixtures in each shape at one party level.
pub const PER_SHAPE: usize = 6;
/// Copies of one fixture in the group shape, one per party member.
pub const GROUP_COPIES: u32 = 4;

/// How many copies of a fixture a panel fight fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Single,
    /// `GROUP_COPIES` copies of a fixture the control party beats too often alone.
    Group,
}

impl Shape {
    pub fn copies(self) -> u32 {
        match self {
            Shape::Single => 1,
            Shape::Group => GROUP_COPIES,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Shape::Single => "single",
            Shape::Group => "group",
        }
    }
}

/// One fixture in one shape, fought by the control party at one party level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Member {
    pub id: String,
    pub cr: f64,
    pub copies: u32,
    /// Master seed of its fights. A spell run fights it with the same seed, so each fight pairs with a control fight (ADR 0007).
    pub seed: u64,
    /// It casts a spell the SRD effects file models.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spellcaster: bool,
    pub fights: u32,
    pub wins: u32,
    /// Fights with at least one PC death.
    pub deaths: u32,
    pub win_rate: f64,
}

/// One measured panel cell (fixture x level x shape) with the fingerprint of the inputs it was measured from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelCell {
    pub shape: Shape,
    #[serde(flatten)]
    pub member: Member,
    pub fingerprint: String,
}

/// The panel at one party level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelLevel {
    pub party_level: u8,
    /// The spell level the control party lacks when the panel is measured.
    pub control_spell_level: u8,
    pub single: Vec<Member>,
    pub group: Vec<Member>,
    /// The single-shape fixture that casts spells, or `None` when no fixture in the band does;
    /// counter spells then read "not measured" at this level.
    pub spellcasting_fixture: Option<String>,
    /// Every measured cell at this level: each rated fixture alone, and in the group shape where it is too easy alone.
    /// The members above are chosen from these. A level with no cells reads as stale.
    #[serde(default)]
    pub cells: Vec<PanelCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellPanel {
    pub version: u32,
    /// Hash of the selection: each level's control spell level and each member's shape, id, copies and seed.
    pub fingerprint: String,
    pub base_seed: u64,
    pub fights: u32,
    pub max_rounds: u32,
    pub band: [f64; 2],
    pub party: String,
    /// The inputs the control runs were measured with. The party is the standard party the control is taken from.
    pub inputs: Fingerprints,
    /// Hash of the spell effects file, which the control transform reads spell levels from.
    pub effects: String,
    pub excluded: Vec<Excluded>,
    pub levels: Vec<PanelLevel>,
}

impl SpellPanel {
    pub fn level(&self, party_level: u8) -> Option<&PanelLevel> {
        self.levels.iter().find(|l| l.party_level == party_level)
    }

    /// Ways the party or policy of a run differ from the ones this panel was measured with. Whether
    /// the committed cells are current is `stale_levels`.
    pub fn stale_reasons(&self, run: &Fingerprints) -> Vec<String> {
        let mut out = Vec::new();
        if self.inputs.party != run.party {
            out.push(format!("the party differs from the `{}` party the panel was measured against", self.party));
        }
        if self.inputs.policy_id != run.policy_id || self.inputs.policy_version != run.policy_version {
            out.push(format!("the tactics policy is {} v{} and the panel used {} v{}", run.policy_id, run.policy_version, self.inputs.policy_id, self.inputs.policy_version));
        } else if self.inputs.policy != run.policy {
            out.push("the tactics policy constants differ from the panel's".to_string());
        }
        if self.fingerprint != fingerprint(&self.levels) {
            out.push("the panel's members no longer match its fingerprint".to_string());
        }
        out
    }

    /// The party levels whose panel cells are not the ones their inputs give now, each with why.
    /// `rows` must be built from this panel's own seed and knobs.
    pub fn stale_levels(&self, rows: &Rows) -> Vec<(u8, String)> {
        self.levels.iter().filter_map(|level| level.stale_reason(rows).map(|why| (level.party_level, why))).collect()
    }
}

impl PanelLevel {
    /// The level whose members are chosen from `cells`, kept in shape then id order.
    pub fn from_cells(party_level: u8, mut cells: Vec<PanelCell>, prior: Option<&PanelLevel>) -> Self {
        cells.sort_by(|a, b| (a.shape, &a.member.id).cmp(&(b.shape, &b.member.id)));
        let of = |shape| cells.iter().filter(|c| c.shape == shape).map(|c| c.member.clone()).collect::<Vec<_>>();
        let mut level = select(party_level, &of(Shape::Single), &of(Shape::Group), prior);
        level.cells = cells;
        level
    }

    /// Give every stored cell the fingerprint its inputs give now, without fighting.
    pub fn stamp(&mut self, rows: &Rows) -> Result<(), BatchError> {
        for cell in &mut self.cells {
            cell.fingerprint = rows.fingerprint(&RowKey::Panel { fixture: cell.member.id.clone(), party_level: self.party_level, shape: cell.shape })?;
        }
        Ok(())
    }

    pub fn cell(&self, fixture: &str, shape: Shape) -> Option<&PanelCell> {
        self.cells.iter().find(|c| c.shape == shape && c.member.id == fixture)
    }

    /// Why the stored cells are not the ones the inputs give now: a rated fixture with no current
    /// single cell, a too-easy one with no current group cell, or a cell no fixture asks for.
    fn stale_reason(&self, rows: &Rows) -> Option<String> {
        if self.cells.is_empty() {
            return Some("it stores no panel cells".to_string());
        }
        if self.control_spell_level != control_spell_level(self.party_level) {
            return Some("its control spell level is not the one the level gets".to_string());
        }
        let mut expected = 0;
        for key in rows.keys() {
            let RowKey::Panel { fixture, party_level, shape } = &key else { continue };
            if *party_level != self.party_level {
                continue;
            }
            let wanted = *shape == Shape::Single || self.cell(fixture, Shape::Single).is_some_and(|c| too_easy(c.member.win_rate));
            let cell = self.cell(fixture, *shape);
            if !wanted {
                if cell.is_some() {
                    return Some(format!("{key} is stored but its fixture is not too easy alone"));
                }
                continue;
            }
            let Some(cell) = cell else { return Some(format!("{key} has no stored cell")) };
            match rows.fingerprint(&key) {
                Err(e) => return Some(format!("{key} cannot be keyed: {e}")),
                Ok(now) if now != cell.fingerprint => return Some(format!("an input of {key} changed since it was measured")),
                Ok(_) => expected += 1,
            }
        }
        (expected != self.cells.len()).then(|| "it stores a cell no fixture asks for".to_string())
    }
}

fn too_easy(win_rate: f64) -> bool {
    win_rate > BAND.1 + 1e-9
}

/// The panel's rows as the inputs in hand give them, at the panel's own seed and knobs.
pub fn panel_rows<'a>(fixtures: &'a [StatBlock], party: &'a Party, spells: &'a [crate::spell::SpellEffect], constants: &'a crate::tactics::PolicyConstants, base_seed: u64, fights: u32, max_rounds: u32) -> Rows<'a> {
    let knobs = Knobs { fights, max_rounds, lighting: Lighting::Unspecified };
    Rows::new(Recipe {
        fixtures,
        party,
        spells,
        constants,
        panel_levels: &[],
        rules_epoch: RULES_EPOCH,
        rules: RULES,
        curve_base_seed: baseline::DEFAULT_BASE_SEED,
        panel_base_seed: base_seed,
        curve: knobs,
        panel: knobs,
        lift: knobs,
    })
}

/// The spell level the panel at `party_level` is measured without: the highest the caster has a slot for.
pub fn control_spell_level(party_level: u8) -> u8 {
    party_level.div_ceil(2)
}

/// `block` without each ability that casts a spell of `spell_level`. Spell slots and every other
/// ability stay. A cast of a spell `book` lacks stays, since its level is unknown.
pub fn without_spell_level(block: &StatBlock, spell_level: u8, book: &SpellBook) -> StatBlock {
    let casts_level = |entry: &AbilityEntry| {
        crate::stat_block::casts_of(entry).iter().any(|c| book.get(&c.spell_id).is_some_and(|s| s.level == spell_level))
    };
    let mut out = block.clone();
    for list in [&mut out.traits, &mut out.actions, &mut out.bonus_actions, &mut out.reactions, &mut out.legendary_actions] {
        list.retain(|entry| !casts_level(entry));
    }
    out
}

pub(crate) fn is_caster(block: &StatBlock) -> bool {
    crate::party::role_rank(&block.id).is_some_and(|rank| crate::party::ARCHETYPES[rank] == "caster")
}

/// The control party: `party` with the caster role's spells of `spell_level` removed at every level.
pub fn control_party(party: &Party, spell_level: u8, book: &SpellBook) -> Party {
    party
        .iter()
        .map(|(&level, members)| {
            let members = members.iter().map(|m| if is_caster(m) { without_spell_level(m, spell_level, book) } else { m.clone() });
            (level, members.collect())
        })
        .collect()
}

/// Hash of the panel's selection. Measured win rates are left out, so only a change of member,
/// shape, copies, seed or control spell level changes it.
pub fn fingerprint(levels: &[PanelLevel]) -> String {
    #[derive(Serialize)]
    struct Key<'a> {
        party_level: u8,
        control_spell_level: u8,
        shape: Shape,
        id: &'a str,
        copies: u32,
        seed: u64,
    }
    let keys: Vec<Key> = levels
        .iter()
        .flat_map(|l| {
            [(Shape::Single, &l.single), (Shape::Group, &l.group)].into_iter().flat_map(move |(shape, members)| {
                members.iter().map(move |m| Key {
                    party_level: l.party_level,
                    control_spell_level: l.control_spell_level,
                    shape,
                    id: &m.id,
                    copies: m.copies,
                    seed: m.seed,
                })
            })
        })
        .collect();
    baseline::hash_json(&keys)
}

/// Hash of the embedded spell effects file, independent of key order and formatting.
pub fn effects_hash() -> Result<String, BatchError> {
    hash_effects(crate::embedded::spell_effects_json())
}

fn hash_effects(text: &str) -> Result<String, BatchError> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| BatchError::Invalid(format!("invalid spell effects json: {e}")))?;
    Ok(baseline::hash_json(&value))
}

/// Master seed of a member's fights.
pub fn member_seed(base: u64, id: &str, shape: Shape) -> u64 {
    baseline::fixture_seed(base, &format!("{id}:{}", shape.word()))
}

/// A cell is checked after every `CHECK_STEP` fights short of the full count (ADR 0020).
pub const CHECK_STEP: u32 = 10;

/// z of the two-sided 99.9% Wilson interval a check uses.
pub const REJECT_Z: f64 = 3.291;

/// A cell with `wins` of `fights` is out of contention when its Wilson interval lies wholly outside the band.
pub fn rejects(wins: u32, fights: u32) -> bool {
    let n = f64::from(fights);
    let p = f64::from(wins) / n;
    let z2 = REJECT_Z * REJECT_Z;
    let denom = 1.0 + z2 / n;
    let center = (p + z2 / (2.0 * n)) / denom;
    let half = REJECT_Z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denom;
    center + half < BAND.0 || center - half > BAND.1
}

pub(crate) fn in_band(win_rate: f64) -> bool {
    (BAND.0 - 1e-9..=BAND.1 + 1e-9).contains(&win_rate)
}

/// Members in the band, nearest `BAND_CENTER` first, then by id.
fn ranked(pool: &[Member]) -> Vec<&Member> {
    let mut out: Vec<&Member> = pool.iter().filter(|m| in_band(m.win_rate)).collect();
    out.sort_by(|a, b| (a.win_rate - BAND_CENTER).abs().total_cmp(&(b.win_rate - BAND_CENTER).abs()).then_with(|| a.id.cmp(&b.id)));
    out
}

/// The members of `prior` still in `pool`, and the rest of `pool` that fills the vacancies, both in `pool`'s order.
fn keep_and_fill<'a>(pool: &[&'a Member], prior: &[Member]) -> (Vec<&'a Member>, Vec<&'a Member>) {
    let (mut kept, rest): (Vec<&Member>, Vec<&Member>) = pool.iter().copied().partition(|m| prior.iter().any(|p| p.id == m.id));
    kept.truncate(PER_SHAPE);
    let new = rest.into_iter().take(PER_SHAPE - kept.len()).collect();
    (kept, new)
}

/// `pool`'s members that are in `chosen`, in `pool`'s order.
fn in_order(pool: &[&Member], chosen: &[&Member]) -> Vec<Member> {
    pool.iter().filter(|m| chosen.iter().any(|c| c.id == m.id)).map(|m| (*m).clone()).collect()
}

/// The panel at one party level from the control measurements of every fixture in each shape.
/// Each shape holds up to `PER_SHAPE` members in the band: those of `prior` still in it, then the
/// nearest its middle. When no single member casts, the best-placed spellcaster in the band replaces
/// the new member farthest from the middle, or the farthest kept one if none is new. A group
/// member's CR is below every single member's.
pub fn select(party_level: u8, singles: &[Member], groups: &[Member], prior: Option<&PanelLevel>) -> PanelLevel {
    let pool = ranked(singles);
    let (mut kept, mut new) = keep_and_fill(&pool, prior.map_or(&[], |p| &p.single));
    if !kept.iter().chain(&new).any(|m| m.spellcaster) {
        if let Some(caster) = pool.iter().find(|m| m.spellcaster) {
            if new.pop().is_none() {
                kept.pop();
            }
            new.push(caster);
        }
    }
    kept.append(&mut new);
    let single = in_order(&pool, &kept);
    let spellcasting_fixture = single.iter().find(|m| m.spellcaster).map(|m| m.id.clone());
    let lowest = single.iter().map(|m| m.cr).fold(f64::INFINITY, f64::min);
    let lower: Vec<&Member> = ranked(groups).into_iter().filter(|m| m.cr < lowest).collect();
    let (mut kept, mut new) = keep_and_fill(&lower, prior.map_or(&[], |p| &p.group));
    kept.append(&mut new);
    let group = in_order(&lower, &kept);
    PanelLevel { party_level, control_spell_level: control_spell_level(party_level), single, group, spellcasting_fixture, cells: Vec::new() }
}

/// Everything `generate` needs.
pub struct GenerateSpec<'a> {
    pub fixtures: Vec<StatBlock>,
    pub party_name: String,
    pub party: &'a Party,
    pub levels: Vec<u8>,
    pub base_seed: u64,
    pub fights: u32,
    pub max_rounds: u32,
    pub threads: usize,
    /// Choose the members of each selected level afresh, instead of keeping those still in the band.
    pub repick: bool,
}

pub(crate) struct Job<'a> {
    level: u8,
    block: &'a StatBlock,
    shape: Shape,
    label: String,
}

impl<'a> Job<'a> {
    pub(crate) fn new(level: u8, block: &'a StatBlock, shape: Shape) -> Self {
        Self { level, block, shape, label: format!("level {level} {} {}", block.id, shape.word()) }
    }
}

pub(crate) fn measure(spec: &GenerateSpec, controls: &BTreeMap<u8, Party>, job: &Job, book: &SpellBook) -> Result<(u8, Member), BatchError> {
    let (_, assumptions) = baseline::ignoring_unresolved(job.block);
    let seed = member_seed(spec.base_seed, &job.block.id, job.shape);
    let run = BatchSpec {
        monster: job.block.clone(),
        monster_copies: job.shape.copies(),
        party_name: spec.party_name.clone(),
        party: controls[&job.level].clone(),
        levels: vec![job.level],
        fights: spec.fights,
        max_rounds: spec.max_rounds,
        master_seed: seed,
        assumptions,
        lighting: Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![],
        pre_cast: None,
    };
    let chunks = FightChunks::new(&run)?;
    let mut results = Vec::new();
    let mut wins = 0;
    while (results.len() as u32) < spec.fights {
        let from = results.len() as u32;
        let chunk = chunks.run(from..(from + CHECK_STEP).min(spec.fights))?;
        wins += chunk.iter().filter(|r| r.outcome == batch::Outcome::PartyWin).count() as u32;
        results.extend(chunk);
        let ran = results.len() as u32;
        if ran < spec.fights && rejects(wins, ran) {
            break;
        }
    }
    let cell = batch::cell(job.level, &results.iter().collect::<Vec<_>>());
    let spellcaster = job.block.casts().iter().any(|c| book.contains(&c.spell_id));
    Ok((
        job.level,
        Member {
            id: job.block.id.clone(),
            cr: job.block.challenge_rating.unwrap_or_default(),
            copies: job.shape.copies(),
            seed,
            spellcaster,
            fights: cell.fights,
            wins: cell.wins,
            deaths: cell.deaths,
            win_rate: (cell.win_rate * 10_000.0).round() / 10_000.0,
        },
    ))
}

impl GenerateSpec<'_> {
    /// What a journaled row of this run must have been computed from.
    pub fn journal_digest(&self) -> Result<String, BatchError> {
        self.journal_digest_at(RULES)
    }

    fn journal_digest_at(&self, rules: &[(Feature, u32)]) -> Result<String, BatchError> {
        let inputs = baseline::fingerprints_for(self.party, &Default::default())?;
        Ok(baseline::hash_json(&("panel", rules, inputs, effects_hash()?, &self.levels, self.base_seed, self.fights, self.max_rounds)))
    }
}

/// How the panel on disk stands on one party level: every cell it stores carries the fingerprint this run's inputs give it.
fn committed_level(prior: &SpellPanel, rows: &Rows, level: u8) -> Committed {
    let Some(row) = prior.level(level) else { return Committed::Absent };
    Committed::of(Some(row.stale_reason(rows).is_none()))
}

/// The cell of `prior` at `level` that the inputs in `rows` still give, when a run may reuse it.
fn reusable(regen: &Regen<SpellPanel>, rows: &Rows, level: u8, id: &str, shape: Shape) -> Option<PanelCell> {
    if regen.mode == Mode::Full {
        return None;
    }
    let cell = regen.prior?.level(level)?.cell(id, shape)?;
    let now = rows.fingerprint(&RowKey::Panel { fixture: id.to_string(), party_level: level, shape }).ok()?;
    (now == cell.fingerprint).then(|| cell.clone())
}

/// The panel's levels split by `regen`: rows kept from the table on disk and levels to fight.
fn split(spec: &GenerateSpec, regen: &Regen<SpellPanel>, rows: &Rows) -> Result<(BTreeMap<u8, PanelLevel>, Vec<u8>), BatchError> {
    let names: Vec<String> = spec.levels.iter().map(u8::to_string).collect();
    if let Some(unknown) = regen.selector.unknown(names.iter().map(String::as_str)) {
        return Err(BatchError::NotFound(format!("`{unknown}` is not a spell panel party level")));
    }
    let mut kept: BTreeMap<u8, PanelLevel> = BTreeMap::new();
    let mut run_levels = Vec::new();
    for &level in &spec.levels {
        let committed = regen.prior.map_or(Committed::Absent, |prior| committed_level(prior, rows, level));
        match (regen.fate(&level.to_string(), committed), regen.prior.and_then(|p| p.level(level))) {
            (Fate::Reuse, Some(row)) => {
                kept.insert(level, row.clone());
            }
            _ => run_levels.push(level),
        }
    }
    Ok((kept, run_levels))
}

/// What `generate` would run under `regen`, without fighting. The count is the single-cell fights;
/// the group fights, for the fixtures too easy alone, depend on those results and are left out.
pub fn plan(spec: &GenerateSpec, regen: &Regen<SpellPanel>) -> Result<Plan, BatchError> {
    let spells = baseline::embedded_spells()?;
    let constants = Default::default();
    let rows = panel_rows(&spec.fixtures, spec.party, &spells, &constants, spec.base_seed, spec.fights, spec.max_rounds);
    let (kept, run_levels) = split(spec, regen, &rows)?;
    let rated = || spec.fixtures.iter().filter(|b| b.challenge_rating.is_some());
    let cells: u64 = run_levels.iter().map(|&l| rated().filter(|b| reusable(regen, &rows, l, &b.id, Shape::Single).is_none()).count() as u64).sum();
    Ok(Plan {
        units: run_levels.iter().map(|l| format!("party level {l}")).collect(),
        reused: kept.len(),
        fights: cells * u64::from(spec.fights),
        note: Some("group fights for the fixtures too easy alone are not counted: they depend on the single results".into()),
    })
}

/// Build the panel from the levels of `regen.prior` that are current and, for every other level,
/// the cells that are missing or stale, journaling each fixture and shape that runs and reusing
/// those already in `journal`. Each level's members are chosen from its stored cells, keeping the
/// prior ones still in the band unless `spec.repick`. `progress`
/// counts only the fights that run.
pub fn generate(spec: &GenerateSpec, regen: &Regen<SpellPanel>, progress: &(dyn Fn(usize, usize, &str) + Sync), journal: Option<&Journal>) -> Result<Generated<SpellPanel>, BatchError> {
    let book = SpellBook::srd().map_err(|e| BatchError::Invalid(e.into()))?;
    let spells = baseline::embedded_spells()?;
    let constants = Default::default();
    let rows = panel_rows(&spec.fixtures, spec.party, &spells, &constants, spec.base_seed, spec.fights, spec.max_rounds);
    let (mut kept, run_levels) = split(spec, regen, &rows)?;
    let mut controls = BTreeMap::new();
    for &level in &run_levels {
        let members = spec.party.get(&level).ok_or_else(|| BatchError::NotFound(format!("party `{}` has no stat blocks for level {level}", spec.party_name)))?;
        let one = Party::from([(level, members.clone())]);
        controls.insert(level, control_party(&one, control_spell_level(level), &book));
    }
    let (rated, unrated): (Vec<&StatBlock>, Vec<&StatBlock>) = spec.fixtures.iter().partition(|b| b.challenge_rating.is_some());
    let mut excluded: Vec<Excluded> = unrated.iter().map(|b| Excluded { id: b.id.clone(), reason: "no challenge rating".into() }).collect();
    excluded.sort_by(|a, b| a.id.cmp(&b.id));

    let mut cells: BTreeMap<u8, Vec<PanelCell>> = BTreeMap::new();
    let mut reused_cells = 0;
    let mut alone: Vec<Job> = Vec::new();
    for &l in &run_levels {
        for b in &rated {
            match reusable(regen, &rows, l, &b.id, Shape::Single) {
                Some(cell) => {
                    reused_cells += 1;
                    cells.entry(l).or_default().push(cell);
                }
                None => alone.push(Job::new(l, b, Shape::Single)),
            }
        }
    }
    let singles = baseline::run_journaled(&alone, spec.threads, |j| &j.label, |j| measure(spec, &controls, j, &book), progress, journal, "single")?;
    let fresh = |shape: Shape, (level, member): &(u8, Member)| -> Result<(u8, PanelCell), BatchError> {
        let key = RowKey::Panel { fixture: member.id.clone(), party_level: *level, shape };
        Ok((*level, PanelCell { shape, member: member.clone(), fingerprint: rows.fingerprint(&key)? }))
    };
    let mut ran_cells = singles.len();
    for result in &singles {
        let (level, cell) = fresh(Shape::Single, result)?;
        cells.entry(level).or_default().push(cell);
    }
    let mut group_jobs: Vec<Job> = Vec::new();
    for &l in &run_levels {
        let too_easy_here: Vec<PanelCell> = cells.get(&l).into_iter().flatten().filter(|c| c.shape == Shape::Single && too_easy(c.member.win_rate)).cloned().collect();
        for single in too_easy_here {
            match reusable(regen, &rows, l, &single.member.id, Shape::Group) {
                Some(cell) => {
                    reused_cells += 1;
                    cells.entry(l).or_default().push(cell);
                }
                None => {
                    let block = rated.iter().find(|b| b.id == single.member.id).expect("a cell names a rated fixture");
                    group_jobs.push(Job::new(l, block, Shape::Group));
                }
            }
        }
    }
    let groups = baseline::run_journaled(&group_jobs, spec.threads, |j| &j.label, |j| measure(spec, &controls, j, &book), progress, journal, "group")?;
    ran_cells += groups.len();
    for result in &groups {
        let (level, cell) = fresh(Shape::Group, result)?;
        cells.entry(level).or_default().push(cell);
    }

    let mut levels: Vec<PanelLevel> = Vec::new();
    for &l in &spec.levels {
        let repick = spec.repick && regen.selector.admits(&l.to_string());
        match kept.remove(&l) {
            Some(row) => {
                reused_cells += row.cells.len();
                levels.push(if repick { PanelLevel::from_cells(l, row.cells, None) } else { row });
            }
            None => {
                let prior = regen.prior.and_then(|p| p.level(l)).filter(|_| !repick);
                levels.push(PanelLevel::from_cells(l, cells.remove(&l).unwrap_or_default(), prior));
            }
        }
    }
    let table = SpellPanel {
        version: PANEL_VERSION,
        fingerprint: fingerprint(&levels),
        base_seed: spec.base_seed,
        fights: spec.fights,
        max_rounds: spec.max_rounds,
        band: [BAND.0, BAND.1],
        party: spec.party_name.clone(),
        inputs: baseline::fingerprints_for(spec.party, &Default::default())?,
        effects: effects_hash()?,
        excluded,
        levels,
    };
    Ok(Generated { table, reused: reused_cells, ran: ran_cells })
}

/// The committed panel embedded at build time, if there was one.
pub fn embedded() -> Option<Result<SpellPanel, BatchError>> {
    crate::embedded::spell_panel_json()
        .map(|text| serde_json::from_str(text).map_err(|e| BatchError::Invalid(format!("embedded spell panel is invalid: {e}"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corrupt_effects_file_has_no_hash() {
        let err = hash_effects("{not json").unwrap_err();
        assert!(matches!(&err, BatchError::Invalid(m) if m.starts_with("invalid spell effects json:")), "{err:?}");
    }

    fn book() -> SpellBook<'static> {
        SpellBook::srd().unwrap()
    }

    fn cast_levels(block: &StatBlock) -> Vec<(String, u8)> {
        let book = book();
        [&block.actions, &block.bonus_actions, &block.reactions]
            .into_iter()
            .flatten()
            .flat_map(|e| crate::stat_block::casts_of(e).into_iter().map(|c| (e.id.clone(), book.get(&c.spell_id).unwrap().level)))
            .collect()
    }

    fn lower(pool: &[Member]) -> Vec<Member> {
        pool.iter().map(|m| Member { cr: 0.5, ..m.clone() }).collect()
    }

    fn member(id: &str, win_rate: f64, spellcaster: bool) -> Member {
        Member { id: id.into(), cr: 1.0, copies: 1, seed: 7, spellcaster, fights: 100, wins: (win_rate * 100.0) as u32, deaths: 0, win_rate }
    }

    #[test]
    fn control_spell_level_is_the_highest_slot_the_caster_has() {
        let levels: Vec<u8> = PANEL_LEVELS.iter().map(|&l| control_spell_level(l)).collect();
        assert_eq!(levels, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn the_control_removes_only_the_casters_spells_of_one_level_and_keeps_its_slots() {
        let party = batch::standard_party().unwrap();
        let control = control_party(&party, 2, &book());
        let before = party[&5].iter().find(|b| is_caster(b)).unwrap();
        let after = control[&5].iter().find(|b| is_caster(b)).unwrap();
        assert!(cast_levels(before).iter().any(|(_, l)| *l == 2), "the level 5 caster knows level 2 spells");
        let kept = cast_levels(after);
        assert!(kept.iter().all(|(_, l)| *l != 2), "{kept:?}");
        let expected: Vec<(String, u8)> = cast_levels(before).into_iter().filter(|(_, l)| *l != 2).collect();
        assert_eq!(kept, expected, "every spell of another level stays, cantrips and the Shield reaction included");
        assert_eq!(after.spell_slots, before.spell_slots);
        assert!(after.actions.iter().any(|a| a.id == "dagger"));
        for (level, members) in &party {
            for (a, b) in members.iter().zip(&control[level]) {
                if !is_caster(a) {
                    assert_eq!(serde_json::to_value(a).unwrap(), serde_json::to_value(b).unwrap(), "{} changed", a.id);
                }
            }
        }
    }

    #[test]
    fn a_level_one_control_drops_the_shield_reaction() {
        let party = batch::standard_party().unwrap();
        let caster = control_party(&party, 1, &book())[&5].iter().find(|b| is_caster(b)).unwrap().clone();
        assert!(caster.reactions.iter().all(|r| r.id != "shield"));
        assert!(caster.actions.iter().any(|a| a.id == "fire-bolt"), "cantrips are level 0 and stay");
    }

    #[test]
    fn selection_keeps_members_in_the_band_nearest_its_middle() {
        let pool = vec![
            member("a", 0.39, false),
            member("b", 0.40, false),
            member("c", 0.62, false),
            member("d", 0.80, false),
            member("e", 0.81, false),
            member("f", 0.55, false),
            member("g", 0.58, false),
        ];
        let level = select(5, &pool, &lower(&pool), None);
        let ids = |ms: &[Member]| ms.iter().map(|m| m.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&level.single), vec!["c", "g", "f", "b", "d"]);
        assert_eq!(ids(&level.group), vec!["c", "g", "f", "b", "d"]);
        assert_eq!(level.control_spell_level, 3);
        let edges = select(5, &[member("a", 0.39, false), member("b", 0.40, false), member("d", 0.80, false), member("e", 0.81, false)], &[], None);
        assert_eq!(ids(&edges.single), vec!["b", "d"], "the band's ends count");
        assert!(edges.group.is_empty());
    }

    fn ids(members: &[Member]) -> Vec<&str> {
        members.iter().map(|m| m.id.as_str()).collect()
    }

    fn pool(rates: &[(&str, f64)]) -> Vec<Member> {
        rates.iter().map(|(id, rate)| member(id, *rate, false)).collect()
    }

    #[test]
    fn a_member_keeps_its_place_while_its_cell_is_in_the_band() {
        let before = pool(&[("a", 0.75), ("b", 0.70), ("c", 0.68), ("d", 0.66), ("e", 0.64), ("f", 0.62)]);
        let first = select(5, &before, &lower(&before), None);
        let after = pool(&[("a", 0.75), ("b", 0.85), ("c", 0.68), ("d", 0.66), ("e", 0.64), ("f", 0.62), ("new", 0.60), ("near", 0.61)]);
        let kept = select(5, &after, &lower(&after), Some(&first));
        assert_eq!(ids(&kept.single), vec!["new", "f", "e", "d", "c", "a"], "only b's place is filled, nearest 60% first");
        assert_eq!(ids(&kept.group), ids(&kept.single));
        assert_eq!(select(5, &after, &lower(&after), Some(&kept)), kept, "unchanged cells give the same panel");
        assert_eq!(ids(&select(5, &after, &[], None).single), vec!["new", "near", "f", "e", "d", "c"], "without the old members the nearest six are picked");
    }

    #[test]
    fn a_missing_caster_replaces_the_farthest_new_member_or_else_the_farthest_kept_one() {
        let six = pool(&[("a", 0.60), ("b", 0.61), ("c", 0.62), ("d", 0.63), ("e", 0.64), ("f", 0.65)]);
        let first = select(5, &six, &[], None);
        let mut with_mage = six.clone();
        with_mage.push(member("mage", 0.79, true));
        assert_eq!(ids(&select(5, &with_mage, &[], Some(&first)).single), vec!["a", "b", "c", "d", "e", "mage"], "no member is new, so the farthest kept one gives way");
        with_mage[0].win_rate = 0.90;
        with_mage.push(member("g", 0.70, false));
        assert_eq!(ids(&select(5, &with_mage, &[], Some(&first)).single), vec!["b", "c", "d", "e", "f", "mage"], "the new g gives way before any kept member");
    }

    #[test]
    fn a_kept_group_member_must_still_sit_below_every_single_members_cr() {
        let at = |id: &str, cr: f64| Member { cr, ..member(id, 0.60, false) };
        let first = select(7, &[at("big", 8.0)], &[at("low", 3.0), at("mid", 5.0)], None);
        let next = select(7, &[at("small", 4.0)], &[at("low", 3.0), at("mid", 5.0)], Some(&first));
        assert_eq!(ids(&next.group), vec!["low"]);
    }

    #[test]
    fn a_regen_keeps_the_committed_members_and_repick_starts_over() {
        let party = batch::standard_party().unwrap();
        let spec = small_spec(&party, &["goblin-warrior", "ogre"]);
        let mut prior = generate(&spec, &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        for cell in prior.levels[0].cells.iter_mut().filter(|c| c.shape == Shape::Group) {
            cell.member.win_rate = BAND_CENTER;
        }
        prior.levels[0].single.clear();
        prior.levels[0].group.clear();
        let regen = Regen::incremental(Some(&prior));
        let kept = generate(&spec, &regen, &|_, _, _| {}, None).unwrap().table;
        assert!(selected(&kept).is_empty(), "a current level is left as committed");
        let repicked = generate(&GenerateSpec { repick: true, ..spec }, &regen, &|_, _, _| {}, None).unwrap();
        assert_eq!(repicked.ran, 0, "current cells are not fought again");
        assert_eq!(selected(&repicked.table), ["goblin-warrior", "ogre"]);
    }

    #[test]
    fn a_stale_level_runs_again_and_keeps_its_committed_members() {
        let party = batch::standard_party().unwrap();
        let ids = ["bandit", "goblin-warrior", "guard", "kobold-warrior", "ogre", "skeleton", "wolf", "zombie"];
        let spec = GenerateSpec { fights: 2, ..small_spec(&party, &ids) };
        let mut prior = generate(&spec, &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        let level = &mut prior.levels[0];
        level.cells.retain(|c| c.shape == Shape::Single);
        for (cell, i) in level.cells.iter_mut().zip(0..) {
            cell.member.win_rate = BAND_CENTER + f64::from(i) / 100.0;
        }
        level.cells[0].fingerprint = "stale".into();
        level.single = vec![level.cells[7].member.clone()];
        let made = generate(&spec, &Regen::incremental(Some(&prior)), &|_, _, _| {}, None).unwrap().table;
        assert!(made.levels[0].single.iter().any(|m| m.id == "zombie"), "the farthest member kept its place: {:?}", made.levels[0].single);
    }

    #[test]
    fn group_members_sit_below_every_single_members_cr() {
        let at = |id: &str, cr: f64| Member { cr, ..member(id, 0.60, false) };
        let level = select(7, &[at("big", 8.0), at("bigger", 11.0)], &[at("low", 3.0), at("even", 8.0), at("high", 12.0)], None);
        assert_eq!(level.group.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["low"]);
        let no_singles = select(7, &[], &[at("high", 12.0)], None);
        assert_eq!(no_singles.group.len(), 1, "with no single member there is no CR to stay under");
    }

    #[test]
    fn selection_keeps_a_spellcaster_in_the_band_or_records_there_is_none() {
        let mut pool: Vec<Member> = ["a", "b", "c", "d", "e", "f"].iter().zip(0..).map(|(id, i)| member(id, 0.60 + f64::from(i) / 100.0, false)).collect();
        pool.extend([member("mage", 0.75, true), member("lich", 0.90, true)]);
        let level = select(9, &pool, &[], None);
        assert_eq!(level.single.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c", "d", "e", "mage"]);
        assert_eq!(level.spellcasting_fixture.as_deref(), Some("mage"));
        let none = select(9, &pool[..3], &[], None);
        assert_eq!(none.spellcasting_fixture, None);
        let text = serde_json::to_string(&none).unwrap();
        assert!(text.contains(r#""spellcasting_fixture":null"#), "the absence is written out: {text}");
    }

    #[test]
    fn the_fingerprint_changes_with_the_selection_and_not_with_measurements() {
        let pool = vec![member("a", 0.60, false), member("b", 0.50, false)];
        let levels = vec![select(3, &pool, &lower(&pool), None)];
        let base = fingerprint(&levels);
        let mut remeasured = levels.clone();
        remeasured[0].single[0].win_rate = 0.70;
        remeasured[0].single[0].wins = 70;
        assert_eq!(fingerprint(&remeasured), base);
        let changes: [fn(&mut PanelLevel); 5] = [
            |l| l.single[0].id = "z".into(),
            |l| l.single[0].seed = 8,
            |l| l.group[0].copies = 5,
            |l| l.control_spell_level = 1,
            |l| {
                let m = l.single.remove(0);
                l.group.push(m);
            },
        ];
        for change in changes {
            let mut changed = levels.clone();
            change(&mut changed[0]);
            assert_ne!(fingerprint(&changed), base);
        }
    }

    #[test]
    fn member_seeds_differ_by_shape_and_fixture() {
        assert_ne!(member_seed(1, "ogre", Shape::Single), member_seed(1, "ogre", Shape::Group));
        assert_ne!(member_seed(1, "ogre", Shape::Single), member_seed(1, "orc", Shape::Single));
        assert_eq!(member_seed(1, "ogre", Shape::Group), member_seed(1, "ogre", Shape::Group));
    }

    use crate::testing::{batch_spec, fixture, TempDir};

    #[test]
    fn generate_fights_groups_only_of_fixtures_too_easy_alone_and_pairs_seeds() {
        let party = batch::standard_party().unwrap();
        let spec = GenerateSpec {
            fixtures: vec![fixture("goblin-warrior"), fixture("ogre"), fixture("mage")],
            party_name: "standard".into(),
            party: &party,
            levels: vec![5],
            base_seed: 3,
            fights: 20,
            max_rounds: batch::DEFAULT_MAX_ROUNDS,
            threads: 2,
            repick: false,
        };
        let panel = generate(&spec, &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        assert_eq!(panel.levels.len(), 1);
        let level = &panel.levels[0];
        assert_eq!(level.control_spell_level, 3);
        for m in level.single.iter().chain(&level.group) {
            assert!(in_band(m.win_rate), "{} at {}", m.id, m.win_rate);
            assert_eq!(m.fights, 20);
        }
        for m in &level.group {
            assert_eq!(m.copies, GROUP_COPIES);
            assert_eq!(m.seed, member_seed(3, &m.id, Shape::Group));
        }
        assert_eq!(panel.fingerprint, fingerprint(&panel.levels));
        assert!(panel.stale_reasons(&baseline::fingerprints_for(&party, &Default::default()).unwrap()).is_empty());
    }

    #[test]
    fn only_the_levels_whose_cells_are_stale_run_again() {
        let party = batch::standard_party().unwrap();
        let spec = GenerateSpec {
            fixtures: vec![fixture("goblin-warrior"), fixture("ogre")],
            party_name: "standard".into(),
            party: &party,
            levels: vec![3, 5],
            base_seed: 3,
            fights: 4,
            max_rounds: batch::DEFAULT_MAX_ROUNDS,
            threads: 2,
            repick: false,
        };
        let json = |p: &SpellPanel| serde_json::to_value(p).unwrap();
        let first = generate(&spec, &Regen::full(), &|_, _, _| {}, None).unwrap();
        assert_eq!(first.reused, 0);
        let again = generate(&spec, &Regen::incremental(Some(&first.table)), &|_, _, _| {}, None).unwrap();
        assert_eq!((again.reused, again.ran), (first.ran, 0));
        assert_eq!(json(&again.table), json(&first.table));

        let mut prior = first.table.clone();
        prior.levels[1].cells[0].fingerprint = "stale".into();
        let repaired = generate(&spec, &Regen::incremental(Some(&prior)), &|_, _, _| {}, None).unwrap();
        assert_eq!((repaired.reused, repaired.ran), (first.ran - 1, 1), "only the stale cell runs again");
        assert_eq!(json(&repaired.table), json(&first.table));
        let one_thread = GenerateSpec { threads: 1, ..spec };
        assert_eq!(json(&generate(&one_thread, &Regen::full(), &|_, _, _| {}, None).unwrap().table), json(&first.table));
    }

    fn small_spec<'a>(party: &'a Party, fixtures: &[&str]) -> GenerateSpec<'a> {
        GenerateSpec { fixtures: fixtures.iter().map(|id| fixture(id)).collect(), party_name: "standard".into(), party, levels: vec![3], base_seed: 3, fights: 10, max_rounds: batch::DEFAULT_MAX_ROUNDS, threads: 2, repick: false }
    }

    fn selected(table: &SpellPanel) -> Vec<String> {
        table.levels.iter().flat_map(|l| l.single.iter().chain(&l.group)).map(|m| m.id.clone()).collect()
    }

    #[test]
    fn a_rules_epoch_bump_orphans_the_journal() {
        let party = batch::standard_party().unwrap();
        let spec = small_spec(&party, &["ogre"]);
        let dir = TempDir::new("panel-epoch");
        let out = dir.path().join("spell-panel.json");
        let old = Journal::open(&out, spec.journal_digest().unwrap(), false).unwrap();
        old.record("single/ogre", &1u32).unwrap();
        drop(old);
        let same = Journal::open(&out, spec.journal_digest().unwrap(), false).unwrap();
        assert_eq!(same.take::<u32>("single/ogre"), Some(1));
        drop(same);
        let bumped: Vec<_> = RULES.iter().map(|&(f, epoch)| (f, if f == Feature::Zones { epoch + 1 } else { epoch })).collect();
        let next = Journal::open(&out, spec.journal_digest_at(&bumped).unwrap(), false).unwrap();
        assert_eq!(next.take::<u32>("single/ogre"), None);
    }

    #[test]
    fn an_edit_reruns_only_the_edited_fixtures_cells() {
        let party = batch::standard_party().unwrap();
        let pool = ["salamander", "elephant", "cloaker", "swarm-of-piranhas", "giant-toad", "bugbear-warrior", "ogre"];
        let all = generate(&small_spec(&party, &pool), &Regen::full(), &|_, _, _| {}, None).unwrap();
        let chosen = selected(&all.table);
        let added = chosen.first().expect("the pool gives the level a member").clone();
        let without: Vec<&str> = pool.iter().copied().filter(|id| *id != added).collect();
        let base = small_spec(&party, &without);
        let first = generate(&base, &Regen::full(), &|_, _, _| {}, None).unwrap();
        assert!(!selected(&first.table).contains(&added));
        let total = first.table.levels[0].cells.len();
        let of = |table: &SpellPanel, id: &str| table.levels[0].cells.iter().filter(|c| c.member.id == id).count();
        let prior = Regen::incremental(Some(&first.table));

        let unchanged = generate(&base, &prior, &|_, _, _| {}, None).unwrap();
        assert_eq!(unchanged.ran, 0);
        assert_eq!(unchanged.reused, total);
        assert_eq!(serde_json::to_value(&unchanged.table).unwrap(), serde_json::to_value(&first.table).unwrap());

        let with_new = generate(&small_spec(&party, &pool), &prior, &|_, _, _| {}, None).unwrap();
        assert_eq!((with_new.reused, with_new.ran), (total, of(&with_new.table, &added)), "a new fixture runs only its own cells");
        assert!(selected(&with_new.table).contains(&added), "the new fixture is one the level now selects");

        let member = selected(&first.table).into_iter().next().expect("the level kept a member");
        let mut edited = small_spec(&party, &without);
        edited.fixtures.iter_mut().filter(|b| b.id == member).for_each(|b| b.hit_points.average += 10);
        let rerun = generate(&edited, &prior, &|_, _, _| {}, None).unwrap();
        assert_eq!((rerun.reused, rerun.ran), (total - of(&first.table, &member), of(&rerun.table, &member)), "an edited fixture runs only its own cells");
    }

    #[test]
    fn a_level_with_a_missing_or_stale_cell_reads_as_stale() {
        let party = batch::standard_party().unwrap();
        let base = small_spec(&party, &["goblin-warrior", "ogre"]);
        let first = generate(&base, &Regen::full(), &|_, _, _| {}, None).unwrap();
        let mut prior = first.table.clone();
        prior.levels[0].cells.pop();
        let (spells, constants) = (baseline::embedded_spells().unwrap(), Default::default());
        let rows = panel_rows(&base.fixtures, &party, &spells, &constants, base.base_seed, base.fights, base.max_rounds);
        assert_eq!(prior.stale_levels(&rows).len(), 1, "a missing cell");
        prior.levels[0].cells = first.table.levels[0].cells.clone();
        prior.levels[0].cells[0].fingerprint = "stale".into();
        assert_eq!(prior.stale_levels(&rows).len(), 1, "a stale cell");
        prior.levels[0].cells[0].fingerprint = first.table.levels[0].cells[0].fingerprint.clone();
        prior.levels[0].control_spell_level += 1;
        assert_eq!(prior.stale_levels(&rows).len(), 1, "a control spell level the level does not get");
        assert!(first.table.stale_levels(&rows).is_empty());
    }

    #[test]
    fn a_control_fight_and_a_spell_fight_with_one_seed_share_their_fight_seeds() {
        let party = batch::standard_party().unwrap();
        let run = |party: Party| {
            let spec = BatchSpec {
                monster_copies: 2,
                party,
                master_seed: member_seed(1, "ogre", Shape::Group),
                ..batch_spec(fixture("ogre"), vec![3], 5)
            };
            batch::fight::run_fights(&spec).unwrap().iter().map(|r| (r.index, r.seed)).collect::<Vec<_>>()
        };
        assert_eq!(run(control_party(&party, 2, &book())), run(party.clone()));
    }

    fn early_spec<'a>(party: &'a Party, fixtures: &[&str]) -> GenerateSpec<'a> {
        GenerateSpec { fixtures: fixtures.iter().map(|id| fixture(id)).collect(), party_name: "standard".into(), party, levels: vec![3], base_seed: 3, fights: 100, max_rounds: batch::DEFAULT_MAX_ROUNDS, threads: 2, repick: false }
    }

    #[test]
    fn the_rule_rejects_a_cell_wholly_outside_the_band_and_never_one_inside_it() {
        let stops = |wins: fn(u32) -> u32| (CHECK_STEP..100).step_by(CHECK_STEP as usize).find(|&n| rejects(wins(n), n));
        assert_eq!(stops(|_| 0), Some(20));
        assert_eq!(stops(|n| n), Some(50));
        for n in (CHECK_STEP..100).step_by(CHECK_STEP as usize) {
            for rate in [0.4, 0.5, 0.6, 0.7, 0.8] {
                assert!(!rejects((rate * f64::from(n)).round() as u32, n), "{rate} at {n} fights");
            }
        }
    }

    #[test]
    fn a_hopeless_cell_stops_at_its_first_rejecting_check_with_the_first_fights_of_the_full_run() {
        let party = batch::standard_party().unwrap();
        let spec = early_spec(&party, &["aboleth"]);
        let controls = BTreeMap::from([(3, control_party(&Party::from([(3, party[&3].clone())]), control_spell_level(3), &book()))]);
        let block = fixture("aboleth");
        let (_, stopped) = measure(&spec, &controls, &Job::new(3, &block, Shape::Single), &book()).unwrap();
        assert_eq!((stopped.fights, stopped.wins), (30, 2));
        assert!(!in_band(stopped.win_rate));

        let (_, assumptions) = baseline::ignoring_unresolved(&block);
        let run = |fights| BatchSpec {
            party: controls[&3].clone(),
            master_seed: stopped.seed,
            assumptions: assumptions.clone(),
            ..batch_spec(block.clone(), vec![3], fights)
        };
        let whole = batch::fight::run_fights(&run(100)).unwrap();
        let full = run(100);
        let chunks = FightChunks::new(&full).unwrap();
        let pieces: Vec<_> = [0..10, 10..20, 20..30].into_iter().flat_map(|r| chunks.run(r).unwrap()).collect();
        assert_eq!(pieces.iter().map(|r| (r.index, r.seed, r.outcome)).collect::<Vec<_>>(), whole[..30].iter().map(|r| (r.index, r.seed, r.outcome)).collect::<Vec<_>>());
    }

    #[test]
    fn a_stopped_cell_reads_as_current_and_is_never_a_member() {
        let party = batch::standard_party().unwrap();
        let spec = early_spec(&party, &["aboleth", "ogre"]);
        let panel = generate(&spec, &Regen::full(), &|_, _, _| {}, None).unwrap().table;
        let level = &panel.levels[0];
        assert_eq!(level.cell("aboleth", Shape::Single).unwrap().member.fights, 30);
        assert!(!selected(&panel).contains(&"aboleth".to_string()));
        let (spells, constants) = (baseline::embedded_spells().unwrap(), Default::default());
        let rows = panel_rows(&spec.fixtures, &party, &spells, &constants, 3, 100, batch::DEFAULT_MAX_ROUNDS);
        assert!(panel.stale_levels(&rows).is_empty());
        let again = generate(&spec, &Regen::incremental(Some(&panel)), &|_, _, _| {}, None).unwrap();
        assert_eq!(again.ran, 0);
    }

    #[test]
    fn a_fixture_with_no_challenge_rating_is_left_out_of_the_panel() {
        let party = crate::testing::standard_party();
        let unrated = |id: &str| crate::testing::test_stat_block(id, id, 10, 10);
        let spec = GenerateSpec {
            fixtures: vec![unrated("zz-unrated"), unrated("aa-unrated")],
            party_name: "standard".into(),
            party: &party,
            levels: vec![1],
            base_seed: 7,
            fights: 1,
            max_rounds: batch::DEFAULT_MAX_ROUNDS,
            threads: 1,
            repick: false,
        };
        assert_eq!(plan(&spec, &Regen::full()).unwrap().fights, 0);
        let made = generate(&spec, &Regen::full(), &|_, _, _| {}, None).unwrap();
        assert_eq!((made.reused, made.ran), (0, 0));
        let excluded: Vec<(&str, &str)> = made.table.excluded.iter().map(|e| (e.id.as_str(), e.reason.as_str())).collect();
        assert_eq!(excluded, [("aa-unrated", "no challenge rating"), ("zz-unrated", "no challenge rating")]);
        assert!(made.table.levels.iter().all(|l| l.single.is_empty() && l.group.is_empty()));
    }
}
