//! Batch runner: one monster against a party across levels (ADR 0002, 0007, 0012).
//!
//! Every fight is a fresh encounter on its own ChaCha8 stream, seeded from the
//! master seed and a global fight index (`(level - 1) * fights + i`), so a run
//! is order-independent and `--fight <index>` replays one fight bit for bit.
//! The runner writes nothing itself; the caller saves the HTML and logs.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::baseline::{self, Baseline, Comparison};
use crate::effect::{Effect, Lighting};
use crate::engine::{self, EngineError};
use crate::encounter::StandingAssumption;
use crate::pre_cast::PreCast;
use crate::spell::SpellEffect;
use crate::stat_block::{IntakeFlag, StatBlock};
use crate::tactics::{self, PolicyConstants};

#[cfg(test)]
use {
    crate::encounter::{self, EncounterSettings, EncounterState, EndState, Entrant, RangeBand, StartSpec, PARTY_SIDE},
    crate::engine::EngineEvent,
    crate::rng::derive_fight_seed,
    crate::stat_block::{AbilityEntry, AbilityKind, DefaultResolution},
    crate::tactics::Section,
    fight::{decided, end_turn, execute, start_spec, take_turn},
    log::{failure_labels, replace_ids, Log},
};

mod assumptions;
pub mod fight;
mod log;
mod report_html;
mod srd;

pub use assumptions::{check_ability_assumptions, resolve_assumptions, unresolved, unresolved_spell_clauses};
pub(crate) use assumptions::{check_spell_clause_paths, homebrew_spell_rows, spell_clause_findings};
use assumptions::{findings, lighting_row, prepare};
use fight::{fight, play, templates};
pub use fight::{fight_index, level_of, replay_fight, run_fights, FightChunks};
pub use report_html::render_html;
use srd::{proficiency, srd_facts, srd_xp, thousands};

/// Assumption paths for a homebrew spell's clauses start with this: `spells.<id>.agent_clauses.<n>`
/// (`n` from 0, in the entry's order) and `spells.<id>.upcast_clause`.
pub const SPELL_PATH: &str = "spells.";
pub const MONSTER_SIDE: &str = "monsters";
pub const DEFAULT_FIGHTS: u32 = 100;
pub const DEFAULT_MAX_ROUNDS: u32 = 20;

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

impl From<EngineError> for BatchError {
    fn from(err: EngineError) -> Self {
        match err {
            EngineError::NotFound(s) => Self::NotFound(s),
            EngineError::Invalid(s) | EngineError::Pending(s) | EngineError::Illegal(s) => Self::Invalid(s),
        }
    }
}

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

/// Whether darkness would change a run's result: the combatants that fought don't all have or all
/// lack Darkvision, Blindsight or Truesight, or one of them has a roll modifier keyed to `darkness`
/// or `dim_light`.
fn sight_is_uneven(spec: &BatchSpec) -> bool {
    let fighters: Vec<&StatBlock> = std::iter::once(&spec.monster).chain(spec.levels.iter().filter_map(|l| spec.party.get(l)).flatten()).collect();
    let sees_in_dark = |b: &StatBlock| b.senses.darkvision.is_some() || b.senses.blindsight.is_some() || b.senses.truesight.is_some();
    let keyed = |b: &&StatBlock| {
        b.abilities().any(|a| a.effects.iter().any(|e| matches!(e, Effect::RollModifier(m) if matches!(m.lighting, Lighting::Darkness | Lighting::DimLight))))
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
    let templates = templates(spec, &spec.levels, &constants)?;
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
    let fingerprints = baseline::fingerprints_for(&spec.party, &constants)?;
    let comparison = spec.baseline.as_ref().map(|b| -> Result<_, BatchError> {
        let mut c = baseline::compare(
            b,
            &baseline::RunReading {
                claimed_cr: spec.monster.challenge_rating,
                cells: &cells,
                representative_level,
                effective_cr: &effective,
                fingerprints: &fingerprints,
                now: baseline::current_curve()?,
            },
        );
        if spec.lighting != Lighting::Unspecified {
            c.basis.push_str(" The baseline curve's fixtures fought with lighting unspecified.");
        }
        Ok(c)
    }).transpose()?;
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
    push_run_flags(&mut cmd, spec.fights, DEFAULT_FIGHTS, spec.max_rounds);
    if let Some(party) = party {
        cmd.push_str(&format!(" --party {}", shell_quote(party)));
    }
    if (1..=20).any(|l| !spec.party.contains_key(&l)) {
        cmd.push_str(&format!(" --levels {}", level_of(index, spec.fights)));
    }
    push_lighting_and_invocation(&mut cmd, spec.lighting, inv);
    cmd
}

pub(crate) fn push_run_flags(cmd: &mut String, fights: u32, default_fights: u32, max_rounds: u32) {
    if fights != default_fights {
        cmd.push_str(&format!(" --fights {fights}"));
    }
    if max_rounds != DEFAULT_MAX_ROUNDS {
        cmd.push_str(&format!(" --max-rounds {max_rounds}"));
    }
}

pub(crate) fn push_lighting_and_invocation(cmd: &mut String, lighting: Lighting, inv: Option<&Invocation>) {
    if lighting != Lighting::Unspecified {
        cmd.push_str(&format!(" --lighting {}", lighting.as_str()));
    }
    if let Some(inv) = inv {
        cmd.push_str(&invocation_tail(inv));
    }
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

pub use crate::party::{load_party_dir, parse_levels, standard_party, Party};

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests;
