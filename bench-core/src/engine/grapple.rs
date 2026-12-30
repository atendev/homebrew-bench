//! Grapples landed by an attack or a failed save (ADR 0005): landing, carrying, damage each turn and ending.

use super::*;
use crate::effect::{DamageEffect, Grapple, TickAt};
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
        let mark = GrappleMark { source: actor_id.into(), ability: ability.clone(), hold: reached.map_or(landed, |r| r.max(landed)), carries: grapple.carries, each_turn: grapple.each_turn.clone() };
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

/// The turn hook for damage each turn that falls at a turn's start.
pub(super) fn on_turn_start(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::StartFire {
        tick(state, TickAt::SourceTurnStart, ctx.subject, events)?;
        tick(state, TickAt::OwnTurnStart, ctx.subject, events)?;
    }
    Ok(())
}

/// The turn hook for damage each turn that falls at the end of the grappler's turn.
pub(super) fn on_turn_end(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::EndFire {
        tick(state, TickAt::SourceTurnEnd, ctx.subject, events)?;
    }
    Ok(())
}

/// Deals the damage each grapple owes at this moment of `subject`'s turn, one damage event a grapple.
/// `subject` is the held creature for `own_turn_start` and the grappler otherwise.
pub(super) fn tick(state: &mut EncounterState, at: TickAt, subject: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let due: Vec<(String, GrappleMark)> = state
        .initiative_order
        .iter()
        .filter_map(|id| state.combatants.iter().find(|c| &c.id == id))
        .flat_map(|held| marks(held).map(move |mark| (held, mark)))
        .filter(|(held, mark)| {
            let whose = if at == TickAt::OwnTurnStart { &held.id } else { &mark.source };
            whose == subject && mark.each_turn.as_ref().is_some_and(|e| e.at == at)
        })
        .map(|(held, mark)| (held.id.clone(), mark.clone()))
        .collect();
    if due.is_empty() {
        return Ok(());
    }
    release(state, events);
    on_stream(state, |state, stream| {
        for (held_id, mark) in due {
            let held = state.combatants[index_of(state, &held_id)?].clone();
            if !marks(&held).any(|m| *m == mark) || matches!(held.end_state, EndState::Dead | EndState::Vanished) {
                continue;
            }
            let damage = &mark.each_turn.as_ref().expect("only a mark with each_turn is due").damage;
            let message = format!("{held_id} takes {}'s {} damage while grappled", mark.source, mark.ability);
            events.push(event("grapple_damage", message, &mark.source, &held_id));
            let (first, plus) = damage.split_first().expect("the loader refuses an each_turn with no damage");
            let effect = Effect::Damage(DamageEffect { first: first.clone(), plus: plus.to_vec() });
            resolve_effect(state, stream, &mark.source, effect, std::slice::from_ref(&held_id), events)?;
        }
        Ok(())
    })
}

/// The mark of each grapple on `held`, once.
fn marks(held: &Combatant) -> impl Iterator<Item = &GrappleMark> {
    held.conditions.iter().filter(|c| c.condition == Condition::Grappled).filter_map(|c| c.grapple.as_ref())
}

/// The creatures that move with `mover`, what they carry in turn included, each after its carrier.
pub(super) fn carried(state: &EncounterState, mover: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if !state.combatants.iter().any(|c| c.id == mover && can_act(c)) {
        return out;
    }
    let mut next = 0;
    let mut carrier = mover.to_string();
    loop {
        for held in &state.combatants {
            let travels = marks(held).any(|m| m.carries && m.source == carrier) && !matches!(held.end_state, EndState::Dead | EndState::Vanished);
            if travels && held.id != mover && !out.iter().any(|(id, _)| id == &held.id) {
                out.push((held.id.clone(), carrier.clone()));
            }
        }
        let Some((id, _)) = out.get(next) else { return out };
        carrier = id.clone();
        next += 1;
    }
}

/// Gives each creature `mover` carries its carrier's new bands, with Engaged read as Near, which
/// cuts its other engagements. Returns who came along.
pub(super) fn carry(state: &mut EncounterState, mover: &str) -> Result<Vec<String>, EngineError> {
    let moved = carried(state, mover);
    for (held_id, carrier_id) in &moved {
        let held = index_of(state, held_id)?;
        let carrier = &state.combatants[index_of(state, carrier_id)?];
        let bands: Vec<(String, RangeBand)> = state
            .combatants
            .iter()
            .filter(|c| &c.id != held_id && &c.id != carrier_id)
            .map(|c| (c.id.clone(), movement::band_between(carrier, c).max(RangeBand::Near)))
            .collect();
        for (other, band) in bands {
            movement::set_band(state, held, held_id, &other, band)?;
        }
    }
    Ok(moved.into_iter().map(|(held, _)| held).collect())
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
