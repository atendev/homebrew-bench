//! Sealed-off enclosures: a `seal` puts creatures in an enclosure that nothing crosses (ADR 0029).

use super::*;
use crate::effect::Seal;
use crate::encounter::SealInstance;

fn enclosure<'a>(state: &'a EncounterState, id: &str) -> Option<&'a SealInstance> {
    state.seals.iter().find(|s| s.members.iter().any(|m| m == id))
}

/// Whether a seal lies between `a` and `b`: they sit in different enclosures, where outside is its own place.
/// Every targeting, area, zone, aura, delayed-effect and reaction path asks this (ADR 0029).
pub(super) fn across(state: &EncounterState, a: &str, b: &str) -> bool {
    if state.seals.is_empty() || a == b {
        return false;
    }
    enclosure(state, a).map(|s| &s.id) != enclosure(state, b).map(|s| &s.id)
}

/// Whether `id` is inside any enclosure.
pub(super) fn is_sealed(state: &EncounterState, id: &str) -> bool {
    enclosure(state, id).is_some()
}

/// The sentence that refuses an act of `actor` on `other` across a seal, or none when no seal lies between them.
pub(super) fn refusal(state: &EncounterState, actor: &str, other: &str) -> Option<String> {
    if !across(state, actor, other) {
        return None;
    }
    let (sealed, seal) = match enclosure(state, actor) {
        Some(seal) => (actor, seal),
        None => (other, enclosure(state, other)?),
    };
    Some(format!("{sealed} is sealed off by {}'s {}; nothing crosses the seal", seal.source, seal.spell_id))
}

/// The first of `targets` that a seal puts out of `actor`'s reach, as a refusal sentence.
pub(super) fn refuse_any(state: &EncounterState, actor: &str, targets: &[String]) -> Option<String> {
    targets.iter().find_map(|t| refusal(state, actor, t))
}

fn next_id(state: &EncounterState) -> String {
    let top = state.seals.iter().filter_map(|s| s.id.strip_prefix("seal-")?.parse::<u32>().ok()).max().unwrap_or(0);
    format!("seal-{}", top + 1)
}

/// The id the next cast's enclosures and zones share.
pub(super) fn top_cast(state: &EncounterState) -> u32 {
    state.seals.iter().map(|s| s.cast).max().unwrap_or(0)
}

/// Put each of `target_ids` the seal reaches in the cast's enclosure, creating it on the first. A target the size
/// limit skips, or that is down, or already sealed by another cast, is left out (ADR 0029).
pub(super) fn resolve(
    state: &mut EncounterState,
    actor_id: &str,
    seal: &Seal,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let mut added: Vec<String> = Vec::new();
    for id in target_ids {
        let i = index_of(state, id)?;
        if state.combatants[i].end_state != EndState::Active {
            continue;
        }
        let size = stat_block(state, &state.combatants[i])?.size;
        if !seal.reaches(size) {
            events.push(event("seal_skip", format!("{} is too large for {}'s seal; it is left out", id, actor_id), actor_id, id));
            continue;
        }
        if let Some(other) = enclosure(state, id) {
            if !(other.cast == seal.origin.cast && other.source == actor_id && other.spell_id == seal.origin.spell_id) {
                events.push(event("seal_skip", format!("{id} is already sealed off by {}'s {}; it stays there", other.source, other.spell_id), actor_id, id));
            }
            continue;
        }
        let n = match state.seals.iter().position(|s| s.cast == seal.origin.cast && s.source == actor_id && s.spell_id == seal.origin.spell_id) {
            Some(n) => n,
            None => {
                let by_source = state.settings.round_durations && state.initiative_order.iter().any(|x| x == actor_id);
                let rounds_left = zone::rounds_of(state, &seal.duration);
                state.seals.push(SealInstance {
                    id: next_id(state),
                    spell_id: seal.origin.spell_id.clone(),
                    source: actor_id.to_string(),
                    level: seal.origin.level,
                    concentration: seal.origin.concentration,
                    members: vec![],
                    started_round: state.round,
                    rounds_left,
                    by_source: by_source && rounds_left.is_some(),
                    cast: seal.origin.cast,
                });
                state.seals.len() - 1
            }
        };
        state.seals[n].members.push(id.clone());
        let name = format!("{} ({})", state.seals[n].spell_id, state.seals[n].id);
        events.push(event("seal", format!("SEAL {name}: {id} is sealed off from everything outside it"), actor_id, id));
        added.push(id.clone());
    }
    for id in &added {
        cut_ties(state, id);
        drop_outside_zones(state, id, events);
    }
    Ok(())
}

/// A sealed creature loses its engagement with everyone across the seal.
fn cut_ties(state: &mut EncounterState, id: &str) {
    let across_ids: Vec<String> = state.combatants.iter().map(|c| c.id.clone()).filter(|o| across(state, id, o)).collect();
    for c in &mut state.combatants {
        if c.id == id {
            c.engagement.retain(|e| !across_ids.contains(e));
        } else if across_ids.contains(&c.id) {
            c.engagement.retain(|e| e != id);
        }
    }
}

/// Take `id` off every placed-zone roster and aura reading it now stands across the seal from (ADR 0029).
fn drop_outside_zones(state: &mut EncounterState, id: &str, events: &mut Vec<EngineEvent>) {
    let mut zones = std::mem::take(&mut state.zones);
    for z in &mut zones {
        let id_is = |m: &String| m == id;
        let outside = |m: &String| across(state, &z.source, m);
        let had = z.members.iter().any(id_is) || z.fill.iter().any(id_is);
        z.members.retain(|m| !outside(m));
        z.fill.retain(|m| !outside(m));
        z.added.retain(|m| !outside(m));
        if had && !(z.members.iter().any(id_is) || z.fill.iter().any(id_is)) {
            events.push(event("zone_leave", format!("ZONE {} ({}): {id} leaves the zone", z.spell_id, z.id), &z.source, id));
        }
    }
    state.zones = zones;
}

/// End an enclosure: its members return at near band to every opposing side and engaged with nobody (ADR 0029).
fn end_seal(state: &mut EncounterState, index: usize, why: &str, events: &mut Vec<EngineEvent>) {
    let seal = state.seals.remove(index);
    let sides: HashMap<String, String> = state.combatants.iter().map(|c| (c.id.clone(), c.side_id.clone())).collect();
    for member in &seal.members {
        let Some(side) = sides.get(member) else { continue };
        for c in &mut state.combatants {
            if &c.id == member {
                c.engagement.clear();
                for (other, other_side) in &sides {
                    if other_side != side {
                        c.ranges.insert(other.clone(), RangeBand::Near);
                    }
                }
            } else {
                c.engagement.retain(|e| e != member);
                if sides.get(&c.id).is_some_and(|s| s != side) {
                    c.ranges.insert(member.clone(), RangeBand::Near);
                }
            }
        }
    }
    events.push(event("seal_end", format!("SEAL {} ({}) ends: {why}", seal.spell_id, seal.id), &seal.source, &seal.source));
}

/// Drop a dead or vanished member; an enclosure with nobody left in it ends quietly.
pub(super) fn prune(state: &mut EncounterState, events: &mut Vec<EngineEvent>) {
    if state.seals.is_empty() {
        return;
    }
    let live: Vec<String> = state.combatants.iter().filter(|c| c.end_state == EndState::Active).map(|c| c.id.clone()).collect();
    for s in &mut state.seals {
        s.members.retain(|m| live.contains(m));
    }
    let mut n = 0;
    while n < state.seals.len() {
        if state.seals[n].members.is_empty() {
            end_seal(state, n, "nobody is left inside", events);
        } else {
            n += 1;
        }
    }
}

/// The source's concentration ended: the enclosures its spells hold end with it.
pub(super) fn end_concentration(state: &mut EncounterState, source: &str, events: &mut Vec<EngineEvent>) {
    let mut n = 0;
    while n < state.seals.len() {
        if state.seals[n].concentration && state.seals[n].rounds_left.is_none() && state.seals[n].source == source {
            end_seal(state, n, "its concentration ended", events);
        } else {
            n += 1;
        }
    }
}

/// Whether a concentration enclosure of `source` is up.
pub(super) fn held_by(state: &EncounterState, source: &str) -> bool {
    state.seals.iter().any(|s| s.concentration && s.source == source)
}

/// The source's turn came round: an enclosure counted in its turns loses a round.
pub(super) fn tick_source(state: &mut EncounterState, source: &str, events: &mut Vec<EngineEvent>) {
    tick(state, events, |s| s.by_source && s.source == source);
}

/// The round clock advanced: an enclosure counted in rounds loses one.
pub(super) fn tick_round(state: &mut EncounterState, events: &mut Vec<EngineEvent>) {
    tick(state, events, |s| !s.by_source);
}

fn tick(state: &mut EncounterState, events: &mut Vec<EngineEvent>, counts: impl Fn(&SealInstance) -> bool) {
    let mut n = 0;
    while n < state.seals.len() {
        if counts(&state.seals[n]) {
            if let Some(left) = state.seals[n].rounds_left.as_mut() {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    end_seal(state, n, "its duration ran out", events);
                    continue;
                }
            }
        }
        n += 1;
    }
}
