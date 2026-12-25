//! The delayed-effect queue that runs from the `DelayedEffects` rules vintage on (ADR 0005).

use super::*;
use crate::effect::AreaOrigin;
use crate::encounter::PendingDelayed;
use crate::spell::{DelayTrigger, DelayedEffect, Scaling, SpellEffect};

/// Every creature within 5 feet of `bearer` that is not dead.
pub(super) fn reach(state: &EncounterState, bearer: &str) -> Vec<String> {
    let Ok(i) = index_of(state, bearer) else { return Vec::new() };
    let centre = &state.combatants[i];
    state
        .combatants
        .iter()
        .filter(|c| c.id != bearer && !c.end_state.is_gone() && within_5_feet(centre, c))
        .map(|c| c.id.clone())
        .collect()
}

/// The targets of a cast that met `entry`'s trigger, each once, read from what each of the
/// cast's effects rolled.
fn bearers(spell: &SpellEffect, entry: &DelayedEffect, actor_id: &str, rolled: &[Vec<Rolled>], target_ids: &[String]) -> Vec<String> {
    let Some(trigger) = entry.trigger else { return Vec::new() };
    let copied = spell.scaling.iter().any(|r| r.effect_index == Some(entry.effect_index) && matches!(r.per_slot, Scaling::ExtraEffects { .. }));
    let read = rolled
        .iter()
        .enumerate()
        .filter(|(i, _)| *i == entry.effect_index || (copied && *i >= spell.effects.len()))
        .flat_map(|(_, r)| r)
        .filter(|r| r.actor == actor_id);
    let mut found: Vec<String> = match trigger {
        DelayTrigger::Always => read.map(|r| r.target.clone()).collect(),
        wanted => read.filter(|r| r.kind == wanted && r.met).map(|r| r.target.clone()).collect(),
    };
    if found.is_empty() && trigger == DelayTrigger::Always {
        found = target_ids.to_vec();
    }
    let mut seen = std::collections::HashSet::new();
    found.retain(|id| seen.insert(id.clone()));
    found
}

/// Resolve the `instant` delayed effects of a cast and queue the rest, per target that met the
/// trigger. `reaches` holds who stood within 5 feet of each target when the cast resolved.
#[allow(clippy::too_many_arguments)]
pub(super) fn queue(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    spell: &SpellEffect,
    level: u8,
    delayed: Vec<DelayedEffect>,
    rolled: &[Vec<Rolled>],
    target_ids: &[String],
    reaches: &std::collections::HashMap<String, Vec<String>>,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for entry in delayed {
        for bearer in bearers(spell, &entry, actor_id, rolled, target_ids) {
            if matches!(entry.delay, Duration::Instant) {
                let near = reaches.get(&bearer).cloned().unwrap_or_else(|| reach(state, &bearer));
                resolve(state, stream, &spell.id, actor_id, &bearer, entry.effect.clone(), &near, events)?;
                continue;
            }
            let held = state.combatants[index_of(state, actor_id)?].concentration.as_deref() == Some(spell.id.as_str());
            if spell.concentration && !held {
                continue;
            }
            state.pending_delayed.push(PendingDelayed {
                spell_id: spell.id.clone(),
                source: actor_id.into(),
                bearer,
                level,
                clock: entry.delay.clone(),
                effect: entry.effect.clone(),
                concentration: spell.concentration,
                fallback_round: match entry.delay {
                    Duration::Rounds(n) => state.round.saturating_add(n),
                    _ => state.round,
                },
            });
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn resolve(
    state: &mut EncounterState,
    stream: &mut Stream,
    spell_id: &str,
    source: &str,
    bearer: &str,
    effect: Effect,
    near: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    events.push(event("delayed_effect", format!("{spell_id} from {source} takes effect on {bearer}"), source, bearer));
    let (effect, targets) = match effect {
        Effect::Area(area) if area.origin == AreaOrigin::TargetCreature => {
            let mut targets = vec![bearer.to_string()];
            targets.extend(near.iter().filter(|id| index_of(state, id).is_ok()).cloned());
            if let Some(count) = area.target_count {
                targets.truncate(count.max(1) as usize);
            }
            (*area.effect, targets)
        }
        other => (other, vec![bearer.to_string()]),
    };
    resolve_spell_effect(state, stream, source, Some(spell_id), Magic::Spell, effect, &targets, events)
}

/// Fire, in queue order, each pending effect `due` picks. A dead or removed bearer drops its
/// effect. Says whether any fired.
fn fire(state: &mut EncounterState, due: impl Fn(&PendingDelayed) -> bool, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    let (ready, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut state.pending_delayed).into_iter().partition(|p| due(p));
    state.pending_delayed = waiting;
    if ready.is_empty() {
        return Ok(false);
    }
    on_stream_ok(state, |state, stream| {
        let mut fired = false;
        for pending in ready {
            let alive = index_of(state, &pending.bearer).is_ok_and(|i| !state.combatants[i].end_state.is_gone());
            // An earlier firing in this batch can have ended the concentration holding a later one.
            let held = !pending.concentration
                || index_of(state, &pending.source).is_ok_and(|i| state.combatants[i].concentration.as_deref() == Some(pending.spell_id.as_str()));
            if !alive || !held {
                continue;
            }
            let near = reach(state, &pending.bearer);
            resolve(state, stream, &pending.spell_id, &pending.source, &pending.bearer, pending.effect, &near, events)?;
            fired = true;
        }
        Ok(fired)
    })
}

/// `bearer`'s turn starts, so an `until_end_of_next_turn` effect now ends with this turn.
pub(super) fn start_of_turn(state: &mut EncounterState, bearer: &str) {
    for p in state.pending_delayed.iter_mut().filter(|p| p.bearer == bearer) {
        if matches!(p.clock, Duration::UntilEndOfNextTurn) {
            p.clock = Duration::UntilEndOfTurn;
        }
    }
}

pub(super) fn end_of_turn(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    fire(state, |p| p.bearer == bearer && matches!(p.clock, Duration::UntilEndOfTurn), events)?;
    Ok(())
}

/// The slot of a creature too hurt to act passes: its turn ends as far as its pending effects go.
pub(super) fn skipped_turn(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    fire(state, |p| p.bearer == bearer && matches!(p.clock, Duration::UntilEndOfNextTurn | Duration::UntilEndOfTurn), events)
}

/// Advance the `rounds` clocks for the initiative slots that came up. A source in the order
/// counts its own slots, down or dead included; without one the round clock counts.
pub(super) fn pass_slots(state: &mut EncounterState, passed: &[String], new_round: bool, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    let mut fired = false;
    if new_round {
        let (round, order) = (state.round, state.initiative_order.clone());
        fired |= fire(
            state,
            |p| matches!(p.clock, Duration::Rounds(_)) && !order.contains(&p.source) && round >= p.fallback_round,
            events,
        )?;
    }
    for (slot, id) in passed.iter().enumerate() {
        for p in state.pending_delayed.iter_mut().filter(|p| &p.source == id) {
            if let Duration::Rounds(n) = &mut p.clock {
                *n = n.saturating_sub(1);
            }
        }
        fired |= fire(state, |p| &p.source == id && matches!(p.clock, Duration::Rounds(0)), events)?;
        let acts = index_of(state, id).is_ok_and(|i| state.combatants[i].end_state == EndState::Active);
        if !acts && slot + 1 < passed.len() {
            fired |= skipped_turn(state, id, events)?;
        }
    }
    Ok(fired)
}

pub(super) fn on_turn_end(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::EndClose {
        end_of_turn(state, ctx.subject, events)?;
    }
    Ok(())
}

pub(super) fn on_turn_start(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    match point {
        TurnPoint::StartSettle => ctx.fired = pass_slots(state, ctx.passed, ctx.new_round, events)?,
        TurnPoint::StartSkipped => {
            skipped_turn(state, ctx.subject, events)?;
        }
        _ => {}
    }
    Ok(())
}
