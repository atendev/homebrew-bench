//! Turn-start modifiers and the forced Dodge they can make a creature take.

use super::*;
use crate::effect::ModifierTarget;
use crate::encounter::ActiveModifier;

pub(super) fn on_turn_start(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::StartFire {
        fire(state, own(state, ctx.subject), events)?;
        fire(state, sourced(state, ctx.subject), events)?;
    }
    Ok(())
}

/// The modifiers that act because `subject`'s own turn starts.
fn own(state: &EncounterState, subject: &str) -> Vec<ActiveModifier> {
    state.modifiers_on(subject).filter(|m| m.target == ModifierTarget::TurnStart).cloned().collect()
}

/// The `source_turn_start` modifiers `subject` made, in their bearers' initiative order.
fn sourced(state: &EncounterState, subject: &str) -> Vec<ActiveModifier> {
    state
        .initiative_order
        .iter()
        .flat_map(|bearer| state.modifiers_on(bearer))
        .filter(|m| m.target == ModifierTarget::SourceTurnStart && m.source.as_deref() == Some(subject))
        .cloned()
        .collect()
}

/// Fires `due` turn-start modifiers. They are collected first, and each fires only if it still
/// stands, its bearer is still Active and, for `source_turn_start`, so is its source.
fn fire(state: &mut EncounterState, due: Vec<ActiveModifier>, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if due.is_empty() {
        return Ok(());
    }
    let key = |m: &ActiveModifier| serde_json::to_value(m).expect("a modifier serializes");
    on_stream(state, |state, stream| {
        for modifier in due {
            let bearer = modifier.bearer().expect("modifiers_on finds a modifier by its bearer").to_string();
            let source = modifier.source.clone().ok_or_else(|| EngineError::Invalid(format!("a turn-start modifier on {bearer} has no source")))?;
            let by_source = modifier.target == ModifierTarget::SourceTurnStart;
            let mut needed = std::iter::once(&bearer).chain(by_source.then_some(&source));
            let active = needed.try_fold(true, |all, id| Ok::<_, EngineError>(all && state.combatants[index_of(state, id)?].end_state == EndState::Active))?;
            let wanted = key(&modifier);
            if !active || !state.modifiers_on(&bearer).any(|m| key(m) == wanted) {
                continue;
            }
            let name = modifier.source_ability.as_deref().unwrap_or("a timed modifier");
            let whose = if by_source { format!("{source}'s") } else { "its".into() };
            events.push(event("turn_start_effect", format!("{name} from {source} acts on {bearer} as {whose} turn starts"), &source, &bearer));
            let mark = events.len();
            in_magic(state, modifier.magic, |state| in_resolution(state, modifier.by_spell, modifier.source_spell.as_deref(), |state| {
                modifier.on_turn_start.into_iter().try_for_each(|effect| resolve_effect(state, stream, &source, effect, std::slice::from_ref(&bearer), events))
            }))?;
            if let Some(spell) = &modifier.source_spell {
                credit_firing(spell, &source, &mut events[mark..]);
            }
        }
        Ok(())
    })
}

/// Mark the events `source` makes in a firing with `spell`, so a tally credits it. A cast, repeat or zone
/// event starts a spell of its own: the mark stops there.
pub(super) fn credit_firing(spell: &str, source: &str, events: &mut [EngineEvent]) {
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
