//! Turn-start modifiers and the forced Dodge they can make a creature take.

use super::*;
use crate::encounter::ActiveModifier;

pub(super) fn on_turn_start(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::StartFire {
        fire(state, ctx.subject, events)?;
    }
    Ok(())
}

/// Fires `bearer`'s turn-start modifiers. They are collected first, and each fires only if it
/// still stands and the bearer is still Active.
fn fire(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let due: Vec<ActiveModifier> = state.modifiers_on(bearer).filter(|m| !m.on_turn_start.is_empty()).cloned().collect();
    if due.is_empty() {
        return Ok(());
    }
    let key = |m: &ActiveModifier| serde_json::to_value(m).expect("a modifier serializes");
    on_stream(state, |state, stream| {
        for modifier in due {
            let active = state.combatants[index_of(state, bearer)?].end_state == EndState::Active;
            let wanted = key(&modifier);
            if !active || !state.modifiers_on(bearer).any(|m| key(m) == wanted) {
                continue;
            }
            let source = modifier.source.ok_or_else(|| EngineError::Invalid(format!("a turn-start modifier on {bearer} has no source")))?;
            let name = modifier.source_ability.as_deref().unwrap_or("a timed modifier");
            events.push(event("turn_start_effect", format!("{name} from {source} acts on {bearer} as its turn starts"), &source, bearer));
            let mark = events.len();
            in_resolution(state, modifier.by_spell, stored_magic(modifier.magical, modifier.source_spell.as_deref()), modifier.source_spell.as_deref(), |state| {
                modifier.on_turn_start.into_iter().try_for_each(|effect| resolve_effect(state, stream, &source, effect, &[bearer.to_string()], events))
            })?;
            if let Some(spell) = &modifier.source_spell {
                credit_firing(spell, &source, &mut events[mark..]);
            }
        }
        Ok(())
    })
}

/// Mark the events `source` makes in a firing with `spell`, so a tally credits it. A cast, repeat or zone
/// event starts a spell of its own: the mark stops there.
fn credit_firing(spell: &str, source: &str, events: &mut [EngineEvent]) {
    let own = events.iter_mut().take_while(|e| !matches!(e.kind.as_str(), "cast" | "repeat") && !e.kind.starts_with("zone"));
    for e in own.filter(|e| e.actor_id.as_deref() == Some(source)) {
        e.source_spell = Some(spell.to_string());
    }
}

/// Spends `bearer`'s Action on the Dodge action. A creature that can't take actions gets nothing.
pub(super) fn force_dodge(state: &mut EncounterState, actor_id: &str, bearer: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, bearer)?;
    let combatant = &state.combatants[i];
    if !can_act(combatant) || no_actions(state, bearer) || combatant.action_economy.dodging {
        return Ok(());
    }
    let economy = &mut state.combatants[i].action_economy;
    economy.action_used = true;
    economy.dodging = true;
    events.push(event("dodge", format!("{bearer} is forced to take the Dodge action"), actor_id, bearer));
    Ok(())
}
