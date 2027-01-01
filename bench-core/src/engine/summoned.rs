//! Summoned combatants: the `command` action, summoning, and vanishing.

use super::*;
use crate::rules_vintage::RulesVintage;

/// The built-in `command` action and the limits on summoned combatants (ADR 0026). `command` is the
/// summoner's bonus action and readies every summon of `bonus_action` command for its next turn.
/// An uncommanded summon may only take the built-in Dodge, whatever its stat block names; below the
/// `Dodge` rules vintage that only spends its action. `None` leaves the action to the caller.
///
/// The order takes no target, so from the `CommandSpell` rules vintage a `command` that names one
/// is the actor's own ability of that id, if its stat block has one (the Command spell).
pub(super) fn summon_action(state: &mut EncounterState, actor_id: &str, action_id: &str, target_ids: &[String], extra: bool) -> Result<Option<Vec<EngineEvent>>, EngineError> {
    use crate::summon::SummonCommand;
    let i = index_of(state, actor_id)?;
    let block = stat_block(state, &state.combatants[i])?;
    let reaction = state.combatants[i].summon.is_some() && block.reactions.iter().any(|a| a.id == action_id);
    let own_command = [&block.actions, &block.bonus_actions, &block.reactions].into_iter().flatten().any(|a| a.id == "command");
    let order = action_id == "command" && !(own_command && !target_ids.is_empty() && state.settings.rules_vintage >= RulesVintage::CommandSpell);
    if state.active_turn.as_deref().is_some_and(|a| a != actor_id) && (order || (state.combatants[i].summon.is_some() && !reaction)) {
        return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
    }
    if order || (state.combatants[i].summon.is_some() && !reaction) {
        refuse_no_actions(state, actor_id)?;
    }
    if order {
        behavior::refuse(state, actor_id, behavior::Doing::Other)?;
        refuse_no_bonus_actions(state, actor_id)?;
        let held: Vec<usize> = (0..state.combatants.len())
            .filter(|&j| state.combatants[j].end_state == EndState::Active)
            .filter(|&j| state.combatants[j].summon.as_ref().is_some_and(|l| l.summoner == actor_id && l.command == SummonCommand::BonusAction))
            .collect();
        if held.is_empty() {
            if own_command {
                return Ok(None);
            }
            return Err(EngineError::Illegal(format!("{actor_id} has no summons to command")));
        }
        if state.combatants[i].action_economy.bonus_action_used {
            return Err(EngineError::Illegal("bonus action already used".into()));
        }
        state.combatants[i].action_economy.bonus_action_used = true;
        let mut events = vec![];
        for j in held {
            if let Some(link) = state.combatants[j].summon.as_mut() {
                link.commanded = true;
            }
            events.push(event("command", format!("{actor_id} commands {}", state.combatants[j].id), actor_id, &state.combatants[j].id));
        }
        return Ok(Some(events));
    }
    let Some(link) = state.combatants[i].summon.clone() else { return Ok(None) };
    if reaction {
        return Ok(None);
    }
    if link.is_uncommanded() {
        if action_id != "dodge" {
            return Err(EngineError::Illegal(format!("{actor_id} was not commanded: command first or Dodge")));
        }
        if state.settings.rules_vintage >= RulesVintage::Dodge {
            return action::dodge(state, actor_id, extra).map(Some);
        }
        if state.combatants[i].action_economy.action_used {
            return Err(spent_action(&state.combatants[i].action_economy, actor_id));
        }
        state.combatants[i].action_economy.action_used = true;
        return Ok(Some(vec![event("dodge", format!("{actor_id} takes the Dodge action"), actor_id, actor_id)]));
    }
    Ok(None)
}

/// Makes the combatants of a `summon` effect: the summoner's side, in initiative right after the
/// summoner and its earlier summons, with the summoner's roll. No RNG is drawn.
pub(super) fn resolve_summon(
    state: &mut EncounterState,
    summoner_id: &str,
    summon: &crate::summon::Summon,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    use crate::summon::{has_calc, Inputs};
    if has_calc(&summon.count) || has_calc(&summon.stat_block) {
        return Err(EngineError::Illegal(format!("{summoner_id} needs spellcasting to cast a summon")));
    }
    let summoner = state.combatants[index_of(state, summoner_id)?].clone();
    let count = summon.count_at(&Inputs::LOW).map_err(EngineError::Invalid)?;
    let block = summon.stat_block_at(&Inputs::LOW).map_err(EngineError::Invalid)?;
    if block.hit_points.average < 1 {
        return Err(EngineError::Invalid(format!("summon {} has {} hit points; a summon needs at least 1", block.id, block.hit_points.average)));
    }
    for _ in 0..count {
        let mut block = block.clone();
        let mut n = 1;
        while state.stat_blocks.iter().any(|s| s.id == block.id && s.hash != crate::encounter::StatBlockSnapshot::from_stat_block(block.id.clone(), block.clone()).hash) {
            n += 1;
            block.id = format!("{}-{n}", block.id);
        }
        crate::encounter::add_snapshot(&mut state.stat_blocks, &block).map_err(EngineError::Invalid)?;
        let taken = |id: &str| state.combatants.iter().any(|c| c.id == id);
        let (id, name) = if !taken(&block.id) && !taken(&format!("{}-1", block.id)) {
            (block.id.clone(), block.name.clone())
        } else {
            let k = (2..).find(|k| !taken(&format!("{}-{k}", block.id))).expect("free id");
            (format!("{}-{k}", block.id), format!("{} {k}", block.name))
        };
        let mut combatant = crate::encounter::new_combatant(id.clone(), name.clone(), &block, &summoner.side_id);
        combatant.summon = Some(crate::encounter::SummonLink {
            summoner: summoner_id.into(),
            spell_id: summon.spell_id.clone(),
            command: summon.command,
            commanded: false,
        });
        for other in state.combatants.iter_mut().filter(|c| c.side_id != summoner.side_id) {
            let (to, from) = if summon.pre_cast {
                (summoner.ranges[&other.id], other.ranges[&summoner.id])
            } else {
                (RangeBand::Near, RangeBand::Near)
            };
            combatant.ranges.insert(other.id.clone(), to);
            other.ranges.insert(id.clone(), from);
        }
        let slot = state
            .initiative_order
            .iter()
            .position(|c| c == summoner_id)
            .map_or(state.initiative_order.len(), |p| {
                let mut at = p + 1;
                while state.initiative_order.get(at).is_some_and(|c| {
                    state.combatants.iter().any(|x| &x.id == c && x.summon.as_ref().is_some_and(|l| l.summoner == summoner_id))
                }) {
                    at += 1;
                }
                at
            });
        state.initiative_order.insert(slot, id.clone());
        let roll = state.initiative_rolls.get(summoner_id).copied().unwrap_or(0);
        state.initiative_rolls.insert(id.clone(), roll);
        state.combatants.push(combatant);
        events.push(event("summon", format!("{summoner_id} summons {name} ({id})"), summoner_id, &id));
        zone::raise_auras(state, &[id], events)?;
    }
    Ok(())
}

/// Stamp the spell id on every `summon` in the effect, nested or not: the places `Effect::check_summons` reads.
pub(super) fn tag_summon(mut effect: Effect, spell_id: &str) -> Effect {
    tag_summons_in(&mut effect, spell_id);
    effect
}

fn tag_summons_in(effect: &mut Effect, spell_id: &str) {
    if let Effect::Summon(summon) = effect {
        summon.spell_id = spell_id.into();
    }
    effect.children_mut().for_each(|child| tag_summons_in(child, spell_id));
}

/// Ends the summons `summoner_id` made, all of them or only those of one spell.
pub(crate) fn vanish_summons(
    state: &mut EncounterState,
    stream: &mut Stream,
    summoner_id: &str,
    spell: Option<&str>,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let ids: Vec<String> = state
        .combatants
        .iter()
        .filter(|c| c.end_state != EndState::Vanished)
        .filter(|c| c.summon.as_ref().is_some_and(|l| l.summoner == summoner_id && spell.is_none_or(|s| l.spell_id == s)))
        .map(|c| c.id.clone())
        .collect();
    for id in ids {
        vanish(state, stream, &id, format!("{id} vanishes (its spell ends)"), events)?;
    }
    Ok(())
}

/// Whether `c` has left the fight without dying. Before the `Departures` rules vintage a vanished
/// summon does not count.
pub(super) fn departed(c: &Combatant, vintage: RulesVintage) -> bool {
    c.end_state == EndState::Vanished && (c.summon.is_none() || vintage >= RulesVintage::Departures)
}

/// A combatant leaves the fight: neither dead nor unconscious, so it never counts as a casualty.
pub(super) fn vanish(state: &mut EncounterState, stream: &mut Stream, id: &str, message: String, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    break_concentration(state, stream, id, events)?;
    let i = index_of(state, id)?;
    let c = &mut state.combatants[i];
    c.end_state = EndState::Vanished;
    c.hp = 0;
    c.temp_hp = 0;
    c.conditions.clear();
    c.engagement.clear();
    for other in &mut state.combatants {
        other.engagement.retain(|e| e != id);
    }
    events.push(event("vanish", message, id, id));
    Ok(())
}

/// A summoner's turn ending withdraws its `command`.
pub(super) fn on_turn_end(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, _events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point != TurnPoint::EndOpen {
        return Ok(());
    }
    if let Ok(i) = index_of(state, ctx.subject) {
        if let Some(link) = state.combatants[i].summon.as_mut() {
            link.commanded = false;
        }
    }
    Ok(())
}

/// A summoned combatant dropped to 0 Hit Points vanishes instead of falling.
pub(super) fn on_damage(state: &mut EncounterState, stream: &mut Stream, ctx: &DamageCtx, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    if !ctx.drops || state.combatants[ctx.i].summon.is_none() {
        return Ok(false);
    }
    vanish(state, stream, ctx.target_id, format!("{} vanishes (it drops to 0 hit points)", ctx.target_id), events)?;
    Ok(true)
}

/// A summon killed outright vanishes instead of dying.
pub(super) fn on_dies_outright(state: &mut EncounterState, stream: &mut Stream, i: usize, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    if state.combatants[i].summon.is_none() {
        return Ok(false);
    }
    vanish(state, stream, target_id, format!("{target_id} vanishes (it dies)"), events)?;
    Ok(true)
}

/// A summon the spell's effect holds is tagged with the spell that cast it.
pub(super) fn on_cast_effect(_state: &mut EncounterState, _stream: &mut Stream, ctx: &CastCtx, effect: Effect, _events: &mut Vec<EngineEvent>) -> Result<Option<Effect>, EngineError> {
    Ok(Some(tag_summon(effect, &ctx.spell.id)))
}
