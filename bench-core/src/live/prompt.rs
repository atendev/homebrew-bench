use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::lines::prompt_line;
use super::overrides::apply_override;
use super::roster::{add_combatant, atomically, remove_combatant};
use super::{Applied, Command, LiveError};
use crate::encounter::{EncounterState, PendingPrompt, PlayerDice};
use crate::engine::{self, OpportunityAttack, StepRequest};
use crate::log::LogLine;
use crate::rules_vintage::RulesVintage;
use crate::engine::{Decision, ReactionAnswer, ReactionDecider, ReactionWindow, Reactions, WindowTrigger};

/// A request a pending prompt holds, with everything its rerun needs. Stored as
/// the prompt's metadata; fields at their defaults are left out, so dice
/// prompts read and write as they did before reaction windows.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Held {
    #[serde(deserialize_with = "held_request")]
    pub(super) request: Request,
    #[serde(default)]
    pub(super) faces: Vec<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(super) engine_fills_rest: bool,
    /// Hit-window answers so far, in window order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) answers: Vec<ReactionAnswer>,
    /// Reaction windows answered so far in this command.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(super) answered: u32,
    /// The window a reaction prompt offers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) window: Option<ReactionWindow>,
}

impl Held {
    pub(super) fn new(request: StepRequest) -> Self {
        Self::holding(Request::Step(request))
    }

    fn holding(request: Request) -> Self {
        Self { request, faces: vec![], engine_fills_rest: false, answers: vec![], answered: 0, window: None }
    }
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn held_request<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Request, D::Error> {
    let value = Value::deserialize(deserializer)?;
    let request = if value.get("command").is_some() {
        serde_json::from_value(value).map(Request::Table)
    } else {
        stored_request(&value).map(Request::Step)
    };
    request.map_err(serde::de::Error::custom)
}

/// What a prompt holds and reruns.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub(super) enum Request {
    Step(StepRequest),
    Table(TableRequest),
}

/// `bench add`, `bench override` or `bench remove`: commands the engine has no step request for.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct TableRequest {
    command: Box<Command>,
    /// The entered initiative d20 of an add.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    face: Option<u32>,
}

fn resolve_table(state: &mut EncounterState, table: &TableRequest) -> Result<Applied, LiveError> {
    match &*table.command {
        Command::Add { stat_block, side, band, engaged_with } => {
            add_combatant(state, stat_block, side, *band, engaged_with.as_deref(), table.face)
        }
        Command::Override { path, value, reason, rule, standing } => apply_override(state, path, value, reason, rule, *standing),
        Command::Remove { id, reason } => remove_combatant(state, id, reason),
        _ => unreachable!("only add, override and remove are table requests"),
    }
}

/// Run `bench add`, `bench override` or `bench remove`, holding it on a prompt when a save it sets
/// off needs an answer. `engine_fills_rest` is set once the user has declined to enter a die.
pub(super) fn run_table(state: &mut EncounterState, command: &Command, face: Option<u32>, engine_fills_rest: bool) -> Result<Applied, LiveError> {
    let table = TableRequest { command: Box::new(command.clone()), face };
    let held_since = match command {
        Command::Remove { .. } => RulesVintage::RemoveWindows,
        _ => RulesVintage::AddOverrideWindows,
    };
    if state.settings.rules_vintage < held_since {
        return atomically(state, |state| resolve_table(state, &table));
    }
    run_engine(state, Held { engine_fills_rest, ..Held::holding(Request::Table(table)) })
}

/// Live: hit-window answers queued from earlier prompts, in window order. Opportunity
/// Attack answers live in the held move's `opportunity` and `declined` lists, so an
/// Opportunity Attack window always waits.
#[derive(Debug, Clone)]
pub(crate) struct PromptAnswers(pub(crate) VecDeque<ReactionAnswer>);

impl ReactionDecider for PromptAnswers {
    fn decide(&mut self, _state: &EncounterState, window: &ReactionWindow) -> Decision {
        if matches!(window.trigger, WindowTrigger::Opportunity { .. }) {
            return Decision::Wait;
        }
        self.0.pop_front().map_or(Decision::Wait, |answer| Decision::Answer { answer, reason: None })
    }

    fn boxed_clone(&self) -> Box<dyn ReactionDecider> {
        Box::new(self.clone())
    }
}

/// Resolve an engine request on a copy. If a PC roll found no face, or a
/// reaction window found no answer, the copy is discarded and a prompt holds
/// the request until `bench respond` answers it and it runs again. Prompts come
/// in the order the engine met them.
pub(super) fn run_engine(state: &mut EncounterState, held: Held) -> Result<Applied, LiveError> {
    let mut trial = state.clone();
    // An override is allowed while a prompt is open, and must leave that prompt alone.
    if matches!(&held.request, Request::Step(request) if !matches!(request, StepRequest::Respond { .. })) {
        trial.pending = None;
    }
    trial.player_dice = PlayerDice { faces: held.faces.clone().into(), engine_fills_rest: held.engine_fills_rest, ..Default::default() };
    trial.reactions = Reactions { decider: Box::new(PromptAnswers(held.answers.clone().into())), ..Default::default() };
    let (events, mut applied) = match &held.request {
        Request::Step(request) => (engine::step_events(&mut trial, request.clone())?, Applied::none()),
        Request::Table(table) => (vec![], resolve_table(&mut trial, table)?),
    };
    let prompting = trial.reactions.waiting.is_some() || trial.player_dice.next_prompt().is_some();
    if let (true, Request::Table(_), Some(open)) = (prompting, &held.request, &state.pending) {
        return Err(LiveError::Pending(format!(
            "answer the pending prompt `{}` with `bench respond` before an override that needs a prompt of its own: {}",
            open.id, open.message
        )));
    }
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
    applied.push_events(state, events);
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
        WindowTrigger::FailedSave { detail, .. } => format!("{}: {detail}. Use {}?", window.reactor_id, options.join(" or ")),
    };
    let kind = if matches!(window.trigger, WindowTrigger::FailedSave { .. }) { PendingPrompt::RESISTANCE } else { PendingPrompt::REACTION };
    let reactor = window.reactor_id.clone();
    let prompt = PendingPrompt {
        id: format!("reaction-{}-{}", state.rng.cursor, held.answered),
        kind: kind.into(),
        actor_id: reactor.clone(),
        message,
        sides: None,
        remaining: 1,
        metadata: serde_json::to_value(Held { window: Some(window), ..held }).unwrap_or_default(),
    };
    let line = format!("PROMPT {}", prompt.message);
    let line = if state.asks_party(&prompt) { LogLine::same(line) } else { LogLine::hidden(line) };
    state.pending = Some(prompt);
    Applied::line("prompt", Some(&reactor), line)
}

pub(super) fn respond(state: &mut EncounterState, values: &[u32], decline: bool, take: Option<&str>) -> Result<Applied, LiveError> {
    let prompt = state.pending.clone().ok_or_else(|| LiveError::Invalid("there is no pending prompt".into()))?;
    if prompt.is_window() {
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
        let command = Command::Add { stat_block, side, band, engaged_with };
        state.pending = None;
        let mut applied = run_table(state, &command, face, decline)?;
        applied.items.insert(0, prompt_line(&prompt, &answer, false));
        return Ok(applied);
    }
    let mut held: Held = serde_json::from_value(prompt.metadata.clone()).map_err(unreadable)?;
    if !decline {
        held.faces.extend_from_slice(values);
    }
    held.engine_fills_rest |= decline;
    state.pending = None;
    fill_choice(state, &mut held.request);
    let mut applied = run_engine(state, held)?;
    applied.items.insert(0, prompt_line(&prompt, &answer, false));
    Ok(applied)
}

/// A request held by a save made before the action held a choice takes the first option.
fn fill_choice(state: &EncounterState, request: &mut Request) {
    if let Request::Step(StepRequest::Action { actor_id, action_id, choice: choice @ None, .. }) = request {
        *choice = crate::choice::first_option(state, actor_id, action_id);
    }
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
        (WindowTrigger::Opportunity { .. }, Request::Step(StepRequest::Move { opportunity, declined, .. })) => match &answer {
            ReactionAnswer::Take(id) => opportunity.push(OpportunityAttack { reactor_id: window.reactor_id.clone(), attack_id: Some(id.clone()) }),
            ReactionAnswer::Pass => declined.push(window.reactor_id.clone()),
        },
        (WindowTrigger::Opportunity { .. }, _) => return Err(LiveError::Invalid("an Opportunity Attack prompt must hold a move".into())),
        (WindowTrigger::Hit { .. } | WindowTrigger::SpellCast { .. } | WindowTrigger::FailedSave { .. }, _) => held.answers.push(answer.clone()),
    }
    held.answered += 1;
    let party = state.asks_party(prompt);
    state.pending = None;
    let (text, hidden) = match &answer {
        ReactionAnswer::Take(id) => (format!("answered: takes {}", window.option(id).map_or(id.as_str(), |o| o.name.as_str())), false),
        ReactionAnswer::Pass => ("declined".to_string(), !party),
    };
    fill_choice(state, &mut held.request);
    let mut applied = run_engine(state, held)?;
    let (event, mut line) = prompt_line(prompt, &text, hidden);
    // A resistance prompt names a monster's Hit Points, so only the answer is public.
    if !hidden && matches!(window.trigger, WindowTrigger::FailedSave { .. }) && !party {
        line = LogLine::replaced(line.text, format!("PROMPT {} {text}", window.reactor_id));
    }
    applied.items.insert(0, (event, line));
    Ok(applied)
}

/// The request a prompt holds. Prompts saved before end-turn took
/// legendary actions hold a bare `"end_turn"`.
pub(super) fn stored_request(value: &Value) -> Result<StepRequest, serde_json::Error> {
    if value.as_str() == Some("end_turn") {
        return Ok(StepRequest::end_turn());
    }
    serde_json::from_value(value.clone())
}

/// Hold a PC's `bench add` until the user enters its initiative d20.
pub(super) fn add_prompt(state: &mut EncounterState, cmd: &Command, owner: &str) -> Applied {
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


