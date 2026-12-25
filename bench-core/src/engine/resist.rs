//! Legendary Resistance (ADR 0037): a holder's failed save opens a resistance window.

use super::*;

/// Lets `target_id` turn the failed save just logged into a success, if it has a use left and
/// its window is taken. Draws nothing. `stakes` is read only for a holder.
#[allow(clippy::too_many_arguments)]
pub(super) fn resisted(
    state: &mut EncounterState,
    source_id: &str,
    target_id: &str,
    ability: Ability,
    dc: i32,
    total: Option<i32>,
    stakes: impl FnOnce(&EncounterState) -> SaveStakes,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let left = query::resistance_uses_left(state, target_id);
    if left == 0 {
        return Ok(false);
    }
    let i = index_of(state, target_id)?;
    let target = &state.combatants[i];
    let Some(entry) = stat_block(state, target)?.legendary_resistance().cloned() else { return Ok(false) };
    let stakes = stakes(state);
    let later: Vec<&str> = state.reactions.later_targets.iter().map(String::as_str).filter(|id| query::resistance_uses_left(state, id) > 0).collect();
    let mut detail = format!(
        "failed a {ability:?} save against DC {dc} from {source_id} ({}); HP {}, temporary HP {}, {left} use{} left; {}",
        total.map_or("automatic failure".to_string(), |t| format!("total {t}")),
        target.hp,
        target.temp_hp,
        if left == 1 { "" } else { "s" },
        stakes.describe(),
    );
    if !later.is_empty() {
        detail.push_str(&format!("; later targets with uses: {}", later.join(", ")));
    }
    let window = ReactionWindow {
        reactor_id: target_id.into(),
        trigger: WindowTrigger::FailedSave { source_id: source_id.into(), detail, stakes },
        options: vec![ReactionOption { id: entry.id.clone(), name: entry.name.clone() }],
    };
    let Some(ReactionAnswer::Take(_)) = ask(state, window, events) else { return Ok(false) };
    let Some(usage) = &entry.usage else { return Ok(false) };
    spend_usage(state, i, &entry.id, usage)?;
    events.push(event("legendary_resistance", format!("{target_id} uses Legendary Resistance ({} left) and succeeds", left - 1), target_id, target_id));
    Ok(true)
}

/// What one repeat save of these condition and modifier instances decides for its bearer.
pub(super) fn repeat_stakes(state: &EncounterState, i: usize, conditions: &[usize], modifiers: &[usize], converts: Vec<ConditionEffect>) -> SaveStakes {
    let bearer = &state.combatants[i];
    let held: Vec<Condition> = conditions.iter().map(|&n| bearer.conditions[n].condition).collect();
    let no_actions = modifiers.iter().any(|&n| state.active_modifiers[n].target == ModifierTarget::Actions)
        || state.active_modifiers.iter().any(|m| {
            m.target == ModifierTarget::Actions && m.bearer() == Some(bearer.id.as_str()) && m.while_condition.is_some_and(|c| held.contains(&c))
        });
    SaveStakes::Repeat { held, no_actions, converts }
}
