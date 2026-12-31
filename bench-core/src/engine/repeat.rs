//! The repeat grant: a concentration spell that lets its caster spend a later action to repeat it.

use super::action::ActionSection;
use super::*;
use crate::spell::RepeatCost;

/// The id of the action a repeating spell gives its caster, in a plan and in the engine's action list.
pub const REPEAT_ABILITY_ID: &str = "repeat";

/// The action a repeating spell gives its caster, bound at the cast level (ADR 0030).
/// `None` when the caster holds no grant. Whether it is usable this turn is the grant's `armed` flag.
pub fn repeat_ability(state: &EncounterState, actor_id: &str) -> Option<crate::stat_block::AbilityEntry> {
    let actor = &state.combatants[index_of(state, actor_id).ok()?];
    let grant = actor.repeat.as_ref()?;
    let book = book_of(state).ok()?;
    let spell = book.get(&grant.spell_id)?;
    let cast = cast_effects(state.settings.rules_vintage, spell, grant.level, Some(stat_block(state, actor).ok()?)).ok()?;
    Some(crate::stat_block::AbilityEntry {
        id: REPEAT_ABILITY_ID.into(),
        name: format!("Repeat {}", spell.name),
        desc: Some(format!("Repeat {} at level {}.", spell.name, grant.level)),
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: cast.effects,
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        must_see: spell.must_see,
        magical_effect: false,
        repeats_spell: true,
        trigger: None,
    })
}

/// Which action the caster's held grant costs. `None` when the caster holds no grant.
pub fn repeat_cost(state: &EncounterState, actor_id: &str) -> Option<RepeatCost> {
    let grant = state.combatants[index_of(state, actor_id).ok()?].repeat.as_ref()?;
    book_of(state).ok()?.get(&grant.spell_id)?.repeat
}

/// The repeat action and the section it spends, when `action_id` names it and the caster holds a grant.
pub(super) fn granted_action(state: &EncounterState, actor_id: &str, action_id: &str) -> Option<(crate::stat_block::AbilityEntry, ActionSection)> {
    if action_id != REPEAT_ABILITY_ID {
        return None;
    }
    let section = match repeat_cost(state, actor_id)? {
        RepeatCost::Action => ActionSection::Action,
        RepeatCost::BonusAction => ActionSection::Bonus,
    };
    Some((repeat_ability(state, actor_id)?, section))
}

/// The spell a repeat grant casts again, refused until the grant is armed or above its target cap.
pub(super) fn on_granted_action(
    state: &EncounterState,
    actor_index: usize,
    actor_id: &str,
    action_id: &str,
    target_ids: &[String],
) -> Result<Option<String>, EngineError> {
    if action_id != REPEAT_ABILITY_ID {
        return Ok(None);
    }
    let grant = state.combatants[actor_index].repeat.clone().ok_or_else(|| EngineError::NotFound(format!("action {action_id} not found")))?;
    if !grant.armed {
        return Err(EngineError::Illegal(format!("{actor_id}'s repeat starts on a later turn")));
    }
    let book = book_of(state)?;
    if let Some(spell) = book.get(&grant.spell_id) {
        check_target_cap(state.settings.rules_vintage, actor_id, spell, grant.level, target_ids.len())?;
    }
    Ok(Some(grant.spell_id))
}

pub(super) fn on_action_begin(actor_id: &str, casting: &Option<String>, events: &mut Vec<EngineEvent>) {
    if let Some(spell_id) = casting {
        events.push(EngineEvent { source_spell: Some(spell_id.clone()), ..event("repeat", format!("{actor_id} repeats {spell_id}"), actor_id, actor_id) });
    }
}

/// A repeating concentration spell arms its grant on a later turn, or at once when cast off-turn.
pub(super) fn on_cast_committed(state: &mut EncounterState, i: usize, spell: &crate::spell::SpellEffect, level: u8) {
    if !(spell.concentration && spell.repeat.is_some()) {
        return;
    }
    let armed = state.active_turn.as_deref() != Some(state.combatants[i].id.as_str());
    state.combatants[i].repeat = Some(crate::encounter::RepeatGrant { spell_id: spell.id.clone(), level, armed });
}

/// A cast before the fight's first turn leaves the grant usable at once.
pub(super) fn on_pre_cast(state: &mut EncounterState, i: usize) {
    if let Some(grant) = state.combatants[i].repeat.as_mut() {
        grant.armed = true;
    }
}

/// A bearer's turn ending arms its repeat grant.
pub(super) fn on_turn_end(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, _events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point != TurnPoint::EndOpen {
        return Ok(());
    }
    if let Ok(i) = index_of(state, ctx.subject) {
        if let Some(grant) = state.combatants[i].repeat.as_mut() {
            grant.armed = true;
        }
    }
    Ok(())
}

pub(super) fn on_concentration_broken(state: &mut EncounterState, i: usize) {
    state.combatants[i].repeat = None;
}
