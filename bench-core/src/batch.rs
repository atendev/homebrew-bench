//! Batch runner: one monster against a party across levels (ADR 0002, 0007, 0012).
//!
//! Every fight is a fresh encounter on its own ChaCha8 stream, seeded from the
//! master seed and a global fight index (`(level - 1) * fights + i`), so a run
//! is order-independent and `--fight <index>` replays one fight bit for bit.
//! The runner writes nothing itself; the caller saves the HTML and logs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::baseline::{self, Baseline, Comparison};
use crate::effect::{Effect, Lighting};
use crate::pre_cast::{self, PreCast};

use crate::encounter::{self, EncounterState, EndState, PcDice, RangeBand, StandingAssumption, PARTY_SIDE};
use crate::engine::{self, EngineEvent, StepRequest};
use crate::live::{Entrant, StartSpec};
use crate::reaction::ReactionDecider;
use crate::rng::derive_fight_seed;
use crate::spell::SpellEffect;
use crate::stat_block::{AbilityEntry, AbilityKind, DefaultResolution, IntakeFlag, StatBlock};
use crate::tactics::{self, PolicyConstants, Section};

/// Assumption paths for a homebrew spell's clauses start with this: `spells.<id>.agent_clauses.<n>`
/// (`n` from 0, in the entry's order) and `spells.<id>.upcast_clause`.
pub const SPELL_PATH: &str = "spells.";
pub const MONSTER_SIDE: &str = "monsters";
pub const DEFAULT_FIGHTS: u32 = 100;
pub const DEFAULT_MAX_ROUNDS: u32 = 20;

/// Party stat blocks by level.
pub type Party = BTreeMap<u8, Vec<StatBlock>>;

/// Everything one batch run needs.
#[derive(Debug, Clone)]
pub struct BatchSpec {
    pub monster: StatBlock,
    /// Copies of `monster` in every fight; the spell panel's group shape fields more than one.
    pub monster_copies: u32,
    pub party_name: String,
    pub party: Party,
    pub levels: Vec<u8>,
    pub fights: u32,
    pub max_rounds: u32,
    pub master_seed: u64,
    pub assumptions: Vec<StandingAssumption>,
    /// Every fight's encounter lighting, from `--lighting`.
    pub lighting: Lighting,
    /// The curve to compare against; `None` compares against party level only.
    pub baseline: Option<Baseline>,
    /// The arguments the batch was named by, so each sample's replay command reruns it.
    /// `None` names the monster by id and the party by `party_name`.
    pub invocation: Option<Invocation>,
    /// Homebrew spell entries from `--spell`, copied into every fight (ADR 0021).
    pub homebrew_spells: Vec<SpellEffect>,
    /// A long spell a party member casts before initiative in every fight (ADR 0024).
    pub pre_cast: Option<PreCast>,
}

/// The `bench batch` arguments that `BatchSpec` holds only in parsed form.
#[derive(Debug, Clone)]
pub struct Invocation {
    /// The monster argument as passed: a stat block path or fixture id.
    pub monster: String,
    /// The `--party` folder name as passed; `None` is the built-in standard party.
    pub party: Option<String>,
    /// The `--assumptions` file as passed.
    pub assumptions_file: Option<String>,
    /// Each `--assume path=value` as passed, in order.
    pub assume: Vec<String>,
    /// `--assume-reason`, when it differs from the default.
    pub assume_reason: Option<String>,
    /// Each `--spell` file as passed, in order.
    pub spells: Vec<String>,
}

/// Why a batch cannot run.
#[derive(Debug, Clone, PartialEq)]
pub enum BatchError {
    /// Abilities with no resolution, by id.
    Unresolved(Vec<String>),
    Invalid(String),
    NotFound(String),
    /// A disk read or write failed.
    Io(String),
}

impl std::fmt::Display for BatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unresolved(ids) => {
                let (clauses, abilities): (Vec<&String>, Vec<&String>) = ids.iter().partition(|id| id.starts_with(SPELL_PATH));
                let join = |ids: Vec<&String>| ids.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ");
                let mut parts = Vec::new();
                if !abilities.is_empty() {
                    parts.push(format!(
                        "unresolved unmodeled abilities or agent clauses: {}; add `--assume abilities.<id>=ignored` or a standing assumption for each",
                        join(abilities)
                    ));
                }
                if !clauses.is_empty() {
                    parts.push(format!(
                        "unresolved homebrew spell clauses: {}; a homebrew spell has no default, so add `--assume <path>=ignored` or a standing assumption that says how to play each",
                        join(clauses)
                    ));
                }
                f.write_str(&parts.join("; "))
            }
            Self::Invalid(s) | Self::NotFound(s) | Self::Io(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for BatchError {}

/// How one fight ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    PartyWin,
    MonsterWin,
    /// The round cap came first. Counted apart from wins and losses.
    Stalemate,
}

#[derive(Debug, Clone, Serialize)]
pub struct FightResult {
    pub level: u8,
    pub index: u64,
    pub seed: u64,
    pub outcome: Outcome,
    pub rounds: u32,
    pub monster_damage: i32,
    pub pc_deaths: u32,
    #[serde(skip)]
    pub log: Option<String>,
    /// Every engine error a plan threw in this fight, in order.
    #[serde(skip)]
    pub plan_failures: Vec<PlanFailure>,
    /// What the party's casts did in this fight, by spell id (the spell lift diagnostic).
    #[serde(skip)]
    pub party_casts: BTreeMap<String, CastTally>,
}

/// Casts of one spell by the party in one fight, and what resolved from them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CastTally {
    pub casts: u32,
    /// The casts a counter cancelled. They are part of `casts` and deliver nothing.
    pub countered: u32,
    /// Damage the casts dealt, counted from the events the casts raised in their own plan.
    pub damage: i32,
    /// Hit points the casts restored, as rolled.
    pub healing: i32,
    /// Target ids the casts took, summed: the planned cast's ids, or 1 for a cast a reaction made.
    pub ids: u32,
}

/// One plan the engine refused, blamed on the ability that raised the error: the
/// planned action, or a reaction another creature took while it resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanFailure {
    /// The blamed creature's role label when `role_keyed`, its name otherwise.
    pub combatant: String,
    /// `combatant` is a party role shared by every level, not a name.
    pub role_keyed: bool,
    pub action: String,
    pub error: String,
    /// What the refused plan would have spent: "action", "bonus action" or "legendary action".
    pub during: &'static str,
    /// The error came from `combatant`'s reaction during another creature's plan.
    pub as_reaction: bool,
    /// No plan ran in that slot after this failure.
    pub lost: bool,
}

impl FightResult {
    pub fn dpr(&self) -> f64 {
        f64::from(self.monster_damage) / f64::from(self.rounds.max(1))
    }
}

/// Median, mean and P10 to P90 spread.
#[derive(Debug, Clone, Serialize)]
pub struct Spread {
    pub median: f64,
    pub mean: f64,
    pub p10: f64,
    pub p90: f64,
}

impl Spread {
    pub(crate) fn of(values: &[f64]) -> Self {
        let mut sorted = values.to_vec();
        sorted.sort_by(f64::total_cmp);
        let rank = |p: f64| {
            if sorted.is_empty() {
                return 0.0;
            }
            let i = ((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len()) - 1;
            sorted[i]
        };
        let median = if sorted.is_empty() {
            0.0
        } else if sorted.len() % 2 == 1 {
            sorted[sorted.len() / 2]
        } else {
            (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
        };
        let mean = if sorted.is_empty() { 0.0 } else { sorted.iter().sum::<f64>() / sorted.len() as f64 };
        Self { median: round2(median), mean: round2(mean), p10: round2(rank(0.1)), p90: round2(rank(0.9)) }
    }
}

/// Difficulty band from the project calibration thresholds (ticket 015).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Band {
    Low,
    Moderate,
    High,
}

impl Band {
    pub fn of(win_rate: f64, death_rate: f64) -> Self {
        if win_rate >= 0.95 && death_rate < 0.02 {
            Band::Low
        } else if win_rate >= 0.75 && death_rate < 0.15 {
            Band::Moderate
        } else {
            Band::High
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Band::Low => "Low",
            Band::Moderate => "Moderate",
            Band::High => "High",
        }
    }
}

/// Results for one party level.
#[derive(Debug, Clone, Serialize)]
pub struct Cell {
    pub level: u8,
    pub fights: u32,
    pub wins: u32,
    pub losses: u32,
    pub stalemates: u32,
    /// Fights with at least one PC death.
    pub deaths: u32,
    pub win_rate: f64,
    pub rounds: Spread,
    pub monster_dpr: Spread,
    pub band: Band,
    pub flags: Vec<String>,
}

/// One ability's resolution as the report lists it.
#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub ability_id: String,
    pub name: String,
    /// `agent_clause`, `skipped`, `neutral`, `base_form`, `ignored`, `assumed`, `inert` or `lighting`.
    pub kind: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HomebrewSpellRow {
    pub id: String,
    pub name: String,
    pub level: u8,
    pub fingerprint: String,
    /// What intake flagged on the entry, listed as written. A flag never grades the spell.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intake_flags: Vec<IntakeFlag>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Sample {
    pub selection: String,
    pub level: u8,
    pub index: u64,
    pub seed: u64,
    pub file: String,
    pub replay: String,
}

/// The JSON summary printed on stdout.
#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub monster: String,
    pub monster_name: String,
    pub claimed_cr: Option<f64>,
    pub party: String,
    pub engine_version: String,
    pub policy: PolicyInfo,
    pub master_seed: u64,
    pub fights_per_level: u32,
    pub max_rounds: u32,
    pub lighting: Lighting,
    pub levels: Vec<Cell>,
    pub effective_cr: String,
    pub representative_level: Option<u8>,
    pub standing_assumptions: Vec<StandingAssumption>,
    pub findings: Vec<Finding>,
    /// The homebrew spell entries this run cast from, fingerprinted so versions of a file can be told apart.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub homebrew_spells: Vec<HomebrewSpellRow>,
    pub warnings: Vec<String>,
    pub samples: Vec<Sample>,
    pub comparison: Option<Comparison>,
    pub srd: SrdFacts,
}

/// SRD 5.2.1 reference numbers for the claimed CR, kept apart from the project-derived reading.
#[derive(Debug, Clone, Serialize)]
pub struct SrdFacts {
    pub xp: Option<u64>,
    pub proficiency_bonus: Option<u32>,
    pub level: Option<u8>,
    /// Four-character XP budget at `level`: Low, Moderate, High.
    pub budget: Option<[u64; 3]>,
    /// Which budget the claimed CR's XP fits under, as a plain statement.
    pub within: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PolicyInfo {
    pub id: String,
    pub version: u32,
    pub fingerprint: String,
    pub constants: PolicyConstants,
}

/// A finished batch: summary, report page and the sampled logs by file name.
#[derive(Debug, Clone)]
pub struct BatchReport {
    pub summary: Summary,
    pub html: String,
    pub logs: Vec<(String, String)>,
}

/// Split standing assumptions into policy constants and ability resolutions.
pub fn resolve_assumptions(assumptions: &[StandingAssumption]) -> Result<(PolicyConstants, BTreeMap<String, String>), BatchError> {
    let mut constants = PolicyConstants::default();
    let mut abilities = BTreeMap::new();
    for a in assumptions {
        if constants.apply(&a.path, &a.value).map_err(BatchError::Invalid)? {
            continue;
        }
        let value = a.value.as_str().map_or_else(|| a.value.to_string(), str::to_string);
        if let Some(rest) = a.path.strip_prefix(SPELL_PATH) {
            if spell_clause_path(rest).is_none() {
                return Err(BatchError::Invalid(format!(
                    "`{}` is not a spell clause path; use `spells.<id>.agent_clauses.<n>` or `spells.<id>.upcast_clause`",
                    a.path
                )));
            }
            if value.trim().is_empty() {
                return Err(BatchError::Invalid(format!("`{}` has an empty value; say how to play the clause, or use `ignored`", a.path)));
            }
            abilities.insert(a.path.clone(), value);
            continue;
        }
        match a.path.strip_prefix("abilities.") {
            Some(id) if !id.is_empty() => {
                if id.starts_with(SPELL_PATH) {
                    return Err(BatchError::Invalid(format!("`{}` names no ability; spell clauses take the path `{id}` without the `abilities.` prefix", a.path)));
                }
                abilities.insert(id.to_string(), value);
            }
            _ => {
                return Err(BatchError::Invalid(format!(
                    "`{}` is not a batch assumption path; use `policy.<constant>`, `abilities.<id>`, `spells.<id>.agent_clauses.<n>` or `spells.<id>.upcast_clause`",
                    a.path
                )))
            }
        }
    }
    Ok((constants, abilities))
}

/// Whether `rest` (a path after `spells.`) is `<id>.agent_clauses.<n>` or `<id>.upcast_clause`.
fn spell_clause_path(rest: &str) -> Option<()> {
    let (head, last) = rest.rsplit_once('.')?;
    let id = if last == "upcast_clause" {
        head
    } else {
        last.parse::<usize>().ok()?;
        head.strip_suffix(".agent_clauses")?
    };
    (!id.is_empty()).then_some(())
}

/// One finding per resolved homebrew clause. Every clause must already have a resolution.
pub(crate) fn spell_clause_findings(spells: &[SpellEffect], resolutions: &BTreeMap<String, String>) -> Vec<Finding> {
    spell_clauses(spells)
        .into_iter()
        .map(|(path, clause)| {
            let value = &resolutions[&path];
            let name = spells.iter().find(|s| path.starts_with(&format!("{SPELL_PATH}{}.", s.id))).map_or(String::new(), |s| s.name.clone());
            let kind = if value == "ignored" { "ignored" } else { "assumed" };
            Finding { ability_id: path, name, kind: kind.into(), note: format!("Clause \"{clause}\" resolved by standing assumption: {value}.") }
        })
        .collect()
}

pub(crate) fn homebrew_spell_rows(spells: &[SpellEffect]) -> Vec<HomebrewSpellRow> {
    spells.iter().map(|s| HomebrewSpellRow { id: s.id.clone(), name: s.name.clone(), level: s.level, fingerprint: s.fingerprint(), intake_flags: s.intake_flags.clone() }).collect()
}

/// Every clause of the loaded homebrew entries, as its assumption path and the clause text.
pub(crate) fn spell_clauses(spells: &[SpellEffect]) -> Vec<(String, &str)> {
    let mut out = Vec::new();
    for spell in spells {
        for (n, clause) in spell.agent_clauses.iter().enumerate() {
            out.push((format!("{SPELL_PATH}{}.agent_clauses.{n}", spell.id), clause.as_str()));
        }
        if let Some(clause) = &spell.upcast_clause {
            out.push((format!("{SPELL_PATH}{}.upcast_clause", spell.id), clause.as_str()));
        }
    }
    out
}

/// Paths of homebrew clauses with no standing assumption. A homebrew entry never has a default (ADR 0021).
pub fn unresolved_spell_clauses(spells: &[SpellEffect], resolutions: &BTreeMap<String, String>) -> Vec<String> {
    spell_clauses(spells).into_iter().map(|(path, _)| path).filter(|path| !resolutions.contains_key(path)).collect()
}

fn all_abilities(block: &StatBlock) -> impl Iterator<Item = &AbilityEntry> {
    block
        .traits
        .iter()
        .chain(&block.actions)
        .chain(&block.bonus_actions)
        .chain(&block.reactions)
        .chain(&block.legendary_actions)
}

/// Whether an assumption has anything to resolve on this ability: the engine cannot play it
/// (`unmodeled`) or it carries agent clauses.
fn has_something_to_resolve(ability: &AbilityEntry) -> bool {
    ability.kind == AbilityKind::Unmodeled || !ability.agent_clauses.is_empty()
}

/// Refuses an `abilities.<id>` assumption that names no ability of the monster or one with
/// nothing to resolve. Spell clause paths are checked apart.
pub fn check_ability_assumptions(monster: &StatBlock, resolutions: &BTreeMap<String, String>) -> Result<(), BatchError> {
    for id in resolutions.keys().filter(|k| !k.starts_with(SPELL_PATH)) {
        let Some(ability) = all_abilities(monster).find(|a| &a.id == id) else {
            return Err(BatchError::Invalid(format!("`abilities.{id}` names no ability of {}", monster.name)));
        };
        if !has_something_to_resolve(ability) {
            let kind = match ability.kind {
                AbilityKind::Modeled => "modeled",
                AbilityKind::PartlyModeled => "partly_modeled",
                AbilityKind::Inert => "inert",
                AbilityKind::Unmodeled => "unmodeled",
            };
            return Err(BatchError::Invalid(format!(
                "`abilities.{id}` names {}'s {}, a `{kind}` ability with no agent clauses; an assumption only resolves what the engine can't play. To fight without it, edit a copy of the stat block.",
                monster.name, ability.name
            )));
        }
    }
    Ok(())
}

/// Ids of abilities batch refuses: unmodeled or carrying agent clauses, with
/// no imported default resolution and no standing assumption.
pub fn unresolved(monster: &StatBlock, resolutions: &BTreeMap<String, String>) -> Vec<String> {
    all_abilities(monster)
        .filter(|a| has_something_to_resolve(a))
        .filter(|a| a.default_resolution.is_none() && !resolutions.contains_key(&a.id))
        .map(|a| a.id.clone())
        .collect()
}

fn findings(monster: &StatBlock, resolutions: &BTreeMap<String, String>, lighting: Lighting) -> Vec<Finding> {
    let mut out = Vec::new();
    for a in all_abilities(monster) {
        let (kind, note) = if let Some(value) = resolutions.get(&a.id) {
            let kind = if value == "ignored" { "ignored" } else { "assumed" };
            let note = if kind == "ignored" && !a.effects.is_empty() && !a.agent_clauses.is_empty() {
                format!("Modeled effects run; agent judgment left out: {}", a.agent_clauses.join(" "))
            } else {
                format!("Resolved by standing assumption: {value}.")
            };
            (kind, note)
        } else if let Some(line) = lighting_line(a, lighting) {
            let kind = if a.default_resolution == Some(DefaultResolution::Skipped) { "skipped" } else { "lighting" };
            match a.agent_clauses.is_empty() {
                true => (kind, line),
                false => (kind, format!("{line} Agent judgment left out: {}", a.agent_clauses.join(" "))),
            }
        } else if let Some(resolution) = a.default_resolution {
            match resolution {
                DefaultResolution::Skipped => ("skipped", "Not modeled in phase 1; results may understate or overstate the monster.".into()),
                DefaultResolution::Neutral => ("neutral", "SRD default: no combat effect.".into()),
                DefaultResolution::BaseForm => ("base_form", "SRD default: the monster stays in its stat-block form.".into()),
            }
        } else if a.kind == AbilityKind::Inert {
            ("inert", "No combat effect in this encounter.".into())
        } else if !a.agent_clauses.is_empty() {
            ("agent_clause", format!("Modeled effects run; agent judgment left out: {}", a.agent_clauses.join(" ")))
        } else {
            continue;
        };
        out.push(Finding { ability_id: a.id.clone(), name: a.name.clone(), kind: kind.into(), note });
    }
    out
}

fn lighting_line(ability: &AbilityEntry, lighting: Lighting) -> Option<String> {
    let required = ability.effects.iter().find_map(|e| match e {
        Effect::RollModifier(m) => Some(m.lighting),
        _ => None,
    })?;
    let on = if lighting.meets(required) { "on" } else { "off" };
    Some(format!("Applies in {}; {on} in this run.", light_words(required)))
}

fn light_words(lighting: Lighting) -> &'static str {
    match lighting {
        Lighting::Unspecified => "unspecified light",
        Lighting::DimLight => "Dim Light",
        Lighting::BrightLight => "Bright Light",
        Lighting::Sunlight => "sunlight",
        Lighting::Darkness => "Darkness",
    }
}

fn lighting_row(lighting: Lighting) -> &'static str {
    match lighting {
        Lighting::Unspecified => "unspecified, lighting traits off",
        Lighting::DimLight => "dim light",
        Lighting::BrightLight => "bright light",
        Lighting::Sunlight => "sunlight (also Bright Light)",
        Lighting::Darkness => "darkness (nonmagical), a creature without Darkvision, Blindsight or Truesight sees no one; spell targeting not gated by sight",
    }
}

/// Whether darkness would change a run's result: the combatants that fought don't all have or all
/// lack Darkvision, Blindsight or Truesight, or one of them has a roll modifier keyed to `darkness`
/// or `dim_light`.
fn sight_is_uneven(spec: &BatchSpec) -> bool {
    let fighters: Vec<&StatBlock> = std::iter::once(&spec.monster).chain(spec.levels.iter().filter_map(|l| spec.party.get(l)).flatten()).collect();
    let sees_in_dark = |b: &StatBlock| b.senses.darkvision.is_some() || b.senses.blindsight.is_some() || b.senses.truesight.is_some();
    let keyed = |b: &&StatBlock| {
        all_abilities(b).any(|a| a.effects.iter().any(|e| matches!(e, Effect::RollModifier(m) if matches!(m.lighting, Lighting::Darkness | Lighting::DimLight))))
    };
    fighters.iter().any(|b| sees_in_dark(b) != sees_in_dark(fighters[0])) || fighters.iter().any(keyed)
}

/// Run the whole batch on one thread.
pub fn run(spec: &BatchSpec) -> Result<BatchReport, BatchError> {
    run_with_threads(spec, 1)
}

/// Run the whole batch with its fights spread over `threads` workers. Fight seeds are per fight, so
/// the report and logs are the same at any thread count.
pub fn run_with_threads(spec: &BatchSpec, threads: usize) -> Result<BatchReport, BatchError> {
    let (constants, resolutions) = prepare(spec)?;
    let templates = templates(spec, &spec.levels)?;
    let results = play(spec, &templates, &constants, threads)?;
    let cells: Vec<Cell> = spec
        .levels
        .iter()
        .map(|&level| cell(level, &results.iter().filter(|r| r.level == level).collect::<Vec<_>>()))
        .collect();
    let representative_level = representative_level(spec);
    let mut samples = Vec::new();
    let mut logs = Vec::new();
    for (selection, index) in pick_samples(&results, representative_level) {
        let level = level_of(index, spec.fights);
        let replayed = fight(spec, &templates, &constants, level, index, true)?;
        let file = log_file_name(&spec.monster.id, level, index);
        samples.push(Sample {
            selection: selection.into(),
            level,
            index,
            seed: replayed.seed,
            file: format!("logs/{file}"),
            replay: replay_command(spec, index),
        });
        logs.push((file, replayed.log.unwrap_or_default()));
    }
    let mut findings = findings(&spec.monster, &resolutions, spec.lighting);
    findings.extend(spell_clause_findings(&spec.homebrew_spells, &resolutions));
    let mut warnings: Vec<String> = findings
        .iter()
        .filter(|f| f.kind == "skipped")
        .map(|f| format!("Skipped mechanic: {} ({}) is not modeled; results may change.", f.name, f.ability_id))
        .collect();
    let book = crate::spell::SpellBook::new(&spec.homebrew_spells).ok();
    for spell in book.iter().flat_map(|b| engine::missing_spells(&spec.monster, b)) {
        warnings.push(format!("Spell `{spell}` is not in the spell effects file; a cast of it does nothing, so results may understate this monster."));
    }
    for (spell, level, clause) in book.iter().flat_map(|b| engine::unapplied_upcasts(&spec.monster, b)) {
        let clause = clause.trim_end_matches('.');
        warnings.push(format!("Spell `{spell}` at level {level}: {clause} is not applied; results may understate this monster."));
    }
    let effective = effective_cr(&cells);
    let fingerprints = baseline::fingerprints_for(&spec.party, &constants);
    let comparison = spec.baseline.as_ref().map(|b| {
        let mut c = baseline::compare(
            b,
            &baseline::RunReading {
                claimed_cr: spec.monster.challenge_rating,
                cells: &cells,
                representative_level,
                effective_cr: &effective,
                fingerprints: &fingerprints,
            },
        );
        if spec.lighting != Lighting::Unspecified {
            c.basis.push_str(" The baseline curve's fixtures fought with lighting unspecified.");
        }
        c
    });
    match &comparison {
        None => warnings.push("No baseline curve was supplied; the claimed-CR comparison uses party level only.".into()),
        Some(c) if !c.stale.is_empty() => {
            warnings.push(format!("Stale baseline: {}. The comparison below may not hold for this run.", c.stale.join("; ")))
        }
        Some(_) => {}
    }
    warnings.extend(plan_failure_warnings(&results));
    if spec.lighting != Lighting::Darkness && sight_is_uneven(spec) {
        let dark = BatchSpec { lighting: Lighting::Darkness, ..spec.clone() };
        let index = samples.first().map_or(0, |s| s.index);
        warnings.push(format!(
            "Sight is uneven (not every combatant has Darkvision, Blindsight or Truesight, or a trait is keyed to darkness or Dim Light), so darkness would change this result. Replay a sample with `{}`; drop `--fight` to rerun the batch.",
            replay_command(&dark, index)
        ));
    }
    if spec.fights < DEFAULT_FIGHTS {
        warnings.push(format!("Thin data: {} fights per level, below the 100-fight reference cell.", spec.fights));
    }
    let summary = Summary {
        monster: spec.monster.id.clone(),
        monster_name: spec.monster.name.clone(),
        claimed_cr: spec.monster.challenge_rating,
        party: spec.party_name.clone(),
        engine_version: crate::ENGINE_VERSION.into(),
        policy: PolicyInfo {
            id: tactics::POLICY_ID.into(),
            version: tactics::POLICY_VERSION,
            fingerprint: tactics::fingerprint(&constants),
            constants,
        },
        master_seed: spec.master_seed,
        fights_per_level: spec.fights,
        max_rounds: spec.max_rounds,
        lighting: spec.lighting,
        effective_cr: effective,
        levels: cells,
        representative_level,
        standing_assumptions: spec.assumptions.clone(),
        findings,
        homebrew_spells: homebrew_spell_rows(&spec.homebrew_spells),
        warnings,
        samples,
        comparison,
        srd: srd_facts(spec.monster.challenge_rating, representative_level),
    };
    let html = render_html(&summary);
    Ok(BatchReport { summary, html, logs })
}

/// One warning per distinct (combatant, action, error) a plan threw across the batch,
/// most frequent first, so a fault that costs turns shows outside sampled logs.
fn plan_failure_warnings(results: &[FightResult]) -> Vec<String> {
    type Row<'a> = (&'a str, bool, &'a str, &'a str, &'static str, bool);
    let mut tally: BTreeMap<Row, (u32, u32, BTreeSet<u8>)> = BTreeMap::new();
    for (level, f) in results.iter().flat_map(|r| r.plan_failures.iter().map(|f| (r.level, f))) {
        let entry = tally.entry((&f.combatant, f.role_keyed, &f.action, &f.error, f.during, f.as_reaction)).or_default();
        entry.0 += 1;
        entry.1 += u32::from(f.lost);
        entry.2.insert(level);
    }
    let times = |n: u32| if n == 1 { "once".to_string() } else { format!("{n} times") };
    let mut rows: Vec<_> = tally.into_iter().collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.1 .0));
    rows.into_iter()
        .map(|((combatant, role_keyed, action, error, during, as_reaction), (failed, lost, levels))| {
            let ran = failed - lost;
            let cost = if ran == 0 {
                format!("the {during} was lost each time")
            } else if lost == 0 {
                "a recomputed plan ran instead each time".to_string()
            } else if ran == 1 {
                format!("the {during} was lost {} and a recomputed plan ran the other time", times(lost))
            } else {
                format!("the {during} was lost {} and a recomputed plan ran the other {ran} times", times(lost))
            };
            let context = if as_reaction { format!(" as a reaction during another creature's {during}") } else { String::new() };
            let who = if role_keyed { format!("{combatant} ({})", level_list(&levels)) } else { combatant.to_string() };
            format!("{who}: {action} failed {}{context} ({error}); {cost}", times(failed))
        })
        .collect()
}

/// Levels as compact ascending ranges: `level 5`, `levels 3-5`, `levels 1-4, 7, 9-10`.
fn level_list(levels: &BTreeSet<u8>) -> String {
    let mut runs: Vec<(u8, u8)> = Vec::new();
    for &l in levels {
        match runs.last_mut() {
            Some((_, end)) if *end + 1 == l => *end = l,
            _ => runs.push((l, l)),
        }
    }
    let parts: Vec<String> = runs.iter().map(|&(a, b)| if a == b { a.to_string() } else { format!("{a}-{b}") }).collect();
    format!("level{} {}", if levels.len() == 1 { "" } else { "s" }, parts.join(", "))
}

/// Play every fight without building a report or logs.
pub fn run_fights(spec: &BatchSpec) -> Result<Vec<FightResult>, BatchError> {
    let (constants, _) = prepare(spec)?;
    play(spec, &templates(spec, &spec.levels)?, &constants, 1)
}

/// One party level's fights, played a range at a time. Each fight keeps the index it has in a run of
/// `spec.fights`, so ranges of one run give the results of the whole run.
pub struct FightChunks<'a> {
    spec: &'a BatchSpec,
    level: u8,
    templates: Templates,
    constants: PolicyConstants,
}

impl<'a> FightChunks<'a> {
    pub fn new(spec: &'a BatchSpec) -> Result<Self, BatchError> {
        let (constants, _) = prepare(spec)?;
        let level = *spec.levels.first().ok_or_else(|| BatchError::Invalid("a chunked run needs a party level".into()))?;
        Ok(Self { spec, level, templates: templates(spec, &[level])?, constants })
    }

    pub fn run(&self, fights: std::ops::Range<u32>) -> Result<Vec<FightResult>, BatchError> {
        fights.map(|i| fight(self.spec, &self.templates, &self.constants, self.level, fight_index(self.level, i, self.spec.fights), false)).collect()
    }
}

fn play(spec: &BatchSpec, templates: &Templates, constants: &PolicyConstants, threads: usize) -> Result<Vec<FightResult>, BatchError> {
    let jobs: Vec<(u8, u64)> = spec
        .levels
        .iter()
        .flat_map(|&level| (0..spec.fights).map(move |i| (level, fight_index(level, i, spec.fights))))
        .collect();
    baseline::run_parallel(&jobs, threads, |_| "", |&(level, index)| fight(spec, templates, constants, level, index, false), &|_, _, _| {})
}

/// Replay one fight by its global index, with its full log.
pub fn replay_fight(spec: &BatchSpec, index: u64) -> Result<FightResult, BatchError> {
    let (constants, _) = prepare(spec)?;
    let level = level_of(index, spec.fights);
    if !spec.party.contains_key(&level) || index >= 20 * u64::from(spec.fights) {
        return Err(BatchError::NotFound(format!("fight {index} is outside levels 1-20 at {} fights per level", spec.fights)));
    }
    fight(spec, &templates(spec, &[level])?, &constants, level, index, true)
}

fn prepare(spec: &BatchSpec) -> Result<(PolicyConstants, BTreeMap<String, String>), BatchError> {
    if spec.fights == 0 || spec.max_rounds == 0 || spec.monster_copies == 0 {
        return Err(BatchError::Invalid("fights, max rounds and monster copies must be at least 1".into()));
    }
    let (constants, resolutions) = resolve_assumptions(&spec.assumptions)?;
    if let Some(path) = resolutions.keys().find(|k| k.starts_with(SPELL_PATH) && !spell_clauses(&spec.homebrew_spells).iter().any(|(p, _)| p == *k)) {
        return Err(BatchError::Invalid(format!("`{path}` names no clause of a loaded homebrew spell; pass the spell's file with `--spell`")));
    }
    check_ability_assumptions(&spec.monster, &resolutions)?;
    let mut refused = unresolved(&spec.monster, &resolutions);
    refused.extend(unresolved_spell_clauses(&spec.homebrew_spells, &resolutions));
    if !refused.is_empty() {
        return Err(BatchError::Unresolved(refused));
    }
    let missing: Vec<String> = spec.levels.iter().filter(|l| !spec.party.contains_key(l)).map(u8::to_string).collect();
    if !missing.is_empty() {
        return Err(BatchError::NotFound(format!("party `{}` has no stat blocks for level {}", spec.party_name, missing.join(", "))));
    }
    Ok((constants, resolutions))
}

pub fn fight_index(level: u8, i: u32, fights: u32) -> u64 {
    u64::from(level - 1) * u64::from(fights) + u64::from(i)
}

pub fn level_of(index: u64, fights: u32) -> u8 {
    (index / u64::from(fights.max(1)) + 1).min(255) as u8
}

pub fn log_file_name(monster: &str, level: u8, index: u64) -> String {
    format!("{monster}-level-{level}-fight-{index}.txt")
}

/// The POSIX shell command that replays fight `index` of this batch with its full log.
pub fn replay_command(spec: &BatchSpec, index: u64) -> String {
    let inv = spec.invocation.as_ref();
    let monster = inv.map_or(&spec.monster.id, |i| &i.monster);
    let party = match inv {
        Some(i) => i.party.as_ref(),
        None => Some(&spec.party_name).filter(|p| p.as_str() != "standard"),
    };
    let mut cmd = format!("bench batch {} --seed {} --fight {index}", shell_quote(monster), spec.master_seed);
    if spec.fights != DEFAULT_FIGHTS {
        cmd.push_str(&format!(" --fights {}", spec.fights));
    }
    if spec.max_rounds != DEFAULT_MAX_ROUNDS {
        cmd.push_str(&format!(" --max-rounds {}", spec.max_rounds));
    }
    if let Some(party) = party {
        cmd.push_str(&format!(" --party {}", shell_quote(party)));
    }
    if (1..=20).any(|l| !spec.party.contains_key(&l)) {
        cmd.push_str(&format!(" --levels {}", level_of(index, spec.fights)));
    }
    if spec.lighting != Lighting::Unspecified {
        cmd.push_str(&format!(" --lighting {}", spec.lighting.as_str()));
    }
    if let Some(inv) = inv {
        cmd.push_str(&invocation_tail(inv));
    }
    cmd
}

/// The `--spell`, `--assumptions`, `--assume` and `--assume-reason` arguments of a batch invocation.
pub(crate) fn invocation_tail(inv: &Invocation) -> String {
    let mut cmd = String::new();
    for file in &inv.spells {
        cmd.push_str(&format!(" --spell {}", shell_quote(file)));
    }
    if let Some(file) = &inv.assumptions_file {
        cmd.push_str(&format!(" --assumptions {}", shell_quote(file)));
    }
    for a in &inv.assume {
        cmd.push_str(&format!(" --assume {}", shell_quote(a)));
    }
    if let Some(reason) = &inv.assume_reason {
        cmd.push_str(&format!(" --assume-reason {}", shell_quote(reason)));
    }
    cmd
}

fn shell_quote(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./=:,+@%".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The fight's encounter at a party level; the id and seed are filled in per fight.
fn start_spec(spec: &BatchSpec, level: u8) -> StartSpec {
    let mut entrants: Vec<Entrant> = (0..spec.monster_copies)
        .map(|_| Entrant { stat_block: spec.monster.clone(), side: MONSTER_SIDE.into(), band: RangeBand::Near })
        .collect();
    for pc in &spec.party[&level] {
        entrants.push(Entrant { stat_block: pc.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near });
    }
    StartSpec {
        id: String::new(),
        origin_directory: String::new(),
        entrants,
        seed: 0,
        surprised: vec![],
        individual_initiative: true,
        pc_dice: PcDice::Engine,
        lighting: spec.lighting,
        reaction_windows: true,
        spell_cast_windows: true,
        teleport_near: true,
        long_durations: true,
        round_durations: true,
        flat_save_bonuses: true,
        repeat_saves: true,
        end_of_turn_repeat_saves: true,
        delayed_effects: true,
        homebrew_spells: spec.homebrew_spells.clone(),
        pre_casts: vec![],
    }
}

type Templates = BTreeMap<u8, encounter::Template>;

/// One encounter per party level, built once for every fight of that level.
fn templates(spec: &BatchSpec, levels: &[u8]) -> Result<Templates, BatchError> {
    levels
        .iter()
        .map(|&level| {
            let template = encounter::prepare(&start_spec(spec, level))
            .map_err(|e| BatchError::Invalid(e.to_string()))?;
            Ok((level, template))
        })
        .collect()
}

fn fight(spec: &BatchSpec, templates: &Templates, constants: &PolicyConstants, level: u8, index: u64, with_log: bool) -> Result<FightResult, BatchError> {
    let seed = derive_fight_seed(spec.master_seed, index);
    let id = format!("{}-level-{level}-fight-{index}", spec.monster.id);
    let mut state = templates[&level].start(id, seed).map_err(|e| BatchError::Invalid(e.to_string()))?;
    state.reactions.decider = ReactionDecider::Policy(constants.clone());
    state.player_dice.retarget_downed = true;
    let mut log = Log::new(with_log);
    log.header(spec, constants, level, index, seed);
    let mut monster_damage = 0;
    if let Some(p) = &spec.pre_cast {
        let invalid = |e: engine::EngineError| BatchError::Invalid(e.to_string());
        let caster = state
            .combatants
            .iter()
            .find(|c| c.side_id == PARTY_SIDE && c.stat_block_id == p.caster_block)
            .map(|c| c.id.clone())
            .ok_or_else(|| BatchError::Invalid(format!("the pre-cast of {} has no caster `{}` in the party", p.spell_id, p.caster_block)))?;
        log.line_with(|| format!("PRE-CAST {caster}: {}", p.spell_id));
        let events = pre_cast::cast(&mut state, &caster, &p.spell_id, p.slot_level, constants).map_err(invalid)?;
        log.events(&state, &events, &mut monster_damage);
        // Everyone is at full health, so a heal's rolled total restored nothing.
        if let Some(tally) = log.casts.get_mut(&p.spell_id) {
            tally.healing = 0;
        }
    }
    log.line_with(|| format!("INITIATIVE {}", state.initiative_order.join(", ")));
    if spec.pre_cast.is_some() {
        let events = engine::open_first_turn(&mut state).map_err(|e| BatchError::Invalid(e.to_string()))?;
        log.events(&state, &events, &mut monster_damage);
    }
    let mut printed_round = 0;
    let outcome = loop {
        if let Some(outcome) = decided(&state) {
            break outcome;
        }
        if state.round > spec.max_rounds {
            break Outcome::Stalemate;
        }
        if state.round != printed_round {
            printed_round = state.round;
            log.line_with(|| format!("ROUND {}", state.round));
        }
        let actor = state.active_turn.clone().ok_or_else(|| BatchError::Invalid("fight has no active turn".into()))?;
        take_turn(&mut state, &actor, constants, &mut log, &mut monster_damage);
        end_turn(&mut state, constants, &mut log, &mut monster_damage)?;
    };
    let rounds = state.round.min(spec.max_rounds).max(1);
    let pc_deaths = state
        .combatants
        .iter()
        .filter(|c| c.side_id == PARTY_SIDE)
        .filter(|c| c.end_state == EndState::Dead || (outcome == Outcome::MonsterWin && c.end_state == EndState::Unconscious))
        .count() as u32;
    log.result(outcome, rounds, monster_damage, pc_deaths, spec);
    let plan_failures = std::mem::take(&mut log.failures);
    let party_casts = std::mem::take(&mut log.casts);
    Ok(FightResult { level, index, seed, outcome, rounds, monster_damage, pc_deaths, log: log.finish(), plan_failures, party_casts })
}

fn decided(state: &EncounterState) -> Option<Outcome> {
    let standing = |side_is_party: bool| {
        state
            .combatants
            .iter()
            .filter(|c| (c.side_id == PARTY_SIDE) == side_is_party)
            .any(|c| c.end_state == EndState::Active && c.summon.is_none())
    };
    match (standing(true), standing(false)) {
        (true, false) => Some(Outcome::PartyWin),
        (false, _) => Some(Outcome::MonsterWin),
        _ => None,
    }
}

/// Start of the caster's turn, before its action: each movable zone it holds re-runs the cast's area pick (ADR 0025).
fn move_zones(state: &mut EncounterState, actor: &str, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) {
    for zone_id in engine::movable_zones(state, actor) {
        let Some(picked) = tactics::zone_repick(state, &zone_id, constants) else { continue };
        if let Ok(events) = engine::repick_zone(state, &zone_id, &picked) {
            log.events(state, &events, damage);
        }
    }
}

/// A summon that waits on its summoner's command and has not had it (ADR 0026): its only legal action is Dodge.
fn uncommanded_summon(state: &EncounterState, actor: &str) -> bool {
    state.combatants.iter().find(|c| c.id == actor).and_then(|c| c.summon.as_ref()).is_some_and(|l| l.command == crate::summon::SummonCommand::BonusAction && !l.commanded)
}

fn take_turn(state: &mut EncounterState, actor: &str, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) {
    move_zones(state, actor, constants, log, damage);
    let order = if tactics::bonus_marks_first(state, actor, constants) { [Section::Bonus, Section::Action, Section::Extra] } else { [Section::Action, Section::Bonus, Section::Extra] };
    for section in order {
        if decided(state).is_some() {
            return;
        }
        let during = match section {
            Section::Action => "action",
            Section::Bonus => "bonus action",
            _ => "extra action",
        };
        let first_failure = log.failures.len();
        let mut ran = false;
        let mut attempts = 0;
        loop {
            attempts += 1;
            let plan = tactics::choose(state, actor, section, constants);
            if section == Section::Action && attempts == 1 {
                if let Some(escape) = tactics::choose_escape(state, actor, plan.as_ref(), constants) {
                    log.line_with(|| format!("  {}", escape.log_line()));
                    match engine::step_events(state, StepRequest::Escape { actor_id: actor.into(), condition: Some(escape.condition) }) {
                        Ok(events) => {
                            log.events(state, &events, damage);
                            ran = true;
                        }
                        Err(e) => log.line_with(|| format!("  escape failed ({e}); no action taken")),
                    }
                    break;
                }
            }
            match plan {
                Some(plan) => {
                    log.line_with(|| format!("  {}", plan.log_line()));
                    match execute(state, &plan) {
                        Ok(events) => {
                            log.plan_ids = Some((plan.actor_id.clone(), plan.targets.len().max(1) as u32));
                            log.events(state, &events, damage);
                            log.plan_ids = None;
                            ran = true;
                            break;
                        }
                        Err((spent, e)) if attempts < 2 => {
                            log.events(state, &spent, damage);
                            log.plan_failed(state, &plan, &e, during);
                            log.line_with(|| format!("  plan failed ({e}); recomputing from the updated state"));
                        }
                        Err((spent, e)) => {
                            log.events(state, &spent, damage);
                            log.plan_failed(state, &plan, &e, during);
                            log.line_with(|| format!("  plan failed again ({e}); no action taken"));
                            break;
                        }
                    }
                }
                None if section == Section::Action && uncommanded_summon(state, actor) => {
                    log.line("  Dodges: not commanded this round (a summon bound to the bonus action command)".to_string());
                    let request = StepRequest::Action { actor_id: actor.into(), action_id: "dodge".into(), target_ids: vec![], slot_level: None, extra: false };
                    match engine::step_events(state, request) {
                        Ok(events) => log.events(state, &events, damage),
                        Err(e) => log.line_with(|| format!("  dodge failed ({e}); no action taken")),
                    }
                    break;
                }
                None if section == Section::Action => {
                    let fallback = tactics::fallback(state, actor, constants);
                    log.line_with(|| format!("  {}", fallback.log_line()));
                    for m in &fallback.movement {
                        let request = StepRequest::Move { actor_id: actor.into(), target_id: Some(m.target_id.clone()), band: m.band, feet: m.feet, opportunity: vec![], declined: vec![] };
                        if let Ok(events) = engine::step_events(state, request) {
                            log.events(state, &events, damage);
                        }
                    }
                    break;
                }
                None => break,
            }
        }
        if !ran {
            log.failures[first_failure..].iter_mut().for_each(|f| f.lost = true);
        }
    }
}

/// Run a plan. On failure, the error comes back with the events of a Disengage the plan already
/// spent, so the log shows it.
fn execute(state: &mut EncounterState, plan: &tactics::Plan) -> Result<Vec<EngineEvent>, (Vec<EngineEvent>, engine::EngineError)> {
    state.reactions.fault = None;
    let mut spent = Vec::new();
    if let Some(by) = &plan.disengage {
        let actor_id = plan.actor_id.clone();
        let request = match by {
            tactics::DisengageBy::Bonus(id) => StepRequest::Action { actor_id, action_id: id.clone(), target_ids: vec![], slot_level: None, extra: false },
            tactics::DisengageBy::Extra => StepRequest::Disengage { actor_id, extra: true },
        };
        spent = engine::step_events(state, request).map_err(|e| (vec![], e))?;
    }
    let mut events = spent.clone();
    if let Err(e) = execute_steps(state, plan, &mut events) {
        return Err((spent, e));
    }
    Ok(events)
}

fn execute_steps(state: &mut EncounterState, plan: &tactics::Plan, events: &mut Vec<EngineEvent>) -> Result<(), engine::EngineError> {
    for m in &plan.movement {
        let left = m.feet;
        events.extend(engine::step_events(
            state,
            StepRequest::Move { actor_id: plan.actor_id.clone(), target_id: Some(m.target_id.clone()), band: m.band, feet: left, opportunity: vec![], declined: vec![] },
        )?);
    }
    state.player_dice.picks = plan.picks.iter().cloned().collect();
    let result = match plan.section {
        Section::Legendary => engine::use_legendary_action(state, &plan.actor_id, &plan.action_id, &plan.targets),
        _ => engine::step_events(
            state,
            StepRequest::Action {
                actor_id: plan.actor_id.clone(),
                action_id: plan.action_id.clone(),
                target_ids: plan.targets.clone(),
                slot_level: None,
                extra: plan.section == Section::Extra,
            },
        ),
    };
    state.player_dice.picks.clear();
    events.extend(result?);
    Ok(())
}

/// Finish the active turn, open the legendary window, then start the next
/// turn, so legendary actions resolve before start-of-turn resets and rolls.
fn end_turn(state: &mut EncounterState, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) -> Result<(), BatchError> {
    let invalid = |e: engine::EngineError| BatchError::Invalid(e.to_string());
    let events = engine::finish_turn(state).map_err(invalid)?;
    log.events(state, &events, damage);
    if decided(state).is_none() {
        legendary_window(state, constants, log, damage);
    }
    let events = engine::start_next_turn(state).map_err(invalid)?;
    log.events(state, &events, damage);
    Ok(())
}

/// Each creature that may take a legendary action spends one use when a plan
/// scores. Unused uses lapse when its own turn starts.
fn legendary_window(state: &mut EncounterState, constants: &PolicyConstants, log: &mut Log, damage: &mut i32) {
    let holders: Vec<String> = engine::legendary_holders(state).into_iter().map(|h| h.id).collect();
    for id in holders {
        if decided(state).is_some() || engine::legendary_uses_left(state, &id).is_err() {
            continue;
        }
        if let Some(plan) = tactics::choose(state, &id, Section::Legendary, constants) {
            log.line_with(|| format!("  {}", plan.log_line()));
            match execute(state, &plan) {
                Ok(events) => log.events(state, &events, damage),
                Err((_, e)) => {
                    log.plan_failed(state, &plan, &e, "legendary action");
                    if let Some(f) = log.failures.last_mut() {
                        f.lost = true;
                    }
                    log.line_with(|| format!("  legendary action failed ({e})"));
                }
            }
        }
    }
}

fn heal_amount(message: &str) -> i32 {
    message.rsplit_once(" regains ").and_then(|(_, rest)| rest.strip_suffix(" HP")).and_then(|n| n.parse::<i32>().ok()).unwrap_or(0)
}

/// What each combatant is called in a plan-failure warning: (id, label, role-keyed). A
/// party member whose stat block id names a role no other member names is its
/// capitalized role; everyone else, the monster included, is its name.
fn failure_labels(state: &EncounterState) -> Vec<(String, String, bool)> {
    let role_of = |c: &crate::encounter::Combatant| (c.side_id == PARTY_SIDE && c.summon.is_none()).then(|| crate::party::role_rank(&c.stat_block_id)).flatten();
    state
        .combatants
        .iter()
        .map(|c| match role_of(c).filter(|&rank| state.combatants.iter().filter(|o| role_of(o) == Some(rank)).count() == 1) {
            Some(rank) => {
                let role = crate::party::ARCHETYPES[rank];
                (c.id.clone(), format!("{}{}", role[..1].to_uppercase(), &role[1..]), true)
            }
            None => (c.id.clone(), c.name.clone(), false),
        })
        .collect()
}

/// Replace each combatant id in `text` with its label, longest id first, on whole
/// tokens: the characters on either side are the text's edge or not a letter, digit or `-`.
fn replace_ids(text: &str, labels: &[(String, String, bool)]) -> String {
    let mut order: Vec<&(String, String, bool)> = labels.iter().filter(|(id, _, _)| !id.is_empty()).collect();
    order.sort_by_key(|(id, _, _)| std::cmp::Reverse(id.len()));
    let in_token = |c: char| c.is_alphanumeric() || c == '-';
    let mut out = String::new();
    let mut prev: Option<char> = None;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let hit = order.iter().find(|(id, _, _)| rest.starts_with(id.as_str()) && !prev.is_some_and(in_token) && !rest[id.len()..].chars().next().is_some_and(in_token));
        if let Some((id, label, _)) = hit {
            out.push_str(label);
            prev = id.chars().last();
            i += id.len();
        } else {
            let c = rest.chars().next().unwrap();
            out.push(c);
            prev = Some(c);
            i += c.len_utf8();
        }
    }
    out
}

struct Log {
    lines: Option<Vec<String>>,
    failures: Vec<PlanFailure>,
    casts: BTreeMap<String, CastTally>,
    /// The caster and id count of the plan whose events are being logged.
    plan_ids: Option<(String, u32)>,
}

/// The event kinds a zone's effect resolution emits after its `zone` event. `tally_casts` keeps crediting the zone's spell through them, up to a second `save`: a firing resolves against one creature, so a second save is another spell's.
const ZONE_EFFECT_KINDS: [&str; 18] = [
    "save", "damage", "heal", "condition", "condition_kept", "no_effect", "rider", "temp_hp", "modifier", "forced_move", "dies", "unconscious", "concentration", "repeat_save", "summon", "area", "revive", "destabilize",
];

impl Log {
    fn new(enabled: bool) -> Self {
        Self { lines: enabled.then(Vec::new), failures: Vec::new(), casts: BTreeMap::new(), plan_ids: None }
    }

    /// Record a refused plan against whichever ability raised the error. `lost` starts
    /// false; the caller sets it once it knows no plan ran in that slot.
    fn plan_failed(&mut self, state: &mut EncounterState, plan: &tactics::Plan, error: &engine::EngineError, during: &'static str) {
        let fault = state.reactions.fault.take();
        let (actor_id, ability_id) = match &fault {
            Some(f) => (f.reactor_id.as_str(), f.ability_id.as_str()),
            None => (plan.actor_id.as_str(), plan.action_id.as_str()),
        };
        let combatant = state.combatants.iter().find(|c| c.id == actor_id);
        let block = combatant.and_then(|c| state.stat_blocks.iter().find(|s| s.id == c.stat_block_id)).map(|s| &s.stat_block);
        let action = block
            .and_then(|b| b.traits.iter().chain(&b.actions).chain(&b.bonus_actions).chain(&b.reactions).chain(&b.legendary_actions).find(|a| a.id == ability_id))
            .map_or_else(|| ability_id.to_string(), |a| a.name.clone());
        let labels = failure_labels(state);
        let (label, role_keyed) = labels.iter().find(|(id, _, _)| id == actor_id).map_or_else(|| (actor_id.to_string(), false), |(_, l, r)| (l.clone(), *r));
        self.failures.push(PlanFailure {
            combatant: label,
            role_keyed,
            action,
            error: replace_ids(&error.to_string(), &labels),
            during,
            as_reaction: fault.is_some(),
            lost: false,
        });
    }

    fn line(&mut self, text: String) {
        if let Some(lines) = &mut self.lines {
            lines.push(text);
        }
    }

    fn line_with(&mut self, text: impl FnOnce() -> String) {
        if let Some(lines) = &mut self.lines {
            lines.push(text());
        }
    }

    fn header(&mut self, spec: &BatchSpec, constants: &PolicyConstants, level: u8, index: u64, seed: u64) {
        if self.lines.is_none() {
            return;
        }
        self.line("HOMEBREW BENCH BATCH FIGHT LOG".into());
        self.line(format!("Monster: {} ({})", spec.monster.name, spec.monster.id));
        self.line(format!("Party: {} at level {level}", spec.party_name));
        self.line(format!("Fight index: {index}"));
        self.line(format!("Master seed: {}", spec.master_seed));
        self.line(format!("Fight seed: {seed}"));
        self.line(format!("Engine: {}", crate::ENGINE_VERSION));
        self.line(format!("Policy: {} v{} ({})", tactics::POLICY_ID, tactics::POLICY_VERSION, tactics::fingerprint(constants)));
        for spell in &spec.homebrew_spells {
            self.line(format!("Homebrew spell: {} ({}, level {}, {})", spell.name, spell.id, spell.level, spell.log_stamp()));
        }
        self.line("STANDING ASSUMPTIONS".into());
        self.line("  standard batch rules: one monster against the party, both sides start near, round cap counts as a stalemate".into());
        self.line(format!("  lighting = {}", spec.lighting.as_str()));
        if spec.assumptions.is_empty() {
            self.line("  none beyond policy defaults".into());
        }
        for a in &spec.assumptions {
            self.line(format!("  {} = {} ({})", a.path, a.value, a.reason));
        }
        self.line(String::new());
    }

    /// Count each party cast, and credit it with the damage and healing its caster's events show before the next cast.
    /// A zone's firing credits the spell that cast the zone, wherever it falls.
    /// A countered cast is marked and credited with nothing.
    fn tally_casts(&mut self, state: &EncounterState, events: &[EngineEvent]) {
        let mut current: Option<(&str, &str)> = None;
        let mut zone: Option<(&str, &str)> = None;
        let mut saved = false;
        for e in events {
            if let Some((source, spell)) = zone {
                let second_save = e.kind == "save" && std::mem::replace(&mut saved, true);
                if !second_save && e.actor_id.as_deref() == Some(source) && ZONE_EFFECT_KINDS.contains(&e.kind.as_str()) {
                    let tally = self.casts.entry(spell.to_string()).or_default();
                    match e.kind.as_str() {
                        "damage" => tally.damage += e.damage.unwrap_or(0),
                        "heal" => tally.healing += heal_amount(&e.message),
                        _ => {}
                    }
                    continue;
                }
                zone = None;
            }
            if e.kind == "spell_countered" {
                if let Some((_, spell)) = current.filter(|(caster, _)| e.target_id.as_deref() == Some(*caster)) {
                    self.casts.entry(spell.to_string()).or_default().countered += 1;
                    current = None;
                }
                continue;
            }
            let Some(actor) = e.actor_id.as_deref().filter(|id| state.combatants.iter().any(|c| c.id == *id && c.side_id == PARTY_SIDE)) else { continue };
            if e.kind == "zone" {
                zone = e.message.strip_prefix("ZONE ").and_then(|rest| rest.split_once(" (")).map(|(spell, _)| (actor, spell));
                saved = false;
                continue;
            }
            let summoned = state.combatants.iter().find(|c| c.id == actor).and_then(|c| c.summon.as_ref()).filter(|l| !l.spell_id.is_empty());
            if let Some(link) = summoned {
                let tally = self.casts.entry(link.spell_id.clone()).or_default();
                match e.kind.as_str() {
                    "damage" => tally.damage += e.damage.unwrap_or(0),
                    "heal" => tally.healing += heal_amount(&e.message),
                    _ => {}
                }
                continue;
            }
            if e.kind == "repeat" {
                current = e.message.rsplit_once(" repeats ").map(|(_, spell)| (actor, spell));
                continue;
            }
            if e.kind == "cast" {
                current = e.message.rsplit_once(" casts ").map(|(_, spell)| (actor, spell));
                if let Some((_, spell)) = current {
                    let ids = self.plan_ids.as_ref().filter(|(caster, _)| caster == actor).map_or(1, |(_, n)| *n);
                    let tally = self.casts.entry(spell.to_string()).or_default();
                    tally.casts += 1;
                    tally.ids += ids;
                }
                continue;
            }
            let Some((_, spell)) = current.filter(|(caster, _)| *caster == actor) else { continue };
            let tally = self.casts.entry(spell.to_string()).or_default();
            match e.kind.as_str() {
                "damage" => tally.damage += e.damage.unwrap_or(0),
                "heal" => tally.healing += heal_amount(&e.message),
                _ => {}
            }
        }
    }

    fn events(&mut self, state: &EncounterState, events: &[EngineEvent], damage: &mut i32) {
        self.tally_casts(state, events);
        for e in events {
            let monster_source = e
                .actor_id
                .as_deref()
                .and_then(|id| state.combatants.iter().find(|c| c.id == id))
                .is_some_and(|c| c.side_id != PARTY_SIDE);
            if e.kind == "damage" && monster_source {
                *damage += e.damage.unwrap_or(0);
            }
            if self.lines.is_some() && !matches!(e.kind.as_str(), "end_turn" | "start_turn") {
                self.line(format!("    {}", e.message));
            }
        }
    }

    fn result(&mut self, outcome: Outcome, rounds: u32, damage: i32, deaths: u32, spec: &BatchSpec) {
        if self.lines.is_none() {
            return;
        }
        self.line(String::new());
        self.line("RESULT".into());
        self.line(format!(
            "  {} after {rounds} rounds.",
            match outcome {
                Outcome::PartyWin => "Party victory",
                Outcome::MonsterWin => "Monster victory",
                Outcome::Stalemate => "Stalemate at the round cap",
            }
        ));
        self.line(format!("  Monster damage per round: {:.1}.", f64::from(damage) / f64::from(rounds.max(1))));
        self.line(format!("  PC deaths: {deaths}."));
        for a in all_abilities(&spec.monster).filter(|a| a.default_resolution == Some(DefaultResolution::Skipped)) {
            self.line(format!("  Skipped mechanic warning: {} may change this result.", a.name));
        }
    }

    fn finish(self) -> Option<String> {
        self.lines.map(|l| l.join("\n") + "\n")
    }
}

pub(crate) fn cell(level: u8, results: &[&FightResult]) -> Cell {
    let n = results.len() as u32;
    let wins = results.iter().filter(|r| r.outcome == Outcome::PartyWin).count() as u32;
    let losses = results.iter().filter(|r| r.outcome == Outcome::MonsterWin).count() as u32;
    let deaths = results.iter().filter(|r| r.pc_deaths > 0).count() as u32;
    let win_rate = f64::from(wins) / f64::from(n.max(1));
    let death_rate = f64::from(deaths) / f64::from(n.max(1));
    let rounds: Vec<f64> = results.iter().map(|r| f64::from(r.rounds)).collect();
    let dpr: Vec<f64> = results.iter().map(|r| r.dpr()).collect();
    let mut flags = Vec::new();
    if n < DEFAULT_FIGHTS {
        flags.push("Thin data".into());
    }
    if n - wins - losses > 0 {
        flags.push(format!("{} stalemates", n - wins - losses));
    }
    Cell {
        level,
        fights: n,
        wins,
        losses,
        stalemates: n - wins - losses,
        deaths,
        win_rate: round2(win_rate),
        rounds: Spread::of(&rounds),
        monster_dpr: Spread::of(&dpr),
        band: Band::of(win_rate, death_rate),
        flags,
    }
}

/// Lowest level that reads Low, phrased for the ends of the range.
pub fn effective_cr(cells: &[Cell]) -> String {
    let Some(first) = cells.iter().find(|c| c.band == Band::Low) else {
        return match cells.last() {
            Some(c) if c.level == 20 => "over 20".into(),
            Some(c) => format!("over {} (levels run)", c.level),
            None => "unknown".into(),
        };
    };
    if first.level == 1 {
        "around 1 or trivial".into()
    } else {
        first.level.to_string()
    }
}

/// Party level matching the claimed CR, clamped to the levels run, else the middle level.
fn representative_level(spec: &BatchSpec) -> Option<u8> {
    let target = spec.monster.challenge_rating.map(|cr| cr.round().clamp(1.0, 20.0) as u8);
    match target {
        Some(t) => spec.levels.iter().copied().min_by_key(|l| (l.abs_diff(t), *l)),
        None => spec.levels.get(spec.levels.len() / 2).copied(),
    }
}

/// Hybrid sample rule, all ties to the lowest fight index: representative is
/// the fight nearest the representative cell's median rounds; high variance
/// is the fight in that cell furthest from its median DPR; casualty edge is
/// the first fight with a PC death, else a stalemate, else the longest fight.
fn pick_samples(results: &[FightResult], level: Option<u8>) -> Vec<(&'static str, u64)> {
    let Some(level) = level else { return vec![] };
    let in_cell: Vec<&FightResult> = results.iter().filter(|r| r.level == level).collect();
    if in_cell.is_empty() {
        return vec![];
    }
    let rounds = Spread::of(&in_cell.iter().map(|r| f64::from(r.rounds)).collect::<Vec<_>>()).median;
    let dpr = Spread::of(&in_cell.iter().map(|r| r.dpr()).collect::<Vec<_>>()).median;
    let mut chosen: Vec<(&'static str, u64)> = Vec::new();
    let taken = |chosen: &Vec<(&str, u64)>, i: u64| chosen.iter().any(|c| c.1 == i);
    let nearest = in_cell
        .iter()
        .min_by(|a, b| (f64::from(a.rounds) - rounds).abs().total_cmp(&(f64::from(b.rounds) - rounds).abs()).then(a.index.cmp(&b.index)))
        .map(|r| r.index);
    if let Some(i) = nearest {
        chosen.push(("Representative", i));
    }
    let varied = in_cell
        .iter()
        .filter(|r| !taken(&chosen, r.index))
        .max_by(|a, b| (a.dpr() - dpr).abs().total_cmp(&(b.dpr() - dpr).abs()).then(b.index.cmp(&a.index)))
        .map(|r| r.index);
    if let Some(i) = varied {
        chosen.push(("High variance", i));
    }
    let free: Vec<&FightResult> = results.iter().filter(|r| !taken(&chosen, r.index)).collect();
    let edge = free
        .iter()
        .find(|r| r.pc_deaths > 0)
        .or_else(|| free.iter().find(|r| r.outcome == Outcome::Stalemate))
        .or_else(|| free.iter().max_by(|a, b| a.rounds.cmp(&b.rounds).then(b.index.cmp(&a.index))))
        .map(|r| r.index);
    if let Some(i) = edge {
        chosen.push(("Casualty edge", i));
    }
    chosen
}

/// Parse `--levels`: `n` or `a-b` within 1 to 20.
pub fn parse_levels(text: &str) -> Result<Vec<u8>, BatchError> {
    let bad = || BatchError::Invalid(format!("`{text}` is not a level or range such as 5 or 1-20"));
    let (a, b) = match text.split_once('-') {
        Some((a, b)) => (a.trim().parse::<u8>().map_err(|_| bad())?, b.trim().parse::<u8>().map_err(|_| bad())?),
        None => {
            let n = text.trim().parse::<u8>().map_err(|_| bad())?;
            (n, n)
        }
    };
    if a < 1 || b > 20 || a > b {
        return Err(bad());
    }
    Ok((a..=b).collect())
}

/// The standard party, embedded from `data/party/standard/`.
pub fn standard_party() -> Result<Party, BatchError> {
    let blocks = crate::embedded::standard_party_json()
        .map(|(path, text)| serde_json::from_str(text).map_err(|e| BatchError::Invalid(format!("embedded party file {path}: {e}"))))
        .collect::<Result<Vec<StatBlock>, _>>()?;
    group_party(blocks, "the embedded standard party")
}

/// A party folder: one stat block JSON file per member, each with `level`.
/// Members group by level; a folder may cover any subset of levels 1 to 20.
pub fn load_party_dir(dir: &Path) -> Result<Party, BatchError> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| BatchError::NotFound(format!("cannot read party folder {}: {e}", dir.display())))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut blocks = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).map_err(|e| BatchError::Invalid(format!("{}: {e}", path.display())))?;
        blocks.push(serde_json::from_str(&text).map_err(|e| BatchError::Invalid(format!("{} is not a stat block: {e}", path.display())))?);
    }
    group_party(blocks, &format!("party folder {}", dir.display()))
}

fn group_party(blocks: Vec<StatBlock>, origin: &str) -> Result<Party, BatchError> {
    let mut party = Party::new();
    for block in blocks {
        let level = block.level.ok_or_else(|| BatchError::Invalid(format!("{} in {origin} has no `level`", block.id)))?;
        party.entry(level).or_default().push(block);
    }
    for members in party.values_mut() {
        members.sort_by_key(|b| {
            let rank = crate::party::role_rank(&b.id).unwrap_or(usize::MAX);
            (rank, b.id.clone())
        });
    }
    if party.is_empty() {
        return Err(BatchError::NotFound(format!("{origin} holds no stat blocks")));
    }
    Ok(party)
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn num(x: f64) -> String {
    format!("{x:.1}")
}

use baseline::cr_word;

const STYLE: &str = ":root { color-scheme: light; --ink:#18212b; --muted:#5d6873; --line:#d7dde3; --panel:#f5f7f9; --blue:#075985; --warn:#7c2d12; --good:#166534; }
    * { box-sizing:border-box; }
    body { margin:0; color:var(--ink); background:#fff; font:16px/1.5 system-ui,-apple-system,BlinkMacSystemFont,\"Segoe UI\",sans-serif; }
    main { max-width:1180px; margin:auto; padding:2rem 1rem 4rem; }
    h1,h2,h3 { line-height:1.2; margin:0 0 .75rem; }
    h1 { font-size:clamp(2rem,4vw,3.2rem); }
    h2 { margin-top:2.5rem; border-bottom:2px solid var(--line); padding-bottom:.45rem; }
    h3 { margin-top:1.5rem; }
    p { max-width:78ch; }
    a { color:var(--blue); text-underline-offset:3px; }
    a:focus-visible { outline:3px solid #f59e0b; outline-offset:3px; }
    .eyebrow { color:var(--muted); text-transform:uppercase; letter-spacing:.08em; font-weight:700; font-size:.8rem; }
    .grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(210px,1fr)); gap:1rem; }
    .card { border:1px solid var(--line); border-radius:8px; padding:1rem; background:var(--panel); }
    .card strong { display:block; font-size:1.45rem; }
    .good { color:var(--good); }
    .warn { color:var(--warn); font-weight:700; }
    table { width:100%; border-collapse:collapse; margin:1rem 0; font-variant-numeric:tabular-nums; }
    caption { text-align:left; font-weight:700; margin-bottom:.5rem; }
    th,td { border:1px solid var(--line); padding:.55rem .65rem; text-align:left; vertical-align:top; }
    th { background:#e9eef2; }
    tbody tr:nth-child(even) { background:#fafbfc; }
    .scroll { overflow-x:auto; }
    code { background:#edf1f4; padding:.1rem .3rem; border-radius:3px; }
    .two { display:grid; grid-template-columns:repeat(auto-fit,minmax(320px,1fr)); gap:1.5rem; }
    dt { font-weight:700; margin-top:.7rem; }
    dd { margin-left:0; color:var(--muted); }
    footer { border-top:1px solid var(--line); margin-top:3rem; padding-top:1rem; color:var(--muted); font-size:.9rem; }";

/// The static report page, in the section order of `docs/prototypes/report-format.html`.
pub fn render_html(s: &Summary) -> String {
    let name = esc(&s.monster_name);
    let mut h = String::new();
    h.push_str(&format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  <title>Batch report: {name}</title>\n  <style>\n    {STYLE}\n  </style>\n</head>\n<body>\n<main>\n"
    ));
    let levels_text = match (s.levels.first(), s.levels.last()) {
        (Some(a), Some(b)) if a.level != b.level => format!("party levels {} through {}", a.level, b.level),
        (Some(a), _) => format!("party level {}", a.level),
        _ => "no party levels".into(),
    };
    h.push_str(&format!(
        "  <header>\n    <p class=\"eyebrow\">Homebrew Bench batch report</p>\n    <h1>{name}</h1>\n    <p>One {name} against the {} party, {} fights per level, for {levels_text}.</p>\n  </header>\n\n",
        esc(&s.party),
        s.fights_per_level
    ));

    let rep = s.representative_level.and_then(|l| s.levels.iter().find(|c| c.level == l));
    let claimed = s.claimed_cr.map_or("None".to_string(), cr_word);
    let xp = s.claimed_cr.and_then(srd_xp).map_or("No SRD XP reference".to_string(), |xp| format!("SRD XP reference: {}", thousands(xp)));
    let comparison = match (s.claimed_cr, s.effective_cr.parse::<f64>().ok()) {
        (Some(c), Some(e)) if e > c.max(1.0) => "Above claimed CR",
        (Some(c), Some(e)) if e < c.max(1.0) => "Below claimed CR",
        (Some(_), Some(_)) => "Matches claimed CR",
        (Some(_), None) if s.effective_cr.starts_with("over") => "Above claimed CR",
        (Some(_), None) => "Below claimed CR",
        _ => "No claimed CR",
    };
    let comparison = match s.comparison.as_ref().map(|c| c.verdict_kind.as_str()) {
        Some("harder") => "Harder than fixtures",
        Some("easier") => "Easier than fixtures",
        Some("no_threat") => "No threat at this level",
        Some("matches") => "Matches fixtures",
        _ => comparison,
    };
    let rep_text = rep.map_or("No representative level".to_string(), |c| format!("At party level {}, this reads {}.", c.level, c.band.word()));
    let band = rep.map_or("—", |c| c.band.word());
    h.push_str("  <section aria-labelledby=\"headline\">\n    <h2 id=\"headline\">Headline reading</h2>\n    <div class=\"grid\">\n");
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Claimed CR</span><strong>{claimed}</strong><span>{xp}</span></div>\n"));
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Effective CR</span><strong>{}</strong><span>Lowest whole level reading Low</span></div>\n", esc(&s.effective_cr)));
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Claimed-CR comparison</span><strong>{comparison}</strong><span>{rep_text}</span></div>\n"));
    h.push_str(&format!("      <div class=\"card\"><span class=\"eyebrow\">Representative band</span><strong>{band}</strong><span>Project calibration, not an SRD threshold</span></div>\n    </div>\n"));
    for w in &s.warnings {
        h.push_str(&format!("    <p class=\"warn\">Warning: {}</p>\n", esc(w)));
    }
    h.push_str("  </section>\n\n");

    h.push_str(&format!(
        "  <section aria-labelledby=\"levels\">\n    <h2 id=\"levels\">Results by party level</h2>\n    <p>Each row represents {} fights. Median is the primary statistic. Mean follows in parentheses. P10–P90 gives the spread. DPR means total monster damage divided by encounter rounds. Stalemates hit the {}-round cap and count as neither wins nor losses.</p>\n    <div class=\"scroll\">\n      <table>\n        <caption>Results for {name} by party level</caption>\n        <thead><tr><th scope=\"col\">Level</th><th scope=\"col\">Wins</th><th scope=\"col\">Deaths</th><th scope=\"col\">Win rate</th><th scope=\"col\">Rounds</th><th scope=\"col\">Monster DPR</th><th scope=\"col\">Band</th><th scope=\"col\">Flags</th></tr></thead>\n        <tbody>\n",
        s.fights_per_level, s.max_rounds
    ));
    let effective_level: Option<u8> = s.effective_cr.parse().ok().or((s.effective_cr == "around 1 or trivial").then_some(1));
    for c in &s.levels {
        let mut flags = c.flags.clone();
        if Some(c.level) == effective_level {
            flags.push("Effective CR".into());
        }
        let flags = if flags.is_empty() { "—".to_string() } else { esc(&flags.join(", ")) };
        h.push_str(&format!(
            "          <tr><th scope=\"row\">{}</th><td>{} / {}</td><td>{} / {}</td><td>{:.0}%</td><td>{} ({})<br>P10–P90: {}–{}</td><td>{} ({})<br>P10–P90: {}–{}</td><td>{}</td><td>{flags}</td></tr>\n",
            c.level, c.wins, c.fights, c.deaths, c.fights, c.win_rate * 100.0,
            num(c.rounds.median), num(c.rounds.mean), num(c.rounds.p10), num(c.rounds.p90),
            num(c.monster_dpr.median), num(c.monster_dpr.mean), num(c.monster_dpr.p10), num(c.monster_dpr.p90),
            c.band.word()
        ));
    }
    h.push_str("        </tbody>\n      </table>\n    </div>\n  </section>\n\n");

    h.push_str("  <section aria-labelledby=\"cr\">\n    <h2 id=\"cr\">CR comparison and reference facts</h2>\n    <div class=\"two\">\n      <div>\n        <h3 id=\"cr-project\">Project-derived reading</h3>\n        <dl>\n");
    h.push_str("          <dt>Difficulty bands</dt><dd>Low: at least 95% party wins and deaths in under 2% of fights. Moderate: at least 75% wins and deaths in under 15%. High: anything riskier. These are Homebrew Bench calibration thresholds.</dd>\n");
    h.push_str("          <dt>Effective CR</dt><dd>Lowest whole party level reading Low. A monster already Low at level 1 reads around 1 or trivial; one never Low by level 20 reads over 20.</dd>\n");
    match &s.comparison {
        None => h.push_str("          <dt>Baseline</dt><dd>No baseline curve was supplied, so this report compares against party level only. Rounds and DPR flag anomalies; they do not grade CR.</dd>\n"),
        Some(c) => {
            h.push_str(&format!("          <dt>Claimed-CR verdict</dt><dd>{}</dd>\n", esc(&c.verdict)));
            if c.anomalies.is_empty() {
                h.push_str("          <dt>Rounds and damage per round</dt><dd>No level falls outside the fixture spread. These never grade CR.</dd>\n");
            } else {
                let items: Vec<String> = c.anomalies.iter().map(|a| format!("<li>{}</li>", esc(a))).collect();
                h.push_str(&format!("          <dt>Rounds and damage per round</dt><dd>Outside the fixture spread, which flags an anomaly and never grades CR:<ul>{}</ul></dd>\n", items.join("")));
            }
            if !c.thin_cells.is_empty() {
                h.push_str(&format!("          <dt>Thin data</dt><dd>{}</dd>\n", esc(&c.thin_cells.join("; "))));
            }
            h.push_str(&format!("          <dt>Basis</dt><dd>{}</dd>\n", esc(c.basis.trim_start_matches("Basis: "))));
            if !c.stale.is_empty() {
                h.push_str(&format!("          <dt>Stale baseline</dt><dd class=\"warn\">{}</dd>\n", esc(&c.stale.join("; "))));
            }
        }
    }
    h.push_str("        </dl>\n      </div>\n      <div>\n        <h3 id=\"cr-srd\">SRD reference facts</h3>\n        <dl>\n");
    match s.claimed_cr {
        Some(cr) => h.push_str(&format!(
            "          <dt>Claimed CR {}</dt><dd>{}. Monster proficiency bonus: +{}.</dd>\n",
            cr_word(cr),
            srd_xp(cr).map_or("No SRD XP entry".to_string(), |xp| format!("{} XP", thousands(xp))),
            proficiency(cr)
        )),
        None => h.push_str("          <dt>Claimed CR</dt><dd>The stat block states no challenge rating.</dd>\n"),
    }
    if let (Some(level), Some([low, moderate, high])) = (s.srd.level, s.srd.budget) {
        h.push_str(&format!(
            "          <dt>Encounter budget at level {level}</dt><dd>For four characters the SRD budget is {} XP Low, {} Moderate, {} High.{}</dd>\n",
            thousands(low), thousands(moderate), thousands(high), s.srd.within.as_ref().map_or(String::new(), |w| format!(" {}", esc(w)))
        ));
    }
    h.push_str("          <dt>SRD anchor</dt><dd>The SRD says a single monster generally presents a low-difficulty challenge for a party of four characters whose level equals its Challenge Rating. The XP budget above is a separate SRD measure, and the two need not agree.</dd>\n        </dl>\n      </div>\n    </div>\n  </section>\n\n");

    h.push_str("  <section aria-labelledby=\"findings\">\n    <h2 id=\"findings\">Wording and coverage findings</h2>\n");
    if s.findings.is_empty() {
        h.push_str("    <p>Every ability is fully modeled.</p>\n");
    } else {
        h.push_str("    <ul>\n");
        for f in &s.findings {
            let label = match f.kind.as_str() {
                "skipped" => "Skipped mechanic",
                "agent_clause" => "Agent clause",
                "inert" => "Inert ability",
                "lighting" => "Lighting trait",
                "ignored" => "Left out by assumption",
                "assumed" => "Resolved by assumption",
                _ => "Resolved wording",
            };
            h.push_str(&format!("      <li><strong>{label}:</strong> {} — {}</li>\n", esc(&f.name), esc(&f.note)));
        }
        h.push_str("    </ul>\n");
    }
    if s.findings.iter().any(|f| f.kind == "skipped") {
        h.push_str("    <p class=\"warn\">The verdict remains available, but skipped mechanics qualify it.</p>\n");
    }
    h.push_str("  </section>\n\n");

    h.push_str("  <section aria-labelledby=\"assumptions\">\n    <h2 id=\"assumptions\">Standing assumptions</h2>\n    <table>\n      <caption>Inputs held constant for every fight</caption>\n      <thead><tr><th scope=\"col\">Input</th><th scope=\"col\">Value</th></tr></thead>\n      <tbody>\n");
    let rows = [
        ("Party", format!("{} party; no magic items", s.party)),
        ("Ruleset", "SRD 5.2.1".into()),
        ("Tactics", format!("{} v{}, fingerprint <code>{}</code>", s.policy.id, s.policy.version, s.policy.fingerprint)),
        ("Encounter", format!("One {name} against the party; both sides start near; abstract engagement and range bands; {}-round cap", s.max_rounds)),
        ("Randomness", format!("Master seed <code>{}</code>; {} derived fight seeds per level", s.master_seed, s.fights_per_level)),
        ("Lighting", format!("{} (set by <code>--lighting</code>)", lighting_row(s.lighting))),
    ];
    for (k, v) in rows {
        h.push_str(&format!("        <tr><th scope=\"row\">{k}</th><td>{}</td></tr>\n", if matches!(k, "Tactics" | "Randomness" | "Lighting") { v } else { esc(&v) }));
    }
    for spell in &s.homebrew_spells {
        let items: String = spell.intake_flags.iter().map(|f| format!("<li>Intake flag <code>{}</code>: {}</li>", esc(&f.path), esc(&f.note))).collect();
        let flags = if items.is_empty() { items } else { format!("<ul>{items}</ul>") };
        h.push_str(&format!(
            "        <tr><th scope=\"row\">Homebrew spell <code>{}</code></th><td>{}, level {}; entry fingerprint <code>{}</code>{flags}</td></tr>\n",
            esc(&spell.id), esc(&spell.name), spell.level, esc(&spell.fingerprint)
        ));
    }
    if s.standing_assumptions.is_empty() {
        h.push_str("        <tr><th scope=\"row\">Overrides</th><td>None.</td></tr>\n");
    }
    for a in &s.standing_assumptions {
        h.push_str(&format!("        <tr><th scope=\"row\"><code>{}</code></th><td>{} ({})</td></tr>\n", esc(&a.path), esc(&a.value.to_string()), esc(&a.reason)));
    }
    h.push_str("      </tbody>\n    </table>\n  </section>\n\n");

    h.push_str("  <section aria-labelledby=\"repro\">\n    <h2 id=\"repro\">Reproducibility and sampled logs</h2>\n    <p>Samples use the hybrid rule: one representative result, one high-variance result, and one casualty or edge result. Each row carries the fight index, its seed and the command that replays it.</p>\n    <table>\n      <caption>Sampled logs</caption>\n      <thead><tr><th scope=\"col\">Selection</th><th scope=\"col\">Level</th><th scope=\"col\">Fight index</th><th scope=\"col\">Seed</th><th scope=\"col\">Replay</th><th scope=\"col\">Log</th></tr></thead>\n      <tbody>\n");
    for sample in &s.samples {
        h.push_str(&format!(
            "        <tr><th scope=\"row\">{}</th><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td><td><a href=\"{}\">Read log</a></td></tr>\n",
            sample.selection, sample.level, sample.index, sample.seed, esc(&sample.replay), esc(&sample.file)
        ));
    }
    h.push_str("      </tbody>\n    </table>\n  </section>\n\n");

    h.push_str(&format!(
        "  <section aria-labelledby=\"method\">\n    <h2 id=\"method\">Method and limitations</h2>\n    <p>Every fight is one {name} against the party at one level, played by the deterministic batch tactics policy for both sides with engine-rolled dice. A fight ends when one side is down or at the round cap. When the monster wins, downed PCs count as deaths. Policy v{} values an effect that raises AC, saving throws or attack rolls by the damage it prevents or adds over up to two rounds, no more than the fight is expected to last, weighted by the chance the caster keeps concentration, on the ally it helps most, Haste's extra action as one more attack less a lost turn when lethargy is likely, a push as the melee it denies, and a teleport as the Opportunity Attacks it avoids, spends a Disengage only to step out of melee without provoking, gives other unscored effects no value, reads Advantage, Disadvantage and automatic save failures from the same sources the engine rolls with, values a summon cast as the damage its summons deal per round over the buff horizon (soak and control unvalued) and the command Bonus Action as the damage it frees, takes Shield or Parry only when it turns a hit into a miss and an Opportunity Attack only when it is worth more than the reaction held back, and agent clauses on any stat block are left out. Engine {}.</p>\n  </section>\n\n",
        s.policy.version, esc(&s.engine_version)
    ));
    h.push_str("  <footer>\n    <p>This work includes material from the System Reference Document 5.2.1 (\"SRD 5.2.1\") by Wizards of the Coast LLC, available at <a href=\"https://www.dndbeyond.com/srd\">https://www.dndbeyond.com/srd</a>. The SRD 5.2.1 is licensed under the <a href=\"https://creativecommons.org/licenses/by/4.0/legalcode\">Creative Commons Attribution 4.0 International License</a>. The SRD-derived material is modified here by reformatting and restructuring into a report. The difficulty bands and results above are Homebrew Bench analysis, not SRD tables.</p>\n  </footer>\n</main>\n</body>\n</html>\n");
    h
}

/// SRD 5.2.1 XP budget per character at a party level: Low, Moderate, High.
fn budget_per_character(level: u8) -> Option<[u64; 3]> {
    const TABLE: [[u64; 3]; 20] = [
        [50, 75, 100], [100, 150, 200], [150, 225, 400], [250, 375, 500], [500, 750, 1100], [600, 1000, 1400],
        [750, 1300, 1700], [1000, 1700, 2100], [1300, 2000, 2600], [1600, 2300, 3100], [1900, 2900, 4100],
        [2200, 3700, 4700], [2600, 4200, 5400], [2900, 4900, 6200], [3300, 5400, 7800], [3800, 6100, 9800],
        [4500, 7200, 11700], [5000, 8700, 14200], [5500, 10700, 17200], [6400, 13200, 22000],
    ];
    TABLE.get(usize::from(level).checked_sub(1)?).copied()
}

fn srd_facts(cr: Option<f64>, level: Option<u8>) -> SrdFacts {
    let xp = cr.and_then(srd_xp);
    let budget = level.and_then(budget_per_character).map(|b| b.map(|x| x * 4));
    let within = match (xp, budget) {
        (Some(xp), Some([low, moderate, high])) => Some(
            match xp {
                x if x <= low => "The claimed CR's XP fits the Low budget.",
                x if x <= moderate => "The claimed CR's XP fits the Moderate budget but not Low.",
                x if x <= high => "The claimed CR's XP fits the High budget but not Moderate.",
                _ => "The claimed CR's XP is over the High budget.",
            }
            .to_string(),
        ),
        _ => None,
    };
    SrdFacts { xp, proficiency_bonus: cr.map(proficiency), level, budget, within }
}

/// SRD 5.2.1 XP by challenge rating.
fn srd_xp(cr: f64) -> Option<u64> {
    const TABLE: [(f64, u64); 34] = [
        (0.0, 10), (0.125, 25), (0.25, 50), (0.5, 100), (1.0, 200), (2.0, 450), (3.0, 700), (4.0, 1100),
        (5.0, 1800), (6.0, 2300), (7.0, 2900), (8.0, 3900), (9.0, 5000), (10.0, 5900), (11.0, 7200),
        (12.0, 8400), (13.0, 10000), (14.0, 11500), (15.0, 13000), (16.0, 15000), (17.0, 18000),
        (18.0, 20000), (19.0, 22000), (20.0, 25000), (21.0, 33000), (22.0, 41000), (23.0, 50000),
        (24.0, 62000), (25.0, 75000), (26.0, 90000), (27.0, 105000), (28.0, 120000), (29.0, 135000), (30.0, 155000),
    ];
    TABLE.iter().find(|(c, _)| (c - cr).abs() < 1e-9).map(|(_, xp)| *xp)
}

fn proficiency(cr: f64) -> u32 {
    match cr {
        c if c < 5.0 => 2,
        c if c < 9.0 => 3,
        c if c < 13.0 => 4,
        c if c < 17.0 => 5,
        c if c < 21.0 => 6,
        c if c < 25.0 => 7,
        c if c < 29.0 => 8,
        _ => 9,
    }
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live;

    fn fixture(id: &str) -> StatBlock {
        serde_json::from_str(crate::embedded::fixture_json(id).unwrap()).unwrap()
    }

    fn spec(monster: StatBlock, levels: Vec<u8>, fights: u32) -> BatchSpec {
        BatchSpec {
            monster,
            monster_copies: 1,
            party_name: "standard".into(),
            party: standard_party().unwrap(),
            levels,
            fights,
            max_rounds: DEFAULT_MAX_ROUNDS,
            master_seed: 42,
            assumptions: vec![],
            lighting: Lighting::Unspecified,
            baseline: None,
            invocation: None,
            homebrew_spells: vec![],
            pre_cast: None,
        }
    }

    #[test]
    fn standard_party_covers_every_level_in_archetype_order() {
        let party = standard_party().unwrap();
        assert_eq!(party.len(), 20);
        let ids: Vec<&str> = party[&3].iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, ["standard-defender-03", "standard-striker-03", "standard-healer-03", "standard-caster-03"]);
    }

    #[test]
    fn a_group_fight_fields_every_copy_and_no_copies_is_refused() {
        let mut s = spec(fixture("ogre"), vec![3], 1);
        s.monster_copies = 3;
        let log = replay_fight(&s, fight_index(3, 0, 1)).unwrap().log.unwrap();
        let initiative = log.lines().find(|l| l.starts_with("INITIATIVE")).unwrap();
        for n in 1..=3 {
            assert!(initiative.contains(&format!("ogre-{n}")), "{initiative}");
        }
        s.monster_copies = 0;
        assert!(matches!(run_fights(&s), Err(BatchError::Invalid(_))));
    }

    #[test]
    fn a_countered_party_cast_counts_as_a_cast_and_as_countered() {
        // Under policy v9 the Mage counters nothing from level 4 up (a counter pays the shared
        // pool's reserve), so the test fights at level 2, where it does.
        let s = spec(fixture("mage"), vec![2], 20);
        let (mut counted, mut logged) = (0, 0);
        for i in 0..s.fights {
            let result = replay_fight(&s, fight_index(2, i, s.fights)).unwrap();
            logged += result.log.as_deref().unwrap().lines().filter(|l| l.contains(" is countered by mage ")).count();
            for tally in result.party_casts.values() {
                assert!(tally.countered <= tally.casts, "{:?}", result.party_casts);
                counted += tally.countered as usize;
            }
        }
        assert!(logged > 0, "the Mage countered no party cast, so the test proves nothing");
        assert_eq!(counted, logged);
    }

    #[test]
    fn fight_index_is_global_and_level_major() {
        assert_eq!(fight_index(1, 0, 100), 0);
        assert_eq!(fight_index(3, 7, 100), 207);
        assert_eq!(level_of(207, 100), 3);
        assert_eq!(level_of(99, 100), 1);
    }

    #[test]
    fn a_template_draws_nothing_and_starts_like_a_fresh_build() {
        let mut s = spec(fixture("ogre"), vec![3], 1);
        s.monster_copies = 2;
        let templates = templates(&s, &s.levels).unwrap();
        assert_eq!(templates[&3].cursor(), 0, "building the template drew from the RNG");
        for index in [0, 7] {
            let seed = derive_fight_seed(s.master_seed, index);
            let id = format!("fight-{index}");
            let started = templates[&3].start(id.clone(), seed).unwrap();
            let built = encounter::build(&StartSpec { id, seed, ..start_spec(&s, 3) }).unwrap();
            assert_eq!(serde_json::to_value(&started).unwrap(), serde_json::to_value(&built).unwrap());
        }
    }

    #[test]
    fn thread_count_changes_neither_report_nor_logs() {
        let s = spec(fixture("ogre"), vec![1, 2, 3], 5);
        let one = run_with_threads(&s, 1).unwrap();
        let four = run_with_threads(&s, 4).unwrap();
        assert_eq!(one.html, four.html);
        assert_eq!(one.logs, four.logs);
        assert_eq!(serde_json::to_string(&one.summary).unwrap(), serde_json::to_string(&four.summary).unwrap());
    }

    #[test]
    fn batch_is_reproducible_and_replay_matches() {
        let s = spec(fixture("ogre"), vec![1, 2], 4);
        let a = run(&s).unwrap();
        let b = run(&s).unwrap();
        assert_eq!(a.html, b.html);
        assert_eq!(a.logs, b.logs);
        assert_eq!(serde_json::to_string(&a.summary).unwrap(), serde_json::to_string(&b.summary).unwrap());
        let sample = &a.summary.samples[0];
        let replay = replay_fight(&s, sample.index).unwrap();
        let (_, log) = a.logs.iter().find(|(f, _)| sample.file.ends_with(f.as_str())).unwrap();
        assert_eq!(replay.log.as_deref(), Some(log.as_str()));
        assert!(log.contains("STANDING ASSUMPTIONS") && log.contains("DECISION") && log.contains("RESULT"));
        assert_eq!(a.summary.levels.len(), 2);
        assert_eq!(a.summary.samples.len(), 3);
    }

    #[test]
    fn batch_fights_decide_reaction_windows_and_log_why() {
        let s = spec(fixture("knight"), vec![1], 4);
        let logs: Vec<String> = (0..4).map(|i| replay_fight(&s, fight_index(1, i, 4)).unwrap().log.unwrap()).collect();
        let again: Vec<String> = (0..4).map(|i| replay_fight(&s, fight_index(1, i, 4)).unwrap().log.unwrap()).collect();
        assert_eq!(logs, again);
        let all = logs.join("\n");
        assert!(all.contains("Policy: homebrew-bench.tactics v18 ("));
        assert!(all.contains("    knight: Parry (") || all.contains("    knight: holds its reaction ("), "no Parry window was decided");
        let html = run(&s).unwrap().html;
        assert!(html.contains("takes Shield or Parry only when it turns a hit into a miss"));
        assert!(html.contains("values a summon cast as the damage its summons deal per round over the buff horizon (soak and control unvalued)"));
        assert!(html.contains("over up to two rounds, no more than the fight is expected to last, weighted by the chance the caster keeps concentration, on the ally it helps most, "));
        assert!(html.contains("Haste's extra action as one more attack less a lost turn when lethargy is likely, a push as the melee it denies, and a teleport as the Opportunity Attacks it avoids, spends a Disengage only to step out of melee without provoking, gives other unscored effects no value, reads Advantage, Disadvantage and automatic save failures from the same sources the engine rolls with"));
        assert!(!html.contains("gives buffs"));
    }

    #[test]
    fn a_monster_takes_a_policy_opportunity_attack_on_a_caster_stepping_out() {
        let mut rat = fixture("giant-rat");
        rat.hit_points.average = 200;
        let s = spec(rat, vec![5], 20);
        let logs: Vec<String> = (0..20).map(|i| replay_fight(&s, fight_index(5, i, 20)).unwrap().log.unwrap()).collect();
        let all = logs.join("\n");
        assert!(all.contains("    giant-rat: Opportunity Attack on standard-caster-05 (bite, expected "), "no Opportunity Attack fired");
        assert!(all.contains("OPPORTUNITY ATTACK giant-rat on standard-caster-05 (reaction)"));
        let lines: Vec<&str> = all.lines().collect();
        for pair in lines.windows(2) {
            assert!(!(pair[0].contains("holds its reaction against") && pair[1].contains("may use an Opportunity Attack")), "{pair:?}");
        }
    }

    #[test]
    fn an_engaged_striker_shooting_the_ogre_names_the_close_combat_source() {
        let s = spec(fixture("ogre"), vec![1], 10);
        let all: String = (0..10).map(|i| replay_fight(&s, fight_index(1, i, 10)).unwrap().log.unwrap()).collect::<Vec<_>>().join("\n");
        assert!(
            all.lines().any(|l| l.trim_start().starts_with("Standard Striker (Level 1) attacks Ogre: ") && l.ends_with(" (Disadvantage: ranged attack in close combat)")),
            "no engaged striker shot"
        );
    }

    /// An ogre with 400 HP that the standard caster's spells can't hurt or control, so it ranks
    /// another PC first and the caster hastes.
    fn hasting_ogre() -> StatBlock {
        use crate::stat_block::{Condition, DamageType};
        let mut ogre = fixture("ogre");
        ogre.hit_points.average = 400;
        ogre.damage_immunities = vec![DamageType::Fire, DamageType::Force, DamageType::Thunder, DamageType::Lightning, DamageType::Cold];
        ogre.condition_immunities = vec![Condition::Charmed, Condition::Incapacitated, Condition::Paralyzed, Condition::Unconscious];
        ogre
    }

    fn turn_log(state: &mut EncounterState, actor: &str) -> String {
        state.active_turn = Some(actor.into());
        let mut log = Log::new(true);
        let mut damage = 0;
        take_turn(state, actor, &PolicyConstants::default(), &mut log, &mut damage);
        log.finish().unwrap()
    }

    /// The level 5 caster takes its turn against the hasting ogre and hastes the striker.
    fn striker_hasted_by_the_caster() -> EncounterState {
        let mut state = level_five_fight(hasting_ogre());
        let log = turn_log(&mut state, "standard-caster-05");
        assert!(log.contains("DECISION standard-caster-05 action: haste -> standard-striker-05 | reason: haste on standard-striker-05 (+2 AC"), "{log}");
        state
    }

    #[test]
    fn a_hasted_striker_makes_one_extra_attack_per_turn_and_never_a_multiattack() {
        let mut state = striker_hasted_by_the_caster();
        let log = turn_log(&mut state, "standard-striker-05");
        let extras: Vec<&str> = log.lines().filter(|l| l.contains("DECISION standard-striker-05 extra action:")).collect();
        assert_eq!(extras.len(), 1, "{log}");
        assert!(extras[0].contains("extra action: longbow ") || extras[0].contains("extra action: shortsword "), "{log}");
        assert!(log.contains("standard-striker-05 uses its extra action"), "{log}");
        assert!(!log.contains("extra action: multiattack"), "{log}");
    }

    #[test]
    fn when_haste_ends_the_striker_loses_its_next_turn() {
        let mut state = striker_hasted_by_the_caster();
        let events = engine::end_concentration(&mut state, &["standard-caster-05".to_string()]).unwrap();
        assert!(events.iter().any(|e| e.message == "haste ends on standard-striker-05"), "{events:?}");
        let log = turn_log(&mut state, "standard-striker-05");
        assert!(log.contains("DECISION standard-striker-05 action: no legal plan"), "{log}");
        assert!(!log.contains("extra action"), "{log}");
    }

    #[test]
    fn a_failed_extra_action_is_reported_as_a_lost_extra_action() {
        let mut s = spec(hasting_ogre(), vec![5], 6);
        for pc in s.party.get_mut(&5).unwrap().iter_mut().filter(|b| b.id == "standard-striker-05") {
            for a in pc.actions.iter_mut() {
                set_damage_dice(a, "70");
            }
        }
        let report = run(&s).unwrap();
        let rows = failure_rows(&report);
        assert!(rows.iter().any(|r| r.contains("the extra action was lost")), "{rows:?}");
    }

    #[test]
    fn replay_command_quotes_the_invocation_and_names_the_level_for_partial_parties() {
        let mut s = spec(fixture("ogre"), vec![1], 4);
        assert_eq!(replay_command(&s, 2), "bench batch ogre --seed 42 --fight 2 --fights 4");
        s.invocation = Some(Invocation {
            monster: "ogre".into(),
            party: Some("standard".into()),
            assumptions_file: None,
            assume: vec![],
            assume_reason: None,
            spells: vec![],
        });
        assert_eq!(replay_command(&s, 2), "bench batch ogre --seed 42 --fight 2 --fights 4 --party standard");
        s.invocation = Some(Invocation {
            monster: "brews/my ogre.json".into(),
            party: Some("mine".into()),
            assumptions_file: Some("a.json".into()),
            assume: vec!["abilities.x=ignored".into()],
            assume_reason: Some("the DM's call".into()),
            spells: vec![],
        });
        s.party.retain(|&l, _| l == 3);
        s.party_name = "mine".into();
        assert_eq!(
            replay_command(&s, 9),
            r"bench batch 'brews/my ogre.json' --seed 42 --fight 9 --fights 4 --party mine --levels 3 --assumptions a.json --assume abilities.x=ignored --assume-reason 'the DM'\''s call'"
        );
    }

    #[test]
    fn unresolved_abilities_refuse_and_assumptions_clear_them() {
        let mut monster = fixture("ogre");
        monster.actions[0].agent_clauses = vec!["Something unusual happens.".into()];
        monster.actions[0].default_resolution = None;
        let id = monster.actions[0].id.clone();
        let mut s = spec(monster, vec![1], 1);
        assert_eq!(run(&s).unwrap_err(), BatchError::Unresolved(vec![id.clone()]));
        s.assumptions.push(StandingAssumption { path: format!("abilities.{id}"), value: "ignored".into(), reason: "test".into() });
        let report = run(&s).unwrap();
        assert!(report.summary.findings.iter().any(|f| f.ability_id == id && f.kind == "ignored"));
    }

    fn assume(spec: &mut BatchSpec, id: &str, value: &str) {
        spec.assumptions.push(StandingAssumption { path: format!("abilities.{id}"), value: value.into(), reason: "test".into() });
    }

    fn invalid(err: BatchError) -> String {
        match err {
            BatchError::Invalid(m) => m,
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn an_assumption_on_an_ability_with_nothing_to_resolve_is_refused() {
        for value in ["ignored", "once per fight"] {
            let mut s = spec(fixture("ogre"), vec![1], 1);
            assume(&mut s, "greatclub", value);
            let message = invalid(run(&s).unwrap_err());
            assert!(message.contains("`abilities.greatclub` names Ogre's Greatclub, a `modeled` ability with no agent clauses"), "{message}");
            assert!(message.ends_with("To fight without it, edit a copy of the stat block."), "{message}");
            assert!(invalid(replay_fight(&s, 0).unwrap_err()).contains("edit a copy"));
        }
        let mut s = spec(fixture("ogre"), vec![1], 1);
        s.monster.actions[0].kind = AbilityKind::Inert;
        assume(&mut s, "greatclub", "ignored");
        assert!(invalid(run(&s).unwrap_err()).contains("a `inert` ability"));
        s.assumptions.clear();
        s.monster.actions[0].kind = AbilityKind::PartlyModeled;
        assume(&mut s, "greatclub", "ignored");
        assert!(invalid(run(&s).unwrap_err()).contains("a `partly_modeled` ability with no agent clauses"));
    }

    #[test]
    fn an_assumption_naming_no_ability_is_refused_naming_the_monster() {
        let mut s = spec(fixture("ogre"), vec![1], 1);
        assume(&mut s, "no-such-ability", "ignored");
        assert_eq!(invalid(run(&s).unwrap_err()), "`abilities.no-such-ability` names no ability of Ogre");
        let mut s = spec(fixture("ogre"), vec![1], 1);
        assume(&mut s, "spells.x.agent_clauses.0", "ignored");
        assert!(invalid(run(&s).unwrap_err()).contains("names no ability"));
    }

    #[test]
    fn an_assumption_with_something_to_resolve_is_accepted() {
        let mut s = spec(fixture("mage"), vec![1], 1);
        assume(&mut s, "spellcasting", "ignored");
        assert!(run(&s).is_ok(), "an unmodeled ability with a default_resolution");
        let mut s = spec(fixture("ogre"), vec![1], 1);
        s.monster.actions[0].kind = AbilityKind::PartlyModeled;
        s.monster.actions[0].agent_clauses = vec!["Something unusual happens.".into()];
        s.monster.actions[0].default_resolution = None;
        assume(&mut s, "greatclub", "ignored");
        assert!(run(&s).is_ok(), "a partly modeled ability with clauses");
    }

    #[test]
    fn ignored_on_a_partly_modeled_ability_says_only_the_clauses_are_left_out() {
        let mut s = spec(fixture("ogre"), vec![1], 1);
        s.monster.actions[0].kind = AbilityKind::PartlyModeled;
        s.monster.actions[0].agent_clauses = vec!["Something unusual happens.".into()];
        s.monster.actions[0].default_resolution = None;
        assume(&mut s, "greatclub", "ignored");
        let report = run(&s).unwrap();
        let f = report.summary.findings.iter().find(|f| f.ability_id == "greatclub").unwrap();
        assert_eq!(f.kind, "ignored");
        assert_eq!(f.note, "Modeled effects run; agent judgment left out: Something unusual happens.");
        let html = render_html(&report.summary);
        assert!(html.contains("Left out by assumption:") && !html.contains("Ignored by assumption"));
        let mut s = spec(fixture("mage"), vec![1], 1);
        assume(&mut s, "spellcasting", "ignored");
        let f = run(&s).unwrap().summary.findings.into_iter().find(|f| f.ability_id == "spellcasting").unwrap();
        assert_eq!((f.kind.as_str(), f.note.as_str()), ("ignored", "Resolved by standing assumption: ignored."));
    }

    #[test]
    fn the_cr_curve_assumptions_pass_the_ability_check_on_every_fixture() {
        for monster in baseline::embedded_fixtures().unwrap() {
            let (_, assumptions) = baseline::ignoring_unresolved(&monster);
            let (_, resolutions) = resolve_assumptions(&assumptions).unwrap();
            check_ability_assumptions(&monster, &resolutions).unwrap_or_else(|e| panic!("{}: {e}", monster.id));
        }
    }

    #[test]
    fn an_upcast_with_an_unapplied_clause_warns() {
        let mut monster = fixture("ogre");
        monster.actions.push(AbilityEntry {
            id: "dominate-person".into(),
            name: "Dominate Person".into(),
            desc: None,
            kind: AbilityKind::Modeled,
            effects: vec![crate::effect::Effect::Cast(crate::effect::Cast {
                spell_id: "dominate-person".into(),
                slot_level: Some(6),
                upcast: true,
            })],
            agent_clauses: vec![],
            default_resolution: None,
            usage: None,
            trigger: None,
        });
        let report = run(&spec(monster, vec![1], 1)).unwrap();
        let expected = "Spell `dominate-person` at level 6: Your Concentration can last longer with a spell slot of level 6 (up to 10 minutes), 7 (up to 1 hour), or 8+ (up to 8 hours) is not applied; results may understate this monster.";
        assert_eq!(
            report
                .summary
                .warnings
                .iter()
                .filter(|w| *w == expected)
                .count(),
            1,
            "{:?}",
            report.summary.warnings
        );
        assert!(run(&spec(fixture("ogre"), vec![1], 1))
            .unwrap()
            .summary
            .warnings
            .iter()
            .all(|w| !w.contains("is not applied")));
    }

    fn set_damage_dice(entry: &mut AbilityEntry, dice: &str) {
        let Some(crate::effect::Effect::Attack(attack)) = entry.effects.first_mut() else { panic!("{} is not an attack", entry.id) };
        attack.damage[0].dice = dice.into();
        attack.modifier = 30;
    }

    fn failure_rows(report: &BatchReport) -> Vec<&String> {
        report.summary.warnings.iter().filter(|w| w.contains(" failed ")).collect()
    }

    fn failure_lines_in_every_fight(s: &BatchSpec) -> usize {
        s.levels
            .iter()
            .flat_map(|&l| (0..s.fights).map(move |i| fight_index(l, i, s.fights)))
            .map(|index| replay_fight(s, index).unwrap().log.unwrap())
            .map(|log| log.lines().filter(|l| l.contains("plan failed")).count())
            .sum()
    }

    #[test]
    fn an_action_that_always_errors_warns_once_with_its_count() {
        let mut ogre = fixture("ogre");
        ogre.actions.retain(|a| a.id == "greatclub");
        set_damage_dice(&mut ogre.actions[0], "70");
        let s = spec(ogre, vec![1], 4);
        let report = run(&s).unwrap();
        assert_eq!(report.summary.levels[0].fights, 4);
        let warnings = failure_rows(&report);
        assert_eq!(warnings.len(), 1, "{:?}", report.summary.warnings);
        let failures = failure_lines_in_every_fight(&s);
        assert!(failures > 0);
        assert!(
            warnings[0].starts_with(&format!("Ogre: Greatclub failed {failures} times (invalid dice expression 70); ")),
            "{}",
            warnings[0]
        );
    }

    #[test]
    fn two_errors_on_one_action_give_two_warnings() {
        let mut ogre = fixture("ogre");
        set_damage_dice(&mut ogre.actions[0], "70");
        set_damage_dice(&mut ogre.actions[1], "71");
        let multiattack: AbilityEntry = serde_json::from_value(serde_json::json!({
            "id": "multiattack", "name": "Multiattack", "kind": "modeled",
            "effects": [{"multiattack": {"steps": [{"action": {"action_id": "javelin", "count": 1}}, {"action": {"action_id": "greatclub", "count": 1}}]}}]
        }))
        .unwrap();
        ogre.actions = vec![multiattack, ogre.actions[0].clone(), ogre.actions[1].clone()];
        ogre.actions[1].kind = AbilityKind::Inert;
        ogre.actions[2].kind = AbilityKind::Inert;
        let report = run(&spec(ogre, vec![1, 2, 3], 4)).unwrap();
        let warnings = failure_rows(&report);
        for dice in ["70", "71"] {
            let wanted = "Ogre: Multiattack failed ";
            let hits = warnings.iter().filter(|w| w.starts_with(wanted) && w.contains(&format!("(invalid dice expression {dice})"))).count();
            assert_eq!(hits, 1, "{warnings:?}");
        }
    }

    #[test]
    fn a_reaction_that_errors_is_blamed_on_its_reactor() {
        let mut ogre = fixture("ogre");
        ogre.actions.retain(|a| a.id == "greatclub");
        set_damage_dice(&mut ogre.actions[0], "70");
        let report = run(&spec(ogre, vec![3, 4], 8)).unwrap();
        let rows = failure_rows(&report);
        assert!(rows.iter().all(|w| w.starts_with("Ogre: Greatclub failed ")), "{rows:?}");
        assert!(
            rows.iter().any(|w| w.contains(" as a reaction during another creature's action (invalid dice expression 70); ")),
            "{rows:?}"
        );
    }

    #[test]
    fn a_failed_legendary_action_loses_the_legendary_action() {
        let mut ogre = fixture("ogre");
        let mut tail = ogre.actions[0].clone();
        tail.id = "tail".into();
        tail.name = "Tail".into();
        set_damage_dice(&mut tail, "70");
        ogre.legendary_actions.push(tail);
        ogre.legendary_uses_per_round = 1;
        let report = run(&spec(ogre, vec![5], 4)).unwrap();
        let rows = failure_rows(&report);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].starts_with("Ogre: Tail failed ") && rows[0].ends_with("; the legendary action was lost each time"), "{}", rows[0]);
    }

    #[test]
    fn a_plan_whose_recomputed_plan_also_fails_lost_the_action() {
        let mut ogre = fixture("ogre");
        ogre.actions[0].id = "big-club".into();
        ogre.actions[0].name = "Big Club".into();
        ogre.actions[0].usage = Some(crate::effect::Usage::PerDay { uses: 1, group: None });
        set_damage_dice(&mut ogre.actions[0], "70");
        set_damage_dice(&mut ogre.actions[1], "71");
        if let Some(crate::effect::Effect::Attack(attack)) = ogre.actions[0].effects.first_mut() {
            attack.damage[0].modifier = 40;
        }
        let report = run(&spec(ogre, vec![1], 4)).unwrap();
        let rows = failure_rows(&report);
        let big = rows.iter().find(|w| w.starts_with("Ogre: Big Club failed ")).unwrap_or_else(|| panic!("{rows:?}"));
        assert!(big.ends_with("; the action was lost each time"), "{rows:?}");
    }

    #[test]
    fn each_row_tail_says_what_followed_the_failures() {
        let failure = |action: &str, lost: bool, during: &'static str, reactor: bool| PlanFailure {
            combatant: "Ogre".into(),
            role_keyed: false,
            action: action.into(),
            error: "boom".into(),
            during,
            as_reaction: reactor,
            lost,
        };
        let result = FightResult {
            level: 1,
            index: 0,
            seed: 0,
            outcome: Outcome::PartyWin,
            rounds: 1,
            monster_damage: 0,
            pc_deaths: 0,
            log: None,
            plan_failures: vec![
                failure("Club", true, "action", false),
                failure("Club", false, "action", false),
                failure("Club", true, "action", false),
                failure("Shove", false, "bonus action", false),
                failure("Club", true, "action", true),
            ],
            party_casts: BTreeMap::new(),
        };
        assert_eq!(
            plan_failure_warnings(&[result]),
            [
                "Ogre: Club failed 3 times (boom); the action was lost 2 times and a recomputed plan ran the other time",
                "Ogre: Club failed once as a reaction during another creature's action (boom); the action was lost each time",
                "Ogre: Shove failed once (boom); a recomputed plan ran instead each time",
            ]
        );
    }

    fn break_longbow(block: &mut StatBlock) {
        let bow = block.actions.iter_mut().find(|a| a.id == "longbow").unwrap();
        set_damage_dice(bow, "70");
    }

    fn broken_striker_rows(levels: Vec<u8>, edit: impl Fn(&mut Party)) -> Vec<String> {
        let mut s = spec(fixture("ogre"), levels.clone(), 20);
        for l in &levels {
            s.party.get_mut(l).unwrap().iter_mut().filter(|b| b.id.contains("striker")).for_each(break_longbow);
        }
        edit(&mut s.party);
        failure_rows(&run(&s).unwrap()).into_iter().cloned().collect()
    }

    #[test]
    fn a_broken_party_role_is_one_row_across_levels() {
        let rows = broken_striker_rows(vec![3, 4, 5], |_| {});
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].starts_with("Striker (levels 3-5): Longbow failed "), "{rows:?}");
        assert!(rows[0].contains("(invalid dice expression 70)"), "{rows:?}");
    }

    #[test]
    fn two_members_of_a_role_keep_their_names() {
        let rows = broken_striker_rows(vec![3], |party| {
            let mut extra = party[&3].iter().find(|b| b.id.contains("striker")).unwrap().clone();
            extra.id = "extra-striker-03".into();
            extra.name = "Extra Striker".into();
            party.get_mut(&3).unwrap().push(extra);
        });
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert!(rows.iter().any(|r| r.starts_with("Standard Striker (Level 3): Longbow failed ")), "{rows:?}");
        assert!(rows.iter().any(|r| r.starts_with("Extra Striker: Longbow failed ")), "{rows:?}");
    }

    #[test]
    fn a_member_naming_no_role_keeps_its_name() {
        let rows = broken_striker_rows(vec![3], |party| {
            let members = party.get_mut(&3).unwrap();
            let striker = members.iter_mut().find(|b| b.id.contains("striker")).unwrap();
            striker.id = "archer-03".into();
        });
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].starts_with("Standard Striker (Level 3): Longbow failed "), "{rows:?}");
    }

    #[test]
    fn ids_in_error_text_become_labels_on_whole_tokens() {
        let labels = |pairs: &[(&str, &str, bool)]| pairs.iter().map(|&(a, b, c)| (a.to_string(), b.to_string(), c)).collect::<Vec<_>>();
        let l = labels(&[("standard-striker-05-1", "Striker", true), ("standard-striker-05-10", "Other", false), ("ogre", "Ogre", false)]);
        assert_eq!(replace_ids("standard-striker-05-1 cannot act", &l), "Striker cannot act");
        assert_eq!(replace_ids("standard-striker-05-10 cannot act", &l), "Other cannot act");
        assert_eq!(replace_ids("(standard-striker-05-1, ogre)", &l), "(Striker, Ogre)");
        assert_eq!(replace_ids("x-standard-striker-05-1 and standard-striker-05-1x and ogres", &l), "x-standard-striker-05-1 and standard-striker-05-1x and ogres");
        assert_eq!(replace_ids("no ids here", &l), "no ids here");
    }

    #[test]
    fn level_lists_are_compact_ascending_ranges() {
        let list = |v: &[u8]| level_list(&v.iter().copied().collect());
        assert_eq!(list(&[5]), "level 5");
        assert_eq!(list(&[3, 4, 5]), "levels 3-5");
        assert_eq!(list(&[10, 1, 2, 3, 4, 7, 9]), "levels 1-4, 7, 9-10");
    }

    #[test]
    fn labels_resolve_roles_only_for_unique_party_members() {
        let mut s = spec(fixture("ogre"), vec![3], 1);
        let extra = {
            let mut e = s.party[&3].iter().find(|b| b.id.contains("striker")).unwrap().clone();
            e.id = "extra-striker-03".into();
            e.name = "Extra Striker".into();
            e
        };
        let party = s.party.get_mut(&3).unwrap();
        party.push(extra);
        let mut entrants = vec![Entrant { stat_block: s.monster.clone(), side: MONSTER_SIDE.into(), band: RangeBand::Near }];
        for pc in &s.party[&3] {
            entrants.push(Entrant { stat_block: pc.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near });
        }
        let (state, _) = live::start(StartSpec {
            id: "labels".into(),
            origin_directory: String::new(),
            entrants,
            seed: 1,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: s.lighting,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![],
            pre_casts: vec![],
        })
        .unwrap();
        let labels = failure_labels(&state);
        let label_of = |needle: &str| labels.iter().find(|(id, _, _)| id.contains(needle)).map(|(_, l, r)| (l.as_str(), *r)).unwrap();
        assert_eq!(label_of("defender"), ("Defender", true));
        assert_eq!(label_of("caster"), ("Caster", true));
        assert_eq!(label_of("standard-striker"), ("Standard Striker (Level 3)", false));
        assert_eq!(label_of("extra-striker"), ("Extra Striker", false));
        assert_eq!(label_of("ogre"), ("Ogre", false));
    }

    #[test]
    fn a_clean_batch_has_no_plan_failure_warning() {
        let report = run(&spec(fixture("ogre"), vec![1, 2], 4)).unwrap();
        assert_eq!(failure_rows(&report), Vec::<&String>::new());
    }

    #[test]
    fn skipped_defaults_warn() {
        let mut monster = fixture("ogre");
        monster.traits.push(AbilityEntry {
            id: "odd-aura".into(),
            name: "Odd Aura".into(),
            desc: None,
            kind: AbilityKind::Unmodeled,
            effects: vec![],
            agent_clauses: vec![],
            default_resolution: Some(DefaultResolution::Skipped),
            usage: None,
            trigger: None,
        });
        let report = run(&spec(monster, vec![1], 1)).unwrap();
        assert!(report.summary.warnings.iter().any(|w| w.contains("Odd Aura")));
        assert!(report.html.contains("Skipped mechanic"));
    }

    #[test]
    fn no_provoke_and_disengage_abilities_are_not_called_unmodeled() {
        let mut monster = fixture("goblin-warrior");
        monster.traits.push(AbilityEntry {
            id: "flyby".into(),
            name: "Flyby".into(),
            desc: None,
            kind: AbilityKind::Modeled,
            effects: vec![crate::effect::Effect::NoProvoke],
            agent_clauses: vec![],
            default_resolution: None,
            usage: None,
            trigger: None,
        });
        let mut s = spec(monster, vec![1], 1);
        s.assumptions = baseline::ignoring_unresolved(&s.monster).1;
        let report = run(&s).unwrap();
        let kind = |id: &str| report.summary.findings.iter().find(|f| f.ability_id == id).map(|f| f.kind.as_str());
        assert_eq!((kind("flyby"), kind("nimble-escape")), (None, Some("ignored")));
        assert!(!report.summary.warnings.iter().any(|w| w.contains("Flyby") || w.contains("Nimble Escape")), "{:?}", report.summary.warnings);
        let log = replay_fight(&s, fight_index(1, 0, 1)).unwrap().log.unwrap();
        assert!(!log.contains("Skipped mechanic warning"), "{log}");
    }

    /// An assassin engaged with a level 5 defender on its own turn.
    fn engaged_assassin() -> EncounterState {
        let mut assassin = fixture("assassin");
        assassin.bonus_actions.iter_mut().for_each(|a| a.agent_clauses.clear());
        let defender = standard_party().unwrap()[&5][0].clone();
        let entrants = vec![
            Entrant { stat_block: assassin, side: MONSTER_SIDE.into(), band: RangeBand::Near },
            Entrant { stat_block: defender, side: PARTY_SIDE.into(), band: RangeBand::Near },
        ];
        let start = StartSpec {
            id: "t".into(),
            origin_directory: String::new(),
            entrants,
            seed: 1,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![],
            pre_casts: vec![],
        };
        let (mut state, _) = live::start(start).unwrap();
        state.reactions.decider = ReactionDecider::Policy(PolicyConstants::default());
        let ids: Vec<String> = state.combatants.iter().map(|c| c.id.clone()).collect();
        for (a, b) in [(0, 1), (1, 0)] {
            state.combatants[a].engagement.push(ids[b].clone());
            state.combatants[a].ranges.insert(ids[b].clone(), RangeBand::Engaged);
        }
        state.active_turn = Some(ids[0].clone());
        state
    }

    #[test]
    fn the_assassin_disengages_with_cunning_action_before_it_steps_out() {
        let mut state = engaged_assassin();
        let constants = PolicyConstants::default();
        let plan = tactics::choose(&state, "assassin", Section::Action, &constants).unwrap();
        assert_eq!(plan.disengage, Some(tactics::DisengageBy::Bonus("cunning-action".into())), "{}", plan.reason);
        assert!(plan.reason.contains("steps out of melee, cunning-action avoids"), "{}", plan.reason);
        let events = execute(&mut state, &plan).unwrap();
        assert_eq!(events[0].message, "assassin uses Cunning Action to Disengage");
        assert!(events.iter().all(|e| e.kind != "opportunity_attack" && e.kind != "reaction_window"), "{events:?}");
        assert!(tactics::choose(&state, "assassin", Section::Bonus, &constants).is_none(), "the bonus action is spent");
    }

    #[test]
    fn a_disengage_spent_before_a_failed_plan_leaves_a_free_step_out() {
        let mut state = engaged_assassin();
        let constants = PolicyConstants::default();
        let mut plan = tactics::choose(&state, "assassin", Section::Action, &constants).unwrap();
        plan.movement.iter_mut().for_each(|m| m.feet = 0);
        let (spent, _) = execute(&mut state, &plan).unwrap_err();
        assert_eq!(spent.iter().map(|e| e.message.as_str()).collect::<Vec<_>>(), ["assassin uses Cunning Action to Disengage"], "the failed plan still reports the Disengage it spent");
        let economy = &state.combatants[0].action_economy;
        assert!(economy.disengaged && economy.bonus_action_used);
        let retry = tactics::choose(&state, "assassin", Section::Action, &constants).unwrap();
        assert_eq!(retry.disengage, None);
        assert!(!retry.movement.is_empty() && !retry.reason.contains("opportunity damage"), "{}", retry.reason);
        assert!(execute(&mut state, &retry).is_ok());
    }


    #[test]
    fn a_restrained_creature_with_nothing_in_reach_spends_its_action_to_escape() {
        let mut state = engaged_assassin();
        let block = state.stat_blocks.iter_mut().find(|s| s.id == "assassin").unwrap();
        block.stat_block.actions.retain(|a| !a.id.contains("crossbow"));
        for c in state.combatants.iter_mut() {
            c.engagement.clear();
            c.ranges.values_mut().for_each(|b| *b = RangeBand::Near);
        }
        state.combatants[0].conditions.push(crate::encounter::ConditionInstance {
            condition: crate::stat_block::Condition::Restrained,
            duration: crate::effect::Duration::Permanent,
            source: None,
            ends_on_damage: false,
            started_round: 0,
            source_ability: None,
            zone: None, escape: Some(crate::effect::Escape { check: crate::effect::EscapeCheck::Best, dc: crate::effect::EscapeDc::Fixed(1) }),
        });
        let mut log = Log::new(true);
        let mut damage = 0;
        take_turn(&mut state, "assassin", &PolicyConstants::default(), &mut log, &mut damage);
        let log = log.finish().unwrap();
        assert!(log.contains("DECISION assassin action: escape restrained"), "{log}");
        assert!(log.contains("assassin succeeds to escape restrained"), "{log}");
        assert!(state.combatants[0].conditions.is_empty());
    }

    fn hexing_ogre_turn() -> (EncounterState, String) {
        let mut monster = fixture("ogre");
        monster.bonus_actions.push(serde_json::from_value(serde_json::json!({"id": "curse", "name": "curse", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "hex", "slot_level": 1, "upcast": false}}]})).unwrap());
        let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
        entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
        let start = StartSpec {
            id: "t".into(),
            origin_directory: String::new(),
            entrants,
            seed: 1,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![],
            pre_casts: vec![],
        };
        let (mut state, _) = live::start(start).unwrap();
        let ogre = state.combatants[0].id.clone();
        state.active_turn = Some(ogre.clone());
        let mut log = Log::new(true);
        let mut damage = 0;
        take_turn(&mut state, &ogre, &PolicyConstants::default(), &mut log, &mut damage);
        (state, log.finish().unwrap())
    }

    #[test]
    fn a_bonus_plan_that_casts_a_mark_runs_before_the_action_and_its_hit_carries_the_rider() {
        let (state, log) = hexing_ogre_turn();
        let bonus = log.find("DECISION ogre bonus action: curse").unwrap_or_else(|| panic!("no mark cast:\n{log}"));
        let action = log.find("DECISION ogre action:").unwrap();
        assert!(bonus < action, "the mark is cast first:\n{log}");
        assert!(state.active_modifiers.iter().any(|m| m.source_ability.as_deref() == Some("hex")), "{log}");
        let attack = log.find("Ogre attacks").unwrap();
        assert!(log.contains(" Necrotic damage to Ogre's hit on "), "the hit carries the mark's rider:\n{log}");
        assert!(attack > bonus);
    }

    fn plan_casting(spell: &str, slot: Option<u8>, given: usize) -> (EncounterState, Result<(), String>) {
        let mut monster = fixture("ogre");
        monster.actions.push(serde_json::from_value(serde_json::json!({"id": "rite", "name": "rite", "kind": "modeled",
            "effects": [{"cast": {"spell_id": spell, "slot_level": slot, "upcast": false}}]})).unwrap());
        let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
        entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
        let start = StartSpec {
            id: "t".into(),
            origin_directory: String::new(),
            entrants,
            seed: 1,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![],
            pre_casts: vec![],
        };
        let (mut state, _) = live::start(start).unwrap();
        let ids: Vec<String> = state.combatants.iter().map(|c| c.id.clone()).collect();
        state.active_turn = Some(ids[0].clone());
        let plan = tactics::Plan {
            actor_id: ids[0].clone(),
            section: Section::Action,
            action_id: "rite".into(),
            targets: ids[1..=given].to_vec(),
            movement: vec![],
            picks: vec![],
            expected_damage: 0.0,
            control: 0.0,
            survival: 0.0,
            score: 0.0,
            reason: String::new(),
            resource: None,
            area: None,
            disengage: None,
        };
        let result = execute(&mut state, &plan).map(|_| ()).map_err(|(_, error)| error.to_string());
        (state, result)
    }

    /// Fights with no summon draw exactly as they did before summons existed (ADR 0026).
    /// The line was captured at the commit before the summon work.
    #[test]
    fn a_fight_with_no_summon_draws_as_it_did_before_summons() {
        let results = run_fights(&spec(fixture("ogre"), vec![1, 2], 8)).unwrap();
        let line: Vec<String> = results.iter().map(|f| format!("{:?}/{}/{}/{}", f.outcome, f.rounds, f.monster_damage, f.pc_deaths)).collect();
        assert_eq!(line.join(" "), "PartyWin/2/0/0 PartyWin/6/38/1 PartyWin/4/17/0 PartyWin/4/19/0 PartyWin/4/23/0 PartyWin/3/38/0 PartyWin/6/41/0 PartyWin/4/26/0 PartyWin/4/19/0 PartyWin/3/26/0 PartyWin/5/18/0 PartyWin/3/0/0 PartyWin/4/33/0 PartyWin/4/22/0 PartyWin/4/9/0 PartyWin/4/9/0");
    }

    /// A fresh live fight of `monster` against the level 5 standard party.
    fn level_five_fight(monster: StatBlock) -> EncounterState {
        let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
        entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
        let start = StartSpec {
            id: "t".into(),
            origin_directory: String::new(),
            entrants,
            seed: 1,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![],
            pre_casts: vec![],
        };
        live::start(start).unwrap().0
    }

    fn fight_with_a_summon(summoned_side: &str) -> EncounterState {
        let mut state = level_five_fight(fixture("ogre"));
        let mut summon = state.combatants.iter().find(|c| c.side_id == summoned_side).unwrap().clone();
        summon.id = "wolf".into();
        summon.name = "Wolf".into();
        summon.summon = Some(crate::encounter::SummonLink {
            summoner: summon_owner(&state, summoned_side),
            spell_id: "conjure_animals".into(),
            command: crate::summon::SummonCommand::Free,
            commanded: false,
        });
        state.combatants.push(summon);
        state
    }

    fn summon_owner(state: &EncounterState, side: &str) -> String {
        state.combatants.iter().find(|c| c.side_id == side).unwrap().id.clone()
    }

    fn knock_out_all_but_summons(state: &mut EncounterState, side: &str) {
        for c in state.combatants.iter_mut().filter(|c| c.side_id == side && c.summon.is_none()) {
            c.end_state = EndState::Dead;
        }
    }

    fn bound_summon_turn(commanded: bool) -> (EncounterState, String) {
        let mut state = fight_with_a_summon(MONSTER_SIDE);
        let wolf = state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap();
        let link = wolf.summon.as_mut().unwrap();
        link.command = crate::summon::SummonCommand::BonusAction;
        link.commanded = commanded;
        state.active_turn = Some("wolf".into());
        let mut log = Log::new(true);
        let mut damage = 0;
        take_turn(&mut state, "wolf", &PolicyConstants::default(), &mut log, &mut damage);
        let log = log.finish().unwrap();
        (state, log)
    }

    #[test]
    fn a_caster_casts_a_summon_spell_over_nothing_and_its_summon_joins_the_fight() {
        let mut monster = fixture("ogre");
        let mut wolf = fixture("ogre");
        wolf.id = "wolf".into();
        wolf.name = "Wolf".into();
        monster.actions = vec![serde_json::from_value(serde_json::json!({"id": "rite", "name": "rite", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "pack", "slot_level": null, "upcast": false}}]})).unwrap()];
        let spell: crate::spell::SpellEffect = serde_json::from_value(serde_json::json!({"id": "pack", "name": "pack", "level": 0, "casting_time": "action",
            "concentration": false, "source": "homebrew", "pasted_source": "x",
            "effects": [{"summon": {"count": 1, "command": "free", "stat_block": wolf}}]})).unwrap();
        let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
        entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
        let start = StartSpec {
            id: "t".into(),
            origin_directory: String::new(),
            entrants,
            seed: 1,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![spell],
            pre_casts: vec![],
        };
        let (mut state, _) = live::start(start).unwrap();
        let ogre = state.combatants.iter().find(|c| c.side_id == MONSTER_SIDE).unwrap().id.clone();
        state.active_turn = Some(ogre.clone());
        let mut log = Log::new(true);
        let mut damage = 0;
        take_turn(&mut state, &ogre, &PolicyConstants::default(), &mut log, &mut damage);
        let log = log.finish().unwrap();
        assert!(log.contains("summons 1,"), "{log}");
        let wolf = state.combatants.iter().find(|c| c.summon.is_some()).expect("the summon joined");
        assert_eq!(wolf.side_id, MONSTER_SIDE);
    }

    #[test]
    fn the_summoner_takes_the_command_bonus_action_and_its_summon_is_then_commanded() {
        let mut state = fight_with_a_summon(MONSTER_SIDE);
        let ogre = summon_owner(&state, MONSTER_SIDE);
        let link = state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().summon.as_mut().unwrap();
        link.command = crate::summon::SummonCommand::BonusAction;
        link.commanded = false;
        state.active_turn = Some(ogre.clone());
        let mut log = Log::new(true);
        let mut damage = 0;
        take_turn(&mut state, &ogre, &PolicyConstants::default(), &mut log, &mut damage);
        let log = log.finish().unwrap();
        assert!(log.contains("commands 1 summons"), "{log}");
        assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().summon.as_ref().unwrap().commanded, "{log}");
        assert!(state.combatants.iter().find(|c| c.id == ogre).unwrap().action_economy.bonus_action_used, "{log}");
    }

    #[test]
    fn an_uncommanded_summon_dodges_and_a_commanded_one_attacks() {
        let (state, log) = bound_summon_turn(false);
        assert!(log.contains("Dodges: not commanded"), "{log}");
        assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().action_economy.action_used, "{log}");
        assert!(!log.contains("wolf attacks"), "{log}");
        let (state, log) = bound_summon_turn(true);
        assert!(!log.contains("Dodges"), "{log}");
        assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().action_economy.action_used, "{log}");
    }

    #[test]
    fn a_standing_summon_does_not_keep_its_side_in_the_fight() {
        let mut state = fight_with_a_summon(PARTY_SIDE);
        assert_eq!(decided(&state), None);
        knock_out_all_but_summons(&mut state, PARTY_SIDE);
        assert_eq!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().end_state, EndState::Active);
        assert_eq!(decided(&state), Some(Outcome::MonsterWin));

        let mut state = fight_with_a_summon(MONSTER_SIDE);
        knock_out_all_but_summons(&mut state, MONSTER_SIDE);
        assert_eq!(decided(&state), Some(Outcome::PartyWin));
    }

    #[test]
    fn a_summon_does_not_stand_in_for_a_party_role_in_the_failure_labels() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let template = state.combatants.iter().find(|c| c.side_id == PARTY_SIDE).unwrap();
        let labels = failure_labels(&state);
        let label = |id: &str| labels.iter().find(|(l, _, _)| l == id).unwrap().clone();
        let (_, name, is_role) = label(&template.id);
        assert!(is_role && name == name[..1].to_uppercase() + &name[1..], "{name}");
        assert_eq!(label("wolf"), ("wolf".into(), "Wolf".into(), false));
    }

    #[test]
    fn a_summons_damage_and_healing_credit_the_spell_that_made_it() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let event = |kind: &str, actor: &str, message: &str, damage: Option<i32>| EngineEvent {
            kind: kind.into(),
            message: message.into(),
            actor_id: Some(actor.into()),
            target_id: None,
            roll: None,
            total: None,
            damage,
            player_dice: false,
        };
        let caster = summon_owner(&state, PARTY_SIDE);
        let events = vec![
            event("cast", &caster, "Cleric casts conjure_animals", None),
            event("damage", "wolf", "Wolf bites Ogre", Some(7)),
            event("heal", "wolf", "Wolf regains 3 HP", None),
            event("damage", "wolf", "Wolf bites Ogre", Some(4)),
        ];
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        let tally = &log.casts["conjure_animals"];
        assert_eq!((tally.casts, tally.damage, tally.healing), (1, 11, 3));
        assert_eq!(log.casts.len(), 1);
    }

    #[test]
    fn a_repeats_damage_credits_the_spell_that_made_the_grant_with_no_new_cast() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let caster = summon_owner(&state, PARTY_SIDE);
        let event = |kind: &str, message: &str, damage: Option<i32>| EngineEvent {
            kind: kind.into(),
            message: message.into(),
            actor_id: Some(caster.clone()),
            target_id: None,
            roll: None,
            total: None,
            damage,
            player_dice: false,
        };
        let events = vec![event("repeat", "Cleric repeats spiritual-weapon", None), event("damage", "Cleric hits Ogre", Some(9))];
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        let tally = &log.casts["spiritual-weapon"];
        assert_eq!((tally.casts, tally.damage), (0, 9));
    }

    fn zone_event(kind: &str, actor: &str, message: &str, damage: Option<i32>) -> EngineEvent {
        EngineEvent {
            kind: kind.into(),
            message: message.into(),
            actor_id: Some(actor.into()),
            target_id: None,
            roll: None,
            total: None,
            damage,
            player_dice: false,
        }
    }

    #[test]
    fn a_zones_damage_and_healing_credit_the_spell_that_cast_it_with_no_new_cast() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let caster = summon_owner(&state, PARTY_SIDE);
        let events = vec![
            zone_event("end_turn", "ogre1", "ogre1 ends its turn", None),
            zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): end_turn for ogre1", None),
            zone_event("save", &caster, "ogre1 fails the save", None),
            zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8)),
            zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): end_turn for ogre2", None),
            zone_event("heal", &caster, "Cleric regains 3 HP", None),
            zone_event("damage", &caster, "ogre2 takes 5 damage", Some(5)),
        ];
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        let tally = &log.casts["spirit-guardians"];
        assert_eq!((tally.casts, tally.damage, tally.healing), (0, 13, 3));
        assert_eq!(log.casts.len(), 1);
    }

    #[test]
    fn a_zones_credit_ends_at_the_next_event_that_is_not_the_zones_own_effect() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let caster = summon_owner(&state, PARTY_SIDE);
        let events = vec![
            zone_event("cast", &caster, "Cleric casts bless", None),
            zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): start_turn for ogre1", None),
            zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8)),
            zone_event("start_turn", "ogre1", "ogre1 starts its turn", None),
            zone_event("damage", &caster, "ogre1 takes 2 damage", Some(2)),
            zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): start_turn for ogre2", None),
            zone_event("damage", &caster, "ogre2 takes 4 damage", Some(4)),
            zone_event("attack", &caster, "Cleric attacks ogre2", None),
            zone_event("damage", &caster, "Cleric hits ogre2", Some(6)),
        ];
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        assert_eq!(log.casts["spirit-guardians"].damage, 12, "the next turn event and the caster's attack end the span");
        assert_eq!(log.casts["bless"].damage, 8, "damage after the span falls back to the caster's own cast");
    }

    #[test]
    fn a_second_save_after_a_zone_firing_is_another_spells_and_ends_the_credit() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let caster = summon_owner(&state, PARTY_SIDE);
        let events = vec![
            zone_event("cast", &caster, "Cleric casts thunderwave", None),
            zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): enter for ogre1", None),
            zone_event("save", &caster, "ogre1 fails the save", None),
            zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8)),
            zone_event("save", &caster, "ogre2 fails the save", None),
            zone_event("damage", &caster, "ogre2 takes 6 damage", Some(6)),
        ];
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        assert_eq!(log.casts["spirit-guardians"].damage, 8);
        assert_eq!(log.casts["thunderwave"].damage, 6, "the pushing spell keeps the rest of its own damage");
    }

    #[test]
    fn a_zone_a_monster_bears_credits_no_party_spell() {
        let state = fight_with_a_summon(PARTY_SIDE);
        let monster = state.combatants.iter().find(|c| c.side_id != PARTY_SIDE).unwrap().id.clone();
        let events = vec![zone_event("zone", &monster, "ZONE spirit-guardians (zone-1): end_turn for Cleric", None), zone_event("damage", &monster, "Cleric takes 8 damage", Some(8))];
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        assert!(log.casts.is_empty());
    }

    #[test]
    fn a_plan_that_casts_past_the_target_cap_is_an_error() {
        let (state, result) = plan_casting("bless", None, 4);
        let error = result.unwrap_err();
        assert!(error.contains("casts bless at level 1, which takes 1 to 3 target ids; 4 given"), "{error}");
        assert!(!state.combatants[0].action_economy.action_used);
    }

    #[test]
    fn a_plan_that_casts_fly_is_held_to_one_id_at_level_3_and_two_at_level_4() {
        let refused = |slot: u8, given: usize| plan_casting("fly", Some(slot), given).1.unwrap_err();
        assert!(refused(3, 2).contains("casts fly at level 3, which takes 1 target id; 2 given"));
        assert!(refused(3, 0).contains("casts fly at level 3, which takes 1 target id; 0 given"));
        assert!(refused(4, 3).contains("casts fly at level 4, which takes 1 to 2 target ids; 3 given"));
        assert!(plan_casting("fly", Some(3), 1).1.is_ok() && plan_casting("fly", Some(4), 2).1.is_ok());
    }

    #[test]
    fn legendary_actions_spend_in_other_turns() {
        let mut monster = fixture("ogre");
        let mut tail = monster.actions[0].clone();
        tail.id = "tail".into();
        tail.name = "Tail".into();
        monster.legendary_actions.push(tail);
        monster.legendary_uses_per_round = 1;
        let s = spec(monster, vec![5], 1);
        let fight = replay_fight(&s, fight_index(5, 0, 1)).unwrap();
        let log = fight.log.unwrap();
        assert!(log.contains("legendary action: tail"), "{log}");
        assert!(log.contains("LEGENDARY ACTION ogre: Tail (1 of 1)"), "{log}");
    }

    #[test]
    fn the_creature_up_next_spends_before_its_budget_resets() {
        let mut monster = fixture("ogre");
        let mut tail = monster.actions[0].clone();
        tail.id = "tail".into();
        tail.name = "Tail".into();
        monster.legendary_actions.push(tail);
        monster.legendary_uses_per_round = 1;
        let s = spec(monster, vec![5], 1);
        let mut entrants = vec![Entrant { stat_block: s.monster.clone(), side: MONSTER_SIDE.into(), band: RangeBand::Near }];
        entrants.extend(s.party[&5].iter().map(|pc| Entrant { stat_block: pc.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
        let (mut state, _) = live::start(StartSpec {
            id: "t".into(),
            origin_directory: String::new(),
            entrants,
            seed: 3,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: false,
            spell_cast_windows: false,
            teleport_near: false,
            long_durations: false,
            round_durations: false,
            flat_save_bonuses: false,
            repeat_saves: false,
            end_of_turn_repeat_saves: false,
            delayed_effects: false,
            homebrew_spells: vec![],
            pre_casts: vec![],
        })
        .unwrap();
        let ogre = state.combatants.iter().find(|c| c.side_id != PARTY_SIDE).unwrap().id.clone();
        let before = state.initiative_order.iter().position(|id| id == &ogre).unwrap();
        let len = state.initiative_order.len();
        state.active_turn = Some(state.initiative_order[(before + len - 1) % len].clone());
        let party: Vec<String> = state.combatants.iter().filter(|c| c.side_id == PARTY_SIDE).map(|c| c.id.clone()).collect();
        for c in state.combatants.iter_mut() {
            let others: Vec<String> = if c.id == ogre { party.clone() } else { vec![ogre.clone()] };
            for other in others {
                c.ranges.insert(other.clone(), RangeBand::Engaged);
                c.engagement.push(other);
            }
        }
        let mut log = Log::new(true);
        let mut damage = 0;
        end_turn(&mut state, &PolicyConstants::default(), &mut log, &mut damage).unwrap();
        let log = log.finish().unwrap();
        assert!(log.contains("LEGENDARY ACTION"), "{log}");
        assert_eq!(state.active_turn.as_deref(), Some(ogre.as_str()));
        let ogre = state.combatants.iter().find(|c| c.id == ogre).unwrap();
        assert!(!ogre.resources.keys().any(|k| k.ends_with(":legendary")), "the spend came before the reset: {:?}", ogre.resources);
    }

    #[test]
    fn bad_assumption_paths_are_rejected() {
        let mut s = spec(fixture("ogre"), vec![1], 1);
        s.assumptions.push(StandingAssumption { path: "hp".into(), value: 3.into(), reason: "x".into() });
        assert!(matches!(run(&s), Err(BatchError::Invalid(_))));
    }

    #[test]
    fn bands_and_effective_cr() {
        assert_eq!(Band::of(0.96, 0.01), Band::Low);
        assert_eq!(Band::of(0.96, 0.05), Band::Moderate);
        assert_eq!(Band::of(0.7, 0.0), Band::High);
        let s = spec(fixture("ogre"), vec![1, 2], 2);
        let report = run(&s).unwrap();
        assert!(!report.summary.effective_cr.is_empty());
    }

    #[test]
    fn html_follows_prototype_order_with_unique_ids() {
        let report = run(&spec(fixture("ogre"), vec![1, 2], 2)).unwrap();
        let html = &report.html;
        let order = ["id=\"headline\"", "id=\"levels\"", "id=\"cr\"", "id=\"findings\"", "id=\"assumptions\"", "id=\"repro\"", "id=\"method\"", "<footer>"];
        let positions: Vec<usize> = order.iter().map(|m| html.find(m).unwrap_or_else(|| panic!("{m} missing"))).collect();
        assert!(positions.windows(2).all(|w| w[0] < w[1]));
        let mut ids: Vec<&str> = html.match_indices(" id=\"").map(|(i, _)| html[i + 5..].split('"').next().unwrap()).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "duplicate ids");
        assert!(html.contains("<html lang=\"en\">") && html.contains("<main>") && !html.contains("<script"));
        assert_eq!(html.matches("<caption>").count(), html.matches("<table>").count());
    }

    fn lit_run(monster: &str, lighting: Lighting) -> BatchReport {
        let mut s = spec(fixture(monster), vec![1], 1);
        s.assumptions = baseline::ignoring_unresolved(&s.monster).1;
        s.lighting = lighting;
        s.baseline = Some(baseline::embedded().unwrap().unwrap());
        run(&s).unwrap()
    }

    #[test]
    fn darkness_is_stated_and_uneven_sight_adds_a_hint_with_the_replay_command() {
        let dark = lit_run("ogre", Lighting::Darkness);
        assert!(dark.html.contains("darkness (nonmagical), a creature without Darkvision, Blindsight or Truesight sees no one; spell targeting not gated by sight (set by"), "{}", dark.html);
        assert!(dark.logs.iter().all(|(_, log)| log.contains("  lighting = darkness\n")));
        assert!(dark.summary.samples.iter().all(|s| s.replay.ends_with(" --lighting darkness")));
        assert!(dark.summary.warnings.iter().all(|w| !w.starts_with("Sight is uneven")));
        let hint = |report: &BatchReport| report.summary.warnings.iter().find(|w| w.starts_with("Sight is uneven")).cloned();
        let text = hint(&lit_run("ogre", Lighting::Unspecified)).expect("the ogre has no Darkvision and the standard party does");
        assert!(text.contains("darkness would change this result") && text.contains("--lighting darkness"), "{text}");
    }

    #[test]
    fn even_sight_adds_no_darkness_hint() {
        let mut s = spec(fixture("ogre"), vec![1], 1);
        s.assumptions = baseline::ignoring_unresolved(&s.monster).1;
        let all_blind = |b: &mut StatBlock| b.senses.darkvision = None;
        all_blind(&mut s.monster);
        s.party.values_mut().flatten().for_each(|b| {
            b.senses.darkvision = None;
            b.senses.blindsight = None;
            b.senses.truesight = None;
        });
        let report = run(&s).unwrap();
        assert!(report.summary.warnings.iter().all(|w| !w.starts_with("Sight is uneven")), "{:?}", report.summary.warnings);
    }

    fn finding<'a>(report: &'a BatchReport, id: &str) -> &'a Finding {
        report.summary.findings.iter().find(|f| f.ability_id == id).unwrap()
    }

    #[test]
    fn the_default_lighting_is_stated_and_turns_lighting_traits_off() {
        let report = lit_run("kobold-warrior", Lighting::Unspecified);
        assert!(report.html.contains("<th scope=\"row\">Lighting</th><td>unspecified, lighting traits off (set by <code>--lighting</code>)</td>"), "{}", report.html);
        assert!(report.logs.iter().all(|(_, log)| log.contains("STANDING ASSUMPTIONS\n  standard batch rules: one monster against the party, both sides start near, round cap counts as a stalemate\n  lighting = unspecified\n")));
        assert_eq!(serde_json::to_value(&report.summary).unwrap()["lighting"], "unspecified");
        assert_eq!(finding(&report, "sunlight-sensitivity").note, "Applies in sunlight; off in this run.");
        assert_eq!(finding(&report, "sunlight-sensitivity").kind, "lighting");
        assert!(report.summary.samples.iter().all(|s| !s.replay.contains("--lighting")));
        assert!(!report.summary.comparison.unwrap().basis.contains("lighting unspecified"));
    }

    #[test]
    fn sunlight_is_stated_and_turns_sunlight_traits_on() {
        let report = lit_run("kobold-warrior", Lighting::Sunlight);
        assert!(report.html.contains("<td>sunlight (also Bright Light) (set by <code>--lighting</code>)</td>"));
        assert!(report.logs.iter().all(|(_, log)| log.contains("  lighting = sunlight\n")));
        assert_eq!(serde_json::to_value(&report.summary).unwrap()["lighting"], "sunlight");
        assert_eq!(finding(&report, "sunlight-sensitivity").note, "Applies in sunlight; on in this run.");
        assert!(report.summary.samples.iter().all(|s| s.replay.ends_with(" --lighting sunlight")), "{:?}", report.summary.samples);
        assert!(report.summary.comparison.unwrap().basis.ends_with(" The baseline curve's fixtures fought with lighting unspecified."));
    }

    #[test]
    fn dim_and_bright_light_rows_and_the_cloaker_line() {
        assert!(lit_run("cloaker", Lighting::DimLight).html.contains("<td>dim light (set by"));
        let bright = lit_run("cloaker", Lighting::BrightLight);
        assert!(bright.html.contains("<td>bright light (set by"));
        assert_eq!(finding(&bright, "light-sensitivity").note, "Applies in Bright Light; on in this run.");
    }

    #[test]
    fn a_vampire_spawn_in_sunlight_reports_its_lighting_and_its_clause() {
        let report = lit_run("vampire-spawn", Lighting::Sunlight);
        let sunlight = finding(&report, "sunlight");
        assert_eq!(sunlight.kind, "skipped");
        assert_eq!(
            sunlight.note,
            "Applies in sunlight; on in this run. Agent judgment left out: The vampire takes 20 Radiant damage if it starts its turn in sunlight."
        );
        assert!(report.summary.warnings.iter().any(|w| w.starts_with("Skipped mechanic: Sunlight (sunlight)")));
    }
    #[test]
    fn a_homebrew_teleporter_teleports_itself_and_targets_nobody() {
        let mut blinker = fixture("blink-dog");
        blinker.id = "blinker".into();
        blinker.name = "blinker".into();
        for action in blinker.actions.iter_mut().chain(blinker.bonus_actions.iter_mut()).filter(|a| a.id == "teleport") {
            *action = serde_json::from_value(serde_json::json!({"id": "teleport", "name": "Teleport", "kind": "modeled",
                "usage": {"recharge": {"dice": "4-6"}},
                "effects": [{"teleport": {"range": 40, "destination": "unoccupied space you can see"}}]}))
            .unwrap();
        }
        let mut s = spec(blinker, vec![5], 20);
        s.master_seed = 7;
        let report = run(&s).unwrap();
        let log = report.logs.iter().map(|(_, log)| log.as_str()).find(|log| log.contains("blinker teleports up to 40 feet")).expect("a sampled fight teleports");
        assert!(log.contains("DECISION blinker bonus action: teleport -> none | reason: teleports clear of "), "{log}");
    }
}
