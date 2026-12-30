//! Grapples landed by an attack or a failed save (ADR 0005): landing and ending.

use super::*;
use crate::effect::Grapple;
use crate::encounter::GrappleMark;

/// Why `grapple` from `source`'s `ability` would not land on `target`, or `None` when it would.
pub(crate) fn refusal(state: &EncounterState, source: &str, ability: &str, target: &Combatant, grapple: &Grapple) -> Option<&'static str> {
    let Ok(block) = stat_block(state, target) else { return Some("it has no stat block") };
    let held_by_this = |c: &Combatant| c.conditions.iter().any(|x| x.grapple.as_ref().is_some_and(|m| m.source == source && m.ability == ability));
    if target.end_state != EndState::Active {
        Some("it is not Active")
    } else if block.condition_immunities.contains(&Condition::Grappled) {
        Some("it is immune to Grappled")
    } else if grapple.max_size.is_some_and(|max| block.size as u8 > max as u8) {
        Some("it is too large")
    } else if held_by_this(target) {
        Some("this ability already holds it")
    } else if grapple.holds.is_some_and(|holds| state.combatants.iter().filter(|c| held_by_this(c)).count() >= holds as usize) {
        Some("this ability holds all it can")
    } else {
        None
    }
}

pub(super) fn land(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    grapple: &Grapple,
    reach: Option<u32>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    // A stat block's spell cast clears the ability, so the spell's id stands for it.
    let ability = state.resolving.as_ref().map(|(_, ability)| ability.clone()).or_else(|| state.source_spell.clone()).expect("the loader allows a grapple only inside an ability or a spell");
    for target_id in target_ids {
        let i = index_of(state, target_id)?;
        if let Some(why) = refusal(state, actor_id, &ability, &state.combatants[i], grapple) {
            events.push(event("no_effect", format!("{target_id} is not grappled: {why}"), actor_id, target_id));
            continue;
        }
        let landed = movement::band_between(&state.combatants[index_of(state, actor_id)?], &state.combatants[i]);
        let reached = reach.map(|feet| if feet < 30 { RangeBand::Engaged } else { RangeBand::Near });
        let mark = GrappleMark { source: actor_id.into(), ability: ability.clone(), hold: reached.map_or(landed, |r| r.max(landed)) };
        let immunities = stat_block(state, &state.combatants[i])?.condition_immunities.clone();
        for condition in grapple.conditions().filter(|c| !immunities.contains(&c.condition)) {
            let word = format!("{:?}", condition.condition).to_lowercase();
            let message = match condition.escape {
                Some(_) => format!("{target_id} is {word} by {actor_id} (escape DC {})", grapple.escape_dc),
                None => format!("{target_id} is {word}"),
            };
            state.combatants[i].conditions.push(ConditionInstance {
                condition: condition.condition,
                duration: condition.duration,
                source: Some(actor_id.into()),
                ends_on_damage: false,
                started_round: state.round,
                source_ability: None,
                escape: condition.escape,
                magic: Magic::None,
                zone: None,
                grapple: Some(mark.clone()),
            });
            events.push(event("condition", message, actor_id, target_id));
            if incapacitates(condition.condition) {
                break_concentration(state, stream, target_id, events)?;
            }
        }
    }
    Ok(())
}

/// Ends every marked grapple that can no longer hold: its grappler can't act or is gone, the held
/// creature is dead or gone, the two are farther apart than the hold, or its Grappled instance
/// has ended.
pub(crate) fn release(state: &mut EncounterState, events: &mut Vec<EngineEvent>) {
    end_where(state, events, |state, held, mark| {
        let grappler = state.combatants.iter().find(|c| c.id == mark.source);
        !grappler.is_some_and(|g| can_act(g) && movement::band_between(g, held) <= mark.hold)
            || matches!(held.end_state, EndState::Dead | EndState::Vanished)
            || !held.conditions.iter().any(|c| c.condition == Condition::Grappled && c.grapple.as_ref() == Some(mark))
    });
}

/// A teleport by either side ends a grapple outright: a band past Near is never set by one.
pub(super) fn release_teleported(state: &mut EncounterState, subject: &str, events: &mut Vec<EngineEvent>) {
    end_where(state, events, |_, held, mark| held.id == subject || mark.source == subject);
}

fn end_where(state: &mut EncounterState, events: &mut Vec<EngineEvent>, ends: impl Fn(&EncounterState, &Combatant, &GrappleMark) -> bool) {
    for i in 0..state.combatants.len() {
        let held = &state.combatants[i];
        let ended: Vec<GrappleMark> = held.conditions.iter().filter_map(|c| c.grapple.as_ref()).filter(|m| ends(state, held, m)).cloned().collect();
        for mark in ended {
            let held = &mut state.combatants[i];
            let before = held.conditions.len();
            held.conditions.retain(|c| c.grapple.as_ref() != Some(&mark));
            if held.conditions.len() < before {
                events.push(event("condition_end", format!("{} is no longer grappled by {}", held.id, mark.source), &mark.source, &held.id));
            }
        }
    }
}
