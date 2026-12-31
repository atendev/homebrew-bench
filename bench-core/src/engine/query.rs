//! The read-only view of the engine the batch policy plans from (ticket 066).
//!
//! The policy imports engine items from here and nowhere else. Everything below reads an
//! `EncounterState` or a stat block and changes neither. Items the engine also uses itself are
//! re-exported; the ones only the policy reads are defined here.

use crate::stat_block::AbilityEntry;
use super::*;

pub(crate) use super::damage::zone_magic;
pub(crate) use super::zone::{acts_on, aura_reading};
pub(crate) use super::sight::{sight_refusal, step_refusal, teleport_blocked, Steps};
pub(crate) use super::{
    ability_ready, automatic_save_failure, bound_cast_delayed, bound_cast_effects, can_act, cast_effects, cast_level, cast_level_of, disposition_with, escape_dc,
    escape_modifier, extra_action_allows, extra_action_uses, no_actions, no_bonus_actions, opportunity_attack_candidates, repeat_ability, repeat_cost, save_disposition_with, walk_speed,
    Decision, ReactionAnswer, ReactionDecider, ReactionWindow, TargetCount, Within, WindowTrigger, REPEAT_ABILITY_ID, STOPS_ACTING,
};

/// Every flat and die bonus on `actor`'s attack rolls, with each die read as its mean, for the
/// policy's hit chance.
pub(crate) fn mean_attack_bonus(state: &EncounterState, actor: &Combatant) -> f64 {
    mean_added(state, &actor.id, |t| *t == ModifierTarget::AttackRolls)
}

/// Every flat and die bonus on `target`'s saves of `ability`, with each die read as its mean, for
/// the policy's save chance.
pub(crate) fn mean_save_bonus(state: &EncounterState, target: &Combatant, ability: Ability) -> f64 {
    mean_added(state, &target.id, |t| reaches(t, Roll::Save(ability)))
}

/// Whether `reactor_id` can take the spell-cast reaction `ability` against `target_ids` (the
/// caster): the ability is ready and `action_refusal` finds nothing against it. A reaction the
/// engine refuses fails the whole command (`blame_reaction`), so the policy drops it unscored.
pub(crate) fn reaction_refusal(state: &EncounterState, reactor_id: &str, ability: &crate::stat_block::AbilityEntry, target_ids: &[String]) -> Result<(), EngineError> {
    let index = index_of(state, reactor_id)?;
    if !ability_ready(state, reactor_id, ability) {
        return Err(EngineError::Illegal(format!("{reactor_id}'s {} is not ready", ability.id)));
    }
    action_refusal(state, index, &ability.effects, target_ids)?;
    charm::refusal(state, index, &ability.effects, None, target_ids).map(drop)
}

/// The uses left in the per-day pool `ability` draws from, and that pool's group, when the
/// ability is a grouped `per_day` usage. `None` for any other usage.
pub(crate) fn per_day_group_left(state: &EncounterState, actor_id: &str, ability: &crate::stat_block::AbilityEntry) -> Option<(String, i32)> {
    let Some(usage @ Usage::PerDay { uses, group: Some(group) }) = &ability.usage else { return None };
    let i = index_of(state, actor_id).ok()?;
    let spent = state.combatants[i].resources.get(&usage_key(actor_id, &ability.id, usage)).copied().unwrap_or(0);
    Some((group.clone(), *uses as i32 - spent))
}

/// The Legendary Resistance uses `id` has left; 0 without the trait.
pub(crate) fn resistance_uses_left(state: &EncounterState, id: &str) -> u32 {
    resistance(state, id).map_or(0, |(.., left)| left)
}

/// The holder's Legendary Resistance trait, its usage and the uses left.
pub(super) fn resistance<'a>(state: &'a EncounterState, id: &str) -> Option<(&'a AbilityEntry, &'a Usage, u32)> {
    let actor = &state.combatants[index_of(state, id).ok()?];
    let entry = stat_block(state, actor).ok()?.legendary_resistance()?;
    let usage @ (Usage::PerDay { uses, .. } | Usage::PerRest { uses, .. }) = entry.usage.as_ref()? else { return None };
    let spent = actor.resources.get(&usage_key(id, &entry.id, usage)).copied().unwrap_or(0);
    Some((entry, usage, (*uses as i32 - spent).max(0) as u32))
}

/// Whether `reactor_id` may make an Opportunity Attack on `mover_id` under the
/// engine's one eligibility rule. The batch policy prices step-outs with it.
pub(crate) fn opportunity_eligible(state: &EncounterState, reactor_id: &str, mover_id: &str) -> bool {
    match (index_of(state, reactor_id), index_of(state, mover_id)) {
        (Ok(r), Ok(m)) => opportunity_eligibility(state, r, m).is_ok(),
        _ => false,
    }
}

/// A copy of `state` where `summoner` has already summoned one commanded `block` as `id`, placed
/// in initiative right after it and Near every opponent. The policy prices a summon from it.
pub(crate) fn state_with_summon(state: &EncounterState, summoner: &Combatant, block: &StatBlock, summon: &crate::summon::Summon, id: &str) -> Option<EncounterState> {
    let mut state = state.clone();
    crate::encounter::add_snapshot(&mut state.stat_blocks, block).ok()?;
    let mut c = crate::encounter::new_combatant(id.to_string(), block.name.clone(), block, &summoner.side_id);
    c.summon = Some(crate::encounter::SummonLink { summoner: summoner.id.clone(), spell_id: summon.spell_id.clone(), command: summon.command, commanded: true });
    for o in state.combatants.iter_mut().filter(|o| o.side_id != summoner.side_id) {
        c.ranges.insert(o.id.clone(), crate::encounter::RangeBand::Near);
        o.ranges.insert(id.to_string(), crate::encounter::RangeBand::Near);
    }
    let at = state.initiative_order.iter().position(|i| *i == summoner.id).map_or(state.initiative_order.len(), |p| p + 1);
    state.initiative_order.insert(at, id.to_string());
    state.combatants.push(c);
    Some(state)
}
