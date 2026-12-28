//! Legendary Resistance (ADR 0037): a holder's failed save opens a resistance window.

use super::*;

/// The failed save a resistance window is about.
pub(super) struct FailedSave<'a> {
    pub source_id: &'a str,
    pub target_id: &'a str,
    pub ability: Ability,
    pub dc: i32,
    /// `None` for an automatic failure.
    pub total: Option<i32>,
    /// The targets the same effect has still to roll after this one.
    pub later_targets: &'a [String],
}

/// Lets the saver turn the failed save just logged into a success, if it has a use left and
/// its window is taken. Draws nothing. `stakes` is read only for a holder.
pub(super) fn resisted(state: &mut EncounterState, failed: FailedSave, stakes: impl FnOnce(&EncounterState) -> SaveStakes, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    let FailedSave { source_id, target_id, ability, dc, total, later_targets } = failed;
    let Some((entry, usage, left)) = query::resistance(state, target_id).filter(|(.., left)| *left > 0) else { return Ok(false) };
    let (entry, usage) = (entry.clone(), usage.clone());
    let i = index_of(state, target_id)?;
    let target = &state.combatants[i];
    let stakes = stakes(state);
    let later: Vec<&str> = later_targets.iter().map(String::as_str).filter(|id| query::resistance_uses_left(state, id) > 0).collect();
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
        trigger: WindowTrigger::FailedSave { source_id: source_id.into(), detail },
        options: vec![ReactionOption { id: entry.id.clone(), name: entry.name.clone() }],
    };
    let Some(ReactionAnswer::Take(_)) = ask_resistance(state, window, &stakes, events) else { return Ok(false) };
    spend_usage(state, i, &entry.id, &usage)?;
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
