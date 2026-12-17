//! Live encounters: one command in, one log entry and one response out.
//!
//! `start` builds an encounter and its initial snapshot. `execute` gates a
//! command on the encounter's pending prompt and end state, applies it,
//! appends it to the command history, and writes its log entry. `undo` and
//! `replay` re-execute the history from the initial snapshot, so the state is
//! always a fold over the commands that made it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::digest;
use crate::encounter::{
    Combatant, EncounterEnd, EncounterState,
    PcDice, PendingPrompt, PlayerDice, RangeBand, StandingAssumption,
};
use crate::engine::{self, EngineEvent, OpportunityAttack, StepRequest};
use crate::log::LogLine;
use crate::override_path;
use crate::reaction::{ReactionAnswer, ReactionDecider, ReactionWindow, Reactions, WindowTrigger};
use crate::rng::Stream;
use crate::stat_block::StatBlock;
use crate::effect::Lighting;

mod command;
mod history;
mod lines;
mod roster;
mod start;
#[cfg(test)]
mod tests;

pub use history::{execute, replay};
pub use command::{Command, LiveError};
use lines::{assumption_tag, compact, event_line, prompt_line, rule_tag};
pub use start::start;
use history::write_entry;
use roster::{add_combatant, atomically, forget_combatant, remove_combatant};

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
