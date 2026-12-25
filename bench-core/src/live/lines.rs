use serde_json::Value;

use crate::digest::wounded;
use crate::encounter::{EncounterState, PendingPrompt};
use crate::engine::EngineEvent;
use crate::log::LogLine;

pub(super) fn prompt_line(prompt: &PendingPrompt, answer: &str, hidden: bool) -> (EngineEvent, LogLine) {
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
            ..Default::default()
        },
        line,
    )
}

pub(super) fn event_line(state: &EncounterState, e: &EngineEvent) -> LogLine {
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
        ("legendary_resistance", true, _) => LogLine::replaced(text, format!("{target} uses Legendary Resistance and succeeds")),
        ("legendary", _, _) if !state.is_party(e.actor_id.as_deref().unwrap_or_default()) => {
            let public = text.rsplit_once(" (").map_or(text.as_str(), |(head, _)| head).to_string();
            LogLine::replaced(text, public)
        }
        _ => LogLine::same(text),
    }
}

/// Names the standing assumptions whose subject is the event's actor or target.
pub(super) fn assumption_tag(state: &EncounterState, e: &EngineEvent) -> String {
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

pub(super) fn rule_tag(rule: &Option<String>) -> String {
    rule.as_ref().map(|r| format!(" [house rule: {r}]")).unwrap_or_default()
}

pub(super) fn compact(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
