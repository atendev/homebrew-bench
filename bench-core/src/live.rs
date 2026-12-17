//! Live encounters: one command in, one log entry and one response out.
//!
//! `start` builds an encounter and its initial snapshot. `execute` gates a
//! command on the encounter's pending prompt and end state, applies it,
//! appends it to the command history, and writes its log entry. `undo` and
//! `replay` re-execute the history from the initial snapshot, so the state is
//! always a fold over the commands that made it.

use serde::Serialize;
use serde_json::Value;

use crate::digest;
use crate::encounter::{
    EncounterEnd, EncounterState,
    PcDice, PendingPrompt, RangeBand,
};
use crate::engine::{EngineEvent, StepRequest};
use crate::log::LogLine;
use crate::rng::Stream;
use crate::stat_block::StatBlock;
use crate::effect::Lighting;

mod command;
mod history;
mod lines;
mod overrides;
mod prompt;
mod roster;
mod start;
#[cfg(test)]
mod tests;

pub use history::{execute, replay};
pub use command::{Command, LiveError};
use lines::{assumption_tag, event_line, rule_tag};
pub use start::start;
use history::write_entry;
use prompt::{add_prompt, respond, run_engine, Held};
use roster::{add_combatant, atomically, remove_combatant};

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

    fn push_events(&mut self, state: &EncounterState, events: impl IntoIterator<Item = EngineEvent>) {
        for event in events {
            let line = event_line(state, &event).tagged(&assumption_tag(state, &event));
            self.items.push((event, line));
        }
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

/// The current digest, DM or public.
pub fn digest_of(state: &EncounterState, public: bool) -> Value {
    if public {
        digest::public_digest(state)
    } else {
        digest::digest(state)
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
        Command::Override { path, value, reason, rule, standing } => overrides::apply_override(state, path, value, reason, rule, *standing),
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
