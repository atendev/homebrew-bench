//! Live encounters: one command in, one log entry and one response out.
//!
//! `start` builds an encounter and its initial snapshot. `execute` gates a
//! command on the encounter's pending prompt and end state, applies it,
//! appends it to the command history, and writes its log entry. `undo` and
//! `replay` re-execute the history from the initial snapshot, so the state is
//! always a fold over the commands that made it.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::digest::{self, wounded};
use crate::encounter::{
    add_snapshot, new_combatant, CommandRecord, Combatant, EncounterEnd, EncounterSettings, EncounterState,
    PcDice, PendingPrompt, PlayerDice, RangeBand, Side, StandingAssumption, StatBlockSnapshot, PARTY_SIDE,
};
use crate::engine::{self, EngineError, EngineEvent, InitiativeOptions, LegendaryUse, OpportunityAttack, StepRequest};
use crate::log::{LogEntry, LogLine};
use crate::override_path;
use crate::reaction::{ReactionAnswer, ReactionDecider, ReactionWindow, Reactions, WindowTrigger};
use crate::rng::{RngState, Stream};
use crate::stat_block::StatBlock;
use crate::effect::Lighting;
use crate::ENGINE_VERSION;

/// One mutating live command, as stored in the command history.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Command {
    Action {
        actor: String,
        action: String,
        #[serde(default)]
        targets: Vec<String>,
        /// Spell slot level for every leveled Cast in the action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        slot: Option<u8>,
        /// Spend the extra action a modifier grants (Haste) instead of the action.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
    },
    Move {
        actor: String,
        #[serde(default)]
        target: Option<String>,
        band: RangeBand,
        #[serde(default)]
        feet: Option<u32>,
        /// Reactors that take an Opportunity Attack on this move, in order.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        opportunity: Vec<OpportunityAttack>,
    },
    Respond {
        #[serde(default)]
        values: Vec<u32>,
        #[serde(default)]
        decline: bool,
        /// Take the offered reaction with this id; empty when only one is offered.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        take: Option<String>,
    },
    Disengage {
        actor: String,
        /// Spend the extra action a modifier grants (Haste) instead of the action.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
    },
    /// Spend the action on the escape check a condition names, to end that condition on the actor.
    /// With no `condition`, the actor's first escapable one.
    Escape {
        actor: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<crate::stat_block::Condition>,
    },
    /// Put a creature into a zone or take it out (ADR 0025). `enter` fires the zone's `enter` moment. On an
    /// aura the change holds until the creature or the bearer next changes band or engagement.
    Zone {
        /// A zone id, or the spell's id when only one of its zones is up.
        zone: String,
        creature: String,
        enter: bool,
    },
    /// End the active turn. Legendary actions listed here resolve in order
    /// between the end of this turn and the start of the next.
    EndTurn {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        legendary: Vec<LegendaryUse>,
    },
    End {
        reason: String,
    },
    Override {
        path: String,
        /// New value, or `None` to clear the field.
        #[serde(default)]
        value: Option<Value>,
        reason: String,
        #[serde(default)]
        rule: Option<String>,
        /// Record the override as a standing assumption and tag the lines it affects.
        #[serde(default)]
        standing: bool,
    },
    Roll {
        expression: String,
        reason: String,
        #[serde(default)]
        rule: Option<String>,
    },
    Add {
        stat_block: Box<StatBlock>,
        side: String,
        #[serde(default)]
        band: Option<RangeBand>,
        #[serde(default)]
        engaged_with: Option<String>,
    },
    Remove {
        id: String,
        reason: String,
    },
    Undo,
}

impl Command {
    /// An end-turn with no legendary actions.
    pub fn end_turn() -> Self {
        Command::EndTurn { legendary: vec![] }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Command::Action { .. } => "action",
            Command::Move { .. } => "move",
            Command::Disengage { .. } => "disengage",
            Command::Escape { .. } => "escape",
            Command::Zone { .. } => "zone",
            Command::Respond { .. } => "respond",
            Command::EndTurn { .. } => "end-turn",
            Command::End { .. } => "end",
            Command::Override { .. } => "override",
            Command::Roll { .. } => "roll",
            Command::Add { .. } => "add",
            Command::Remove { .. } => "remove",
            Command::Undo => "undo",
        }
    }

    fn reason(&self) -> Option<String> {
        match self {
            Command::End { reason }
            | Command::Override { reason, .. }
            | Command::Roll { reason, .. }
            | Command::Remove { reason, .. } => Some(reason.clone()),
            _ => None,
        }
    }

    fn user_dice(&self) -> Vec<u32> {
        match self {
            Command::Respond { values, .. } => values.clone(),
            _ => vec![],
        }
    }
}

/// Why a live command was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveError {
    /// Bad input: unknown dice expression, bad override value, and so on.
    Invalid(String),
    /// A combatant, action or stat block does not exist.
    NotFound(String),
    /// The rules forbid the command right now.
    Illegal(String),
    /// A pending prompt must be answered first.
    Pending(String),
    /// The encounter has ended.
    Ended(String),
}

impl std::fmt::Display for LiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) | Self::NotFound(s) | Self::Illegal(s) | Self::Pending(s) | Self::Ended(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for LiveError {}

impl From<EngineError> for LiveError {
    fn from(err: EngineError) -> Self {
        match err {
            EngineError::NotFound(s) => Self::NotFound(s),
            EngineError::Invalid(s) => Self::Invalid(s),
            EngineError::Pending(s) => Self::Pending(s),
            EngineError::Illegal(s) => Self::Illegal(s),
        }
    }
}

/// One event in a response, with its ready-made log line.
#[derive(Debug, Clone, Serialize)]
pub struct EventOut {
    #[serde(flatten)]
    pub event: EngineEvent,
    pub line: String,
}

/// The response to every live command.
#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    pub encounter: String,
    pub events: Vec<EventOut>,
    pub digest: Value,
    pub pending: Option<PendingPrompt>,
    pub log_entry: usize,
    /// Notes for the agent that refuse nothing, such as a cast of a spell no loaded file supplies.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// One combatant entering at `bench start`.
#[derive(Debug, Clone)]
pub struct Entrant {
    pub stat_block: StatBlock,
    pub side: String,
    pub band: RangeBand,
}

/// Everything `bench start` needs to build an encounter.
#[derive(Debug, Clone)]
pub struct StartSpec {
    pub id: String,
    pub origin_directory: String,
    pub entrants: Vec<Entrant>,
    pub seed: u64,
    /// Combatant ids or side ids that start surprised.
    pub surprised: Vec<String>,
    pub individual_initiative: bool,
    pub pc_dice: PcDice,
    pub lighting: Lighting,
    /// Open reaction windows (ADR 0018). `bench start` sets it; batch leaves it off.
    pub reaction_windows: bool,
    /// Open spell-cast windows (ADR 0019).
    pub spell_cast_windows: bool,
    /// A teleport leaves the pairs it frees at Near (ADR 0005).
    pub teleport_near: bool,
    /// Minutes, hours and days count against the round clock (ADR 0005).
    pub long_durations: bool,
    /// `rounds` durations end on their source's turn count (ADR 0005).
    pub round_durations: bool,
    /// Flat timed save bonuses reach concentration, repeat and death saves (ADR 0005).
    pub flat_save_bonuses: bool,
    /// Repeat saves use the original DC, reach timed modifiers and roll once per ability
    /// (ADR 0005).
    pub repeat_saves: bool,
    /// Repeat saves roll at the end of the bearer's turn, not its start (ADR 0005).
    pub end_of_turn_repeat_saves: bool,
    pub delayed_effects: bool,
    /// Homebrew spell entries from `--spell` files, copied into the encounter (ADR 0022).
    pub homebrew_spells: Vec<crate::spell::SpellEffect>,
    /// Long spells cast before initiative, in order (ADR 0022).
    pub pre_casts: Vec<crate::pre_cast::Declaration>,
}

/// Result of `bench replay`.
#[derive(Debug, Clone, Serialize)]
pub struct ReplayReport {
    pub commands: usize,
    pub matches: bool,
    /// Index into the command history of the first command whose re-derived
    /// state differs from the recorded one.
    pub first_divergence: Option<usize>,
    /// Log entry number of that command, as `bench log` and `UNDO` lines count.
    pub first_divergence_log_entry: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub divergence_error: Option<String>,
    pub recorded_engine_version: String,
    pub running_engine_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_warning: Option<String>,
}

struct Applied {
    items: Vec<(EngineEvent, LogLine)>,
}

impl Applied {
    fn none() -> Self {
        Self { items: vec![] }
    }

    fn line(kind: &str, actor: Option<&str>, line: LogLine) -> Self {
        let mut applied = Self::none();
        applied.push(kind, actor, line);
        applied
    }

    fn push(&mut self, kind: &str, actor: Option<&str>, line: LogLine) {
        self.items.push((
            EngineEvent {
                kind: kind.into(),
                message: line.text.clone(),
                actor_id: actor.map(str::to_string),
                target_id: None,
                roll: None,
                total: None,
                damage: None,
                player_dice: false,
            },
            line,
        ));
    }
}

/// Build a new encounter, roll initiative, and write log entry 0.
pub fn start(spec: StartSpec) -> Result<(EncounterState, Outcome), LiveError> {
    if spec.entrants.is_empty() {
        return Err(LiveError::Invalid("an encounter needs at least one combatant".into()));
    }
    crate::spell::check_homebrew_list(&spec.homebrew_spells).map_err(LiveError::Invalid)?;
    let book = crate::spell::SpellBook::new(&spec.homebrew_spells).map_err(|e| LiveError::Invalid(e.into()))?;
    let mut warnings: Vec<String> = Vec::new();
    for entrant in &spec.entrants {
        let block = &entrant.stat_block;
        crate::stat_block::check_live_casts(block, &book).map_err(LiveError::Invalid)?;
        for (ability, spell_id) in crate::stat_block::unknown_casts(block, &book) {
            let warning = format!(
                "{}: {ability} casts {spell_id}, which neither the SRD nor a --spell file supplies, so a cast of it is an unmodeled_cast that does nothing",
                block.id
            );
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
        }
    }
    for d in &spec.pre_casts {
        let Some(spell) = book.get(&d.spell_id) else { continue };
        let level = d.slot_level.unwrap_or(spell.level);
        if !crate::pre_cast::lasts(spell, level) {
            warnings.push(format!(
                "--pre-cast {}:{}: nothing it does lasts into the fight by itself, so it only spends the slot; resolve anything else by hand",
                d.caster, d.spell_id
            ));
        }
    }
    let mut snapshots: Vec<StatBlockSnapshot> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for entrant in &spec.entrants {
        *counts.entry(entrant.stat_block.id.clone()).or_default() += 1;
        add_snapshot(&mut snapshots, &entrant.stat_block).map_err(LiveError::Invalid)?;
    }
    let mut taken: HashSet<String> = counts.iter().filter(|(_, &n)| n == 1).map(|(id, _)| id.clone()).collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut sides: Vec<Side> = Vec::new();
    let mut combatants = Vec::new();
    let mut bands = Vec::new();
    for entrant in &spec.entrants {
        if entrant.band == RangeBand::Engaged {
            return Err(LiveError::Invalid("starting bands are near or far; engage with `bench move`".into()));
        }
        let block = &entrant.stat_block;
        let (id, name) = if counts[&block.id] > 1 {
            let n = seen.entry(block.id.clone()).or_default();
            *n += 1;
            while taken.contains(&format!("{}-{n}", block.id)) {
                *n += 1;
            }
            let id = format!("{}-{n}", block.id);
            taken.insert(id.clone());
            (id, format!("{} {n}", block.name))
        } else {
            (block.id.clone(), block.name.clone())
        };
        if !sides.iter().any(|s| s.id == entrant.side) {
            sides.push(side(&entrant.side));
        }
        combatants.push(new_combatant(id, name, block, &entrant.side));
        bands.push(entrant.band);
    }
    for i in 0..combatants.len() {
        for j in 0..combatants.len() {
            if combatants[i].side_id != combatants[j].side_id {
                let band = farther(bands[i], bands[j]);
                let other = combatants[j].id.clone();
                combatants[i].ranges.insert(other, band);
            }
        }
    }
    let mut surprised = Vec::new();
    for name in &spec.surprised {
        let matched: Vec<String> = combatants
            .iter()
            .filter(|c| &c.id == name || &c.side_id == name)
            .map(|c| c.id.clone())
            .collect();
        if matched.is_empty() {
            return Err(LiveError::NotFound(format!("surprised `{name}` is neither a combatant nor a side")));
        }
        surprised.extend(matched);
    }

    let mut state = EncounterState {
        id: spec.id.clone(),
        engine_version: ENGINE_VERSION.into(),
        origin_directory: spec.origin_directory.clone(),
        stat_blocks: snapshots,
        sides,
        combatants,
        round: 0,
        initiative_order: vec![],
        active_turn: None,
        active_effects: vec![],
        active_modifiers: vec![],
        standing_assumptions: vec![],
        pending_delayed: vec![],
        zones: vec![],
        seals: vec![],
        zone_fired: vec![],
        homebrew_spells: spec.homebrew_spells.clone(),
        command_history: vec![],
        pending: None,
        rng: RngState::new(spec.seed),
        initiative_rolls: HashMap::new(),
        settings: EncounterSettings { pc_dice: spec.pc_dice, lighting: spec.lighting, reaction_windows: spec.reaction_windows, spell_cast_windows: spec.spell_cast_windows, teleport_near: spec.teleport_near, long_durations: spec.long_durations, round_durations: spec.round_durations, flat_save_bonuses: spec.flat_save_bonuses, repeat_saves: spec.repeat_saves, end_of_turn_repeat_saves: spec.end_of_turn_repeat_saves, delayed_effects: spec.delayed_effects },
        ended: None,
        initial_snapshot: None,
        log: vec![],
        tamper_hash: String::new(),
        player_dice: PlayerDice::default(),
        reactions: Default::default(),
        rolled: vec![],
    };
    let mut applied = Applied::none();
    let pc_dice = match spec.pc_dice {
        PcDice::Engine => "engine",
        PcDice::Ask => "ask",
    };
    let lighting = spec.lighting.as_str();
    applied.push(
        "start",
        None,
        LogLine::replaced(
            format!("START encounter {} (seed {}, pc dice {pc_dice}, lighting {lighting}, engine {ENGINE_VERSION})", spec.id, spec.seed),
            format!("START encounter {} (pc dice {pc_dice}, lighting {lighting}, engine {ENGINE_VERSION})", spec.id),
        ),
    );
    for spell in &state.homebrew_spells {
        applied.push(
            "homebrew_spell",
            None,
            LogLine::hidden(format!(
                "SPELL {} ({}, homebrew level {}, casting time {}, {})",
                spell.id,
                spell.name,
                spell.level,
                spell.casting_time.as_str(),
                spell.log_stamp()
            )),
        );
    }
    for c in &state.combatants {
        let band = state.combatants.iter().find_map(|o| c.ranges.get(&o.id)).copied().unwrap_or_default();
        let text = format!("{} ({}) on {}, {}", c.id, c.name, c.side_id, band_word(band));
        let line = if state.is_party(&c.id) {
            LogLine::same(format!("{text}, {}/{} HP", c.hp, c.max_hp))
        } else {
            LogLine::same(text)
        };
        applied.push("combatant", Some(&c.id), line);
    }
    if !surprised.is_empty() {
        applied.push("surprise", None, LogLine::same(format!("surprised: {}", surprised.join(", "))));
    }
    let initiative = run_engine(
        &mut state,
        Held::new(StepRequest::RollInitiative(InitiativeOptions {
            individual: spec.individual_initiative,
            surprised: surprised.clone(),
            pre_casts: spec.pre_casts.clone(),
        })),
    )?;
    applied.items.extend(initiative.items);
    state.initial_snapshot = Some(Box::new(state.bare()));
    let mut outcome = write_entry(&mut state, None, applied, 0, None);
    outcome.warnings = warnings;
    Ok((state, outcome))
}

/// Run one mutating command against a loaded encounter.
pub fn execute(state: &mut EncounterState, cmd: Command) -> Result<Outcome, LiveError> {
    if matches!(cmd, Command::Undo) {
        return undo(state);
    }
    if let Some(end) = &state.ended {
        return Err(LiveError::Ended(format!(
            "the encounter ended in round {} ({}); only undo and read-only commands work",
            end.round, end.reason
        )));
    }
    if let Some(prompt) = &state.pending {
        if !matches!(cmd, Command::Respond { .. } | Command::Override { .. }) {
            return Err(LiveError::Pending(format!(
                "answer the pending prompt `{}` with `bench respond` first: {}",
                prompt.id, prompt.message
            )));
        }
    }
    let cmd = with_sole_option(state, cmd);
    let round = state.round;
    let turn = state.active_turn.clone();
    let applied = apply(state, &cmd)?;
    Ok(write_entry(state, Some(&cmd), applied, round, turn))
}

/// `respond --take` with no id names the one reaction on offer, so the history
/// records which reaction was taken.
fn with_sole_option(state: &EncounterState, cmd: Command) -> Command {
    let Command::Respond { values, decline, take: Some(id) } = cmd else { return cmd };
    let sole = state
        .pending
        .as_ref()
        .filter(|p| p.kind == "reaction" && id.is_empty())
        .and_then(|p| serde_json::from_value::<Held>(p.metadata.clone()).ok())
        .and_then(|held| held.window)
        .filter(|w| w.options.len() == 1)
        .map(|w| w.options[0].id.clone());
    Command::Respond { values, decline, take: Some(sole.unwrap_or(id)) }
}

/// Re-execute the command history and check each command's state hash.
pub fn replay(state: &EncounterState) -> ReplayReport {
    let version_warning = (state.engine_version != ENGINE_VERSION).then(|| {
        format!(
            "recorded with engine {} and replayed with {ENGINE_VERSION}; rules changes can make the replay diverge",
            state.engine_version
        )
    });
    let mut report = ReplayReport {
        commands: state.command_history.len(),
        matches: false,
        first_divergence: None,
        first_divergence_log_entry: None,
        divergence_error: None,
        recorded_engine_version: state.engine_version.clone(),
        running_engine_version: ENGINE_VERSION.into(),
        version_warning,
    };
    let Some(initial) = state.initial_snapshot.as_deref() else {
        report.first_divergence = Some(0);
        report.divergence_error = Some("the encounter has no initial snapshot".into());
        return report;
    };
    match fold(initial, &state.command_history) {
        Ok(folded) => {
            report.first_divergence = folded
                .hashes
                .iter()
                .zip(&state.command_history)
                .position(|(hash, record)| *hash != record.state_hash);
            if report.first_divergence.is_none() && folded.state.game_hash() != state.game_hash() {
                report.first_divergence = Some(state.command_history.len().saturating_sub(1));
            }
        }
        Err((index, err)) => {
            report.first_divergence = Some(index);
            report.divergence_error = Some(err.to_string());
        }
    }
    report.matches = report.first_divergence.is_none();
    report.first_divergence_log_entry = report.first_divergence.map(|i| i + 1);
    report
}

/// The current digest, DM or public.
pub fn digest_of(state: &EncounterState, public: bool) -> Value {
    if public {
        digest::public_digest(state)
    } else {
        digest::digest(state)
    }
}

fn undo(state: &mut EncounterState) -> Result<Outcome, LiveError> {
    let initial = state
        .initial_snapshot
        .as_deref()
        .ok_or_else(|| LiveError::Invalid("the encounter has no initial snapshot to undo from".into()))?;
    let mut history = state.command_history.clone();
    history.push(record_for(&Command::Undo, String::new()));
    let folded = fold(initial, &history).map_err(|(_, err)| err)?;
    let reverted = folded.reverted.ok_or_else(|| LiveError::Invalid("there is no command to undo".into()))?;
    let reverted_name = state.command_history[reverted].name.clone();

    let round = state.round;
    let turn = state.active_turn.clone();
    let mut next = folded.state;
    next.initial_snapshot = state.initial_snapshot.take();
    next.log = std::mem::take(&mut state.log);
    next.command_history = std::mem::take(&mut state.command_history);
    *state = next;
    let applied = Applied::line(
        "undo",
        None,
        LogLine::same(format!("UNDO reverts entry [{}] ({reverted_name})", reverted + 1)),
    );
    Ok(write_entry(state, Some(&Command::Undo), applied, round, turn))
}

struct Folded {
    state: EncounterState,
    hashes: Vec<String>,
    reverted: Option<usize>,
}

fn fold(initial: &EncounterState, history: &[CommandRecord]) -> Result<Folded, (usize, LiveError)> {
    let mut state = initial.bare();
    let mut stack: Vec<(EncounterState, usize)> = Vec::new();
    let mut hashes = Vec::with_capacity(history.len());
    let mut reverted = None;
    for (index, record) in history.iter().enumerate() {
        let cmd: Command = serde_json::from_value(record.args.clone())
            .map_err(|e| (index, LiveError::Invalid(format!("history entry {index} is unreadable: {e}"))))?;
        if matches!(cmd, Command::Undo) {
            let (previous, undone) = stack
                .pop()
                .ok_or((index, LiveError::Invalid("there is no command to undo".into())))?;
            state = previous;
            reverted = Some(undone);
        } else {
            stack.push((state.clone(), index));
            apply(&mut state, &cmd).map_err(|e| (index, e))?;
        }
        hashes.push(state.game_hash());
    }
    Ok(Folded { state, hashes, reverted })
}

fn record_for(cmd: &Command, state_hash: String) -> CommandRecord {
    CommandRecord {
        name: cmd.name().into(),
        args: serde_json::to_value(cmd).unwrap_or(Value::Null),
        user_dice: cmd.user_dice(),
        reason: cmd.reason(),
        state_hash,
    }
}

fn write_entry(
    state: &mut EncounterState,
    cmd: Option<&Command>,
    applied: Applied,
    round: u32,
    turn: Option<String>,
) -> Outcome {
    let state_hash = state.game_hash();
    if let Some(cmd) = cmd {
        state.command_history.push(record_for(cmd, state_hash.clone()));
    }
    let index = state.log.len();
    state.log.push(LogEntry {
        index,
        command: cmd.map_or("start", Command::name).into(),
        round,
        turn,
        lines: applied.items.iter().map(|(_, line)| line.clone()).collect(),
        state_hash,
    });
    state.update_tamper_hash();
    Outcome {
        encounter: state.id.clone(),
        events: applied
            .items
            .into_iter()
            .map(|(event, line)| EventOut { event, line: line.text })
            .collect(),
        digest: digest::digest(state),
        pending: state.pending.clone(),
        log_entry: index,
        warnings: vec![],
    }
}

fn apply(state: &mut EncounterState, cmd: &Command) -> Result<Applied, LiveError> {
    match cmd {
        Command::Action {
            actor,
            action,
            targets,
            slot,
            extra,
        } => {
            crate::cast_card::check_action_targets(state, actor, action, *slot, targets.len()).map_err(LiveError::Invalid)?;
            run_engine(
                state,
                Held::new(StepRequest::Action {
                    actor_id: actor.clone(),
                    action_id: action.clone(),
                    target_ids: targets.clone(),
                    slot_level: *slot,
                    extra: *extra,
                }),
            )
        }
        Command::Move { actor, target, band, feet, opportunity } => {
            let feet = match feet {
                Some(f) => *f,
                None => remaining_speed(state, actor)?,
            };
            run_engine(
                state,
                Held::new(StepRequest::Move {
                    actor_id: actor.clone(),
                    target_id: target.clone(),
                    band: *band,
                    feet,
                    opportunity: opportunity.clone(),
                    declined: vec![],
                }),
            )
        }
        Command::Disengage { actor, extra } => run_engine(state, Held::new(StepRequest::Disengage { actor_id: actor.clone(), extra: *extra })),
        Command::Escape { actor, condition } => run_engine(state, Held::new(StepRequest::Escape { actor_id: actor.clone(), condition: *condition })),
        Command::Zone { zone, creature, enter } => run_engine(state, Held::new(StepRequest::Zone { zone: zone.clone(), creature_id: creature.clone(), enter: *enter })),
        Command::EndTurn { legendary } => run_engine(state, Held::new(StepRequest::EndTurn { legendary: legendary.clone() })),
        Command::Respond { values, decline, take } => respond(state, values, *decline, take.as_deref()),
        Command::End { reason } => {
            state.ended = Some(EncounterEnd { round: state.round, reason: reason.clone() });
            state.pending_delayed.clear();
            Ok(Applied::line(
                "end",
                None,
                LogLine::same(format!("END encounter ended by agent judgment: {reason}")),
            ))
        }
        Command::Override { path, value, reason, rule, standing } => atomically(state, |state| {
            let previous = state.combatants.clone();
            let before: Vec<(String, bool, Option<String>)> = previous
                .iter()
                .map(|c| (c.id.clone(), engine::cannot_concentrate(c), c.concentration.clone()))
                .collect();
            let target = override_path::apply(state, path, value.clone()).map_err(LiveError::Invalid)?;
            let count = |list: &[Combatant], id: &str| list.iter().filter(|c| c.id == id).count();
            if let Some(twice) = state.combatants.iter().find(|c| {
                let now = count(&state.combatants, &c.id);
                now > 1 && now > count(&previous, &c.id)
            }) {
                return Err(LiveError::Invalid(format!(
                    "{} is in combatants twice; each combatant needs its own id, so use `bench add` for another one",
                    twice.id
                )));
            }
            if let Some(added) = state.combatants.iter().find(|c| !previous.iter().any(|p| p.id == c.id)) {
                return Err(LiveError::Invalid(format!(
                    "{} is not in the encounter; an override can't add a combatant, use `bench add`, which rolls its initiative",
                    added.id
                )));
            }
            let removed: Vec<&Combatant> = previous.iter().filter(|c| !state.combatants.iter().any(|d| d.id == c.id)).collect();
            if let (Some(prompt), Some(first)) = (&state.pending, removed.first()) {
                return Err(LiveError::Pending(format!(
                    "answer the pending prompt `{}` with `bench respond` before removing {}: {}",
                    prompt.id, first.id, prompt.message
                )));
            }
            if let Some(active) = state.active_turn.as_deref().filter(|a| removed.iter().any(|c| c.id == *a)) {
                return Err(LiveError::Invalid(format!(
                    "{active} holds the active turn; use `bench remove {active}`, which ends the turn first"
                )));
            }
            let mut concentration_events = Vec::new();
            for leaving in &removed {
                state.combatants.push((*leaving).clone());
                concentration_events.extend(engine::end_concentration_on_leaving(state, std::slice::from_ref(&leaving.id))?);
                state.combatants.retain(|c| c.id != leaving.id);
                forget_combatant(state, &leaving.id);
            }
            let dropped: Vec<String> = state
                .combatants
                .iter()
                .filter(|c| c.concentration.is_some() && engine::cannot_concentrate(c))
                .filter(|c| before.iter().find(|(id, ..)| id == &c.id).map_or(true, |(_, unable, held)| !unable || held != &c.concentration))
                .map(|c| c.id.clone())
                .collect();
            concentration_events.extend(engine::end_concentration(state, &dropped)?);
            let mut tag = rule_tag(rule);
            state.standing_assumptions.retain(|a| &a.path != path);
            if *standing {
                state.standing_assumptions.push(StandingAssumption {
                    path: path.clone(),
                    value: value.clone().unwrap_or(Value::Null),
                    reason: reason.clone(),
                });
                tag.push_str(" [standing assumption]");
            }
            let change = match value {
                Some(v) => format!("{path} = {}", compact(v)),
                None => format!("{path} cleared"),
            };
            let text = format!("OVERRIDE {change} (reason: {reason}){tag}");
            let line = if target.hides_value(state) {
                LogLine::replaced(text, format!("OVERRIDE {path} (reason: {reason}){tag}"))
            } else {
                LogLine::same(text)
            };
            let mut applied = Applied::line("override", target.combatant.as_deref(), line);
            for event in concentration_events {
                let line = event_line(state, &event).tagged(&assumption_tag(state, &event));
                applied.items.push((event, line));
            }
            Ok(applied)
        }),
        Command::Roll { expression, reason, rule } => {
            let mut stream = Stream::from_state(state.rng.clone());
            let (total, faces) = roll_expression(&mut stream, expression)?;
            state.rng = stream.state();
            let faces = faces.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
            let mut applied = Applied::line(
                "agent_roll",
                None,
                LogLine::same(format!(
                    "AGENT JUDGMENT roll {expression} = {total} [{faces}] (reason: {reason}){}",
                    rule_tag(rule)
                )),
            );
            applied.items[0].0.total = Some(total);
            Ok(applied)
        }
        Command::Add { stat_block, side: side_id, band, engaged_with } => {
            let book = state.spell_book().map_err(|e| LiveError::Invalid(e.into()))?;
            crate::stat_block::check_live_casts(stat_block, &book).map_err(LiveError::Invalid)?;
            if state.settings.pc_dice == PcDice::Ask && stat_block.class.is_some() {
                let mut dry_run = state.clone();
                add_combatant(&mut dry_run, stat_block, side_id, *band, engaged_with.as_deref(), Some(1))?;
                let owner = dry_run.combatants.last().map(|c| c.id.clone()).unwrap_or_default();
                return Ok(add_prompt(state, cmd, &owner));
            }
            add_combatant(state, stat_block, side_id, *band, engaged_with.as_deref(), None)
        }
        Command::Remove { id, reason } => atomically(state, |state| remove_combatant(state, id, reason)),
        Command::Undo => Err(LiveError::Invalid("undo is not replayable as a single step".into())),
    }
}

/// A request a pending prompt holds, with everything its rerun needs. Stored as
/// the prompt's metadata; fields at their defaults are left out, so dice
/// prompts read and write as they did before reaction windows.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Held {
    #[serde(deserialize_with = "held_request")]
    request: StepRequest,
    #[serde(default)]
    faces: Vec<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    engine_fills_rest: bool,
    /// Hit-window answers so far, in window order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    answers: Vec<ReactionAnswer>,
    /// Reaction windows answered so far in this command.
    #[serde(default, skip_serializing_if = "is_zero")]
    answered: u32,
    /// The window a reaction prompt offers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    window: Option<ReactionWindow>,
}

impl Held {
    fn new(request: StepRequest) -> Self {
        Self { request, faces: vec![], engine_fills_rest: false, answers: vec![], answered: 0, window: None }
    }
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn held_request<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<StepRequest, D::Error> {
    stored_request(&Value::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

/// Resolve an engine request on a copy. If a PC roll found no face, or a
/// reaction window found no answer, the copy is discarded and a prompt holds
/// the request until `bench respond` answers it and it runs again. Prompts come
/// in the order the engine met them.
fn run_engine(state: &mut EncounterState, held: Held) -> Result<Applied, LiveError> {
    let mut trial = state.clone();
    if !matches!(held.request, StepRequest::Respond { .. }) {
        trial.pending = None;
    }
    trial.player_dice = PlayerDice { faces: held.faces.clone().into(), engine_fills_rest: held.engine_fills_rest, ..Default::default() };
    trial.reactions = Reactions { decider: ReactionDecider::Queued(held.answers.clone().into()), ..Default::default() };
    let response = engine::step(&mut trial, held.request.clone())?;
    if let Some(window) = trial.reactions.waiting.take() {
        return Ok(reaction_prompt(state, held, window));
    }
    if let Some((sides, owner, count)) = trial.player_dice.next_prompt() {
        let message = format!("{owner}: enter {count} d{sides} face{}", if count == 1 { "" } else { "s" });
        state.pending = Some(PendingPrompt {
            id: format!("dice-{}-{}", state.rng.cursor, held.faces.len()),
            kind: "dice".into(),
            actor_id: owner.clone(),
            message: message.clone(),
            sides: Some(sides),
            remaining: count,
            metadata: serde_json::to_value(&held).unwrap_or_default(),
        });
        return Ok(Applied::line("prompt", Some(&owner), LogLine::same(format!("PROMPT {message}"))));
    }
    trial.player_dice = PlayerDice::default();
    trial.reactions = Reactions::default();
    *state = trial;
    let mut applied = Applied::none();
    for event in response.events {
        let line = event_line(state, &event).tagged(&assumption_tag(state, &event));
        applied.items.push((event, line));
    }
    Ok(applied)
}

/// Hold the request on a `reaction` prompt for one window. A monster's window
/// stays out of the public view unless it takes the reaction.
fn reaction_prompt(state: &mut EncounterState, held: Held, window: ReactionWindow) -> Applied {
    let options = window.options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>();
    let message = match &window.trigger {
        WindowTrigger::Opportunity { mover_id } => {
            format!("{}: Opportunity Attack on {mover_id} ({})?", window.reactor_id, options.join(", "))
        }
        WindowTrigger::Hit { attacker_id, total, ac, critical } => format!(
            "{}: hit by {attacker_id} (attack {total} vs AC {ac}{}), take {}?",
            window.reactor_id,
            if *critical { ", critical hit" } else { "" },
            options.join(" or ")
        ),
        WindowTrigger::SpellCast { caster_id, spell_id, level, .. } => format!(
            "{}: {caster_id} is casting {spell_id} (level {level}), take {}?",
            window.reactor_id,
            options.join(" or ")
        ),
    };
    let reactor = window.reactor_id.clone();
    let line = format!("PROMPT {message}");
    let line = if state.is_party(&reactor) { LogLine::same(line) } else { LogLine::hidden(line) };
    state.pending = Some(PendingPrompt {
        id: format!("reaction-{}-{}", state.rng.cursor, held.answered),
        kind: "reaction".into(),
        actor_id: reactor.clone(),
        message,
        sides: None,
        remaining: 1,
        metadata: serde_json::to_value(Held { window: Some(window), ..held }).unwrap_or_default(),
    });
    Applied::line("prompt", Some(&reactor), line)
}

fn respond(state: &mut EncounterState, values: &[u32], decline: bool, take: Option<&str>) -> Result<Applied, LiveError> {
    let prompt = state.pending.clone().ok_or_else(|| LiveError::Invalid("there is no pending prompt".into()))?;
    if prompt.kind == "reaction" {
        return respond_reaction(state, &prompt, values, decline, take);
    }
    if take.is_some() {
        return Err(LiveError::Invalid(format!("--take answers a reaction prompt; `{}` asks for dice", prompt.id)));
    }
    if prompt.kind != "dice" {
        let mut applied = run_engine(state, Held::new(StepRequest::Respond { values: values.to_vec(), accept: !decline }))?;
        let answer = if decline { "declined".to_string() } else { format!("answered {values:?}") };
        applied.items.insert(0, prompt_line(&prompt, &answer, false));
        return Ok(applied);
    }
    let sides = prompt.sides.unwrap_or(0);
    if !decline {
        if values.len() != prompt.remaining as usize {
            return Err(LiveError::Invalid(format!("the prompt asks for {} d{sides} faces, got {}", prompt.remaining, values.len())));
        }
        if let Some(bad) = values.iter().find(|v| **v == 0 || **v > sides) {
            return Err(LiveError::Invalid(format!("{bad} is not a face of a d{sides}")));
        }
    }
    let answer = if decline {
        "declined, the engine rolls the rest".to_string()
    } else {
        format!("answered {} (player dice)", values.iter().map(u32::to_string).collect::<Vec<_>>().join(", "))
    };
    if let Some(add) = prompt.metadata.get("add") {
        let Command::Add { stat_block, side, band, engaged_with } = serde_json::from_value(add.clone()).map_err(unreadable)? else {
            return Err(LiveError::Invalid("the pending prompt does not hold an add".into()));
        };
        let face = if decline { None } else { values.first().copied() };
        state.pending = None;
        let mut applied = add_combatant(state, &stat_block, &side, band, engaged_with.as_deref(), face)?;
        applied.items.insert(0, prompt_line(&prompt, &answer, false));
        return Ok(applied);
    }
    let mut held: Held = serde_json::from_value(prompt.metadata.clone()).map_err(unreadable)?;
    if !decline {
        held.faces.extend_from_slice(values);
    }
    held.engine_fills_rest |= decline;
    state.pending = None;
    let mut applied = run_engine(state, held)?;
    applied.items.insert(0, prompt_line(&prompt, &answer, false));
    Ok(applied)
}

fn unreadable(e: serde_json::Error) -> LiveError {
    LiveError::Invalid(format!("the pending prompt is unreadable: {e}"))
}

/// Answer a reaction window. An Opportunity Attack answer joins the held move's
/// `opportunity` or `declined` list; a hit answer joins the queued answers.
/// Either way the held request runs again from the state before the command.
fn respond_reaction(
    state: &mut EncounterState,
    prompt: &PendingPrompt,
    values: &[u32],
    decline: bool,
    take: Option<&str>,
) -> Result<Applied, LiveError> {
    if !values.is_empty() {
        return Err(LiveError::Invalid("a reaction prompt takes `--take [<id>]` or `--decline`, not dice faces".into()));
    }
    let mut held: Held = serde_json::from_value(prompt.metadata.clone()).map_err(unreadable)?;
    let window = held.window.take().ok_or_else(|| LiveError::Invalid("the pending prompt holds no reaction window".into()))?;
    let listed = || window.options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>().join(", ");
    let answer = match (decline, take) {
        (true, Some(_)) => return Err(LiveError::Invalid("choose `--take` or `--decline`, not both".into())),
        (false, None) => return Err(LiveError::Invalid(format!("answer with `--take [<id>]` or `--decline`; the options are {}", listed()))),
        (true, None) => ReactionAnswer::Pass,
        (false, Some("")) if window.options.len() == 1 => ReactionAnswer::Take(window.options[0].id.clone()),
        (false, Some("")) => return Err(LiveError::Invalid(format!("several reactions are on offer; name one with `--take <id>`: {}", listed()))),
        (false, Some(id)) if window.option(id).is_some() => ReactionAnswer::Take(id.into()),
        (false, Some(id)) => return Err(LiveError::Invalid(format!("{id} is not on offer; the options are {}", listed()))),
    };
    match (&window.trigger, &mut held.request) {
        (WindowTrigger::Opportunity { .. }, StepRequest::Move { opportunity, declined, .. }) => match &answer {
            ReactionAnswer::Take(id) => opportunity.push(OpportunityAttack { reactor_id: window.reactor_id.clone(), attack_id: Some(id.clone()) }),
            ReactionAnswer::Pass => declined.push(window.reactor_id.clone()),
        },
        (WindowTrigger::Opportunity { .. }, _) => return Err(LiveError::Invalid("an Opportunity Attack prompt must hold a move".into())),
        (WindowTrigger::Hit { .. } | WindowTrigger::SpellCast { .. }, _) => held.answers.push(answer.clone()),
    }
    held.answered += 1;
    state.pending = None;
    let (text, hidden) = match &answer {
        ReactionAnswer::Take(id) => (format!("answered: takes {}", window.option(id).map_or(id.as_str(), |o| o.name.as_str())), false),
        ReactionAnswer::Pass => ("declined".to_string(), !state.is_party(&window.reactor_id)),
    };
    let mut applied = run_engine(state, held)?;
    applied.items.insert(0, prompt_line(prompt, &text, hidden));
    Ok(applied)
}

/// The request a prompt holds. Prompts saved before end-turn took
/// legendary actions hold a bare `"end_turn"`.
fn stored_request(value: &Value) -> Result<StepRequest, serde_json::Error> {
    if value.as_str() == Some("end_turn") {
        return Ok(StepRequest::end_turn());
    }
    serde_json::from_value(value.clone())
}

/// Hold a PC's `bench add` until the user enters its initiative d20.
fn add_prompt(state: &mut EncounterState, cmd: &Command, owner: &str) -> Applied {
    let message = format!("{owner}: enter 1 d20 face");
    state.pending = Some(PendingPrompt {
        id: format!("dice-{}-0", state.rng.cursor),
        kind: "dice".into(),
        actor_id: owner.into(),
        message: message.clone(),
        sides: Some(20),
        remaining: 1,
        metadata: serde_json::json!({ "add": cmd }),
    });
    Applied::line("prompt", Some(owner), LogLine::same(format!("PROMPT {message}")))
}

fn prompt_line(prompt: &PendingPrompt, answer: &str, hidden: bool) -> (EngineEvent, LogLine) {
    let text = format!("PROMPT {} {answer}", prompt.message);
    let line = if hidden { LogLine::hidden(text.clone()) } else { LogLine::same(text.clone()) };
    (
        EngineEvent {
            kind: "prompt_answered".into(),
            message: text.clone(),
            actor_id: Some(prompt.actor_id.clone()),
            target_id: None,
            roll: None,
            total: None,
            damage: None,
            player_dice: false,
        },
        line,
    )
}

fn event_line(state: &EncounterState, e: &EngineEvent) -> LogLine {
    let mut text = e.message.clone();
    if let Some(roll) = e.roll {
        text.push_str(&format!(" [d20 {roll}]"));
    }
    if e.player_dice {
        text.push_str(" (player dice)");
    }
    let target = e.target_id.as_deref().unwrap_or_default();
    let monster_target = !target.is_empty() && !state.is_party(target);
    let word = state.combatants.iter().find(|c| c.id == target).map(|c| wounded(c).word());
    match (e.kind.as_str(), monster_target, word) {
        ("damage", true, Some(word)) => {
            LogLine::replaced(text, format!("{target} takes damage ({word})"))
        }
        ("heal", true, Some(word)) => LogLine::replaced(text, format!("{target} regains HP ({word})")),
        ("temp_hp", true, Some(_)) => LogLine::replaced(text, format!("{target} gains temporary HP")),
        ("recharge", _, _) if !state.is_party(e.actor_id.as_deref().unwrap_or_default()) => LogLine::hidden(text),
        ("agent_clause" | "upcast_clause", _, _) if !state.is_party(e.actor_id.as_deref().unwrap_or_default()) => LogLine::hidden(text),
        ("legendary", _, _) if !state.is_party(e.actor_id.as_deref().unwrap_or_default()) => {
            let public = text.rsplit_once(" (").map_or(text.as_str(), |(head, _)| head).to_string();
            LogLine::replaced(text, public)
        }
        _ => LogLine::same(text),
    }
}

/// Names the standing assumptions whose subject is the event's actor or target.
fn assumption_tag(state: &EncounterState, e: &EngineEvent) -> String {
    let involved = |id: &str| [e.actor_id.as_deref(), e.target_id.as_deref()].contains(&Some(id));
    let paths: Vec<&str> = state
        .standing_assumptions
        .iter()
        .filter(|a| {
            let mut segments = a.path.split('.');
            match (segments.next(), segments.next()) {
                (Some("stat_blocks"), Some(block)) => {
                    state.combatants.iter().any(|c| c.stat_block_id == block && involved(&c.id))
                }
                (Some(first), _) => involved(first),
                _ => false,
            }
        })
        .map(|a| a.path.as_str())
        .collect();
    if paths.is_empty() {
        String::new()
    } else {
        format!(" [standing assumption: {}]", paths.join(", "))
    }
}

fn add_combatant(
    state: &mut EncounterState,
    block: &StatBlock,
    side_id: &str,
    band: Option<RangeBand>,
    engaged_with: Option<&str>,
    face: Option<u32>,
) -> Result<Applied, LiveError> {
    if band.is_some() && engaged_with.is_some() {
        return Err(LiveError::Invalid("give either a band or --engaged-with, not both".into()));
    }
    if band == Some(RangeBand::Engaged) {
        return Err(LiveError::Invalid("use --engaged-with <id> to add a combatant in melee".into()));
    }
    if let Some(other) = engaged_with {
        let target = state
            .combatants
            .iter()
            .find(|c| c.id == other)
            .ok_or_else(|| LiveError::NotFound(format!("combatant {other} not found")))?;
        if target.side_id == side_id {
            return Err(LiveError::Invalid(format!("{other} is on the same side")));
        }
        if state.seals.iter().any(|s| s.members.iter().any(|m| m == other)) {
            return Err(LiveError::Invalid(format!("{other} is sealed off; a new combatant outside the seal cannot engage it")));
        }
    }
    add_snapshot(&mut state.stat_blocks, block).map_err(LiveError::Invalid)?;
    let taken = |id: &str| state.combatants.iter().any(|c| c.id == id);
    let (id, name) = if !taken(&block.id) && !taken(&format!("{}-1", block.id)) {
        (block.id.clone(), block.name.clone())
    } else {
        let n = (2..).find(|n| !taken(&format!("{}-{n}", block.id))).expect("free id");
        (format!("{}-{n}", block.id), format!("{} {n}", block.name))
    };
    if !state.sides.iter().any(|s| s.id == side_id) {
        state.sides.push(side(side_id));
    }
    let mut combatant = new_combatant(id.clone(), name.clone(), block, side_id);
    let band = band.unwrap_or(RangeBand::Near);
    let opponents: Vec<String> = state
        .combatants
        .iter()
        .filter(|c| c.side_id != side_id)
        .map(|c| c.id.clone())
        .collect();
    for other in &opponents {
        let here = match engaged_with {
            Some(e) if e == other => RangeBand::Engaged,
            Some(_) => RangeBand::Near,
            None => band,
        };
        combatant.ranges.insert(other.clone(), here);
        if let Some(o) = state.combatants.iter_mut().find(|c| &c.id == other) {
            o.ranges.insert(id.clone(), here);
            if here == RangeBand::Engaged {
                o.engagement.push(id.clone());
                combatant.engagement.push(other.clone());
            }
        }
    }

    let mut stream = Stream::from_state(state.rng.clone());
    let drawn = stream.roll_die(20);
    let natural = face.unwrap_or(drawn);
    state.rng = stream.state();
    let total = natural as i32 + block.initiative;
    let slot = state
        .initiative_order
        .iter()
        .position(|other| state.initiative_rolls.get(other).copied().unwrap_or(i32::MIN) < total)
        .unwrap_or(state.initiative_order.len());
    state.initiative_order.insert(slot, id.clone());
    state.initiative_rolls.insert(id.clone(), total);
    state.combatants.push(combatant);

    let position = match engaged_with {
        Some(other) => format!("engaged with {other}"),
        None => band_word(band).into(),
    };
    let mut applied = Applied::line(
        "add",
        Some(&id),
        LogLine::same(format!(
            "ADD {id} ({name}) joins {side_id}, initiative {total}, {position}{}",
            if face.is_some() { " (player dice)" } else { "" }
        )),
    );
    applied.items[0].0.player_dice = face.is_some();
    applied.items[0].0.roll = Some(natural);
    applied.items[0].0.total = Some(total);
    if let Some(other) = engaged_with {
        for event in engine::zone_engagement_changed(state, &[id.as_str(), other])? {
            let line = event_line(state, &event).tagged(&assumption_tag(state, &event));
            applied.items.push((event, line));
        }
    }
    Ok(applied)
}

fn atomically(
    state: &mut EncounterState,
    f: impl FnOnce(&mut EncounterState) -> Result<Applied, LiveError>,
) -> Result<Applied, LiveError> {
    let mut next = state.clone();
    let applied = f(&mut next)?;
    *state = next;
    Ok(applied)
}

fn remove_combatant(state: &mut EncounterState, id: &str, reason: &str) -> Result<Applied, LiveError> {
    if !state.combatants.iter().any(|c| c.id == id) {
        return Err(LiveError::NotFound(format!("combatant {id} not found")));
    }
    let mut applied = Applied::line("remove", Some(id), LogLine::same(format!("REMOVE {id} (reason: {reason})")));
    state.pending_delayed.retain(|p| p.bearer != id);
    if state.active_turn.as_deref() == Some(id) && state.initiative_order.len() > 1 {
        let turn = run_engine(state, Held { engine_fills_rest: true, ..Held::new(StepRequest::end_turn()) })?;
        applied.items.extend(turn.items);
    }
    for event in engine::end_concentration_on_leaving(state, &[id.to_string()])? {
        let line = event_line(state, &event).tagged(&assumption_tag(state, &event));
        applied.items.push((event, line));
    }
    state.combatants.retain(|c| c.id != id);
    forget_combatant(state, id);
    Ok(applied)
}

fn forget_combatant(state: &mut EncounterState, id: &str) {
    state.initiative_order.retain(|c| c != id);
    state.initiative_rolls.remove(id);
    state.pending_delayed.retain(|p| p.bearer != id);
    for c in &mut state.combatants {
        c.engagement.retain(|e| e != id);
        c.ranges.remove(id);
    }
    if state.active_turn.as_deref() == Some(id) {
        state.active_turn = None;
    }
}

fn side(id: &str) -> Side {
    let name = match id {
        PARTY_SIDE => "Party".to_string(),
        "monsters" => "Monsters".to_string(),
        other => other.to_string(),
    };
    Side { id: id.into(), name }
}

fn farther(a: RangeBand, b: RangeBand) -> RangeBand {
    let rank = |band| match band {
        RangeBand::Engaged => 0,
        RangeBand::Near => 1,
        RangeBand::Far => 2,
    };
    if rank(a) >= rank(b) {
        a
    } else {
        b
    }
}

fn band_word(band: RangeBand) -> &'static str {
    match band {
        RangeBand::Engaged => "engaged",
        RangeBand::Near => "near",
        RangeBand::Far => "far",
    }
}

fn remaining_speed(state: &EncounterState, actor: &str) -> Result<u32, LiveError> {
    let c = state
        .combatants
        .iter()
        .find(|c| c.id == actor)
        .ok_or_else(|| LiveError::NotFound(format!("combatant {actor} not found")))?;
    Ok(crate::engine::walk_speed(state, c).saturating_sub(c.action_economy.movement_used_feet))
}

fn rule_tag(rule: &Option<String>) -> String {
    rule.as_ref().map(|r| format!(" [house rule: {r}]")).unwrap_or_default()
}

fn compact(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Roll a dice expression such as `2d6+3`, `d20` or `1d4-1+1d6`.
pub fn roll_expression(stream: &mut Stream, expression: &str) -> Result<(i32, Vec<u32>), LiveError> {
    let bad = || LiveError::Invalid(format!("`{expression}` is not a dice expression like 2d6+3"));
    let compact: String = expression.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return Err(bad());
    }
    let mut terms = Vec::new();
    let mut sign = 1;
    let mut current = String::new();
    let mut signed = false;
    for ch in compact.chars() {
        if ch == '+' || ch == '-' {
            if !current.is_empty() {
                terms.push((sign, std::mem::take(&mut current)));
            } else if signed || !terms.is_empty() {
                return Err(bad());
            }
            signed = true;
            sign = if ch == '-' { -1 } else { 1 };
        } else {
            signed = false;
            current.push(ch);
        }
    }
    if current.is_empty() {
        return Err(bad());
    }
    terms.push((sign, current));
    let mut total = 0i32;
    let mut faces = Vec::new();
    for (sign, term) in terms {
        if let Some((count, sides)) = term.split_once(['d', 'D']) {
            let count: u32 = if count.is_empty() { 1 } else { count.parse().map_err(|_| bad())? };
            let sides: u32 = sides.parse().map_err(|_| bad())?;
            if count == 0 || count > 1000 || sides == 0 {
                return Err(bad());
            }
            for _ in 0..count {
                let face = stream.roll_die(sides);
                faces.push(face);
                total += sign * face as i32;
            }
        } else {
            let flat: i32 = term.parse().map_err(|_| bad())?;
            total += sign * flat;
        }
    }
    Ok((total, faces))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounter::EndState;
    use crate::reaction::{ReactionWindow, WindowTrigger};

    fn block(rel: &str) -> StatBlock {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data").join(rel);
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
    }

    fn spec(pc_dice: PcDice) -> StartSpec {
        StartSpec {
            id: "test-1".into(),
            origin_directory: "/tmp".into(),
            entrants: vec![
                Entrant { stat_block: block("party/standard/standard-striker-03.json"), side: PARTY_SIDE.into(), band: RangeBand::Near },
                Entrant { stat_block: block("fixtures/goblin-warrior.json"), side: "monsters".into(), band: RangeBand::Near },
            ],
            seed: 42,
            surprised: vec![],
            individual_initiative: true,
            pc_dice,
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
        }
    }

    fn attack(state: &EncounterState) -> Command {
        let actor = state.active_turn.clone().expect("active turn");
        let (action, target) = if actor == "standard-striker-03" {
            ("longbow", "goblin-warrior")
        } else {
            ("shortbow", "standard-striker-03")
        };
        Command::Action {
            actor,
            action: action.into(),
            targets: vec![target.into()],
            slot: None,
            extra: false,
        }
    }

    fn lines(outcome: &Outcome) -> Vec<String> {
        outcome.events.iter().map(|e| e.line.clone()).collect()
    }

    fn caster_spec() -> StartSpec {
        let mut spec = spec(PcDice::Engine);
        spec.entrants.insert(
            0,
            Entrant {
                stat_block: block("party/standard/standard-caster-05.json"),
                side: PARTY_SIDE.into(),
                band: RangeBand::Near,
            },
        );
        spec
    }

    fn turn_of(state: &mut EncounterState, id: &str) {
        while state.active_turn.as_deref() != Some(id) {
            execute(state, Command::end_turn()).unwrap();
        }
    }

    fn cast_at(actor: &str, action: &str, slot: Option<u8>) -> Command {
        Command::Action {
            actor: actor.into(),
            action: action.into(),
            targets: vec!["goblin-warrior".into()],
            slot,
            extra: false,
        }
    }

    const CASTER: &str = "standard-caster-05";

    #[test]
    fn the_cast_card_names_a_combatant_the_type_limit_skips() {
        let (mut state, _) = start(caster_spec()).unwrap();
        let hold = crate::spell::SpellBook::srd().unwrap().get("hold-person").unwrap().clone();
        let card_for = |state: &EncounterState| {
            let caster = crate::cast_card::CardCaster::find(state, CASTER).unwrap();
            let mut card = crate::cast_card::card(&hold, Some(caster), None).unwrap();
            crate::cast_card::flag_gated_out(&mut card, state);
            card
        };
        let set_type = |state: &mut EncounterState, creature_type: &str| {
            for stat in state.stat_blocks.iter_mut().filter(|s| s.stat_block.id == "goblin-warrior") {
                stat.stat_block.creature_type = creature_type.into();
            }
        };
        set_type(&mut state, "Undead");
        let card = card_for(&state);
        assert_eq!(card.gated_out.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(), ["goblin-warrior"]);
        assert!(card.text.contains("goblin-warrior (Undead)") && card.text.contains("skipped"), "{}", card.text);
        set_type(&mut state, "Humanoid");
        assert!(card_for(&state).gated_out.is_empty(), "a humanoid is reached");
        set_type(&mut state, "Undead");
        state.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().end_state = crate::encounter::EndState::Dead;
        assert!(card_for(&state).gated_out.is_empty(), "a dead combatant is not a target");
    }

    #[test]
    fn a_wrong_target_count_is_refused_with_the_cast_cards_sentence() {
        let (mut state, _) = start(caster_spec()).unwrap();
        turn_of(&mut state, CASTER);
        let fire_bolt = crate::spell::SpellBook::srd().unwrap().get("fire-bolt").unwrap().clone();
        let caster = crate::cast_card::CardCaster::find(&state, CASTER).unwrap();
        let card = crate::cast_card::card(&fire_bolt, Some(caster), None).unwrap();
        let mut two = cast_at(CASTER, "fire-bolt", None);
        if let Command::Action { targets, .. } = &mut two {
            targets.push(CASTER.into());
        }
        let err = execute(&mut state, two).unwrap_err().to_string();
        assert!(err.contains(&card.targets.to_string()) && card.text.contains(&card.targets.to_string()), "{err}");
        assert!(err.contains("takes 1 target id; 2 given"), "{err}");
        let mut none = cast_at(CASTER, "fire-bolt", None);
        if let Command::Action { targets, .. } = &mut none {
            targets.clear();
        }
        assert!(execute(&mut state, none).unwrap_err().to_string().contains("0 given"));
        execute(&mut state, cast_at(CASTER, "fire-bolt", None)).unwrap();
    }

    #[test]
    fn fly_takes_one_id_at_level_3_two_at_level_4_and_refuses_the_rest() {
        let mut spec = caster_spec();
        let block = &mut spec.entrants[0].stat_block;
        block.spell_slots.as_mut().unwrap()[3] = 1;
        block.actions.push(serde_json::from_value(serde_json::json!({"id": "fly", "name": "Fly", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "fly", "slot_level": 3, "upcast": false}}]})).unwrap());
        let (mut state, _) = start(spec).unwrap();
        turn_of(&mut state, CASTER);
        let fly = |slot: Option<u8>, ids: &[&str]| Command::Action {
            actor: CASTER.into(),
            action: "fly".into(),
            targets: ids.iter().map(|i| i.to_string()).collect(),
            slot,
            extra: false,
        };
        let refused = |state: &mut EncounterState, slot: Option<u8>, ids: &[&str]| execute(state, fly(slot, ids)).unwrap_err().to_string();
        let before = serde_json::to_value(&state).unwrap();
        assert!(refused(&mut state, None, &[CASTER, "goblin-warrior"]).contains("casts fly at level 3, which takes 1 target id; 2 given"));
        assert!(refused(&mut state, None, &[]).contains("takes 1 target id; 0 given"));
        assert!(refused(&mut state, Some(4), &[CASTER, "goblin-warrior", "standard-striker-03"]).contains("casts fly at level 4, which takes 1 to 2 target ids; 3 given"));
        assert_eq!(serde_json::to_value(&state).unwrap(), before, "a refused cast spends nothing");
        execute(&mut state, fly(Some(4), &[CASTER, "standard-striker-03"])).unwrap();
        let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
        assert_eq!(caster.resources.get(&format!("{CASTER}:slot:4")), Some(&1));
    }

    #[test]
    fn slot_spends_the_named_slot_and_scales_the_spell() {
        let (mut state, _) = start(caster_spec()).unwrap();
        execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.hp".into(),
                value: Some(Value::from(500)),
                reason: "test".into(),
                rule: None,
                standing: false,
            },
        )
        .unwrap();
        turn_of(&mut state, CASTER);
        let outcome = execute(&mut state, cast_at(CASTER, "magic-missile", Some(3))).unwrap();
        let darts = outcome
            .events
            .iter()
            .filter(|e| e.event.kind == "damage")
            .count();
        assert_eq!(darts, 5, "{:?}", lines(&outcome));
        let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
        assert_eq!(caster.resources.get(&format!("{CASTER}:slot:3")), Some(&1));
        assert_eq!(caster.resources.get(&format!("{CASTER}:slot:1")), None);
        assert!(replay(&state).matches);
    }

    #[test]
    fn slot_refusals_give_their_reason() {
        let (mut state, _) = start(caster_spec()).unwrap();
        turn_of(&mut state, CASTER);
        let refused =
            |state: &mut EncounterState, cmd: Command| execute(state, cmd).unwrap_err().to_string();
        assert!(refused(&mut state, cast_at(CASTER, "fire-bolt", Some(1)))
            .contains("casts no leveled spell"));
        assert!(refused(&mut state, cast_at(CASTER, "fireball", Some(2))).contains("level 3 spell"));
        assert!(
            refused(&mut state, cast_at(CASTER, "magic-missile", Some(4)))
                .contains("no level 4 spell slot left")
        );
        turn_of(&mut state, "standard-striker-03");
        assert!(refused(
            &mut state,
            cast_at("standard-striker-03", "longbow", Some(1))
        )
        .contains("has no spell slots"));
    }

    #[test]
    fn a_history_without_a_slot_replays() {
        let (mut state, _) = start(caster_spec()).unwrap();
        turn_of(&mut state, CASTER);
        execute(&mut state, cast_at(CASTER, "magic-missile", None)).unwrap();
        let record = state.command_history.last().unwrap();
        assert!(
            record.args.to_string().contains("magic-missile")
                && !record.args.to_string().contains("slot"),
            "{}",
            record.args
        );
        assert!(replay(&state).matches);
    }

    /// A party fight with a wolf of the striker's, summoned by `conjure`.
    fn with_a_wolf(command: crate::summon::SummonCommand) -> EncounterState {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let mut wolf = state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().clone();
        wolf.id = "wolf".into();
        wolf.name = "Wolf".into();
        wolf.side_id = PARTY_SIDE.into();
        wolf.summon = Some(crate::encounter::SummonLink { summoner: "standard-striker-03".into(), spell_id: "conjure".into(), command, commanded: false });
        state.combatants.push(wolf);
        state.initiative_order.push("wolf".into());
        state.initiative_rolls.insert("wolf".into(), 1);
        state
    }

    #[test]
    fn the_digest_shows_who_a_summon_belongs_to() {
        let state = with_a_wolf(crate::summon::SummonCommand::BonusAction);
        for view in [crate::digest::digest(&state), crate::digest::public_digest(&state)] {
            let wolf = view["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "wolf").unwrap().clone();
            assert_eq!(wolf["summoner"], "standard-striker-03");
            assert_eq!(wolf["summon_spell"], "conjure");
            assert_eq!(wolf["summon_command"], "bonus_action");
            assert_eq!(wolf["commanded"], false);
            let striker = view["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "standard-striker-03").unwrap().clone();
            assert!(striker.get("summoner").is_none());
        }
    }

    #[test]
    fn removing_a_summoner_live_vanishes_its_summons() {
        let mut state = with_a_wolf(crate::summon::SummonCommand::Free);
        let outcome = execute(&mut state, Command::Remove { id: "standard-striker-03".into(), reason: "leaves".into() }).unwrap();
        assert!(lines(&outcome).iter().any(|l| l.contains("wolf vanishes")), "{:?}", lines(&outcome));
        assert_eq!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().end_state, EndState::Vanished);
    }

    #[test]
    fn live_refuses_an_uncommanded_summon_any_action_but_dodge() {
        let mut state = with_a_wolf(crate::summon::SummonCommand::BonusAction);
        state.active_turn = Some("wolf".into());
        let action = |id: &str| Command::Action { actor: "wolf".into(), action: id.into(), targets: vec!["goblin-warrior".into()], slot: None, extra: false };
        let name = state.combatants.iter().find(|c| c.id == "wolf").unwrap().stat_block_id.clone();
        let refused = state.stat_blocks.iter().find(|s| s.id == name).unwrap().stat_block.actions[0].id.clone();
        let err = execute(&mut state, action(&refused)).unwrap_err();
        assert!(err.to_string().contains("command first or Dodge"), "{err}");
        assert!(execute(&mut state, action("dodge")).is_ok());
    }

    #[test]
    fn public_view_hides_monster_temp_hp_amounts() {
        let (state, _) = start(spec(PcDice::Engine)).unwrap();
        let gained = |target: &str| EngineEvent {
            kind: "temp_hp".into(),
            message: format!("{target} gains 7 temporary HP"),
            actor_id: Some(target.into()),
            target_id: Some(target.into()),
            roll: None,
            total: None,
            damage: None,
            player_dice: false,
        };
        let monster = event_line(&state, &gained("goblin-warrior"));
        assert_eq!(monster, LogLine::replaced("goblin-warrior gains 7 temporary HP", "goblin-warrior gains temporary HP"));
        let pc = event_line(&state, &gained("standard-striker-03"));
        assert_eq!(pc, LogLine::same("standard-striker-03 gains 7 temporary HP"));
    }

    #[test]
    fn undo_restores_the_dice_stream() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let first = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        let undone = execute(&mut state, Command::Undo).unwrap();
        assert!(undone.events[0].line.starts_with("UNDO reverts entry [1] (action)"), "{:?}", lines(&undone));
        let again = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        assert_eq!(lines(&first), lines(&again));
        assert_eq!(state.command_history.len(), 3);
        assert!(replay(&state).matches);
    }

    #[test]
    fn replay_matches_and_finds_divergence() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        execute(&mut state, Command::end_turn()).unwrap();
        execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.hp".into(),
                value: Some(Value::from(3)),
                reason: "test".into(),
                rule: None,
                standing: false,
            },
        )
        .unwrap();
        execute(&mut state, Command::Roll { expression: "1d6".into(), reason: "luck".into(), rule: None }).unwrap();
        let report = replay(&state);
        assert!(report.matches, "{report:?}");
        assert_eq!(report.commands, 4);

        state.command_history[1].state_hash = "bogus".into();
        assert_eq!(replay(&state).first_divergence, Some(1));
    }

    #[test]
    fn ask_mode_prompts_for_pc_initiative_before_round_one() {
        let striker = block("party/standard/standard-striker-03.json");
        let (mut state, started) = start(spec(PcDice::Ask)).unwrap();
        let prompt = started.pending.clone().expect("initiative prompt");
        assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str(), prompt.sides, prompt.remaining), ("dice", "standard-striker-03", Some(20), 1));
        assert!(lines(&started).iter().any(|l| l.starts_with("PROMPT ")), "{:?}", lines(&started));
        assert_eq!((state.round, state.active_turn.clone()), (0, None));
        assert!(matches!(execute(&mut state, Command::end_turn()), Err(LiveError::Pending(_))));

        let answered = execute(&mut state, Command::Respond { values: vec![17], decline: false, take: None }).unwrap();
        assert!(state.pending.is_none());
        assert_eq!(state.initiative_rolls["standard-striker-03"], 17 + striker.initiative);
        assert_eq!(state.round, 1);
        assert!(state.active_turn.is_some());
        assert!(lines(&answered).iter().any(|l| l.contains("answered 17 (player dice)")), "{:?}", lines(&answered));
        let rolled = format!("standard-striker-03 rolled {} (player dice)", 17 + striker.initiative);
        assert!(lines(&answered).contains(&rolled), "{:?}", lines(&answered));
        assert!(replay(&state).matches);

        execute(&mut state, Command::Undo).unwrap();
        assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), Some(prompt.id));
    }

    #[test]
    fn surprised_pc_enters_both_initiative_dice_and_keeps_the_lower() {
        let striker = block("party/standard/standard-striker-03.json");
        let mut surprised = spec(PcDice::Ask);
        surprised.surprised = vec!["standard-striker-03".into()];
        let (mut state, started) = start(surprised).unwrap();
        assert_eq!(started.pending.as_ref().map(|p| p.remaining), Some(2));
        execute(&mut state, Command::Respond { values: vec![15, 4], decline: false, take: None }).unwrap();
        assert_eq!(state.initiative_rolls["standard-striker-03"], 4 + striker.initiative);
        assert!(replay(&state).matches);
    }

    #[test]
    fn repeated_standing_override_replaces_the_assumption() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        for hp in [5, 3] {
            execute(
                &mut state,
                Command::Override {
                    path: "goblin-warrior.hp".into(),
                    value: Some(Value::from(hp)),
                    reason: format!("hp {hp}"),
                    rule: None,
                    standing: true,
                },
            )
            .unwrap();
        }
        assert_eq!(state.standing_assumptions.len(), 1);
        assert_eq!(state.standing_assumptions[0].value, Value::from(3));
        let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        assert!(lines(&fought).iter().all(|l| l.ends_with(" [standing assumption: goblin-warrior.hp]")), "{:?}", lines(&fought));
    }

    #[test]
    fn declined_pc_initiative_is_not_marked_as_player_dice() {
        let mut two = spec(PcDice::Ask);
        let striker = two.entrants[0].clone();
        two.entrants.insert(1, striker);
        let (mut state, started) = start(two).unwrap();
        assert_eq!(started.pending.as_ref().map(|p| p.actor_id.as_str()), Some("standard-striker-03-1"));
        execute(&mut state, Command::Respond { values: vec![12], decline: false, take: None }).unwrap();
        assert_eq!(state.pending.as_ref().map(|p| p.actor_id.as_str()), Some("standard-striker-03-2"));
        let declined = execute(&mut state, Command::Respond { values: vec![], decline: true, take: None }).unwrap();
        let line = |id: &str| lines(&declined).into_iter().find(|l| l.starts_with(&format!("{id} rolled "))).expect(id);
        assert!(line("standard-striker-03-1").ends_with("(player dice)"), "{:?}", lines(&declined));
        assert!(!line("standard-striker-03-2").contains("(player dice)"), "{:?}", lines(&declined));
    }

    #[test]
    fn declined_damage_after_an_entered_attack_roll_is_not_marked() {
        let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
        if state.active_turn.as_deref() != Some("standard-striker-03") {
            execute(&mut state, Command::end_turn()).unwrap();
        }
        let asked = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        let d20s = asked.pending.expect("attack roll prompt").remaining as usize;
        let hit = execute(&mut state, Command::Respond { values: vec![20; d20s], decline: false, take: None }).unwrap();
        assert_eq!(hit.pending.as_ref().map(|p| p.kind.as_str()), Some("dice"), "{:?}", lines(&hit));
        let resolved = lines(&execute(&mut state, Command::Respond { values: vec![], decline: true, take: None }).unwrap());
        let attack_line = resolved.iter().find(|l| l.contains(" attacks ")).expect("attack line");
        assert!(attack_line.ends_with("(player dice)"), "{resolved:?}");
        let damage_line = resolved.iter().find(|l| l.starts_with("goblin-warrior takes ")).expect("damage line");
        assert!(!damage_line.contains("(player dice)"), "{resolved:?}");
    }

    #[test]
    fn grouped_ask_initiative_marks_every_pc_sharing_the_roll() {
        let mut grouped = spec(PcDice::Ask);
        let striker = grouped.entrants[0].clone();
        grouped.entrants.insert(1, striker);
        grouped.individual_initiative = false;
        let (mut state, started) = start(grouped).unwrap();
        assert_eq!(started.pending.as_ref().map(|p| p.remaining), Some(1));
        let answered = lines(&execute(&mut state, Command::Respond { values: vec![13], decline: false, take: None }).unwrap());
        assert!(state.pending.is_none());
        for id in ["standard-striker-03-1", "standard-striker-03-2"] {
            let line = answered.iter().find(|l| l.starts_with(&format!("{id} rolled "))).expect(id);
            assert!(line.ends_with("(player dice)"), "{answered:?}");
        }
        let goblin = answered.iter().find(|l| l.starts_with("goblin-warrior rolled ")).unwrap();
        assert!(!goblin.contains("(player dice)"), "{answered:?}");
    }

    #[test]
    fn plain_override_clears_a_standing_assumption_on_the_same_path() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        for standing in [true, false] {
            execute(
                &mut state,
                Command::Override {
                    path: "goblin-warrior.hp".into(),
                    value: Some(Value::from(5)),
                    reason: "t".into(),
                    rule: None,
                    standing,
                },
            )
            .unwrap();
        }
        assert!(state.standing_assumptions.is_empty());
        let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        assert!(!lines(&fought).iter().any(|l| l.contains("standing assumption")), "{:?}", lines(&fought));
    }

    #[test]
    fn ask_mode_prompts_for_an_added_pc_initiative() {
        let striker = block("party/standard/standard-striker-03.json");
        let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
        let add = |block: &StatBlock, side: &str| Command::Add {
            stat_block: Box::new(block.clone()),
            side: side.into(),
            band: None,
            engaged_with: None,
        };
        let goblin = block("fixtures/goblin-warrior.json");
        assert!(execute(&mut state, add(&goblin, "monsters")).unwrap().pending.is_none());

        let asked = execute(&mut state, add(&striker, PARTY_SIDE)).unwrap();
        let prompt = asked.pending.expect("initiative prompt for the added PC");
        assert_eq!((prompt.sides, prompt.remaining), (Some(20), 1));
        assert!(!state.combatants.iter().any(|c| c.id == "standard-striker-03-2"));
        assert!(matches!(execute(&mut state, Command::end_turn()), Err(LiveError::Pending(_))));

        let added = lines(&execute(&mut state, Command::Respond { values: vec![14], decline: false, take: None }).unwrap());
        assert_eq!(state.initiative_rolls["standard-striker-03-2"], 14 + striker.initiative);
        let line = added.iter().find(|l| l.starts_with("ADD standard-striker-03-2 ")).expect("add line");
        assert!(line.ends_with("(player dice)"), "{added:?}");
        assert!(replay(&state).matches);

        execute(&mut state, Command::Undo).unwrap();
        assert!(state.pending.is_some());
        let declined = lines(&execute(&mut state, Command::Respond { values: vec![], decline: true, take: None }).unwrap());
        let line = declined.iter().find(|l| l.starts_with("ADD standard-striker-03-2 ")).expect("add line");
        assert!(!line.contains("(player dice)"), "{declined:?}");
    }

    #[test]
    fn engine_mode_rolls_pc_initiative_without_a_prompt() {
        let (state, started) = start(spec(PcDice::Engine)).unwrap();
        assert!(started.pending.is_none());
        assert_eq!(state.round, 1);
        assert_eq!(state.initiative_order.len(), 2);
    }

    #[test]
    fn standing_override_records_an_assumption_and_tags_affected_lines() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let set = execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.hp".into(),
                value: Some(Value::from(5)),
                reason: "wounded scout".into(),
                rule: None,
                standing: true,
            },
        )
        .unwrap();
        assert_eq!(state.standing_assumptions.len(), 1);
        assert_eq!(state.standing_assumptions[0].path, "goblin-warrior.hp");
        assert_eq!(state.standing_assumptions[0].value, Value::from(5));
        assert_eq!(state.standing_assumptions[0].reason, "wounded scout");
        assert!(lines(&set)[0].ends_with("(reason: wounded scout) [standing assumption]"), "{:?}", lines(&set));

        let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        assert!(
            lines(&fought).iter().all(|l| l.ends_with(" [standing assumption: goblin-warrior.hp]")),
            "{:?}",
            lines(&fought)
        );
        let public = crate::log::render_public(&state.log);
        assert!(public.contains("OVERRIDE goblin-warrior.hp (reason: wounded scout) [standing assumption]"), "{public}");
        assert!(replay(&state).matches);

        execute(&mut state, Command::Undo).unwrap();
        execute(&mut state, Command::Undo).unwrap();
        assert!(state.standing_assumptions.is_empty());
    }

    #[test]
    fn public_view_keeps_the_assumption_tag_on_monster_damage() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.max_hp".into(),
                value: Some(Value::from(100)),
                reason: "elite".into(),
                rule: None,
                standing: true,
            },
        )
        .unwrap();
        let damage = |state: &EncounterState| {
            crate::log::render_public(&state.log).lines().find(|l| l.contains("goblin-warrior takes damage (")).map(str::to_string)
        };
        for _ in 0..20 {
            if damage(&state).is_some() {
                break;
            }
            if state.active_turn.as_deref() == Some("standard-striker-03") {
                let cmd = attack(&state);
                execute(&mut state, cmd).unwrap();
            }
            execute(&mut state, Command::end_turn()).unwrap();
        }
        let line = damage(&state).expect("the striker hits the goblin within ten rounds");
        assert!(line.ends_with(" [standing assumption: goblin-warrior.max_hp]"), "{line}");
        let full = crate::log::render(&state.log);
        assert!(full.lines().any(|l| l.contains("goblin-warrior takes ") && l.ends_with(" damage [standing assumption: goblin-warrior.max_hp]")), "{full}");
    }

    #[test]
    fn plain_override_sets_no_assumption() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let set = execute(
            &mut state,
            Command::Override { path: "goblin-warrior.hp".into(), value: Some(Value::from(5)), reason: "t".into(), rule: None, standing: false },
        )
        .unwrap();
        assert!(state.standing_assumptions.is_empty());
        assert!(!lines(&set)[0].contains("standing assumption"));
        let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        assert!(!lines(&fought).iter().any(|l| l.contains("standing assumption")));
    }

    #[test]
    fn stat_block_assumption_tags_every_combatant_using_the_block() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        execute(
            &mut state,
            Command::Override {
                path: "stat_blocks.goblin-warrior.stat_block.armor_class".into(),
                value: Some(serde_json::json!([{ "value": 30 }])),
                reason: "shield wall".into(),
                rule: None,
                standing: true,
            },
        )
        .unwrap();
        let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        let tag = " [standing assumption: stat_blocks.goblin-warrior.stat_block.armor_class]";
        assert!(lines(&fought).iter().all(|l| l.ends_with(tag)), "{:?}", lines(&fought));
    }

    const STRIKER: &str = "standard-striker-03";
    const GOBLIN: &str = "goblin-warrior";

    /// Engage the two combatants, then end turns until `mover` is active.
    fn engage_then_turn_of(state: &mut EncounterState, mover: &str) {
        let actor = state.active_turn.clone().expect("active turn");
        let other = if actor == STRIKER { GOBLIN } else { STRIKER };
        let engage = Command::Move { actor, target: Some(other.into()), band: RangeBand::Engaged, feet: None, opportunity: vec![] };
        execute(state, engage).unwrap();
        while state.active_turn.as_deref() != Some(mover) || state.combatants.iter().any(|c| c.id == mover && c.action_economy.movement_used_feet > 0) {
            execute(state, Command::end_turn()).unwrap();
        }
    }

    fn move_away(mover: &str, reactor: &str) -> Command {
        Command::Move {
            actor: mover.into(),
            target: Some(reactor.into()),
            band: RangeBand::Near,
            feet: None,
            opportunity: vec![OpportunityAttack { reactor_id: reactor.into(), attack_id: None }],
        }
    }

    #[test]
    fn opportunity_attack_on_a_move_undoes_and_replays() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        engage_then_turn_of(&mut state, STRIKER);
        let first = execute(&mut state, move_away(STRIKER, GOBLIN)).unwrap();
        let first_lines = lines(&first);
        assert_eq!(first_lines[0], "OPPORTUNITY ATTACK goblin-warrior on standard-striker-03 (reaction)", "{first_lines:?}");
        assert!(first_lines[1].starts_with("Goblin Warrior attacks"), "{first_lines:?}");
        assert!(state.combatants.iter().find(|c| c.id == GOBLIN).unwrap().action_economy.reaction_used);
        let stored = state.command_history.last().unwrap().args.clone();
        assert_eq!(stored["opportunity"][0]["reactor_id"], GOBLIN);

        execute(&mut state, Command::Undo).unwrap();
        assert!(!state.combatants.iter().find(|c| c.id == GOBLIN).unwrap().action_economy.reaction_used);
        let again = execute(&mut state, move_away(STRIKER, GOBLIN)).unwrap();
        assert_eq!(first_lines, lines(&again));
        assert!(replay(&state).matches);
    }

    #[test]
    fn disengage_stops_provocation_and_undoes_and_replays() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        engage_then_turn_of(&mut state, STRIKER);
        let out = execute(&mut state, Command::Disengage { actor: STRIKER.into(), extra: false }).unwrap();
        assert!(lines(&out)[0].contains("Disengage"), "{:?}", lines(&out));
        assert!(state.combatants.iter().find(|c| c.id == STRIKER).unwrap().action_economy.disengaged);
        let refused = execute(&mut state, move_away(STRIKER, GOBLIN));
        assert!(matches!(&refused, Err(e) if format!("{e:?}").contains("has disengaged")), "{refused:?}");
        let moved = execute(&mut state, Command::Move { actor: STRIKER.into(), target: Some(GOBLIN.into()), band: RangeBand::Near, feet: None, opportunity: vec![] }).unwrap();
        assert!(lines(&moved).iter().all(|l| !l.contains("Opportunity Attack")), "{:?}", lines(&moved));
        assert!(replay(&state).matches);
        execute(&mut state, Command::Undo).unwrap();
        execute(&mut state, Command::Undo).unwrap();
        assert!(!state.combatants.iter().find(|c| c.id == STRIKER).unwrap().action_economy.disengaged);
        assert!(replay(&state).matches);
    }

    #[test]
    fn the_zone_command_and_a_joining_creature_fire_enter_and_undo_and_replay() {
        let mut spec = caster_spec();
        spec.homebrew_spells = vec![crate::spell::SpellEffect::parse(serde_json::json!({
            "id": "guardians", "name": "Guardians", "source": "homebrew", "pasted_source": "Guardians.",
            "level": 3, "casting_time": "action", "concentration": true,
            "effects": [{"zone": {"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["enter"], "spares": "chosen",
                "effect": {"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": false,
                    "damage": [{"dice": "3d8", "type": "radiant"}]}}}}],
        }))
        .unwrap()];
        spec.entrants[0].stat_block.actions.push(
            serde_json::from_value(serde_json::json!({"id": "guardians", "name": "Guardians", "effects": [{"cast": {"spell_id": "guardians", "slot_level": 3, "upcast": false}}]})).unwrap(),
        );
        let (mut state, _) = start(spec).unwrap();
        turn_of(&mut state, CASTER);
        execute(&mut state, Command::Action { actor: CASTER.into(), action: "guardians".into(), targets: vec![], slot: Some(3), extra: false }).unwrap();
        assert_eq!(state.zones.len(), 1);
        let zone = |creature: &str, enter: bool| Command::Zone { zone: "guardians".into(), creature: creature.into(), enter };
        let hp = |state: &EncounterState| state.combatants.iter().find(|c| c.id == GOBLIN).unwrap().hp;
        let before = hp(&state);
        let out = execute(&mut state, zone(GOBLIN, true)).unwrap();
        let got = lines(&out);
        assert!(got.iter().any(|l| l.contains("goblin-warrior enters the zone")), "{got:?}");
        assert!(hp(&state) < before, "enter fired: {got:?}");
        let out = execute(&mut state, zone(GOBLIN, false)).unwrap();
        assert!(lines(&out).iter().any(|l| l.contains("goblin-warrior leaves the zone")));
        assert!(execute(&mut state, zone(GOBLIN, false)).is_err(), "not a member any more");
        let late = block("fixtures/goblin-warrior.json");
        let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: Some(CASTER.into()) };
        let out = execute(&mut state, add).unwrap();
        let got = lines(&out);
        assert!(got.iter().any(|l| l.contains("enter for goblin-warrior-2")), "a creature added in melee fires enter: {got:?}");
        assert!(replay(&state).matches);
        execute(&mut state, Command::Undo).unwrap();
        assert!(!state.combatants.iter().any(|c| c.id == "goblin-warrior-2"));
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_combatant_cannot_be_added_engaged_with_a_sealed_creature() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let pc = state.combatants.iter().find(|c| c.side_id != "monsters").unwrap().id.clone();
        state.seals.push(crate::encounter::SealInstance {
            id: "seal-1".into(),
            spell_id: "sphere".into(),
            source: pc.clone(),
            level: 4,
            concentration: true,
            members: vec![pc.clone()],
            started_round: 1,
            rounds_left: None,
            by_source: false,
            cast: 1,
        });
        let late = block("fixtures/goblin-warrior.json");
        let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: Some(pc.clone()) };
        let err = execute(&mut state, add).unwrap_err();
        assert!(format!("{err:?}").contains("sealed off"), "{err:?}");
    }

    #[test]
    fn escape_ends_the_condition_and_undoes_and_replays() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let actor = state.active_turn.clone().expect("active turn");
        let held = serde_json::json!([{"condition": "restrained", "duration": "permanent", "escape": {"check": "best", "dc": {"fixed": 1}}}]);
        execute(&mut state, Command::Override { path: format!("{actor}.conditions"), value: Some(held), reason: "held".into(), rule: None, standing: false }).unwrap();
        let out = execute(&mut state, Command::Escape { actor: actor.clone(), condition: None }).unwrap();
        let got = lines(&out);
        assert!(got.iter().any(|l| l.contains("succeeds to escape restrained")), "{got:?}");
        let me = |state: &EncounterState| state.combatants.iter().find(|c| c.id == actor).unwrap().clone();
        assert!(me(&state).conditions.is_empty());
        assert!(me(&state).action_economy.action_used);
        assert!(replay(&state).matches);
        let refused = execute(&mut state, Command::Escape { actor: actor.clone(), condition: None });
        assert!(refused.is_err(), "{refused:?}");
        execute(&mut state, Command::Undo).unwrap();
        assert_eq!(me(&state).conditions.len(), 1);
        assert!(!me(&state).action_economy.action_used);
        assert!(replay(&state).matches);
    }

    #[test]
    fn ask_mode_holds_the_move_on_a_pc_reactors_dice() {
        let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
        engage_then_turn_of(&mut state, GOBLIN);
        let before = state.combatants.clone();
        let asked = execute(&mut state, move_away(GOBLIN, STRIKER)).unwrap();
        let prompt = asked.pending.clone().expect("dice prompt");
        assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str(), prompt.sides), ("dice", STRIKER, Some(20)));
        assert_eq!(serde_json::to_value(&state.combatants).unwrap(), serde_json::to_value(&before).unwrap());

        let mut answered = vec![];
        while let Some(p) = state.pending.clone() {
            let out = execute(&mut state, Command::Respond { values: vec![p.sides.unwrap(); p.remaining as usize], decline: false, take: None }).unwrap();
            answered.extend(lines(&out));
        }
        assert!(answered.contains(&"OPPORTUNITY ATTACK standard-striker-03 on goblin-warrior (reaction)".to_string()), "{answered:?}");
        assert!(answered.iter().any(|l| l.contains("attacks") && l.contains("(player dice)")), "{answered:?}");
        assert!(state.combatants.iter().find(|c| c.id == STRIKER).unwrap().action_economy.reaction_used);
        assert!(replay(&state).matches);
    }

    #[test]
    fn pending_dice_prompt_gates_commands() {
        let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
        if state.active_turn.as_deref() != Some("standard-striker-03") {
            execute(&mut state, Command::end_turn()).unwrap();
        }
        let asked = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
        let prompt = asked.pending.clone().expect("dice prompt");
        assert_eq!(prompt.kind, "dice");
        assert!(asked.events[0].line.starts_with("PROMPT "));
        assert!(matches!(execute(&mut state, Command::end_turn()), Err(LiveError::Pending(_))));
        assert!(matches!(
            execute(&mut state, Command::Respond { values: vec![1; prompt.remaining as usize + 1], decline: false, take: None }),
            Err(LiveError::Invalid(_))
        ));

        let mut answered = vec![];
        while let Some(p) = state.pending.clone() {
            let face = p.sides.unwrap();
            let out = execute(&mut state, Command::Respond { values: vec![face; p.remaining as usize], decline: false, take: None }).unwrap();
            answered.extend(lines(&out));
        }
        assert!(answered.iter().any(|l| l.contains("(player dice)")), "{answered:?}");
        execute(&mut state, Command::end_turn()).unwrap();
        let report = replay(&state);
        let names: Vec<_> = state.command_history.iter().map(|r| (r.name.clone(), r.args.clone())).collect();
        assert!(report.matches, "{report:?} {names:?}");
    }

    #[test]
    fn public_view_hides_monster_numbers() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.hp".into(),
                value: Some(Value::from(5)),
                reason: "earlier fight".into(),
                rule: None,
                standing: false,
            },
        )
        .unwrap();
        let public = digest_of(&state, true);
        let goblin = public["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "goblin-warrior").unwrap();
        assert_eq!(goblin["wounded"], "bloodied");
        assert!(goblin.get("hp").is_none());
        assert!(goblin.get("ac").is_some());
        let pc = public["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "standard-striker-03").unwrap();
        assert_eq!(pc["hp"], 28);

        let text = crate::log::render_public(&state.log);
        assert!(text.contains("OVERRIDE goblin-warrior.hp (reason: earlier fight)"), "{text}");
        assert!(!text.contains("= 5"), "{text}");
        assert!(crate::log::render(&state.log).contains("goblin-warrior.hp = 5"));
    }

    #[test]
    fn override_clears_one_array_element() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let set = |state: &mut EncounterState, value: Option<Value>, path: &str| {
            execute(state, Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false })
        };
        set(&mut state, Some(serde_json::json!(["prone", "poisoned"])), "goblin-warrior.conditions").unwrap();
        set(&mut state, None, "goblin-warrior.conditions.0").unwrap();
        let goblin = state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap();
        assert_eq!(goblin.conditions.len(), 1);
        assert!(set(&mut state, None, "goblin-warrior.hp").is_err());
        assert!(set(&mut state, Some(Value::from(1)), "goblin-warrior.id").is_err());
        assert!(set(&mut state, Some(Value::from(1)), "engine_version").is_err());
    }

    #[test]
    fn override_ending_concentration_with_an_incapacitating_condition() {
        let set = |state: &mut EncounterState, path: &str, value: Value| {
            execute(state, Command::Override { path: path.into(), value: Some(value), reason: "t".into(), rule: None, standing: false })
        };
        let concentrating = || {
            let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
            state.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().concentration = Some("bless".into());
            state
        };
        let goblin = |state: &EncounterState| state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration.clone();

        let mut stunned = concentrating();
        stunned.combatants.iter_mut().find(|c| c.id == "standard-striker-03").unwrap().conditions.push(crate::encounter::ConditionInstance {
            source_ability: None,
            condition: crate::stat_block::Condition::Blinded,
            duration: crate::effect::Duration::Concentration,
            source: Some("goblin-warrior".into()),
            ends_on_damage: false,
            started_round: 0, zone: None, escape: None,
        });
        let outcome = set(&mut stunned, "goblin-warrior.conditions", serde_json::json!(["stunned"])).unwrap();
        assert_eq!(goblin(&stunned), None);
        assert!(stunned.combatants.iter().find(|c| c.id == "standard-striker-03").unwrap().conditions.is_empty(), "what it held ends");
        assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));

        let mut prone = concentrating();
        set(&mut prone, "goblin-warrior.conditions", serde_json::json!(["prone"])).unwrap();
        assert_eq!(goblin(&prone), Some("bless".into()), "Prone doesn't incapacitate");

        let mut other = concentrating();
        set(&mut other, "goblin-warrior.hp", Value::from(3)).unwrap();
        assert_eq!(goblin(&other), Some("bless".into()), "an unrelated override leaves it");
    }

    #[test]
    fn override_ending_concentration_for_end_state_and_concentration_overrides() {
        let set = |state: &mut EncounterState, path: &str, value: Value| {
            execute(state, Command::Override { path: path.into(), value: Some(value), reason: "t".into(), rule: None, standing: false })
        };
        let fresh = || start(spec(PcDice::Engine)).unwrap().0;
        let concentrating = || {
            let mut state = fresh();
            state.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().concentration = Some("bless".into());
            state
        };
        let goblin = |state: &EncounterState| state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration.clone();

        for end_state in ["unconscious", "dead", "stable"] {
            let mut state = concentrating();
            let outcome = set(&mut state, "goblin-warrior.end_state", Value::from(end_state)).unwrap();
            assert_eq!(goblin(&state), None, "{end_state}");
            assert!(replay(&state).matches, "{end_state}");
            assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{end_state}: {:?}", lines_of(&outcome));
        }

        let mut active = concentrating();
        set(&mut active, "goblin-warrior.end_state", Value::from("active")).unwrap();
        assert_eq!(goblin(&active), Some("bless".into()), "Active leaves it");

        let mut stunned = fresh();
        set(&mut stunned, "goblin-warrior.conditions", serde_json::json!(["stunned"])).unwrap();
        let outcome = set(&mut stunned, "goblin-warrior.concentration", Value::from("bless")).unwrap();
        assert_eq!(goblin(&stunned), None, "an incapacitated creature can't hold it");
        assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));

        assert!(replay(&stunned).matches);

        let mut able = fresh();
        set(&mut able, "goblin-warrior.concentration", Value::from("bless")).unwrap();
        assert_eq!(goblin(&able), Some("bless".into()), "an able creature keeps it");

        let mut holding = concentrating();
        holding.combatants.iter_mut().find(|c| c.id == "standard-striker-03").unwrap().conditions.push(crate::encounter::ConditionInstance {
            source_ability: None,
            condition: crate::stat_block::Condition::Blinded,
            duration: crate::effect::Duration::Concentration,
            source: Some("goblin-warrior".into()),
            ends_on_damage: false,
            started_round: 0, zone: None, escape: None,
        });
        set(&mut holding, "goblin-warrior.end_state", Value::from("dead")).unwrap();
        assert!(holding.combatants.iter().find(|c| c.id == "standard-striker-03").unwrap().conditions.is_empty(), "what it held ends");

        let mut stale = concentrating();
        stale.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().end_state = EndState::Dead;
        set(&mut stale, "settings.lighting", Value::from("dim_light")).unwrap();
        assert_eq!(goblin(&stale), Some("bless".into()), "an override elsewhere leaves a creature it didn't touch");

        let mut by_id = concentrating();
        set(&mut by_id, "combatants.goblin-warrior.end_state", Value::from("dead")).unwrap();
        assert_eq!(goblin(&by_id), None, "the combatants.<id> path");
        assert!(replay(&by_id).matches);

        let mut by_index = concentrating();
        let index = by_index.combatants.iter().position(|c| c.id == "goblin-warrior").unwrap();
        set(&mut by_index, &format!("combatants.{index}.conditions"), serde_json::json!(["stunned"])).unwrap();
        assert_eq!(goblin(&by_index), None, "the combatants.<index> path");
    }

    #[test]
    fn removal_ending_concentration() {
        let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
        let holding = || {
            let mut state = start(spec(PcDice::Engine)).unwrap().0;
            execute(&mut state, override_cmd("goblin-warrior.concentration", Some(Value::from("haste")))).unwrap();
            execute(
                &mut state,
                override_cmd(
                    "standard-striker-03.conditions",
                    Some(serde_json::json!([{"condition": "blinded", "duration": "concentration", "source": "goblin-warrior"}])),
                ),
            )
            .unwrap();
            execute(
                &mut state,
                override_cmd(
                    "active_modifiers",
                    Some(serde_json::json!([{
                        "target": {"extra_action": {"only": ["one_attack"]}},
                        "change": "none",
                        "remaining": "concentration",
                        "source": "goblin-warrior",
                        "bearer": "standard-striker-03",
                        "on_end": [{"condition": {"condition": "incapacitated", "duration": "until_end_of_next_turn", "source_ability": "haste-lethargy"}}]
                    }])),
                ),
            )
            .unwrap();
            state
        };
        let striker = |state: &EncounterState| {
            let c = state.combatants.iter().find(|c| c.id == "standard-striker-03").unwrap();
            c.conditions.iter().map(|x| x.condition).collect::<Vec<_>>()
        };
        let held = |state: &EncounterState| state.active_modifiers.iter().any(|m| m.source.as_deref() == Some("goblin-warrior"));
        let lethargy = vec![crate::stat_block::Condition::Incapacitated];
        let clear = |state: &mut EncounterState, path: &str| execute(state, override_cmd(path, None));

        let before = holding();
        assert_eq!(striker(&before), vec![crate::stat_block::Condition::Blinded]);
        assert!(held(&before));

        let mut removed = holding();
        let outcome = execute(&mut removed, Command::Remove { id: "goblin-warrior".into(), reason: "flees".into() }).unwrap();
        assert_eq!(striker(&removed), lethargy, "bench remove ends the held condition and fires the modifier's on_end");
        assert!(!held(&removed), "bench remove ends the held modifier");
        let lines = lines_of(&outcome);
        assert_eq!(lines.first().map(String::as_str), Some("REMOVE goblin-warrior (reason: flees)"), "{lines:?}");
        assert!(lines.iter().any(|l| l == "goblin-warrior loses concentration"), "{lines:?}");
        assert!(replay(&removed).matches, "bench remove replays");
        execute(&mut removed, Command::Undo).unwrap();
        assert_eq!(striker(&removed), vec![crate::stat_block::Condition::Blinded], "undo restores what it held");
        assert!(held(&removed));
        assert_eq!(removed.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration, Some("haste".into()));

        let mut by_id = holding();
        let outcome = clear(&mut by_id, "combatants.goblin-warrior").unwrap();
        assert!(!by_id.combatants.iter().any(|c| c.id == "goblin-warrior"));
        assert_eq!(striker(&by_id), lethargy, "clearing combatants.<id> ends what it held");
        assert!(!held(&by_id));
        assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));
        assert!(replay(&by_id).matches, "clearing combatants.<id> replays");

        let mut by_index = holding();
        let index = by_index.combatants.iter().position(|c| c.id == "goblin-warrior").unwrap();
        clear(&mut by_index, &format!("combatants.{index}")).unwrap();
        assert!(!by_index.combatants.iter().any(|c| c.id == "goblin-warrior"));
        assert_eq!(striker(&by_index), lethargy, "clearing combatants.<index> ends what it held");
        assert!(replay(&by_index).matches);
        execute(&mut by_index, Command::Undo).unwrap();
        assert_eq!(striker(&by_index), vec![crate::stat_block::Condition::Blinded], "undo of an override removal restores what it held");
        assert!(held(&by_index));

        for remove in [true, false] {
            let mut cleared = holding();
            execute(&mut cleared, override_cmd("goblin-warrior.concentration", None)).unwrap();
            assert!(held(&cleared), "clearing the field alone leaves what it held");
            let outcome = if remove {
                execute(&mut cleared, Command::Remove { id: "goblin-warrior".into(), reason: "flees".into() }).unwrap()
            } else {
                clear(&mut cleared, "combatants.goblin-warrior").unwrap()
            };
            assert_eq!(striker(&cleared), lethargy, "remove {remove}: a creature that leaves ends what it held");
            assert!(!held(&cleared), "remove {remove}");
            let lines = lines_of(&outcome);
            assert!(lines.iter().any(|l| l == "goblin-warrior leaves; the effects it held by concentration end"), "{lines:?}");
            assert!(!lines.iter().any(|l| l == "goblin-warrior loses concentration"), "{lines:?}");
            assert!(replay(&cleared).matches, "remove {remove}");
        }

        let mut replaced = holding();
        let others: Vec<Value> = replaced
            .combatants
            .iter()
            .filter(|c| c.id != "goblin-warrior")
            .map(|c| serde_json::to_value(c).unwrap())
            .collect();
        let outcome = execute(&mut replaced, override_cmd("combatants", Some(Value::Array(others)))).unwrap();
        assert!(!replaced.combatants.iter().any(|c| c.id == "goblin-warrior"));
        assert_eq!(striker(&replaced), lethargy, "replacing combatants without it ends the condition it held on the bearer");
        assert!(!held(&replaced), "replacing combatants without it ends what it held");
        assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));
        assert!(replay(&replaced).matches, "replacing combatants replays");

        let mut other = holding();
        let striker_index = other.combatants.iter().position(|c| c.id == "standard-striker-03").unwrap();
        let outcome = clear(&mut other, &format!("combatants.{striker_index}.conditions")).unwrap();
        assert_eq!(other.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration, Some("haste".into()), "an override that removes nobody leaves it");
        assert!(held(&other));
        assert!(!lines_of(&outcome).iter().any(|l| l.contains("loses concentration")));

        let mut failed = holding();
        let snapshot = serde_json::to_value(&failed).unwrap();
        assert!(execute(&mut failed, override_cmd("combatants.goblin-warrior.hp", Some(Value::from("many")))).is_err());
        assert_eq!(serde_json::to_value(&failed).unwrap(), snapshot, "a refused override changes nothing");

        let mut plain = start(spec(PcDice::Engine)).unwrap().0;
        execute(&mut plain, Command::Remove { id: "goblin-warrior".into(), reason: "flees".into() }).unwrap();
        assert!(replay(&plain).matches, "bench remove of a creature that isn't concentrating replays");
        let mut plain = start(spec(PcDice::Engine)).unwrap().0;
        clear(&mut plain, "combatants.goblin-warrior").unwrap();
        assert!(replay(&plain).matches, "an override removal of a creature that isn't concentrating replays");
    }

    #[test]
    fn override_removal_cleans_up_the_encounter() {
        let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
        let mentions = |state: &EncounterState, id: &str| {
            state.initiative_order.iter().any(|c| c == id)
                || state.initiative_rolls.contains_key(id)
                || state.active_turn.as_deref() == Some(id)
                || state.combatants.iter().any(|c| c.engagement.iter().any(|e| e == id) || c.ranges.contains_key(id))
        };
        for form in ["id", "index", "list"] {
            let mut state = start(spec(PcDice::Engine)).unwrap().0;
            let victim = state.initiative_order.iter().find(|id| Some(id.as_str()) != state.active_turn.as_deref()).cloned().unwrap();
            let other = state.combatants.iter().find(|c| c.id != victim).unwrap().id.clone();
            state.combatants.iter_mut().find(|c| c.id == other).unwrap().engagement.push(victim.clone());
            state.combatants.iter_mut().find(|c| c.id == other).unwrap().ranges.insert(victim.clone(), RangeBand::Near);
            let before = state.active_turn.clone();
            let remove = match form {
                "id" => override_cmd(&format!("combatants.{victim}"), None),
                "index" => override_cmd(&format!("combatants.{}", state.combatants.iter().position(|c| c.id == victim).unwrap()), None),
                _ => {
                    let rest: Vec<Value> = state.combatants.iter().filter(|c| c.id != victim).map(|c| serde_json::to_value(c).unwrap()).collect();
                    override_cmd("combatants", Some(Value::Array(rest)))
                }
            };
            execute(&mut state, remove).unwrap();
            assert!(!state.combatants.iter().any(|c| c.id == victim));
            assert!(!mentions(&state, &victim), "{form}: nothing keeps `{victim}`");
            assert_eq!(state.active_turn, before, "{form}: the active turn stays");
            assert!(replay(&state).matches, "{form} replays");
            execute(&mut state, Command::Undo).unwrap();
            assert!(state.combatants.iter().any(|c| c.id == victim) && state.initiative_order.contains(&victim), "{form}: undo restores it");
        }

        for form in ["id", "index", "list"] {
            let mut state = start(spec(PcDice::Engine)).unwrap().0;
            let active = state.active_turn.clone().unwrap();
            let remove = match form {
                "id" => override_cmd(&format!("combatants.{active}"), None),
                "index" => override_cmd(&format!("combatants.{}", state.combatants.iter().position(|c| c.id == active).unwrap()), None),
                _ => {
                    let rest: Vec<Value> = state.combatants.iter().filter(|c| c.id != active).map(|c| serde_json::to_value(c).unwrap()).collect();
                    override_cmd("combatants", Some(Value::Array(rest)))
                }
            };
            let snapshot = serde_json::to_value(&state).unwrap();
            let err = execute(&mut state, remove).unwrap_err();
            assert!(matches!(err, LiveError::Invalid(ref m) if m.contains("bench remove")), "{form}: {err:?}");
            assert_eq!(serde_json::to_value(&state).unwrap(), snapshot, "{form}: a refused override changes nothing");
            execute(&mut state, Command::Remove { id: active.clone(), reason: "t".into() }).unwrap();
            assert!(!mentions(&state, &active), "{form}");
        }

        let mut prompted = start(spec(PcDice::Ask)).unwrap().0;
        assert!(prompted.pending.is_some());
        let snapshot = serde_json::to_value(&prompted).unwrap();
        let err = execute(&mut prompted, override_cmd("combatants.goblin-warrior", None)).unwrap_err();
        assert!(matches!(err, LiveError::Pending(ref m) if m.contains("bench respond")), "{err:?}");
        assert_eq!(serde_json::to_value(&prompted).unwrap(), snapshot, "a refused override changes nothing");
        execute(&mut prompted, override_cmd("goblin-warrior.hp", Some(Value::from(3)))).unwrap();
        assert!(prompted.pending.is_some(), "an override that removes nobody still works while a prompt is pending");
    }

    #[test]
    fn override_refuses_added_ids() {
        let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
        for form in ["list", "rename", "index"] {
            let mut state = start(spec(PcDice::Engine)).unwrap().0;
            let add = match form {
                "list" => {
                    let mut all: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
                    let mut copy = all[0].clone();
                    copy["id"] = Value::from("goblin-copy");
                    all.push(copy);
                    override_cmd("combatants", Some(Value::Array(all)))
                }
                "index" => {
                    let mut entry = serde_json::to_value(&state.combatants[0]).unwrap();
                    entry["id"] = Value::from("goblin-copy");
                    override_cmd("combatants.0", Some(entry))
                }
                _ => {
                    let mut all: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
                    let goblin = all.iter_mut().find(|c| c["id"] == "goblin-warrior").unwrap();
                    goblin["id"] = Value::from("goblin-copy");
                    override_cmd("combatants", Some(Value::Array(all)))
                }
            };
            let snapshot = serde_json::to_value(&state).unwrap();
            let err = execute(&mut state, add).unwrap_err();
            assert!(matches!(err, LiveError::Invalid(ref m) if m.contains("goblin-copy") && m.contains("bench add")), "{form}: {err:?}");
            assert_eq!(serde_json::to_value(&state).unwrap(), snapshot, "{form}: a refused override changes nothing");
        }

        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        let same: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
        execute(&mut state, override_cmd("combatants", Some(Value::Array(same)))).unwrap();
        execute(&mut state, override_cmd("combatants.goblin-warrior.hp", Some(Value::from(3)))).unwrap();
        assert_eq!(state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().hp, 3);
        assert!(replay(&state).matches);
    }

    #[test]
    fn override_refuses_duplicate_ids() {
        let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
        for form in ["list", "index"] {
            let mut state = start(spec(PcDice::Engine)).unwrap().0;
            let goblin = state.combatants.iter().position(|c| c.id == "goblin-warrior").unwrap();
            let other = (goblin + 1) % state.combatants.len();
            let duplicate = match form {
                "list" => {
                    let mut all: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
                    all.push(all[goblin].clone());
                    override_cmd("combatants", Some(Value::Array(all)))
                }
                _ => override_cmd(&format!("combatants.{other}"), Some(serde_json::to_value(&state.combatants[goblin]).unwrap())),
            };
            let snapshot = serde_json::to_value(&state).unwrap();
            let err = execute(&mut state, duplicate).unwrap_err();
            assert!(matches!(err, LiveError::Invalid(ref m) if m.contains("goblin-warrior") && m.contains("twice")), "{form}: {err:?}");
            assert_eq!(serde_json::to_value(&state).unwrap(), snapshot, "{form}: a refused override changes nothing");
        }

        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        let same: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
        execute(&mut state, override_cmd("combatants", Some(Value::Array(same)))).unwrap();
        execute(&mut state, override_cmd("combatants.goblin-warrior.hp", Some(Value::from(3)))).unwrap();
        assert_eq!(state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().hp, 3);

        let copy = state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().clone();
        state.combatants.push(copy);
        execute(&mut state, override_cmd("combatants.goblin-warrior.hp", Some(Value::from(5)))).unwrap();
        assert_eq!(state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().hp, 5, "a duplicate the override didn't make doesn't block it");
    }

    #[test]
    fn start_suffixes_past_ids_already_taken() {
        let goblin = block("fixtures/goblin-warrior.json");
        let mut second = goblin.clone();
        second.id = "goblin-warrior-2".into();
        second.name = "Goblin Boss".into();
        let monster = |stat_block: StatBlock| Entrant { stat_block, side: "monsters".into(), band: RangeBand::Near };
        let mut spec = spec(PcDice::Engine);
        spec.entrants.truncate(1);
        spec.entrants.extend([monster(goblin.clone()), monster(second), monster(goblin)]);
        let (state, _) = start(spec).unwrap();
        let ids: Vec<(&str, &str)> = state.combatants.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
        assert_eq!(
            ids,
            [
                ("standard-striker-03", "Standard Striker (Level 3)"),
                ("goblin-warrior-1", "Goblin Warrior 1"),
                ("goblin-warrior-2", "Goblin Boss"),
                ("goblin-warrior-3", "Goblin Warrior 3"),
            ]
        );
        assert_eq!(state.initiative_order.len(), 4);
        assert_eq!(state.combatants[0].ranges.len(), 3);
    }

    #[test]
    fn roll_expression_parses_terms() {
        let mut stream = Stream::from_seed(5);
        let (total, faces) = roll_expression(&mut stream, "2d6+3").unwrap();
        assert_eq!(faces.len(), 2);
        assert_eq!(total, faces.iter().sum::<u32>() as i32 + 3);
        let (total, faces) = roll_expression(&mut stream, "d20 - 1").unwrap();
        assert_eq!(faces.len(), 1);
        assert_eq!(total, faces[0] as i32 - 1);
        for bad in ["", "2x6", "d", "2d", "3+", "+-2", "0d6"] {
            assert!(roll_expression(&mut stream, bad).is_err(), "{bad}");
        }
    }

    /// The goblin gets a legendary Kick and the striker a legendary Volley, one use each.
    fn legendary_spec(pc_dice: PcDice) -> StartSpec {
        let mut spec = spec(pc_dice);
        for (entrant, from, id) in [(0, "shortsword", "volley"), (1, "scimitar", "kick")] {
            let block = &mut spec.entrants[entrant].stat_block;
            let mut action = block.actions.iter().find(|a| a.id == from).unwrap().clone();
            action.id = id.into();
            action.name = id.into();
            block.legendary_actions.push(action);
            block.legendary_uses_per_round = 1;
        }
        spec
    }

    fn until_turn(state: &mut EncounterState, id: &str) {
        while state.active_turn.as_deref() != Some(id) {
            execute(state, Command::end_turn()).unwrap();
        }
    }

    fn legendary(holder: &str, action: &str, target: &str) -> Command {
        Command::EndTurn {
            legendary: vec![LegendaryUse { holder_id: holder.into(), action_id: action.into(), target_ids: vec![target.into()] }],
        }
    }

    #[test]
    fn end_turn_takes_legendary_actions_between_the_turns_and_undo_reverts_it_all() {
        let (mut state, _) = start(legendary_spec(PcDice::Engine)).unwrap();
        until_turn(&mut state, STRIKER);
        let before = (serde_json::to_value(&state.combatants).unwrap(), state.round, state.active_turn.clone());
        let out = execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap();
        let lines = lines(&out);
        let at = |needle: &str| lines.iter().position(|l| l.contains(needle)).unwrap_or_else(|| panic!("{needle}: {lines:?}"));
        assert!(at("ends its turn") < at("LEGENDARY ACTION goblin-warrior: kick (1 of 1)"), "{lines:?}");
        assert!(at("LEGENDARY ACTION") < at("Goblin Warrior attacks"), "{lines:?}");
        assert!(at("Goblin Warrior attacks") < at("starts its turn"), "{lines:?}");
        assert_eq!(state.command_history.last().unwrap().args["legendary"][0]["holder_id"], GOBLIN);

        execute(&mut state, Command::Undo).unwrap();
        assert_eq!((serde_json::to_value(&state.combatants).unwrap(), state.round, state.active_turn.clone()), before);
        execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap();
        assert!(replay(&state).matches);
    }

    #[test]
    fn an_ineligible_legendary_declaration_fails_the_end_turn() {
        let (mut state, _) = start(legendary_spec(PcDice::Engine)).unwrap();
        until_turn(&mut state, GOBLIN);
        let history = state.command_history.len();
        let err = execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap_err();
        assert!(matches!(&err, LiveError::Illegal(why) if why.contains("turn is ending")), "{err:?}");
        assert_eq!(state.command_history.len(), history);
        assert_eq!(state.active_turn.as_deref(), Some(GOBLIN));
    }

    #[test]
    fn digest_lists_who_may_take_a_legendary_action_next() {
        let (mut state, _) = start(legendary_spec(PcDice::Engine)).unwrap();
        until_turn(&mut state, GOBLIN);
        let digest = digest::digest(&state);
        assert_eq!(digest["legendary"], serde_json::json!([{"id": STRIKER, "uses_left": 1, "ready_actions": ["volley"]}]));
        assert!(digest::public_digest(&state).get("legendary").is_none());
    }

    #[test]
    fn ask_mode_holds_the_whole_end_turn_on_a_pc_legendary_attack() {
        let (mut state, _) = start(legendary_spec(PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
        until_turn(&mut state, GOBLIN);
        let before = (serde_json::to_value(&state.combatants).unwrap(), state.round);
        let asked = execute(&mut state, legendary(STRIKER, "volley", GOBLIN)).unwrap();
        assert_eq!(asked.pending.as_ref().map(|p| p.actor_id.as_str()), Some(STRIKER));
        assert_eq!((serde_json::to_value(&state.combatants).unwrap(), state.round), before);
        assert_eq!(state.active_turn.as_deref(), Some(GOBLIN));

        let mut answered = vec![];
        while let Some(p) = state.pending.clone() {
            let out = execute(&mut state, Command::Respond { values: vec![p.sides.unwrap(); p.remaining as usize], decline: false, take: None }).unwrap();
            answered.extend(lines(&out));
        }
        assert_eq!(answered.iter().filter(|l| l.contains("ends its turn")).count(), 1, "{answered:?}");
        assert!(answered.iter().any(|l| l == "LEGENDARY ACTION standard-striker-03: volley (1 of 1)"), "{answered:?}");
        assert_eq!(state.active_turn.as_deref(), Some(STRIKER));
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_bare_end_turn_still_reads_and_writes_the_same() {
        let bare = serde_json::json!({"command": "end_turn"});
        let cmd: Command = serde_json::from_value(bare.clone()).unwrap();
        assert!(matches!(&cmd, Command::EndTurn { legendary } if legendary.is_empty()));
        assert_eq!(serde_json::to_value(&cmd).unwrap(), bare);
        let held: StepRequest = stored_request(&serde_json::json!("end_turn")).unwrap();
        assert!(matches!(held, StepRequest::EndTurn { legendary } if legendary.is_empty()));
    }

    #[test]
    fn lighting_is_set_at_start_overridden_undone_and_replayed() {
        let mut lit = spec(PcDice::Engine);
        lit.lighting = Lighting::Sunlight;
        let (mut state, started) = start(lit).unwrap();
        assert_eq!(state.settings.lighting, Lighting::Sunlight);
        assert_eq!(started.digest["lighting"], "sunlight");
        assert_eq!(digest::public_digest(&state)["lighting"], "sunlight");
        assert!(lines(&started)[0].contains("lighting sunlight"), "{:?}", lines(&started));
        let overridden = execute(
            &mut state,
            Command::Override { path: "settings.lighting".into(), value: Some(Value::from("dim_light")), reason: "dusk".into(), rule: None, standing: false },
        )
        .unwrap();
        assert_eq!(state.settings.lighting, Lighting::DimLight);
        assert_eq!(overridden.digest["lighting"], "dim_light");
        assert!(replay(&state).matches);
        execute(&mut state, Command::Undo).unwrap();
        assert_eq!(state.settings.lighting, Lighting::Sunlight);
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_pre_lighting_state_file_passes_the_tamper_check() {
        let (state, _) = start(spec(PcDice::Engine)).unwrap();
        let value = serde_json::to_value(&state).unwrap();
        assert!(value["settings"].get("lighting").is_none());
        assert!(value["initial_snapshot"]["settings"].get("lighting").is_none());
        let path = std::env::temp_dir().join(format!("bench-pre-lighting-{}.json", std::process::id()));
        for lighting in [Lighting::Unspecified, Lighting::Sunlight] {
            let mut lit = spec(PcDice::Engine);
            lit.lighting = lighting;
            let (state, _) = start(lit).unwrap();
            std::fs::write(&path, serde_json::to_string(&state).unwrap()).unwrap();
            let loaded = crate::store::load(&path, crate::store::VersionCheck::Require);
            assert_eq!(loaded.map(|s| s.settings.lighting).ok(), Some(lighting));
        }
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn old_state_files_load_with_their_lighting() {
        let (state, _) = start(spec(PcDice::Engine)).unwrap();
        let mut value = serde_json::to_value(&state).unwrap();
        value["settings"].as_object_mut().unwrap().remove("lighting");
        let old: EncounterState = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(old.settings.lighting, Lighting::Unspecified);
        value["settings"]["lighting"] = "normal".into();
        let renamed: EncounterState = serde_json::from_value(value).unwrap();
        assert_eq!(renamed.settings.lighting, Lighting::Unspecified);
    }

    fn reaction_spec(entrants: &[(&str, &str)], seed: u64, pc_dice: PcDice) -> StartSpec {
        StartSpec {
            entrants: entrants
                .iter()
                .map(|(rel, side)| Entrant { stat_block: block(rel), side: side.to_string(), band: RangeBand::Near })
                .collect(),
            seed,
            ..spec(pc_dice)
        }
    }

    fn take(id: &str) -> Command {
        Command::Respond { values: vec![], decline: false, take: Some(id.into()) }
    }

    fn decline() -> Command {
        Command::Respond { values: vec![], decline: true, take: None }
    }

    fn step_to(actor: &str, band: RangeBand, target: Option<&str>) -> Command {
        Command::Move { actor: actor.into(), target: target.map(Into::into), band, feet: None, opportunity: vec![] }
    }

    fn swing(actor: &str, action: &str, target: &str) -> Command {
        Command::Action { actor: actor.into(), action: action.into(), targets: vec![target.into()], slot: None, extra: false }
    }

    fn window(state: &EncounterState) -> ReactionWindow {
        let held: Held = serde_json::from_value(state.pending.as_ref().expect("prompt").metadata.clone()).unwrap();
        held.window.expect("reaction window")
    }

    const CASTER_FILE: &str = "party/standard/standard-caster-05.json";

    /// An ogre's greatclub hit that Shield would turn into a miss, held on its prompt.
    fn ogre_hits_the_caster() -> (EncounterState, i32) {
        for seed in 1..300 {
            let (mut state, _) = start(reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/ogre.json", "monsters")], seed, PcDice::Engine)).unwrap();
            turn_of(&mut state, "ogre");
            execute(&mut state, step_to("ogre", RangeBand::Engaged, Some(CASTER))).unwrap();
            execute(&mut state, swing("ogre", "greatclub", CASTER)).unwrap();
            if state.pending.is_none() {
                continue;
            }
            let WindowTrigger::Hit { total, critical, .. } = window(&state).trigger else { panic!("hit window") };
            if !critical && total < 17 {
                return (state, total);
            }
        }
        panic!("no seed");
    }

    #[test]
    fn a_hit_holds_the_action_on_a_reaction_prompt_and_take_answers_it() {
        let (mut state, total) = ogre_hits_the_caster();
        let prompt = state.pending.clone().unwrap();
        assert_eq!(prompt.kind, "reaction");
        assert_eq!(prompt.actor_id, CASTER);
        assert!(prompt.id.starts_with("reaction-"), "{}", prompt.id);
        assert_eq!(prompt.message, format!("{CASTER}: hit by ogre (attack {total} vs AC 12), take shield?"));
        assert_eq!(state.log.last().unwrap().lines[0].text, format!("PROMPT {}", prompt.message));
        let hp = state.combatants.iter().find(|c| c.id == CASTER).unwrap().max_hp;

        let taken = execute(&mut state, take("")).unwrap();
        assert_eq!(state.command_history.last().unwrap().args["take"], "shield");
        let lines = lines(&taken);
        assert_eq!(lines[0], format!("PROMPT {} answered: takes Shield", prompt.message));
        assert!(lines.contains(&format!("REACTION {CASTER}: Shield (hit by ogre)")), "{lines:?}");
        assert!(lines.iter().any(|l| l.ends_with("vs AC 17 (miss) after Shield")), "{lines:?}");
        let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
        assert_eq!(caster.hp, hp);
        assert!(caster.action_economy.reaction_used);
        assert!(state.pending.is_none());
        assert!(replay(&state).matches);

        execute(&mut state, Command::Undo).unwrap();
        assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), Some(prompt.id.clone()));
        let declined = execute(&mut state, decline()).unwrap();
        assert_eq!(lines_of(&declined)[0], format!("PROMPT {} declined", prompt.message));
        assert!(state.combatants.iter().find(|c| c.id == CASTER).unwrap().hp < hp);
        assert!(replay(&state).matches);
        let public = crate::log::render_public(&state.log);
        assert!(public.contains(&format!("PROMPT {} declined", prompt.message)), "a PC's window stays public: {public}");
    }

    fn lines_of(outcome: &Outcome) -> Vec<String> {
        lines(outcome)
    }

    #[test]
    fn a_reaction_prompt_refuses_dice_bad_ids_and_mixed_answers() {
        let (mut state, _) = ogre_hits_the_caster();
        let refused = |state: &mut EncounterState, cmd: Command| match execute(state, cmd) {
            Err(LiveError::Invalid(why)) => why,
            other => panic!("{other:?}"),
        };
        assert!(refused(&mut state, Command::Respond { values: vec![3], decline: false, take: None }).contains("not dice faces"));
        assert!(refused(&mut state, take("parry")).contains("parry is not on offer; the options are shield"));
        assert!(refused(&mut state, Command::Respond { values: vec![], decline: true, take: Some("shield".into()) }).contains("not both"));
        assert!(refused(&mut state, Command::Respond { values: vec![], decline: false, take: None }).contains("--take"));
        assert_eq!(state.pending.as_ref().unwrap().kind, "reaction");
    }

    #[test]
    fn take_on_a_dice_prompt_is_refused() {
        let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
        assert_eq!(state.pending.as_ref().unwrap().kind, "dice");
        assert!(matches!(execute(&mut state, take("")), Err(LiveError::Invalid(why)) if why.contains("asks for dice")));
    }

    #[test]
    fn opportunity_windows_ask_each_reactor_in_initiative_order_and_nest_shield() {
        let goblin = "fixtures/goblin-warrior.json";
        for seed in 1..300 {
            let (mut state, _) = start(reaction_spec(&[(CASTER_FILE, PARTY_SIDE), (goblin, "monsters"), (goblin, "monsters")], seed, PcDice::Engine)).unwrap();
            turn_of(&mut state, CASTER);
            for g in ["goblin-warrior-1", "goblin-warrior-2"] {
                execute(&mut state, step_to(CASTER, RangeBand::Engaged, Some(g))).unwrap();
            }
            let order: Vec<String> = state.initiative_order.iter().filter(|id| id.starts_with("goblin")).cloned().collect();
            let asked = execute(&mut state, step_to(CASTER, RangeBand::Near, None)).unwrap();
            let first = state.pending.clone().expect("first window");
            assert_eq!(first.actor_id, order[0]);
            assert_eq!(first.message, format!("{}: Opportunity Attack on {CASTER} (scimitar)?", order[0]));
            assert_eq!(lines(&asked), [format!("PROMPT {}", first.message)]);
            let second = execute(&mut state, take("")).unwrap();
            let next = state.pending.clone().expect("second window");
            assert_eq!(next.actor_id, order[1]);
            assert_ne!(next.id, first.id);
            assert!(lines(&second).iter().all(|l| !l.starts_with("OPPORTUNITY ATTACK")), "asked before any attack: {:?}", lines(&second));
            assert!(digest_of(&state, true)["pending"].is_null(), "a monster's open window stays private");
            assert_eq!(digest_of(&state, false)["pending"]["kind"], "reaction");
            let declined_from = state.log.len();
            let resolved = execute(&mut state, decline()).unwrap();
            let Some(shield) = state.pending.clone() else { continue };
            assert_eq!((shield.kind.as_str(), shield.actor_id.as_str()), ("reaction", CASTER), "{:?}", lines(&resolved));
            let nested = execute(&mut state, take("shield")).unwrap();
            let nested = lines(&nested);
            assert_eq!(nested.iter().filter(|l| l.starts_with("OPPORTUNITY ATTACK")).count(), 1, "{nested:?}");
            assert!(nested.contains(&format!("REACTION {CASTER}: Shield (hit by {})", order[0])), "{nested:?}");
            assert!(nested.iter().any(|l| l == &format!("{CASTER} moves to near")), "{nested:?}");
            let declined = state.combatants.iter().find(|c| c.id == order[1]).unwrap();
            assert!(!declined.action_economy.reaction_used);
            assert!(replay(&state).matches, "{:?}", replay(&state));

            let public = crate::log::render_public(&state.log);
            assert!(public.contains(&format!("PROMPT {} answered: takes Scimitar", first.message)), "{public}");
            assert!(!public.contains(&next.message), "a declined monster window stays private: {public}");
            let after_decline = crate::log::render_public(&state.log[declined_from..]);
            assert!(!after_decline.contains(&order[1]), "nothing about the declined reactor: {after_decline}");
            assert!(crate::log::render(&state.log).contains(&format!("PROMPT {} declined", next.message)));

            execute(&mut state, Command::Undo).unwrap();
            assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), Some(shield.id));
            assert!(replay(&state).matches);
            return;
        }
        panic!("no seed where the first goblin hits");
    }

    #[test]
    fn a_legendary_hit_holds_the_end_turn_on_shield_and_ticks_durations_once() {
        let mut ogre = block("fixtures/ogre.json");
        let mut club = ogre.actions[0].clone();
        club.id = "club".into();
        ogre.legendary_actions.push(club);
        ogre.legendary_uses_per_round = 1;
        for seed in 1..300 {
            let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE)], seed, PcDice::Engine);
            spec.entrants.push(Entrant { stat_block: ogre.clone(), side: "monsters".into(), band: RangeBand::Near });
            let (mut state, _) = start(spec).unwrap();
            turn_of(&mut state, CASTER);
            let round = state.round;
            let ending = Command::EndTurn { legendary: vec![LegendaryUse { holder_id: "ogre".into(), action_id: "club".into(), target_ids: vec![CASTER.into()] }] };
            execute(&mut state, ending).unwrap();
            let Some(prompt) = state.pending.clone() else { continue };
            assert_eq!(prompt.kind, "reaction");
            assert_eq!(state.active_turn.as_deref(), Some(CASTER), "the end-turn is held");
            let answered = lines(&execute(&mut state, take("shield")).unwrap());
            assert_eq!(answered.iter().filter(|l| l.ends_with("ends its turn")).count(), 1, "{answered:?}");
            assert_eq!(state.active_turn.as_deref(), Some("ogre"));
            assert!(state.round == round || state.round == round + 1);
            let shield = state.active_modifiers.iter().find(|m| m.source.as_deref() == Some(CASTER)).expect("shield");
            assert!(matches!(shield.remaining, crate::effect::Duration::Rounds(1)));
            assert!(replay(&state).matches);
            return;
        }
        panic!("no seed hit");
    }

    fn striker_vs_knight(seed: u64) -> EncounterState {
        let (mut state, _) = start(reaction_spec(&[("party/standard/standard-striker-03.json", PARTY_SIDE), ("fixtures/knight.json", "monsters")], seed, PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
        while state.active_turn.as_deref() != Some("standard-striker-03") {
            execute(&mut state, Command::end_turn()).unwrap();
            while state.pending.is_some() {
                execute(&mut state, decline()).unwrap();
            }
        }
        state
    }

    #[test]
    fn ask_mode_interleaves_dice_and_a_monster_parry_window_keeping_the_faces() {
        let mut state = striker_vs_knight(1);
        let attack = execute(&mut state, swing("standard-striker-03", "shortsword", "knight")).unwrap();
        assert_eq!(state.pending.as_ref().unwrap().kind, "dice", "{:?}", lines(&attack));
        execute(&mut state, Command::Respond { values: vec![19], decline: false, take: None }).unwrap();
        let parry = state.pending.clone().expect("parry window");
        assert_eq!((parry.kind.as_str(), parry.actor_id.as_str()), ("reaction", "knight"));
        assert!(parry.message.starts_with("knight: hit by standard-striker-03"), "{}", parry.message);
        let taken = execute(&mut state, take("parry")).unwrap();
        let mut all = lines(&taken);
        while let Some(p) = state.pending.clone() {
            assert_eq!(p.kind, "dice");
            all.extend(lines(&execute(&mut state, Command::Respond { values: vec![1; p.remaining as usize], decline: false, take: None }).unwrap()));
        }
        let attack = all.iter().find(|l| l.contains("attacks Knight")).expect("attack line");
        assert!(attack.contains("[d20 19] (player dice)"), "{all:?}");
        assert!(all.iter().any(|l| l.contains("after Parry")), "{all:?}");
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_declined_dice_prompt_stays_engine_filled_through_a_reaction_window() {
        for seed in 1..300 {
            let mut state = striker_vs_knight(seed);
            execute(&mut state, swing("standard-striker-03", "shortsword", "knight")).unwrap();
            execute(&mut state, decline()).unwrap();
            let Some(parry) = state.pending.clone() else { continue };
            assert_eq!(parry.kind, "reaction");
            assert_eq!(parry.metadata["engine_fills_rest"], true);
            execute(&mut state, decline()).unwrap();
            assert!(state.pending.is_none(), "the declined dice are not asked again: {:?}", state.pending);
            assert!(replay(&state).matches);
            return;
        }
        panic!("no seed hit");
    }

    #[test]
    fn a_dice_prompt_holds_only_the_request_and_faces_and_old_ones_still_load() {
        let (state, _) = start(spec(PcDice::Ask)).unwrap();
        let metadata = state.pending.unwrap().metadata;
        let keys: Vec<&String> = metadata.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["faces", "request"]);
        let old: Held = serde_json::from_value(serde_json::json!({"request": "end_turn", "faces": [3]})).unwrap();
        assert!(matches!(old.request, StepRequest::EndTurn { .. }) && old.faces == [3] && !old.engine_fills_rest);
        let bare = serde_json::json!({"command": "respond", "values": [4]});
        let cmd: Command = serde_json::from_value(bare.clone()).unwrap();
        assert!(matches!(&cmd, Command::Respond { take: None, .. }));
        assert_eq!(serde_json::to_value(&cmd).unwrap(), serde_json::json!({"command": "respond", "values": [4], "decline": false}));
    }

    fn old_state() -> (std::path::PathBuf, EncounterState) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.4-state.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.4 state loads");
        (path, state)
    }

    #[test]
    fn an_engine_0_1_4_state_passes_the_tamper_check_and_refolds_without_windows() {
        let (path, state) = old_state();
        crate::store::check(&state, &path).unwrap();
        assert_eq!(state.engine_version, "0.1.4");
        assert!(!state.settings.reaction_windows);
        let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "re-serializes unchanged");
        let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["move", "action", "end-turn", "move"]);
        assert!(crate::log::render(&state.log).contains("ogre may use an Opportunity Attack on standard-caster-05"));
        let report = replay(&state);
        assert!(report.matches, "{report:?}");
        let mut state = state;
        for _ in 0..2 {
            execute(&mut state, Command::Undo).unwrap();
            assert!(state.pending.is_none());
            assert!(replay(&state).matches);
        }
        let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
        assert!(caster.hp < caster.max_hp, "the ogre's hit stands without a Shield window");
    }

    #[test]
    fn an_engine_0_1_5_state_reads_each_modifier_bearer_as_its_source() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.5-state.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.5 state loads");
        crate::store::check(&state, &path).unwrap();
        assert_eq!(state.engine_version, "0.1.5");
        let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "re-serializes unchanged");
        assert_eq!(state.active_modifiers.len(), 3);
        assert!(state.active_modifiers.iter().all(|m| m.is_legacy() && m.bearer() == Some(CASTER)));
        assert_eq!(remaining_speed(&state, CASTER).unwrap(), 30, "a legacy Speed modifier stays inert, as on 0.1.5");
        assert_eq!(remaining_speed(&state, "standard-striker-03").unwrap(), 30);
    }

    #[test]
    fn an_engine_0_1_6_state_loads_and_replays_until_its_haste_cast() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.6-state.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.6 state loads");
        crate::store::check(&state, &path).unwrap();
        assert_eq!(state.engine_version, "0.1.6");
        let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "re-serializes unchanged");
        let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["end-turn", "disengage", "end-turn", "end-turn", "action"]);
        assert!(state.command_history.iter().all(|r| r.args.get("extra").is_none()));
        assert_eq!(state.active_modifiers.len(), 3, "0.1.6 Haste has no extra action modifier");
        assert_eq!(crate::engine::extra_action_uses(&state, "standard-striker-03"), None);
        let report = replay(&state);
        assert_eq!(report.first_divergence, Some(4), "the history replays until Haste, which now grants an extra action: {report:?}");
    }

    #[test]
    fn an_engine_0_1_24_goblin_refolds_with_its_unmodeled_nimble_escape() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.24-state.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.24 state loads");
        crate::store::check(&state, &path).unwrap();
        assert_eq!(state.engine_version, "0.1.24");
        let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["action", "move", "action", "end-turn"]);
        let goblin = state.stat_blocks.iter().find(|s| s.id == "goblin-warrior").unwrap();
        assert!(goblin.stat_block.bonus_actions[0].effects.is_empty(), "the save holds the old unmodeled Nimble Escape");
        assert!(!crate::log::render(&state.log).contains("Disengage"));
        let report = replay(&state);
        assert!(report.matches, "{report:?}");
    }

    #[test]
    fn a_hasted_striker_spends_its_extra_action_with_extra() {
        const STRIKER: &str = "standard-striker-03";
        let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/ogre.json", "monsters")], 1, PcDice::Engine);
        spec.entrants.push(Entrant { stat_block: block("party/standard/standard-striker-03.json"), side: PARTY_SIDE.into(), band: RangeBand::Near });
        let (mut state, _) = start(spec).unwrap();
        turn_of(&mut state, CASTER);
        execute(&mut state, Command::Action { actor: CASTER.into(), action: "haste".into(), targets: vec![STRIKER.into()], slot: None, extra: false }).unwrap();
        turn_of(&mut state, STRIKER);
        execute(&mut state, Command::Move { actor: STRIKER.into(), target: Some("ogre".into()), band: RangeBand::Engaged, feet: None, opportunity: vec![] }).unwrap();
        let out = execute(&mut state, swing(STRIKER, "shortsword", "ogre")).unwrap();
        assert_eq!(out.digest["extra_action"], serde_json::json!(["one_attack", "disengage"]));
        let extra = Command::Action { actor: STRIKER.into(), action: "shortsword".into(), targets: vec!["ogre".into()], slot: None, extra: true };
        let out = execute(&mut state, extra.clone()).unwrap();
        assert!(lines(&out).contains(&format!("{STRIKER} uses its extra action")), "{:?}", lines(&out));
        assert!(out.digest.get("extra_action").is_none());
        assert!(matches!(execute(&mut state, extra), Err(LiveError::Illegal(m)) if m == "extra action already used"));
        assert_eq!(state.command_history.last().unwrap().args["extra"], true);
        assert!(replay(&state).matches);
    }

    #[test]
    fn haste_cast_on_an_ally_lets_it_close_from_far() {
        const STRIKER: &str = "standard-striker-03";
        let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/ogre.json", "monsters")], 1, PcDice::Engine);
        spec.entrants.push(Entrant { stat_block: block("party/standard/standard-striker-03.json"), side: PARTY_SIDE.into(), band: RangeBand::Far });
        let (mut state, _) = start(spec).unwrap();
        let close = Command::Move { actor: STRIKER.into(), target: Some("ogre".into()), band: RangeBand::Engaged, feet: None, opportunity: vec![] };
        let mut slow = state.clone();
        turn_of(&mut slow, STRIKER);
        assert!(matches!(execute(&mut slow, close.clone()), Err(LiveError::Illegal(m)) if m.contains("requires 35 feet")), "35 feet is beyond a 30-foot Speed");
        turn_of(&mut state, CASTER);
        let haste = Command::Action { actor: CASTER.into(), action: "haste".into(), targets: vec![STRIKER.into()], slot: None, extra: false };
        assert!(lines(&execute(&mut state, haste).unwrap()).contains(&format!("{STRIKER} gains haste from {CASTER}")));
        assert_eq!((remaining_speed(&state, CASTER).unwrap(), remaining_speed(&state, STRIKER).unwrap()), (30, 60));
        turn_of(&mut state, STRIKER);
        execute(&mut state, close).unwrap();
        let striker = state.combatants.iter().find(|c| c.id == STRIKER).unwrap();
        assert!(striker.engagement.contains(&"ogre".to_string()));
        assert_eq!(remaining_speed(&state, STRIKER).unwrap(), 25);
    }

    #[test]
    fn a_spell_cast_window_holds_the_cast_and_undo_and_replay_cover_it() {
        let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/knight.json", "monsters")], 1, PcDice::Engine);
        let mut knight = spec.entrants[1].stat_block.clone();
        knight.spell_slots = Some(vec![0, 0, 3, 0, 0, 0, 0, 0, 0]);
        knight.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 40, attack_bonus: 0 });
        knight.reactions.push(
            serde_json::from_value(serde_json::json!({
                "id": "counterspell", "name": "Counterspell", "kind": "modeled",
                "effects": [{"cast": {"spell_id": "counterspell", "slot_level": 3, "upcast": false}}],
                "trigger": {"spell_cast": {"caster": "enemy"}}
            }))
            .unwrap(),
        );
        spec.entrants[1].stat_block = knight;
        let (mut state, _) = start(spec).unwrap();
        while state.active_turn.as_deref() != Some(CASTER) {
            execute(&mut state, Command::end_turn()).unwrap();
        }
        let before = state.clone();
        execute(&mut state, swing(CASTER, "magic-missile", "knight")).unwrap();
        let prompt = state.pending.clone().expect("spell-cast window");
        assert_eq!(prompt.kind, "reaction");
        assert_eq!(prompt.actor_id, "knight");
        assert!(prompt.message.contains("standard-caster-05 is casting magic-missile (level 1)"), "{}", prompt.message);
        assert!(!state.combatants.iter().any(|c| c.resources.contains_key(&format!("{CASTER}:slot:1"))));
        let taken = execute(&mut state, take("counterspell")).unwrap();
        let text = lines(&taken).join("\n");
        assert!(text.contains("PROMPT") && text.contains("answered: takes Counterspell"), "{text}");
        assert!(text.contains("REACTION knight: Counterspell (cast by standard-caster-05)"), "{text}");
        assert!(text.contains("is countered by knight (slot not expended)"), "{text}");
        assert!(state.pending.is_none());
        assert!(!state.combatants.iter().find(|c| c.id == CASTER).unwrap().resources.contains_key(&format!("{CASTER}:slot:1")));
        assert!(replay(&state).matches);
        execute(&mut state, Command::Undo).unwrap();
        assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("reaction"), "undo returns to the open window");
        assert_eq!(state.round, before.round);
        assert!(replay(&state).matches);
        execute(&mut state, decline()).unwrap();
        assert!(state.pending.is_none());
        assert!(state.combatants.iter().find(|c| c.id == CASTER).unwrap().resources.contains_key(&format!("{CASTER}:slot:1")));
    }

    #[test]
    fn an_old_state_leaves_spell_cast_windows_off() {
        let (_, state) = old_state();
        assert!(!state.settings.spell_cast_windows);
    }

    #[test]
    fn an_old_state_leaves_teleport_near_off_and_a_new_one_records_it() {
        let (_, state) = old_state();
        assert!(!state.settings.teleport_near);
        let (state, _) = start(spec(PcDice::Engine)).unwrap();
        assert!(state.settings.teleport_near);
        assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""teleport_near":true"#));
    }

    #[test]
    fn an_old_state_leaves_long_durations_off_and_a_new_one_records_it() {
        let (_, state) = old_state();
        assert!(!state.settings.long_durations);
        let (state, _) = start(spec(PcDice::Engine)).unwrap();
        assert!(state.settings.long_durations);
        assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""long_durations":true"#));
        assert!(state.settings.round_durations);
        assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""round_durations":true"#));
        assert!(state.settings.flat_save_bonuses);
        assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""flat_save_bonuses":true"#));
        assert!(state.settings.repeat_saves);
        assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""repeat_saves":true"#));
        let (_, old) = old_state();
        assert!(!old.settings.flat_save_bonuses);
        assert!(!serde_json::to_string(&old.settings).unwrap().contains("flat_save_bonuses"));
        assert!(!old.settings.repeat_saves);
        assert!(!serde_json::to_string(&old.settings).unwrap().contains("repeat_saves"));
        assert!(state.settings.end_of_turn_repeat_saves);
        assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""end_of_turn_repeat_saves":true"#));
        assert!(!old.settings.end_of_turn_repeat_saves);
    }

    #[test]
    fn a_bare_until_save_set_by_override_rolls_at_dc_10_and_says_so() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        turn_of(&mut state, "standard-striker-03");
        let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con"}}}]);
        execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
        execute(&mut state, Command::end_turn()).unwrap();
        let out = execute(&mut state, Command::end_turn()).unwrap();
        assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save (no DC recorded, DC 10) [")), "{:?}", lines(&out));
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_state_without_repeat_saves_replays_and_still_rolls_against_dc_10() {
        let mut off = spec(PcDice::Engine);
        off.repeat_saves = false;
        let (mut state, _) = start(off).unwrap();
        turn_of(&mut state, "standard-striker-03");
        let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
        execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
        execute(&mut state, Command::end_turn()).unwrap();
        let out = execute(&mut state, Command::end_turn()).unwrap();
        assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save DC 10 [")), "{:?}", lines(&out));
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_state_without_end_of_turn_repeat_saves_rolls_at_the_turn_start_and_replays() {
        let mut off = spec(PcDice::Engine);
        off.end_of_turn_repeat_saves = false;
        let (mut state, _) = start(off).unwrap();
        turn_of(&mut state, "standard-striker-03");
        let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
        execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
        let out = execute(&mut state, Command::end_turn()).unwrap();
        assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save DC 40 [")), "{:?}", lines(&out));
        assert!(!serde_json::to_string(&state.settings).unwrap().contains("end_of_turn_repeat_saves"));
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_pc_enters_its_repeat_save_die_in_its_own_end_turn() {
        const STRIKER: &str = "standard-striker-03";
        let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
        execute(&mut state, Command::Respond { values: vec![17], decline: false, take: None }).unwrap();
        turn_of(&mut state, "goblin-warrior");
        let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
        execute(&mut state, Command::Override { path: format!("{STRIKER}.conditions"), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
        execute(&mut state, Command::end_turn()).unwrap();
        assert_eq!((state.active_turn.as_deref(), state.pending.is_none()), (Some(STRIKER), true));
        execute(&mut state, Command::end_turn()).unwrap();
        let prompt = state.pending.as_ref().expect("repeat save prompt");
        assert_eq!((prompt.actor_id.as_str(), state.active_turn.as_deref()), (STRIKER, Some(STRIKER)));
        let values = vec![11; prompt.remaining as usize];
        let out = execute(&mut state, Command::Respond { values, decline: false, take: None }).unwrap();
        assert!(lines(&out).iter().any(|l| l.starts_with(STRIKER) && l.contains(" repeat save DC 40")), "{:?}", lines(&out));
        assert_eq!(state.active_turn.as_deref(), Some("goblin-warrior"));
        assert!(replay(&state).matches);
    }

    #[test]
    fn an_aura_die_added_by_override_rolls_and_replays_and_a_misplaced_one_is_refused() {
        const STRIKER: &str = "standard-striker-03";
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        let aura = |target: Value| {
            serde_json::json!([{"target": target, "change": {"add_dice": "1d4"}, "remaining": "permanent",
                "source": "goblin-warrior", "bearer": STRIKER, "source_ability": "aura-of-luck"}])
        };
        let set = |state: &mut EncounterState, value: Value| {
            execute(state, Command::Override { path: "active_modifiers".into(), value: Some(value), reason: "inside the aura".into(), rule: None, standing: false })
        };
        let refused = set(&mut state, aura(Value::from("armor_class"))).unwrap_err();
        assert!(refused.to_string().contains("add_dice 1d4 can only change attack_rolls or saving_throws, not armor_class"), "{refused}");
        assert!(state.active_modifiers.is_empty());
        set(&mut state, aura(Value::from("attack_rolls"))).unwrap();
        turn_of(&mut state, STRIKER);
        let out = execute(&mut state, swing(STRIKER, "longbow", "goblin-warrior")).unwrap();
        let attack = lines(&out).into_iter().find(|l| l.contains(" vs AC ")).unwrap();
        assert!(attack.contains(" (+1d4 aura-of-luck: "), "{attack}");
        assert!(crate::log::render_public(&state.log).contains(" (+1d4 aura-of-luck: "), "the die shows where the attack total does");
        let clear = Command::Override { path: "active_modifiers.0".into(), value: None, reason: "left the aura".into(), rule: None, standing: false };
        execute(&mut state, clear).unwrap();
        assert!(state.active_modifiers.is_empty());
        assert!(replay(&state).matches);
    }

    fn homebrew(id: &str, casting_time: &str, effects: Value, scaling: Value) -> crate::spell::SpellEffect {
        crate::spell::SpellEffect::parse(serde_json::json!({
            "id": id, "name": id, "source": "homebrew", "pasted_source": format!("{id}, as pasted"),
            "level": 1, "casting_time": casting_time, "concentration": false, "effects": effects, "scaling": scaling,
        }))
        .unwrap()
    }

    fn ember_bolt(casting_time: &str) -> crate::spell::SpellEffect {
        homebrew("ember-bolt", casting_time, serde_json::json!([{"attack": {"modifier": 0, "target_count": 1, "damage": [{"dice": "1d6", "type": "fire"}]}}]), serde_json::json!([]))
    }

    fn spark_darts() -> crate::spell::SpellEffect {
        let dart = serde_json::json!({"damage": {"dice": "1d4", "modifier": 1, "type": "force", "magical": true}});
        homebrew("spark-darts", "action", serde_json::json!([dart, dart, dart]), serde_json::json!([{"effect_index": 0, "per_slot": {"extra_effects": {"count": 1}}}]))
    }

    fn cast_entry(id: &str, spell: &str, slot: Option<u8>, upcast: bool) -> crate::stat_block::AbilityEntry {
        serde_json::from_value(serde_json::json!({"id": id, "name": id, "effects": [{"cast": {"spell_id": spell, "slot_level": slot, "upcast": upcast}}]})).unwrap()
    }

    const CASTER_ENTRANT: usize = 0;
    const GOBLIN_ENTRANT: usize = 2;

    /// The caster spec with `spells` loaded and `entry` added to one entrant's `section`.
    fn homebrew_spec(spells: Vec<crate::spell::SpellEffect>, entrant: usize, section: &str, entry: crate::stat_block::AbilityEntry) -> StartSpec {
        let mut spec = caster_spec();
        let block = &mut spec.entrants[entrant].stat_block;
        match section {
            "traits" => block.traits.push(entry),
            "actions" => block.actions.push(entry),
            "bonus_actions" => block.bonus_actions.push(entry),
            "reactions" => block.reactions.push(entry),
            "legendary_actions" => block.legendary_actions.push(entry),
            other => panic!("no section {other}"),
        }
        spec.homebrew_spells = spells;
        spec
    }

    fn start_error(spec: StartSpec) -> String {
        start(spec).unwrap_err().to_string()
    }

    fn give_spellcasting(spec: &mut StartSpec, entrant: usize) {
        spec.entrants[entrant].stat_block.spellcasting =
            Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 12, attack_bonus: 4 });
    }

    fn hp(state: &mut EncounterState, id: &str, value: i64) {
        let set = Command::Override { path: format!("{id}.hp"), value: Some(Value::from(value)), reason: "test".into(), rule: None, standing: false };
        execute(state, set).unwrap();
    }

    #[test]
    fn start_refuses_a_homebrew_cast_whose_section_does_not_match_its_casting_time() {
        let err = start_error(homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "bonus_actions", cast_entry("flare", "ember-bolt", Some(1), false)));
        assert!(err.contains("flare in bonus_actions") && err.contains("casting time is action") && err.contains("move it to actions"), "{err}");
        let err = start_error(homebrew_spec(vec![ember_bolt("bonus_action")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false)));
        assert!(err.contains("flare in actions") && err.contains("casting time is bonus_action"), "{err}");
        let err = start_error(homebrew_spec(vec![ember_bolt("reaction")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false)));
        assert!(err.contains("flare in actions") && err.contains("casting time is reaction") && err.contains("move it to reactions"), "{err}");
    }

    #[test]
    fn start_refuses_a_homebrew_cast_in_traits() {
        let err = start_error(homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "traits", cast_entry("flare", "ember-bolt", Some(1), false)));
        assert!(err.contains("flare in traits") && err.contains("casting time is action"), "{err}");
    }

    #[test]
    fn start_refuses_a_homebrew_cast_in_legendary_actions() {
        let err = start_error(homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "legendary_actions", cast_entry("flare", "ember-bolt", None, false)));
        assert!(err.contains("flare in legendary_actions") && err.contains("casting time is action"), "{err}");
    }

    #[test]
    fn start_refuses_a_long_homebrew_spell() {
        let err = start_error(homebrew_spec(vec![ember_bolt("long")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false)));
        assert!(err.contains("flare in actions") && err.contains("casting time is long"), "{err}");
    }

    #[test]
    fn start_refuses_a_leveled_homebrew_attack_spell_without_a_spellcasting_block_and_allows_a_utility_spell() {
        let err = start_error(homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "actions", cast_entry("flare", "ember-bolt", None, false)));
        assert!(err.contains("flare in actions") && err.contains("no spellcasting block") && err.contains("casting time action"), "{err}");
        let mut spec = homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "actions", cast_entry("flare", "ember-bolt", None, false));
        give_spellcasting(&mut spec, GOBLIN_ENTRANT);
        assert!(start(spec).is_ok());
        assert!(start(homebrew_spec(vec![spark_darts()], GOBLIN_ENTRANT, "actions", cast_entry("darts", "spark-darts", None, false))).is_ok());
    }

    #[test]
    fn start_refuses_a_leveled_homebrew_save_spell_without_a_spellcasting_block() {
        let save = serde_json::json!([{"saving_throw": {
            "ability": "dex", "dc": 0, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "2d6", "type": "fire"}]
        }}]);
        let cinders = homebrew("cinder-fan", "action", save, serde_json::json!([]));
        let err = start_error(homebrew_spec(vec![cinders], GOBLIN_ENTRANT, "actions", cast_entry("fan", "cinder-fan", None, false)));
        assert!(err.contains("fan in actions") && err.contains("no spellcasting block"), "{err}");
    }

    #[test]
    fn start_refuses_a_homebrew_list_that_shadows_an_srd_spell() {
        let mut shadow = ember_bolt("action");
        shadow.id = "shield".into();
        let mut spec = caster_spec();
        spec.homebrew_spells = vec![shadow];
        assert!(start_error(spec).contains("SRD"));
    }

    #[test]
    fn start_warns_on_a_cast_no_loaded_file_supplies() {
        let (_, out) = start(homebrew_spec(vec![], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false))).unwrap();
        assert!(out.warnings.iter().any(|w| w.contains("flare casts ember-bolt") && w.contains("unmodeled_cast")), "{:?}", out.warnings);
        let (_, quiet) = start(caster_spec()).unwrap();
        assert!(quiet.warnings.is_empty(), "{:?}", quiet.warnings);
        assert!(serde_json::to_value(&quiet).unwrap().get("warnings").is_none());
    }

    fn duel() -> EncounterState {
        let mut spec = homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false));
        give_spellcasting(&mut spec, GOBLIN_ENTRANT);
        spec.entrants[GOBLIN_ENTRANT].stat_block.actions.push(cast_entry("hex-flare", "ember-bolt", None, false));
        let (mut state, out) = start(spec).unwrap();
        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
        hp(&mut state, GOBLIN, 500);
        hp(&mut state, STRIKER, 500);
        state
    }

    fn resolved_homebrew(out: &Outcome) -> bool {
        out.events.iter().any(|e| e.event.kind == "attack") && out.events.iter().all(|e| e.event.kind != "unmodeled_cast")
    }

    #[test]
    fn a_pc_and_a_monster_cast_a_homebrew_spell_and_a_saved_encounter_replays_without_the_file() {
        let mut state = duel();
        assert_eq!(state.homebrew_spells.len(), 1);
        let line = state.log[0].lines.iter().find(|l| l.text.starts_with("SPELL ember-bolt")).expect("spell line");
        assert!(line.text.contains(&ember_bolt("action").fingerprint()), "{}", line.text);
        assert!(line.public_text().is_none());
        turn_of(&mut state, CASTER);
        let pc = execute(&mut state, cast_at(CASTER, "flare", None)).unwrap();
        assert!(resolved_homebrew(&pc), "{:?}", lines(&pc));
        let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
        assert_eq!(caster.resources.get(&format!("{CASTER}:slot:1")), Some(&1));
        turn_of(&mut state, GOBLIN);
        let flare = Command::Action { actor: GOBLIN.into(), action: "hex-flare".into(), targets: vec![STRIKER.into()], slot: None, extra: false };
        let monster = execute(&mut state, flare).unwrap();
        assert!(resolved_homebrew(&monster), "{:?}", lines(&monster));
        let saved: EncounterState = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert!(replay(&saved).matches);
    }

    #[test]
    fn the_spell_line_counts_intake_flags_and_says_nothing_without_them() {
        let spell_line = |flags: usize| {
            let mut bolt = ember_bolt("action");
            bolt.intake_flags = vec![crate::stat_block::IntakeFlag { path: "level".into(), note: "inferred".into() }; flags];
            let fingerprint = bolt.fingerprint();
            let (state, _) = start(homebrew_spec(vec![bolt], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false))).unwrap();
            let line = state.log[0].lines.iter().find(|l| l.text.starts_with("SPELL ember-bolt")).expect("spell line");
            assert!(line.public_text().is_none());
            line.text.split_once(&format!("fingerprint {fingerprint}")).expect("fingerprint").1.to_string()
        };
        assert_eq!(spell_line(0), ")");
        assert_eq!(spell_line(1), ", 1 intake flag)");
        assert_eq!(spell_line(2), ", 2 intake flags)");
    }

    fn clause_duel() -> EncounterState {
        let mut bolt = ember_bolt("action");
        bolt.agent_clauses = vec!["The target smolders.".into()];
        let mut spec = homebrew_spec(vec![bolt], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false));
        give_spellcasting(&mut spec, GOBLIN_ENTRANT);
        spec.entrants[GOBLIN_ENTRANT].stat_block.actions.push(cast_entry("hex-flare", "ember-bolt", None, false));
        let (mut state, _) = start(spec).unwrap();
        hp(&mut state, GOBLIN, 500);
        hp(&mut state, STRIKER, 500);
        state
    }

    #[test]
    fn the_public_view_hides_a_monsters_cast_clauses_and_shows_a_pcs() {
        let mut state = clause_duel();
        turn_of(&mut state, CASTER);
        let pc = execute(&mut state, cast_at(CASTER, "flare", None)).unwrap();
        assert!(lines(&pc).iter().any(|l| l == &format!("{CASTER} ember-bolt, agent clause: The target smolders.")), "{:?}", lines(&pc));
        turn_of(&mut state, GOBLIN);
        let flare = Command::Action { actor: GOBLIN.into(), action: "hex-flare".into(), targets: vec![STRIKER.into()], slot: None, extra: false };
        execute(&mut state, flare).unwrap();
        let private = crate::log::render(&state.log);
        let public = crate::log::render_public(&state.log);
        assert!(private.contains(&format!("{GOBLIN} ember-bolt, agent clause: The target smolders.")), "{private}");
        assert!(!public.contains(&format!("{GOBLIN} ember-bolt, agent clause")), "{public}");
        assert!(public.contains(&format!("{CASTER} ember-bolt, agent clause: The target smolders.")), "{public}");
        assert!(replay(&state).matches);
    }

    #[test]
    fn the_public_view_hides_a_monsters_srd_clauses_and_shows_a_pcs() {
        let entry = cast_entry("hex-missile", "magic-missile", None, false);
        let (mut state, _) = start(homebrew_spec(vec![], GOBLIN_ENTRANT, "actions", entry)).unwrap();
        hp(&mut state, GOBLIN, 500);
        hp(&mut state, STRIKER, 500);
        turn_of(&mut state, CASTER);
        execute(&mut state, cast_at(CASTER, "magic-missile", None)).unwrap();
        turn_of(&mut state, GOBLIN);
        let hex = Command::Action { actor: GOBLIN.into(), action: "hex-missile".into(), targets: vec![STRIKER.into()], slot: None, extra: false };
        execute(&mut state, hex).unwrap();
        let private = crate::log::render(&state.log);
        let public = crate::log::render_public(&state.log);
        let clause = |actor: &str| format!("{actor} magic-missile, agent clause: Each dart hits a visible target");
        assert!(private.contains(&clause(CASTER)) && private.contains(&clause(GOBLIN)), "{private}");
        assert!(public.contains(&clause(CASTER)), "{public}");
        assert!(!public.contains(&format!("{GOBLIN} magic-missile, agent clause")), "{public}");
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_state_saved_before_srd_clause_events_replays_and_only_gains_the_clause_lines() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/pre-srd-clauses.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.60 state loads");
        let report = replay(&state);
        assert_eq!(report.first_divergence, Some(5), "{report:?}");
        assert_eq!(state.command_history[4].args["action"], "hold-person");
        assert_eq!(state.command_history[5].name, "respond");

        let mut folded = state.initial_snapshot.as_deref().expect("initial snapshot").bare();
        let mut gained = Vec::new();
        for (record, entry) in state.command_history.iter().zip(&state.log[1..]).take(5) {
            let cmd: Command = serde_json::from_value(record.args.clone()).unwrap();
            let applied = apply(&mut folded, &cmd).unwrap();
            let (clauses, rest): (Vec<&str>, Vec<&str>) =
                applied.items.iter().map(|(_, line)| line.text.as_str()).partition(|line| line.contains(", agent clause: "));
            assert_eq!(rest, entry.lines.iter().map(|line| line.text.as_str()).collect::<Vec<_>>());
            gained.extend(clauses.iter().map(|line| line.split(", agent clause: ").next().unwrap().to_string()));
        }
        let cast = |spell: &str| format!("standard-caster-07 {spell}");
        assert_eq!(gained, [cast("magic-missile"), cast("magic-missile")], "hold-person's remaining clause line is emitted by the respond command, past these five");
    }

    #[test]
    fn a_pcs_homebrew_attack_spell_asks_for_dice_under_pc_dice_ask() {
        let mut spec = homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false));
        spec.pc_dice = PcDice::Ask;
        let (mut state, _) = start(spec).unwrap();
        while let Some(p) = state.pending.clone() {
            execute(&mut state, Command::Respond { values: vec![10; p.remaining as usize], decline: false, take: None }).unwrap();
        }
        hp(&mut state, GOBLIN, 500);
        turn_of(&mut state, CASTER);
        let asked = execute(&mut state, cast_at(CASTER, "flare", None)).unwrap();
        let prompt = asked.pending.clone().expect("dice prompt");
        assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str(), prompt.sides), ("dice", CASTER, Some(20)));
        while let Some(p) = state.pending.clone() {
            execute(&mut state, Command::Respond { values: vec![p.sides.unwrap(); p.remaining as usize], decline: false, take: None }).unwrap();
        }
        assert!(replay(&state).matches);
    }

    #[test]
    fn a_monster_slot_is_refused() {
        let mut state = duel();
        turn_of(&mut state, GOBLIN);
        let flare = Command::Action { actor: GOBLIN.into(), action: "hex-flare".into(), targets: vec![STRIKER.into()], slot: Some(1), extra: false };
        let err = execute(&mut state, flare).unwrap_err().to_string();
        assert!(err.contains("monster") && err.contains("--slot is for PCs"), "{err}");
    }

    #[test]
    fn a_pc_slot_above_a_homebrew_level_scales_only_on_an_upcast_cast() {
        let darts = |upcast: bool| {
            let (mut state, _) = start(homebrew_spec(vec![spark_darts()], CASTER_ENTRANT, "actions", cast_entry("darts", "spark-darts", Some(1), upcast))).unwrap();
            hp(&mut state, GOBLIN, 500);
            turn_of(&mut state, CASTER);
            state
        };
        let mut upcast = darts(true);
        let out = execute(&mut upcast, cast_at(CASTER, "darts", Some(2))).unwrap();
        assert_eq!(out.events.iter().filter(|e| e.event.kind == "damage").count(), 4, "{:?}", lines(&out));
        let caster = upcast.combatants.iter().find(|c| c.id == CASTER).unwrap();
        assert_eq!(caster.resources.get(&format!("{CASTER}:slot:2")), Some(&1));

        let mut flat = darts(false);
        let err = execute(&mut flat, cast_at(CASTER, "darts", Some(2))).unwrap_err().to_string();
        assert!(err.contains("upcast false") && err.contains("--slot 1"), "{err}");
        let out = execute(&mut flat, cast_at(CASTER, "darts", Some(1))).unwrap();
        assert_eq!(out.events.iter().filter(|e| e.event.kind == "damage").count(), 3, "{:?}", lines(&out));
    }

    #[test]
    fn bench_add_holds_a_stat_block_to_the_encounters_homebrew_rules() {
        let mut state = duel();
        let mut late = block("fixtures/goblin-warrior.json");
        late.id = "goblin-hexer".into();
        late.bonus_actions.push(cast_entry("flare", "ember-bolt", None, false));
        let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: None };
        let err = execute(&mut state, add).unwrap_err().to_string();
        assert!(err.contains("flare in bonus_actions"), "{err}");
    }

    fn lingering_acid() -> crate::spell::SpellEffect {
        crate::spell::SpellEffect::parse(serde_json::json!({
            "id": "linger", "name": "Linger", "source": "homebrew", "pasted_source": "Linger.",
            "level": 1, "casting_time": "action", "concentration": false, "effects": [],
            "delayed": [{"delay": "until_end_of_next_turn", "trigger": "always", "effect": {"damage": {"dice": "2d4", "type": "acid"}}}],
        }))
        .unwrap()
    }

    #[test]
    fn a_pcs_delayed_damage_asks_for_player_dice_and_hides_monster_numbers_in_public() {
        let mut spec = homebrew_spec(vec![lingering_acid()], CASTER_ENTRANT, "actions", cast_entry("ooze", "linger", Some(1), false));
        spec.pc_dice = PcDice::Ask;
        let (mut state, _) = start(spec).unwrap();
        let roll_all = |state: &mut EncounterState, mut out: Outcome| {
            while state.pending.is_some() {
                out = execute(state, Command::Respond { values: vec![], decline: true, take: None }).unwrap();
            }
            out
        };
        let opening = execute(&mut state, Command::Override { path: format!("{GOBLIN}.hp"), value: Some(Value::from(500)), reason: "t".into(), rule: None, standing: false }).unwrap();
        roll_all(&mut state, opening);
        while state.active_turn.as_deref() != Some(CASTER) {
            let out = execute(&mut state, Command::end_turn()).unwrap();
            roll_all(&mut state, out);
        }
        execute(&mut state, cast_at(CASTER, "ooze", None)).unwrap();
        while state.active_turn.as_deref() != Some(GOBLIN) {
            let out = execute(&mut state, Command::end_turn()).unwrap();
            roll_all(&mut state, out);
        }
        let asked = execute(&mut state, Command::end_turn()).unwrap();
        let prompt = asked.pending.expect("the delayed damage asks the caster's player");
        assert_eq!((prompt.actor_id.as_str(), prompt.sides, prompt.remaining), (CASTER, Some(4), 2));
        let out = execute(&mut state, Command::Respond { values: vec![3, 4], decline: false, take: None }).unwrap();
        let text = lines(&out);
        assert!(text.iter().any(|l| l.contains("linger from standard-caster-05 takes effect on goblin-warrior")), "{text:?}");
        assert!(text.iter().any(|l| l.contains("goblin-warrior takes 7") && l.contains("(player dice)")), "{text:?}");
        let public = crate::log::render_public(&state.log);
        assert!(public.contains("linger from standard-caster-05 takes effect on goblin-warrior"), "{public}");
        assert!(!public.contains("goblin-warrior takes 7"), "{public}");
        assert!(replay(&state).matches);
    }

    const UNDECLARED: &str = "a homebrew cast's slot level is above the spell's level with upcast false (spark-darts is level 1, cast with a level 2 slot); set slot_level to 1 or null, or set upcast true on the cast";

    fn darts_error(entrant: usize, section: &str, entry: crate::stat_block::AbilityEntry) -> String {
        start_error(homebrew_spec(vec![spark_darts()], entrant, section, entry))
    }

    #[test]
    fn start_refuses_an_undeclared_homebrew_upcast_from_a_monster_and_a_pc_in_any_section() {
        let cast = || cast_entry("darts", "spark-darts", Some(2), false);
        for entrant in [GOBLIN_ENTRANT, CASTER_ENTRANT] {
            for section in ["actions", "traits", "bonus_actions", "reactions", "legendary_actions"] {
                let err = darts_error(entrant, section, cast());
                assert!(err.contains(&format!("darts: {UNDECLARED}")), "{section}: {err}");
            }
        }
    }

    #[test]
    fn start_refuses_an_undeclared_homebrew_upcast_inside_a_multiattack() {
        let cast = serde_json::json!({"spell_id": "spark-darts", "slot_level": 2, "upcast": false});
        let step = serde_json::json!({"action": {"action_id": "spellcasting", "count": 1, "cast": cast}});
        let choice = serde_json::json!({"choice": {"pick": 1, "options": [{"action_id": "spellcasting", "count": 1, "cast": cast}]}});
        for step in [step, choice] {
            let entry = serde_json::from_value(serde_json::json!({"id": "multiattack", "name": "Multiattack", "effects": [{"multiattack": {"steps": [step]}}]})).unwrap();
            let err = darts_error(GOBLIN_ENTRANT, "actions", entry);
            assert!(err.contains(&format!("multiattack: {UNDECLARED}")), "{err}");
        }
    }

    #[test]
    fn start_refuses_an_undeclared_upcast_of_a_homebrew_spell_with_nothing_to_scale() {
        let mut spec = homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(2), false));
        give_spellcasting(&mut spec, GOBLIN_ENTRANT);
        let err = start_error(spec);
        assert!(err.contains("flare: a homebrew cast's slot level is above"), "{err}");
    }

    #[test]
    fn a_homebrew_cantrip_cast_with_a_slot_gets_the_cantrip_refusal() {
        let mut darts = spark_darts();
        darts.level = 0;
        let err = start_error(homebrew_spec(vec![darts], GOBLIN_ENTRANT, "actions", cast_entry("darts", "spark-darts", Some(2), false)));
        assert!(err.contains("a cantrip's cast names a slot level"), "{err}");
    }

    #[test]
    fn start_allows_a_declared_homebrew_upcast_and_an_undeclared_srd_one() {
        assert!(start(homebrew_spec(vec![spark_darts()], GOBLIN_ENTRANT, "actions", cast_entry("darts", "spark-darts", Some(2), true))).is_ok());
        assert!(start(homebrew_spec(vec![], CASTER_ENTRANT, "actions", cast_entry("bolt", "guiding-bolt", Some(2), false))).is_ok());
    }

    #[test]
    fn bench_add_refuses_an_undeclared_homebrew_upcast() {
        let mut state = duel();
        let mut late = block("fixtures/goblin-warrior.json");
        late.id = "goblin-hexer".into();
        late.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 12, attack_bonus: 4 });
        late.actions.push(cast_entry("flare", "ember-bolt", Some(2), false));
        let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: None };
        let err = execute(&mut state, add).unwrap_err().to_string();
        assert!(err.contains("flare: a homebrew cast's slot level is above"), "{err}");
    }

    #[test]
    fn an_old_sleep_save_refolds_to_the_recorded_hit_points_and_end_states() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.45-sleep-state.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.45 state loads");
        crate::store::check(&state, &path).unwrap();
        assert!(!state.settings.round_durations);
        let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["end-turn", "action", "end-turn", "action", "end-turn", "end-turn", "end-turn", "end-turn"]);
        assert!(crate::log::render(&state.log).contains("loses incapacitated"), "recorded with Sleep's Incapacitated as `rounds: 1`");
        let initial = state.initial_snapshot.as_deref().expect("initial snapshot");
        let folded = fold(initial, &state.command_history).map_err(|(_, e)| e).expect("the history refolds").state;
        let outcome = |s: &EncounterState| s.combatants.iter().map(|c| (c.id.clone(), c.hp, c.end_state)).collect::<Vec<_>>();
        assert_eq!(outcome(&folded), outcome(&state), "Sleep's moved expiry event leaves hit points and end states as recorded");
        assert!(outcome(&state).iter().any(|(id, hp, end)| id == "goblin-warrior" && *hp < 0 && *end == EndState::Dead));
    }

    #[test]
    fn a_state_holding_both_source_units_refolds_to_the_live_state_and_hashes() {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        for (unit, bearer) in [("until_end_of_source_next_turn", "goblin-warrior"), ("until_end_of_source_turn", "standard-striker-03")] {
            state.active_modifiers.push(
                serde_json::from_value(serde_json::json!({
                    "target": {"armor_class": null}, "change": {"add": -2}, "remaining": unit,
                    "source": "standard-striker-03", "bearer": bearer, "started_round": 1,
                }))
                .unwrap(),
            );
            let i = state.combatants.iter().position(|c| c.id == bearer).unwrap();
            state.combatants[i].conditions.push(
                serde_json::from_value(serde_json::json!({"condition": "blinded", "duration": unit, "source": "standard-striker-03", "started_round": 1}))
                    .unwrap(),
            );
        }
        state.initial_snapshot = Some(Box::new(state.bare()));
        for _ in 0..4 {
            execute(&mut state, Command::end_turn()).unwrap();
        }
        assert!(state.active_modifiers.is_empty(), "both units ended during play");
        assert!(state.combatants.iter().all(|c| c.conditions.is_empty()));
        let report = replay(&state);
        assert!(report.matches, "{report:?}");
        let initial = state.initial_snapshot.as_deref().unwrap();
        assert_eq!(initial.active_modifiers.len(), 2, "the snapshot kept both units");
        let folded = fold(initial, &state.command_history).map_err(|(_, e)| e).expect("the history refolds");
        assert_eq!(folded.state.game_hash(), state.game_hash());
        assert_eq!(folded.hashes.last(), state.command_history.last().map(|r| &r.state_hash));
    }

    #[test]
    fn saves_from_before_delayed_effects_refold_unchanged_but_for_the_upcast_clause() {
        for (file, dropped) in [("pre-delayed-acid-arrow.json", 1), ("pre-delayed-vitriolic-sphere.json", 0)] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(file);
            let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.59 state loads");
            assert!(!state.settings.delayed_effects);
            assert!(replay(&state).matches, "{file}: {:?}", replay(&state));

            let mut folded = state.initial_snapshot.as_deref().expect("initial snapshot").bare();
            let mut missing = 0;
            for (record, entry) in state.command_history.iter().zip(&state.log[1..]) {
                let cmd: Command = serde_json::from_value(record.args.clone()).unwrap();
                let applied = apply(&mut folded, &cmd).unwrap();
                let now: Vec<&str> = applied.items.iter().map(|(_, line)| line.text.as_str()).filter(|line| !line.contains(", agent clause: ")).collect();
                let recorded: Vec<&str> = entry.lines.iter().map(|line| line.text.as_str()).collect();
                let kept: Vec<&str> =
                    recorded.iter().copied().filter(|line| !line.contains("at level 3; agent clause:")).collect();
                missing += recorded.len() - kept.len();
                assert_eq!(now, kept, "{file}");
            }
            assert_eq!(missing, dropped, "{file}");
            let outcome = |s: &EncounterState| s.combatants.iter().map(|c| (c.id.clone(), c.hp, c.end_state)).collect::<Vec<_>>();
            assert_eq!(outcome(&folded), outcome(&state), "{file}");
        }
    }

    #[test]
    fn a_save_with_a_trigger_less_delayed_entry_loads_only_without_the_setting() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/pre-delayed-no-trigger.json");
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.59 state loads");
        assert!(state.homebrew_spells[0].delayed[0].trigger.is_none());
        assert!(replay(&state).matches, "{:?}", replay(&state));

        let mut on = state.clone();
        on.settings.delayed_effects = true;
        let edited = std::env::temp_dir().join(format!("bench-no-trigger-{}.json", std::process::id()));
        std::fs::write(&edited, serde_json::to_string(&on).unwrap()).unwrap();
        let refused = crate::store::load(&edited, crate::store::VersionCheck::Require);
        std::fs::remove_file(&edited).unwrap();
        let err = format!("{:?}", refused.expect_err("a trigger-less entry is refused with the setting on"));
        assert!(err.contains("without a trigger"), "{err}");
    }
}
