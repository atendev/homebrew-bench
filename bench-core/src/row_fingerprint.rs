//! Row keys and row fingerprints (ADR 0033).
//!
//! A **row** is one unit of reference data: a curve cell, a panel cell, a control run or a lift
//! row. Its **row fingerprint** hashes what the row's fights read and nothing else, so an edit
//! stales exactly the rows it can move. Nothing here reads or writes a file; the tables still carry
//! whole-file stamps until tickets 013 and 014 put these on every row.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::baseline::{fixture_seed, hash_json};
use crate::batch::{BatchError, Party};
use crate::effect::{casts_in, Lighting};
use crate::spell::{SpellBook, SpellEffect};
use crate::spell_lift::{plan_rows, swap_party};
use crate::spell_panel::{self, control_spell_level, member_seed, PanelLevel, Shape, PANEL_LEVELS};
use crate::stat_block::StatBlock;
use crate::tactics::{self, PolicyConstants};

/// The number in every row fingerprint that stands for the engine's rules. Raise it by hand, in the
/// same commit, when a change can move fight outcomes. A change to the batch tactics policy raises
/// the policy version instead. A comment-only change or a refactor raises neither. The crate
/// version is never an input.
///
/// - 1: ADR 0033 replaces the crate version in the fingerprints. Rows adopted at this epoch were
///   last generated at engine 0.1.86, policy v18.
/// - 2: a dying creature rolls its death save at the start of its own turn (`DeathSaveTurns`
///   rules vintage, ADR 0035), where it was skipped before.
/// - 3: a heal or revive that fills several targets follows the policy's heal and revive rules.
/// - 4: one `damage` or `repeat_damage` list on one target is one damage event, and a
///   concentration DC stops at 30 (`DamageEvents` rules vintage).
/// - 5: a Paralyzed, Petrified, Unconscious or downed creature has Speed 0 (`HeldSpeedZero` rules
///   vintage).
pub const RULES_EPOCH: u32 = 5;

mod features;
pub use features::{Feature, RULES};

/// What one row is, independent of what it holds.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RowKey {
    /// A fixture against the standard party at one level.
    Curve { fixture: String, party_level: u8 },
    /// A fixture in one shape against the control party at one level.
    Panel { fixture: String, party_level: u8, shape: Shape },
    /// A panel member against the control party that lacks the spells of `control_spell_level`.
    Control { party_level: u8, control_spell_level: u8, member: String, shape: Shape },
    /// A spell cast at `cast_level` by the control party's caster at one level, against the panel.
    Lift { spell: String, party_level: u8, cast_level: Option<u8> },
}

impl RowKey {
    pub fn kind(&self) -> &'static str {
        match self {
            RowKey::Curve { .. } => "curve",
            RowKey::Panel { .. } => "panel",
            RowKey::Control { .. } => "control",
            RowKey::Lift { .. } => "lift",
        }
    }
}

impl fmt::Display for RowKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RowKey::Curve { fixture, party_level } => write!(f, "curve {fixture} level {party_level}"),
            RowKey::Panel { fixture, party_level, shape } => write!(f, "panel {fixture} {} level {party_level}", shape.word()),
            RowKey::Control { party_level, control_spell_level, member, shape } => {
                write!(f, "control {member} {} level {party_level} without spell level {control_spell_level}", shape.word())
            }
            RowKey::Lift { spell, party_level, cast_level: Some(cast) } => write!(f, "lift {spell} at level {cast} for party level {party_level}"),
            RowKey::Lift { spell, party_level, cast_level: None } => write!(f, "lift {spell} for party level {party_level}"),
        }
    }
}

/// How many fights a table runs and under what limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Knobs {
    pub fights: u32,
    pub max_rounds: u32,
    pub lighting: Lighting,
}

/// Every input a row fingerprint reads. The crate version is not a field, so it cannot be an input.
pub struct Recipe<'a> {
    pub fixtures: &'a [StatBlock],
    /// The standard party, every level.
    pub party: &'a Party,
    /// The effects entries: the SRD file, with any edit already applied.
    pub spells: &'a [SpellEffect],
    pub constants: &'a PolicyConstants,
    /// Panel membership by party level, as committed. Control runs and lift rows read it.
    pub panel_levels: &'a [PanelLevel],
    pub rules_epoch: u32,
    /// The epochs of the other features, as in [`RULES`].
    pub rules: &'a [(Feature, u32)],
    pub curve_base_seed: u64,
    pub panel_base_seed: u64,
    pub curve: Knobs,
    pub panel: Knobs,
    /// Control runs and lift rows share one set of knobs.
    pub lift: Knobs,
}

/// The pieces a row fingerprint is made of, so a report can say which one moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parts {
    pub kind: &'static str,
    pub rules_epoch: u32,
    /// The epochs of the features the row's inputs use, without `core` and without any at 0, so a
    /// feature that was never bumped is in no fingerprint.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub features: BTreeMap<Feature, u32>,
    pub policy: String,
    pub fixture: Option<String>,
    pub party: String,
    pub closure: String,
    pub panel: Option<String>,
    pub spell: Option<String>,
    pub knobs: String,
}

struct Side {
    blocks: Vec<StatBlock>,
    hash: String,
    casts: BTreeSet<String>,
    features: BTreeSet<Feature>,
}

struct Fixture<'a> {
    block: &'a StatBlock,
    hash: String,
    casts: BTreeSet<String>,
    features: BTreeSet<Feature>,
}

struct SpellPart<'a> {
    entry: &'a SpellEffect,
    hash: String,
    /// The spell itself and every spell reachable from it through casts, summon templates and delayed effects.
    closure: BTreeSet<String>,
    features: BTreeSet<Feature>,
}

/// The hash of a spell closure's entries and the features those entries use.
#[derive(Clone)]
struct Closure {
    hash: String,
    features: BTreeSet<Feature>,
}

pub struct Rows<'a> {
    recipe: Recipe<'a>,
    book: SpellBook<'a>,
    policy: String,
    fixtures: BTreeMap<&'a str, Fixture<'a>>,
    spells: BTreeMap<&'a str, SpellPart<'a>>,
    party: BTreeMap<u8, Side>,
    controls: Mutex<BTreeMap<(u8, u8), Arc<Side>>>,
    closures: Mutex<HashMap<Vec<String>, Closure>>,
}

fn block_casts(block: &StatBlock) -> BTreeSet<String> {
    block.casts().into_iter().map(|c| c.spell_id).collect()
}

fn spell_casts(spell: &SpellEffect) -> BTreeSet<String> {
    let delayed = spell.delayed.iter().flat_map(|d| casts_in(std::slice::from_ref(&d.effect)));
    casts_in(&spell.effects).into_iter().chain(delayed).map(|c| c.spell_id).collect()
}

fn side(blocks: Vec<StatBlock>) -> Side {
    let casts = blocks.iter().flat_map(block_casts).collect();
    let features = blocks.iter().flat_map(features::of_block).collect();
    Side { hash: hash_json(&blocks), casts, features, blocks }
}

fn not_found(what: impl fmt::Display) -> BatchError {
    BatchError::NotFound(what.to_string())
}

impl<'a> Rows<'a> {
    pub fn new(recipe: Recipe<'a>) -> Self {
        let book = SpellBook::homebrew_only(recipe.spells);
        let fixtures = recipe
            .fixtures
            .iter()
            .map(|block| (block.id.as_str(), Fixture { block, hash: hash_json(block), casts: block_casts(block), features: features::of_block(block) }))
            .collect();
        let direct: BTreeMap<&str, BTreeSet<String>> = recipe.spells.iter().map(|s| (s.id.as_str(), spell_casts(s))).collect();
        let spells = recipe
            .spells
            .iter()
            .map(|entry| (entry.id.as_str(), SpellPart { entry, hash: hash_json(entry), closure: reach(&entry.id, &direct), features: features::of_spell(entry) }))
            .collect();
        let party = recipe.party.iter().map(|(&level, blocks)| (level, side(blocks.clone()))).collect();
        let policy = tactics::fingerprint(recipe.constants);
        Self { recipe, book, policy, fixtures, spells, party, controls: Mutex::new(BTreeMap::new()), closures: Mutex::new(HashMap::new()) }
    }

    fn fixture(&self, id: &str) -> Result<&Fixture<'a>, BatchError> {
        self.fixtures.get(id).ok_or_else(|| not_found(format!("fixture `{id}`")))
    }

    fn spell(&self, id: &str) -> Result<&SpellPart<'a>, BatchError> {
        self.spells.get(id).ok_or_else(|| not_found(format!("spell `{id}`")))
    }

    fn standard(&self, level: u8) -> Result<&Side, BatchError> {
        self.party.get(&level).ok_or_else(|| not_found(format!("party level {level}")))
    }

    fn panel_level(&self, level: u8) -> Result<&'a PanelLevel, BatchError> {
        self.recipe.panel_levels.iter().find(|l| l.party_level == level).ok_or_else(|| not_found(format!("spell panel level {level}")))
    }

    /// The party at `level` without the caster's spells of `spell_level`.
    fn control(&self, level: u8, spell_level: u8) -> Result<Arc<Side>, BatchError> {
        if let Some(hit) = self.controls.lock().expect("lock").get(&(level, spell_level)) {
            return Ok(hit.clone());
        }
        let blocks = self.standard(level)?.blocks.iter().map(|m| if spell_panel::is_caster(m) { spell_panel::without_spell_level(m, spell_level, &self.book) } else { m.clone() });
        let made = Arc::new(side(blocks.collect()));
        self.controls.lock().expect("lock").insert((level, spell_level), made.clone());
        Ok(made)
    }

    /// Hash of the entry of every spell in the closure of `roots`. A spell the file lacks counts as
    /// absent, so adding it changes the hash.
    fn closure<'r>(&self, roots: impl IntoIterator<Item = &'r String>) -> Closure {
        let roots: Vec<String> = roots.into_iter().collect::<BTreeSet<_>>().into_iter().cloned().collect();
        if let Some(hit) = self.closures.lock().expect("lock").get(&roots) {
            return hit.clone();
        }
        let mut closure = BTreeSet::new();
        for id in &roots {
            match self.spells.get(id.as_str()) {
                Some(part) => closure.extend(part.closure.iter().cloned()),
                None => {
                    closure.insert(id.clone());
                }
            }
        }
        let entries: Vec<(&String, Option<&String>)> = closure.iter().map(|id| (id, self.spells.get(id.as_str()).map(|s| &s.hash))).collect();
        let features = closure.iter().filter_map(|id| self.spells.get(id.as_str())).flat_map(|s| s.features.iter().copied()).collect();
        let made = Closure { hash: hash_json(&entries), features };
        self.closures.lock().expect("lock").insert(roots, made.clone());
        made
    }

    /// The epochs a row whose inputs use `used` reads, on top of the core epoch.
    fn epochs<'u>(&self, used: impl IntoIterator<Item = &'u Feature>) -> BTreeMap<Feature, u32> {
        let used: BTreeSet<Feature> = used.into_iter().copied().collect();
        self.recipe.rules.iter().filter(|(f, epoch)| *f != Feature::Core && *epoch > 0 && used.contains(f)).copied().collect()
    }

    fn members(&self, level: &PanelLevel) -> Result<Vec<Value>, BatchError> {
        [(Shape::Single, &level.single), (Shape::Group, &level.group)]
            .into_iter()
            .flat_map(|(shape, pool)| pool.iter().map(move |m| (shape, m)))
            .map(|(shape, m)| Ok(json!({"shape": shape, "id": m.id, "fixture": self.fixture(&m.id)?.hash, "copies": m.copies, "seed": m.seed})))
            .collect()
    }

    fn knobs(knobs: &Knobs, seed: Option<u64>, copies: Option<u32>, shape: Option<Shape>, control_spell_level: Option<u8>) -> String {
        hash_json(&json!({
            "seed": seed,
            "fights": knobs.fights,
            "max_rounds": knobs.max_rounds,
            "lighting": knobs.lighting,
            "copies": copies,
            "shape": shape,
            "control_spell_level": control_spell_level,
        }))
    }

    fn base(&self, kind: &'static str) -> Parts {
        Parts { kind, rules_epoch: self.recipe.rules_epoch, features: BTreeMap::new(), policy: self.policy.clone(), fixture: None, party: String::new(), closure: String::new(), panel: None, spell: None, knobs: String::new() }
    }

    /// The pieces of the fingerprint of `key`. Fails when the key names a fixture, spell, party
    /// level or panel member the recipe does not hold.
    pub fn parts(&self, key: &RowKey) -> Result<Parts, BatchError> {
        match key {
            RowKey::Curve { fixture, party_level } => {
                let (f, party) = (self.fixture(fixture)?, self.standard(*party_level)?);
                let seed = fixture_seed(self.recipe.curve_base_seed, fixture);
                let closure = self.closure(f.casts.iter().chain(&party.casts));
                Ok(Parts {
                    features: self.epochs(f.features.iter().chain(&party.features).chain(&closure.features)),
                    fixture: Some(f.hash.clone()),
                    party: party.hash.clone(),
                    closure: closure.hash,
                    knobs: Self::knobs(&self.recipe.curve, Some(seed), Some(1), None, None),
                    ..self.base("curve")
                })
            }
            RowKey::Panel { fixture, party_level, shape } => {
                let csl = control_spell_level(*party_level);
                let (f, party) = (self.fixture(fixture)?, self.control(*party_level, csl)?);
                let seed = member_seed(self.recipe.panel_base_seed, fixture, *shape);
                let closure = self.closure(f.casts.iter().chain(&party.casts));
                Ok(Parts {
                    features: self.epochs(f.features.iter().chain(&party.features).chain(&closure.features)),
                    fixture: Some(f.hash.clone()),
                    party: party.hash.clone(),
                    closure: closure.hash,
                    knobs: hash_json(&json!({
                        "knobs": Self::knobs(&self.recipe.panel, Some(seed), Some(shape.copies()), Some(*shape), Some(csl)),
                        "early_rejection": {"z": spell_panel::REJECT_Z, "step": spell_panel::CHECK_STEP},
                    })),
                    ..self.base("panel")
                })
            }
            RowKey::Control { party_level, control_spell_level: csl, member, shape } => {
                let level = self.panel_level(*party_level)?;
                let pool = if *shape == Shape::Single { &level.single } else { &level.group };
                let m = pool.iter().find(|m| &m.id == member).ok_or_else(|| not_found(format!("the panel at level {party_level} has no {} member `{member}`", shape.word())))?;
                let (f, party) = (self.fixture(member)?, self.control(*party_level, *csl)?);
                let closure = self.closure(f.casts.iter().chain(&party.casts));
                Ok(Parts {
                    features: self.epochs(f.features.iter().chain(&party.features).chain(&closure.features)),
                    fixture: Some(f.hash.clone()),
                    party: party.hash.clone(),
                    closure: closure.hash,
                    panel: Some(hash_json(&self.members(level)?)),
                    knobs: Self::knobs(&self.recipe.lift, Some(m.seed), Some(m.copies), Some(*shape), Some(*csl)),
                    ..self.base("control")
                })
            }
            RowKey::Lift { spell, party_level, cast_level } => {
                let part = self.spell(spell)?;
                let plan = plan_rows(part.entry)
                    .into_iter()
                    .find(|p| p.party_level == *party_level && p.cast_level == *cast_level)
                    .ok_or_else(|| not_found(format!("`{spell}` has no row at party level {party_level} cast at {cast_level:?}")))?;
                let level = self.panel_level(*party_level)?;
                let control = self.control(*party_level, plan.control_spell_level)?;
                let swapped = side(swap_party(&Party::from([(*party_level, control.blocks.clone())]), part.entry, *cast_level).remove(party_level).expect("swap_party keeps every level"));
                let mut members = BTreeSet::new();
                let mut used = BTreeSet::new();
                for m in level.single.iter().chain(&level.group) {
                    let f = self.fixture(&m.id)?;
                    members.extend(f.casts.iter().cloned());
                    used.extend(&f.features);
                }
                let roots: Vec<&String> = members.iter().chain(&control.casts).chain(&swapped.casts).chain([&part.entry.id]).collect();
                let closure = self.closure(roots);
                Ok(Parts {
                    features: self.epochs(used.iter().chain(&control.features).chain(&swapped.features).chain(&closure.features)),
                    party: hash_json(&(&control.hash, &swapped.hash)),
                    closure: closure.hash,
                    panel: Some(hash_json(&self.members(level)?)),
                    spell: Some(hash_json(&json!({"entry": part.hash, "cast_level": cast_level, "upcast": cast_level.is_some_and(|l| l > part.entry.level)}))),
                    knobs: Self::knobs(&self.recipe.lift, None, None, None, Some(plan.control_spell_level)),
                    ..self.base("lift")
                })
            }
        }
    }

    pub fn fingerprint(&self, key: &RowKey) -> Result<String, BatchError> {
        Ok(hash_json(&self.parts(key)?))
    }

    /// Every row the recipe's tables hold, in key order. A fixture with no challenge rating has no
    /// curve or panel row.
    pub fn keys(&self) -> Vec<RowKey> {
        let rated: Vec<&str> = self.recipe.fixtures.iter().filter(|b| b.challenge_rating.is_some()).map(|b| b.id.as_str()).collect();
        let mut keys = BTreeSet::new();
        for fixture in &rated {
            for &party_level in self.party.keys() {
                keys.insert(RowKey::Curve { fixture: fixture.to_string(), party_level });
            }
            for &party_level in PANEL_LEVELS.iter().filter(|l| self.party.contains_key(*l)) {
                for shape in [Shape::Single, Shape::Group] {
                    keys.insert(RowKey::Panel { fixture: fixture.to_string(), party_level, shape });
                }
            }
        }
        for part in self.spells.values() {
            for plan in plan_rows(part.entry) {
                keys.insert(RowKey::Lift { spell: part.entry.id.clone(), party_level: plan.party_level, cast_level: plan.cast_level });
                let Some(level) = self.recipe.panel_levels.iter().find(|l| l.party_level == plan.party_level) else { continue };
                for (shape, pool) in [(Shape::Single, &level.single), (Shape::Group, &level.group)] {
                    for m in pool {
                        keys.insert(RowKey::Control { party_level: plan.party_level, control_spell_level: plan.control_spell_level, member: m.id.clone(), shape });
                    }
                }
            }
        }
        keys.into_iter().collect()
    }
}

/// `id` and every spell reachable from it through `direct`.
fn reach(id: &str, direct: &BTreeMap<&str, BTreeSet<String>>) -> BTreeSet<String> {
    let mut seen = BTreeSet::from([id.to_string()]);
    let mut stack = vec![id.to_string()];
    while let Some(next) = stack.pop() {
        for cast in direct.get(next.as_str()).into_iter().flatten() {
            if seen.insert(cast.clone()) {
                stack.push(cast.clone());
            }
        }
    }
    seen
}

/// How a generation option reaches the fingerprints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    /// The option's value is hashed, through the named parts of the recipe.
    Input(&'static [&'static str]),
    /// The option picks which rows exist, so it is in the key.
    Key,
    /// Changing it cannot change a row's result.
    NotAnInput(&'static str),
}

/// Every field of the generation specs, as `file::Struct.field`. A test reads the structs and fails
/// when a field is missing here, so a new option joins the fingerprint, or this list with a reason,
/// in the commit that adds it.
pub const KNOBS: &[(&str, Use)] = &[
    ("baseline::GenerateSpec.fixtures", Use::Input(&["fixture"])),
    ("baseline::GenerateSpec.party_name", Use::NotAnInput("a label; the party's blocks are hashed")),
    ("baseline::GenerateSpec.party", Use::Input(&["party"])),
    ("baseline::GenerateSpec.base_seed", Use::Input(&["curve_base_seed"])),
    ("baseline::GenerateSpec.fights", Use::Input(&["fights"])),
    ("baseline::GenerateSpec.max_rounds", Use::Input(&["max_rounds"])),
    ("baseline::GenerateSpec.threads", Use::NotAnInput("fights are seeded per fight, so the worker count cannot change a result")),
    ("spell_panel::GenerateSpec.fixtures", Use::Input(&["fixture"])),
    ("spell_panel::GenerateSpec.party_name", Use::NotAnInput("a label; the party's blocks are hashed")),
    ("spell_panel::GenerateSpec.party", Use::Input(&["party"])),
    ("spell_panel::GenerateSpec.levels", Use::Key),
    ("spell_panel::GenerateSpec.base_seed", Use::Input(&["panel_base_seed"])),
    ("spell_panel::GenerateSpec.fights", Use::Input(&["fights"])),
    ("spell_panel::GenerateSpec.max_rounds", Use::Input(&["max_rounds"])),
    ("spell_panel::GenerateSpec.threads", Use::NotAnInput("fights are seeded per fight, so the worker count cannot change a result")),
    ("spell_panel::GenerateSpec.repick", Use::NotAnInput("chooses members from the measured cells; no fight reads it")),
    ("spell_lift::generate::GenerateSpec.party_name", Use::NotAnInput("a label; the party's blocks are hashed")),
    ("spell_lift::generate::GenerateSpec.party", Use::Input(&["party"])),
    ("spell_lift::generate::GenerateSpec.panel", Use::Input(&["panel_members"])),
    ("spell_lift::generate::GenerateSpec.fights", Use::Input(&["fights"])),
    ("spell_lift::generate::GenerateSpec.max_rounds", Use::Input(&["max_rounds"])),
    ("spell_lift::generate::GenerateSpec.threads", Use::NotAnInput("fights are seeded per fight, so the worker count cannot change a result")),
    ("spell_lift::generate::GenerateSpec.only", Use::Key),
    ("spell_lift::LiftSpec.spell_id", Use::Key),
    ("spell_lift::LiftSpec.skip_levels", Use::Key),
    ("spell_lift::LiftSpec.homebrew", Use::Input(&["spells"])),
    ("spell_lift::LiftSpec.party_name", Use::NotAnInput("a label; the party's blocks are hashed")),
    ("spell_lift::LiftSpec.party", Use::Input(&["party"])),
    ("spell_lift::LiftSpec.panel", Use::Input(&["panel_members"])),
    ("spell_lift::LiftSpec.fights", Use::Input(&["fights"])),
    ("spell_lift::LiftSpec.max_rounds", Use::Input(&["max_rounds"])),
    ("spell_lift::LiftSpec.assumptions", Use::NotAnInput("reference rows run with none (ADR 0033); a run that passes some is not a reference row")),
    ("spell_lift::LiftSpec.lighting", Use::Input(&["lighting"])),
    ("spell_lift::LiftSpec.threads", Use::NotAnInput("fights are seeded per fight, so the worker count cannot change a result")),
    ("spell_lift::LiftSpec.invocation", Use::NotAnInput("only words the replay command")),
    ("spell_lift::LiftSpec.baseline", Use::NotAnInput("only places a report's rows against the table; it never changes a fight")),
    ("batch::BatchSpec.monster", Use::Input(&["fixture"])),
    ("batch::BatchSpec.monster_copies", Use::Input(&["copies"])),
    ("batch::BatchSpec.party_name", Use::NotAnInput("a label; the party's blocks are hashed")),
    ("batch::BatchSpec.party", Use::Input(&["party"])),
    ("batch::BatchSpec.levels", Use::Key),
    ("batch::BatchSpec.fights", Use::Input(&["fights"])),
    ("batch::BatchSpec.max_rounds", Use::Input(&["max_rounds"])),
    ("batch::BatchSpec.master_seed", Use::Input(&["curve_base_seed", "panel_base_seed", "panel_members"])),
    ("batch::BatchSpec.assumptions", Use::NotAnInput("reference rows run with the fixture's own unresolved abilities ignored, which follows from the fixture (ADR 0033)")),
    ("batch::BatchSpec.lighting", Use::Input(&["lighting"])),
    ("batch::BatchSpec.baseline", Use::NotAnInput("only places a report against the curve; it never changes a fight")),
    ("batch::BatchSpec.invocation", Use::NotAnInput("only words the replay command")),
    ("batch::BatchSpec.homebrew_spells", Use::Input(&["spells"])),
    ("batch::BatchSpec.pre_cast", Use::NotAnInput("derived from the tested spell and the party, both hashed")),
];

#[cfg(test)]
mod tests;
