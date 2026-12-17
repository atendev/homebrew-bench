use serde_json::Value;

use super::lines::{assumption_tag, compact, event_line, rule_tag};
use super::roster::{atomically, forget_combatant};
use super::{Applied, LiveError};
use crate::encounter::{Combatant, EncounterState, StandingAssumption};
use crate::engine;
use crate::log::LogLine;
use crate::override_path;

pub(super) fn apply_override(
    state: &mut EncounterState,
    path: &str,
    value: &Option<Value>,
    reason: &str,
    rule: &Option<String>,
    standing: bool,
) -> Result<Applied, LiveError> {
    atomically(state, |state| {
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
        state.standing_assumptions.retain(|a| a.path != path);
        if standing {
            state.standing_assumptions.push(StandingAssumption {
                path: path.to_string(),
                value: value.clone().unwrap_or(Value::Null),
                reason: reason.to_string(),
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
    })
}
