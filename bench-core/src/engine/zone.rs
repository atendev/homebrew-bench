//! Zones: a spell's area that stays for the spell's duration, and a trait's aura (ADR 0025).

use super::*;
use super::charm;
use crate::rules_vintage::RulesVintage;
use crate::effect::{TargetSight, ZoneEffect, ZoneMoment, ZoneMove, ZoneOrigin, ZoneSpares};
use crate::spell::RepeatCost;
use crate::encounter::{SaveImmunity, ZoneFired, ZoneInstance};

fn active(state: &EncounterState, id: &str) -> bool {
    index_of(state, id).is_ok_and(|i| state.combatants[i].end_state == EndState::Active)
}

/// Whether `zone` leaves a creature of side `side` alone, the caster being of side `caster`.
fn spares_side(zone: &ZoneEffect, caster: Option<&str>, side: Option<&str>) -> bool {
    match zone.spares {
        Some(ZoneSpares::Chosen) => side == caster,
        Some(ZoneSpares::Opponents) => side != caster,
        None => false,
    }
}

fn side_of<'a>(state: &'a EncounterState, id: &str) -> Option<&'a str> {
    state.combatants.iter().find(|c| c.id == id).map(|c| c.side_id.as_str())
}

/// The band `bearer` holds to `other`, reading an engagement before a stored band.
fn band_to(bearer: &Combatant, other: &Combatant) -> RangeBand {
    if bearer.engagement.contains(&other.id) || other.engagement.contains(&bearer.id) {
        RangeBand::Engaged
    } else {
        bearer.ranges.get(&other.id).copied().unwrap_or(RangeBand::Far)
    }
}

/// An aura's members read from engagement: the engaged opponents, then the fill (ADR 0025). An ally-only aura
/// (`spares: opponents`) reads the bearer's engaged allies instead, capped by the area, with no fill.
/// Opponents engaged with the bearer always count; the area's size-class count caps the rest.
fn read_aura(state: &EncounterState, zone: &ZoneInstance) -> (Vec<String>, Vec<String>) {
    let (mut engaged, mut fill) = aura_reading(state, &zone.source, &zone.zone);
    engaged.retain(|id| !zone.spared.contains(id));
    fill.retain(|id| !zone.spared.contains(id));
    (engaged, fill)
}

/// The reading of an aura of `zone` borne by `source`, for a zone that is not yet an instance: the batch planner reads
/// it before the cast.
pub(crate) fn aura_reading(state: &EncounterState, source: &str, zone: &ZoneEffect) -> (Vec<String>, Vec<String>) {
    let Ok(b) = index_of(state, source) else { return (vec![], vec![]) };
    let bearer = &state.combatants[b];
    if bearer.end_state != EndState::Active {
        return (vec![], vec![]);
    }
    if zone.spares == Some(ZoneSpares::Opponents) {
        let mut allies: Vec<&Combatant> = state
            .combatants
            .iter()
            .filter(|c| c.side_id == bearer.side_id && c.id != bearer.id && c.end_state == EndState::Active && band_to(bearer, c) == RangeBand::Engaged)
            .collect();
        allies.sort_by_key(|c| state.initiative_rank(&c.id));
        let cap = zone.area.size_class_count();
        return (allies.iter().take(cap).map(|c| c.id.clone()).collect(), vec![]);
    }
    let mut opponents: Vec<&Combatant> = state.combatants.iter().filter(|c| c.side_id != bearer.side_id && c.end_state == EndState::Active).collect();
    opponents.sort_by_key(|c| state.initiative_rank(&c.id));
    let engaged: Vec<String> = opponents.iter().filter(|o| band_to(bearer, o) == RangeBand::Engaged).map(|o| o.id.clone()).collect();
    let mut fill: Vec<String> = Vec::new();
    let cap = zone.area.size_class_count();
    let closing = opponents.iter().any(|o| band_to(bearer, o) != RangeBand::Far);
    if zone.area.feet() >= 10 && closing {
        let in_melee = |o: &&&Combatant| {
            !engaged.contains(&o.id)
                && state.combatants.iter().any(|c| {
                    c.side_id == bearer.side_id && c.end_state == EndState::Active && (o.engagement.contains(&c.id) || c.engagement.contains(&o.id))
                })
        };
        for o in opponents.iter().filter(in_melee) {
            if engaged.len() + fill.len() >= cap {
                break;
            }
            fill.push(o.id.clone());
        }
        if zone.spares.is_none() {
            let foes: Vec<&String> = engaged.iter().chain(fill.iter()).collect();
            let mut allies: Vec<&Combatant> = state
                .combatants
                .iter()
                .filter(|c| c.side_id == bearer.side_id && c.id != bearer.id && c.end_state == EndState::Active)
                .filter(|c| foes.iter().any(|f| c.engagement.contains(*f) || state.combatants.iter().any(|o| &o.id == *f && o.engagement.contains(&c.id))))
                .collect();
            allies.sort_by_key(|c| state.initiative_rank(&c.id));
            for a in allies {
                if engaged.len() + fill.len() >= cap {
                    break;
                }
                fill.push(a.id.clone());
            }
        }
    }
    (engaged, fill)
}

/// The members a placed roster or an aura holds, active creatures only.
fn is_member(zone: &ZoneInstance, id: &str) -> bool {
    zone.members.iter().any(|m| m == id) || zone.fill.iter().any(|m| m == id)
}

fn zone_name(zone: &ZoneInstance) -> String {
    format!("{} ({})", zone.spell_id, zone.id)
}

fn next_id(state: &EncounterState) -> String {
    let top = state.zones.iter().filter_map(|z| z.id.strip_prefix("zone-")?.parse::<u32>().ok()).max().unwrap_or(0);
    format!("zone-{}", top + 1)
}

/// Rounds a zone lasts, or none when its spell's concentration holds it. A duration in minutes, hours
/// or days counts only from the `LongDurations` rules vintage on; without it the zone is not timed.
fn rounds_of(state: &EncounterState, duration: &Option<crate::effect::Duration>) -> Option<u32> {
    use crate::effect::Duration as D;
    let long = state.settings.rules_vintage >= RulesVintage::LongDurations;
    match duration.as_ref()? {
        D::Rounds(n) => Some(*n),
        D::Minutes(n) => long.then(|| n.saturating_mul(10)),
        D::Hours(n) => long.then(|| n.saturating_mul(600)),
        D::Days(n) => long.then(|| n.saturating_mul(14_400)),
        _ => None,
    }
}

/// The id the next cast's zones share (ADR 0025).
pub(super) fn next_cast(state: &EncounterState) -> u32 {
    state.zones.iter().map(|z| z.cast).max().map_or(1, |top| top + 1)
}

/// Put a zone up for a cast, then fire its `appear` moment on the creatures in it (ADR 0025).
#[allow(clippy::too_many_arguments)]
pub(super) fn register(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    spell: &crate::spell::SpellEffect,
    level: u8,
    cast: u32,
    mut zone: ZoneEffect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    zone.effect = Box::new(super::summoned::tag_summon(*zone.effect, &spell.id));
    let caster_side = side_of(state, actor_id).map(str::to_string);
    let by_source = state.settings.rules_vintage >= RulesVintage::RoundDurations && state.initiative_order.iter().any(|id| id == actor_id);
    let rounds_left = rounds_of(state, &zone.duration);
    let mut instance = ZoneInstance {
        id: next_id(state),
        spell_id: spell.id.clone(),
        source: actor_id.to_string(),
        level,
        concentration: spell.concentration,
        members: vec![],
        fill: vec![],
        added: vec![],
        removed: vec![],
        spared: vec![],
        started_round: state.round,
        rounds_left,
        by_source: by_source && rounds_left.is_some(),
        cast,
        source_turn: 1,
        trait_aura: false,
        lapsed: false,
        armed: state.active_turn.as_deref() != Some(actor_id),
        zone,
    };
    match instance.zone.origin {
        ZoneOrigin::TargetPoint => {
            for id in target_ids {
                let spared = spares_side(&instance.zone, caster_side.as_deref(), side_of(state, id));
                if !spared && active(state, id) && !instance.members.contains(id) {
                    instance.members.push(id.clone());
                }
            }
        }
        ZoneOrigin::Self_ => {
            instance.spared = charm::spared_by(state, actor_id, &instance.zone.effect)?;
            let (engaged, fill) = read_aura(state, &instance);
            instance.members = engaged;
            instance.fill = fill;
        }
    }
    let kind = match instance.zone.origin {
        ZoneOrigin::Self_ => "an aura around",
        ZoneOrigin::TargetPoint => "a placed zone from",
    };
    let roster = instance.members.iter().chain(instance.fill.iter()).cloned().collect::<Vec<_>>();
    events.push(EngineEvent {
        source_spell: Some(instance.spell_id.clone()),
        cast_id: Some(instance.cast),
        ..event(
            "zone",
            format!("ZONE {} begins: {kind} {actor_id}; members {}", zone_name(&instance), if roster.is_empty() { "none".to_string() } else { roster.join(", ") }),
            actor_id,
            actor_id,
        )
    });
    let id = instance.id.clone();
    state.zones.push(instance);
    let pick = pick_of(state, &id);
    for member in roster {
        fire_picked(state, stream, &id, &member, ZoneMoment::Appear, pick.as_deref(), events)?;
    }
    Ok(())
}

/// Put up the trait auras of the creatures `ids`, which have just joined the fight, in that order.
pub(super) fn raise_auras(state: &mut EncounterState, ids: &[String], events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    for id in ids {
        if state.zones.iter().any(|z| z.trait_aura && &z.source == id) {
            continue;
        }
        let bearer = &state.combatants[index_of(state, id)?];
        let auras: Vec<(String, ZoneEffect)> = stat_block(state, bearer)?
            .traits
            .iter()
            .flat_map(|t| t.effects.iter().filter_map(|e| if let Effect::Zone(zone) = e { Some((t.id.clone(), zone.clone())) } else { None }))
            .collect();
        for (trait_id, zone) in auras {
            let mut instance = ZoneInstance {
                id: next_id(state),
                spell_id: trait_id,
                source: id.clone(),
                level: 0,
                concentration: false,
                members: vec![],
                fill: vec![],
                added: vec![],
                removed: vec![],
                spared: vec![],
                started_round: state.round,
                rounds_left: None,
                by_source: false,
                cast: next_cast(state),
                source_turn: 1,
                trait_aura: true,
                lapsed: !active(state, id),
                armed: false,
                zone,
            };
            (instance.members, instance.fill) = read_aura(state, &instance);
            let roster: Vec<&str> = instance.members.iter().chain(&instance.fill).map(String::as_str).collect();
            let roster = if roster.is_empty() { "none".to_string() } else { roster.join(", ") };
            events.push(event("zone", format!("ZONE {} begins: an aura around {id}; members {roster}", zone_name(&instance)), id, id));
            state.zones.push(instance);
        }
    }
    Ok(())
}

/// The trait auras of `bearer` end with it when it is taken out of the fight.
pub(super) fn end_auras(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) {
    while let Some(n) = state.zones.iter().position(|z| z.trait_aura && z.source == bearer) {
        end_zone(state, n, "its bearer left the fight", events);
    }
}

/// Why a trait aura leaves `creature` alone at a moment, when it does.
fn aura_skips(state: &EncounterState, zone: &ZoneInstance, creature: &str) -> Option<String> {
    let bearer = state.combatants.iter().find(|c| c.id == zone.source)?;
    let member = state.combatants.iter().find(|c| c.id == creature)?;
    if zone.zone.while_able && !can_act(bearer) {
        return Some(format!("{} cannot act, so it does nothing to {creature}", bearer.id));
    }
    let seen = || match state.settings.rules_vintage >= RulesVintage::UnawareTargets {
        true => target_blind_reason(state, member, &bearer.id, TargetSight::User).is_none(),
        false => sees(state, member, bearer),
    };
    if zone.zone.needs_sight && !seen() {
        return Some(format!("{creature} cannot see {}, so it does nothing to it", bearer.id));
    }
    let immune = state.aura_immunities.iter().any(|i| i.creature == creature && i.bearer == zone.source && i.trait_id == zone.spell_id);
    immune.then(|| format!("{creature} is immune to it after a successful save"))
}

/// Whether a moment of `zone` would act on `creature` as the state stands, the once-per-turn record aside: the batch
/// planner's reading of the gates `fire_picked` applies.
pub(crate) fn acts_on(state: &EncounterState, zone: &ZoneInstance, creature: &str) -> bool {
    is_member(zone, creature)
        && active(state, creature)
        && pick_list(state, zone).is_none_or(|p| p.iter().any(|id| id == creature))
        && !(zone.trait_aura && aura_skips(state, zone, creature).is_some())
        && zone.zone.hold.is_none_or(|n| holders(state, &zone.id).len() < n as usize)
}

/// The opponents a zone's `pick` leaves affected: the first `pick` opponents of the caster on the roster in initiative
/// order, or `None` when the zone has no pick (ADR 0025).
fn pick_list(state: &EncounterState, zone: &ZoneInstance) -> Option<Vec<String>> {
    let n = zone.zone.pick?;
    let caster = side_of(state, &zone.source);
    let mut opponents: Vec<&String> = zone.members.iter().chain(zone.fill.iter()).filter(|id| active(state, id) && side_of(state, id) != caster).collect();
    opponents.sort_by_key(|id| state.initiative_rank(id));
    opponents.truncate(n as usize);
    Some(opponents.into_iter().cloned().collect())
}

/// The pick of the zone `zone_id` as it stands now, taken once before a pass over its roster so a creature downed
/// part-way through cannot let the next opponent slide into the pick.
fn pick_of(state: &EncounterState, zone_id: &str) -> Option<Vec<String>> {
    state.zones.iter().find(|z| z.id == zone_id).and_then(|z| pick_list(state, z))
}

/// Act on `creature` for one moment of the zone `zone_id`, unless the zone's spell already acted on it this turn.
fn fire(state: &mut EncounterState, stream: &mut Stream, zone_id: &str, creature: &str, moment: ZoneMoment, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let pick = state.zones.iter().find(|z| z.id == zone_id).and_then(|z| pick_list(state, z));
    fire_picked(state, stream, zone_id, creature, moment, pick.as_deref(), events)
}

/// `fire` with the pick already taken: `None` means the zone has no pick.
fn fire_picked(state: &mut EncounterState, stream: &mut Stream, zone_id: &str, creature: &str, moment: ZoneMoment, pick: Option<&[String]>, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let Some(zone) = state.zones.iter().find(|z| z.id == zone_id).cloned() else { return Ok(()) };
    if !zone.zone.on.contains(&moment) || !active(state, creature) || pick.is_some_and(|p| !p.iter().any(|id| id == creature)) {
        return Ok(());
    }
    if zone.trait_aura {
        if let Some(why) = aura_skips(state, &zone, creature) {
            events.push(event("zone_skip", format!("ZONE {}: {why}", zone_name(&zone)), &zone.source, creature));
            return Ok(());
        }
    }
    if let Some(n) = zone.zone.hold {
        let gripped = holders(state, &zone.id);
        if gripped.len() >= n as usize {
            events.push(event(
                "zone_hold",
                format!("ZONE {}: {} for {creature} does nothing; the zone holds {} creature{}: {}", zone_name(&zone), moment.word(), gripped.len(), if gripped.len() == 1 { "" } else { "s" }, gripped.join(", ")),
                &zone.source,
                creature,
            ));
            return Ok(());
        }
    }
    let key = ZoneFired { creature: creature.to_string(), spell_id: zone.spell_id.clone(), bearer: zone.trait_aura.then(|| zone.source.clone()) };
    if state.zone_fired.contains(&key) {
        events.push(event("zone_skip", format!("ZONE {}: {creature} was already affected by {} this turn, so {} does nothing", zone_name(&zone), zone.spell_id, moment.word()), &zone.source, creature));
        return Ok(());
    }
    state.zone_fired.push(key);
    let announce = event("zone", format!("ZONE {}: {} for {creature}", zone_name(&zone), moment.word()), &zone.source, creature);
    events.push(if zone.trait_aura { announce } else { EngineEvent { source_spell: Some(zone.spell_id.clone()), cast_id: Some(zone.cast), ..announce } });
    let held: Vec<(usize, usize)> = state.combatants.iter().enumerate().find(|(_, c)| c.id == creature).map(|(i, c)| vec![(i, c.conditions.len())]).unwrap_or_default();
    let mark = events.len();
    let outer = state.resolving.take();
    let resolved = match &*zone.zone.effect {
        Effect::SavingThrow(save) if zone.trait_aura && save.immunity_after_success => {
            resolve_aura_save(state, stream, &zone.source, &zone.spell_id, creature, save, events).map(|saved| {
                if saved == Some(true) {
                    state.aura_immunities.push(SaveImmunity { creature: creature.to_string(), bearer: zone.source.clone(), trait_id: zone.spell_id.clone() });
                }
            })
        }
        effect => {
            let magic = zone_magic(state, &zone);
            resolve_spell_effect(state, stream, &zone.source, (!zone.trait_aura).then_some(zone.spell_id.as_str()), magic, effect.clone(), &[creature.to_string()], events)
        }
    };
    state.resolving = outer;
    resolved?;
    if !zone.trait_aura {
        credit_firing(&zone, &mut events[mark..]);
    }
    for &(i, before) in &held {
        if zone.zone.hold.is_some() {
            for condition in &mut state.combatants[i].conditions[before..] {
                condition.zone = Some(zone.id.clone());
            }
        }
        keep_one_copy(state, i, before, &mut events[mark..]);
    }
    Ok(())
}

/// Mark the events a firing resolves from the zone's source with the zone's spell and cast, so a tally credits
/// the zone's spell for them. A cast, repeat or zone event (zone, zone_hold, zone_skip) starts a spell of its own, and a second save is another's: the mark
/// stops there.
fn credit_firing(zone: &ZoneInstance, events: &mut [EngineEvent]) {
    let mut saved = false;
    for e in events {
        let second_save = e.kind == "save" && std::mem::replace(&mut saved, true);
        if second_save || e.actor_id.as_deref() != Some(zone.source.as_str()) || matches!(e.kind.as_str(), "cast" | "repeat") || e.kind.starts_with("zone") {
            return;
        }
        e.source_spell = Some(zone.spell_id.clone());
        e.cast_id = Some(zone.cast);
    }
}

/// The living creatures that carry a condition the held zone `zone_id` applied, wherever they are: on its roster or off it.
/// A condition that ended, a creature that died or vanished, and a zone that ended all stop the count (ADR 0025, held zones).
fn holders(state: &EncounterState, zone_id: &str) -> Vec<String> {
    state
        .combatants
        .iter()
        .filter(|c| !c.end_state.is_gone() && c.conditions.iter().any(|k| k.zone.as_deref() == Some(zone_id)))
        .map(|c| c.id.clone())
        .collect()
}

/// A repeat save rolled for `creature` against conditions the zones `zone_ids` applied. For a held zone it counts as the
/// spell affecting the creature this turn, so the zone's own moment does not save it again (ADR 0025, held zones).
pub(super) fn note_repeat_save(state: &mut EncounterState, creature: &str, zone_ids: &[String]) {
    for id in zone_ids {
        let Some(zone) = state.zones.iter().find(|z| &z.id == id) else { continue };
        if zone.zone.hold.is_none() {
            continue;
        }
        let key = ZoneFired { creature: creature.to_string(), spell_id: zone.spell_id.clone(), bearer: None };
        if !state.zone_fired.contains(&key) {
            state.zone_fired.push(key);
        }
    }
}

/// A condition a zone lands on a member that already holds the same one from the same source stays as it was and is not
/// added a second time; the log says so.
fn keep_one_copy(state: &mut EncounterState, index: usize, before: usize, events: &mut [EngineEvent]) {
    let combatant = &mut state.combatants[index];
    let mut dropped = Vec::new();
    for n in before..combatant.conditions.len() {
        let added = &combatant.conditions[n];
        if combatant.conditions[..n.min(before)].iter().any(|c| c.condition == added.condition && c.source == added.source) {
            dropped.push(n);
        }
    }
    for n in dropped.into_iter().rev() {
        let gone = combatant.conditions.remove(n);
        let word = format!("{:?}", gone.condition).to_lowercase();
        if let Some(e) = events.iter_mut().find(|e| e.kind == "condition" && e.message.ends_with(&format!("is {word}"))) {
            e.kind = "condition_kept".into();
            e.message = format!("{} is already {word}", combatant.id);
        }
    }
}

fn end_zone(state: &mut EncounterState, index: usize, why: &str, events: &mut Vec<EngineEvent>) {
    let zone = state.zones.remove(index);
    for combatant in &mut state.combatants {
        for condition in combatant.conditions.iter_mut().filter(|k| k.zone.as_deref() == Some(zone.id.as_str())) {
            condition.zone = None;
        }
    }
    events.push(event("zone_end", format!("ZONE {} ends: {why}", zone_name(&zone)), &zone.source, &zone.source));
}

/// Drop what no longer stands: a zone whose aura bearer has died or left the fight, a dead or downed creature on a roster.
pub(super) fn prune(state: &mut EncounterState, events: &mut Vec<EngineEvent>) {
    if state.zones.is_empty() {
        return;
    }
    let mut n = 0;
    while n < state.zones.len() {
        let z = &state.zones[n];
        let lost = if z.zone.origin != ZoneOrigin::Self_ {
            None
        } else {
            match index_of(state, &z.source).map(|i| &state.combatants[i]) {
                Ok(bearer) if summoned::departed(bearer, state.settings.rules_vintage) => Some("its bearer left the fight"),
                Ok(bearer) if bearer.end_state != EndState::Dead => None,
                _ => Some("its bearer died"),
            }
        };
        if let Some(why) = lost {
            end_zone(state, n, why, events);
            continue;
        }
        if state.zones[n].trait_aura {
            refresh_lapse(state, n);
        }
        n += 1;
    }
    let live: Vec<bool> = state.combatants.iter().map(|c| c.end_state == EndState::Active).collect();
    let ids: Vec<String> = state.combatants.iter().map(|c| c.id.clone()).collect();
    let keep = |id: &String| ids.iter().position(|x| x == id).is_some_and(|i| live[i]);
    for z in &mut state.zones {
        z.members.retain(keep);
        z.fill.retain(keep);
    }
}

/// A trait aura holds nobody while its bearer is down, and reads its roster again once the bearer is up.
fn refresh_lapse(state: &mut EncounterState, n: usize) {
    let up = active(state, &state.zones[n].source);
    if up && state.zones[n].lapsed {
        let (members, fill) = read_aura(state, &state.zones[n]);
        let zone = &mut state.zones[n];
        (zone.members, zone.fill, zone.lapsed) = (members, fill, false);
    } else if !up {
        let zone = &mut state.zones[n];
        zone.members.clear();
        zone.fill.clear();
        zone.added.clear();
        zone.lapsed = true;
    }
}

/// Recompute every aura after a move, forced move, teleport or engagement change, and take movers out of placed rosters.
/// `touched` creatures lose any `zone enter` or `zone leave` hold; a newly engaged creature fires `enter` (ADR 0025).
pub(super) fn after_change(state: &mut EncounterState, stream: &mut Stream, movers: &[&str], touched: &[&str], events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if state.zones.is_empty() {
        return Ok(());
    }
    prune(state, events);
    let mut entering: Vec<(String, String)> = Vec::new();
    for n in 0..state.zones.len() {
        let zone = state.zones[n].clone();
        match zone.zone.origin {
            ZoneOrigin::TargetPoint => {
                let gone: Vec<String> = zone.members.iter().filter(|m| movers.contains(&m.as_str())).cloned().collect();
                for id in gone {
                    events.push(event("zone_leave", format!("ZONE {}: {id} leaves the zone", zone_name(&zone)), &zone.source, &id));
                }
                state.zones[n].members.retain(|m| !movers.contains(&m.as_str()));
            }
            ZoneOrigin::Self_ => {
                let mut zone = zone;
                if touched.contains(&zone.source.as_str()) {
                    zone.added.clear();
                    zone.removed.clear();
                } else {
                    zone.added.retain(|id| !touched.contains(&id.as_str()));
                    zone.removed.retain(|id| !touched.contains(&id.as_str()));
                }
                let (mut engaged, mut fill) = read_aura(state, &zone);
                for id in &zone.added {
                    if active(state, id) && !engaged.contains(id) {
                        engaged.push(id.clone());
                    }
                }
                engaged.retain(|id| !zone.removed.contains(id));
                fill.retain(|id| !zone.removed.contains(id) && !engaged.contains(id));
                for id in &engaged {
                    if !zone.members.contains(id) {
                        entering.push((zone.id.clone(), id.clone()));
                    }
                }
                let slot = &mut state.zones[n];
                slot.added = zone.added;
                slot.removed = zone.removed;
                slot.members = engaged;
                slot.fill = fill;
            }
        }
    }
    for (zone_id, creature) in entering {
        fire(state, stream, &zone_id, &creature, ZoneMoment::Enter, events)?;
    }
    Ok(())
}

/// [`after_change`] on the encounter stream, for a caller that holds none.
pub(super) fn after_change_own(state: &mut EncounterState, movers: &[&str], touched: &[&str], events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if state.zones.is_empty() {
        return Ok(());
    }
    on_stream(state, |state, stream| after_change(state, stream, movers, touched, events))
}

/// Fire `moment` for `creature` on every zone it is a member of, in the order the zones went up.
pub(super) fn fire_turn(state: &mut EncounterState, creature: &str, moment: ZoneMoment, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if state.zones.is_empty() {
        return Ok(());
    }
    prune(state, events);
    let ids: Vec<String> = state.zones.iter().filter(|z| is_member(z, creature) && z.zone.on.contains(&moment)).map(|z| z.id.clone()).collect();
    if ids.is_empty() {
        return Ok(());
    }
    on_stream(state, |state, stream| {
        for id in ids {
            fire(state, stream, &id, creature, moment, events)?;
        }
        Ok(())
    })
}

/// The caster's own turn: count it for every zone it holds, then fire `moment` on each zone's whole roster in
/// initiative order, for the zones that name this turn (ADR 0025). A downed caster has no turn.
pub(super) fn fire_source_turn(state: &mut EncounterState, source: &str, moment: ZoneMoment, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if state.zones.is_empty() || !active(state, source) {
        return Ok(());
    }
    prune(state, events);
    if moment == ZoneMoment::SourceStartTurn {
        for z in state.zones.iter_mut().filter(|z| z.source == source) {
            z.source_turn += 1;
        }
    }
    let ids: Vec<String> = state
        .zones
        .iter()
        .filter(|z| z.source == source && z.zone.on.contains(&moment) && (z.zone.turns.is_empty() || z.zone.turns.contains(&z.source_turn)))
        .map(|z| z.id.clone())
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    on_stream(state, |state, stream| {
        for id in ids {
            let Some(zone) = state.zones.iter().find(|z| z.id == id) else { continue };
            let mut roster: Vec<String> = zone.members.iter().chain(zone.fill.iter()).cloned().collect();
            roster.sort_by_key(|c| state.initiative_rank(c));
            let pick = pick_of(state, &id);
            for creature in roster {
                fire_picked(state, stream, &id, &creature, moment, pick.as_deref(), events)?;
            }
        }
        Ok(())
    })
}

/// The active turn changed: nobody has been affected on the new turn yet.
pub(super) fn new_turn(state: &mut EncounterState) {
    state.zone_fired.clear();
}

/// The source's turn came round: a zone counted in its turns loses a round.
pub(super) fn tick_source(state: &mut EncounterState, source: &str, events: &mut Vec<EngineEvent>) {
    tick(state, events, |z| z.by_source && z.source == source);
}

/// The round clock advanced: a zone counted in rounds loses one.
pub(super) fn tick_round(state: &mut EncounterState, events: &mut Vec<EngineEvent>) {
    tick(state, events, |z| !z.by_source);
}

fn tick(state: &mut EncounterState, events: &mut Vec<EngineEvent>, counts: impl Fn(&ZoneInstance) -> bool) {
    let mut n = 0;
    while n < state.zones.len() {
        let zone = &mut state.zones[n];
        if counts(zone) {
            if let Some(left) = zone.rounds_left.as_mut() {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    end_zone(state, n, "its duration ran out", events);
                    continue;
                }
            }
        }
        n += 1;
    }
}

/// The source's concentration ended: its concentration zones end with the spell.
pub(super) fn end_concentration(state: &mut EncounterState, source: &str, events: &mut Vec<EngineEvent>) {
    let mut n = 0;
    while n < state.zones.len() {
        if state.zones[n].concentration && state.zones[n].source == source {
            end_zone(state, n, "its concentration ended", events);
        } else {
            n += 1;
        }
    }
}

/// Whether a concentration zone of `source` is up.
pub(super) fn held_by(state: &EncounterState, source: &str) -> bool {
    state.zones.iter().any(|z| z.concentration && z.source == source)
}

/// Whether `c` can move itself on its turn: a walk speed above 0 and able to act.
pub(crate) fn can_move(state: &EncounterState, c: &Combatant) -> bool {
    walk_speed(state, c) > 0 && can_act(c)
}

/// The start of `creature`'s own turn in batch: a creature that can move walks out of every wall it is in (ADR 0025, wall zones).
pub(crate) fn step_out_of_walls(state: &mut EncounterState, creature: &str) -> Vec<EngineEvent> {
    let mut events = Vec::new();
    if !index_of(state, creature).is_ok_and(|i| can_move(state, &state.combatants[i])) {
        return events;
    }
    for zone in state.zones.iter_mut().filter(|z| z.zone.wall && is_member(z, creature)) {
        zone.members.retain(|m| m != creature);
        events.push(event("zone_leave", format!("ZONE {}: {creature} leaves the zone", zone_name(zone)), &zone.source, creature));
    }
    events
}

/// Which action a granted move of `zone` spends, `None` for a zone that takes no action to move.
pub(crate) fn move_cost(zone: &ZoneEffect) -> Option<RepeatCost> {
    match zone.move_? {
        ZoneMove::Action => Some(RepeatCost::Action),
        ZoneMove::BonusAction => Some(RepeatCost::BonusAction),
        ZoneMove::WithCaster => None,
    }
}

/// The roster one zone takes on a move, and the creature it rams when the mover names it.
pub(crate) struct ZoneRoster {
    pub zone_id: String,
    pub members: Vec<String>,
    pub ram: Option<String>,
}

/// The ids of `source`'s movable zones due a re-pick at the start of its turn: a placed zone with `move: with_caster`, from
/// the caster's second turn of the spell on, while the caster can move (walk speed above 0 and able to act).
pub(crate) fn movable(state: &EncounterState, source: &str) -> Vec<String> {
    let Ok(i) = index_of(state, source) else { return vec![] };
    let caster = &state.combatants[i];
    if !can_move(state, caster) {
        return vec![];
    }
    state.zones.iter().filter(|z| z.source == source && z.zone.move_ == Some(ZoneMove::WithCaster) && z.source_turn >= 2).map(|z| z.id.clone()).collect()
}

/// The creature a move onto `picked` rams when nobody names it: the first opponent the move adds, in the pick's order,
/// else the first opponent it keeps. Never an ally (ADR 0025).
pub(crate) fn rammed_by(state: &EncounterState, zone: &ZoneInstance, picked: &[String]) -> Option<String> {
    let caster = side_of(state, &zone.source);
    let opponent = |id: &&String| side_of(state, id) != caster;
    let added = picked.iter().filter(|p| !zone.members.contains(p)).find(opponent);
    added.or_else(|| picked.iter().find(opponent)).cloned()
}

/// Put `picked`, the cast's area pick run again, in place of a movable zone's roster. A creature the pick drops leaves
/// under the usual leave rule and keeps any condition that lasts until the spell ends; a creature it adds joins and fires
/// `enter`, subject to the once-per-turn record; a creature it keeps fires nothing (ADR 0025, movable zones).
/// A zone with `moved_into` also fires it on one creature: `ram`, or without one the first opponent the pick adds, else
/// the first opponent it keeps. Never an ally unless named.
pub(crate) fn repick(state: &mut EncounterState, zone_id: &str, picked: &[String], ram: Option<&str>) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    prune(state, &mut events);
    let Some(n) = state.zones.iter().position(|z| z.id == zone_id) else { return Err(EngineError::NotFound(format!("no zone {zone_id}"))) };
    if state.zones[n].zone.move_.is_none() {
        return Err(EngineError::Invalid(format!("{} does not move", zone_name(&state.zones[n]))));
    }
    let caster_side = side_of(state, &state.zones[n].source).map(str::to_string);
    let mut wanted: Vec<String> = Vec::new();
    for id in picked {
        let spared = spares_side(&state.zones[n].zone, caster_side.as_deref(), side_of(state, id));
        if active(state, id) && !spared && !wanted.contains(id) {
            wanted.push(id.clone());
        }
    }
    let name = zone_name(&state.zones[n]);
    let source = state.zones[n].source.clone();
    let dropped: Vec<String> = state.zones[n].members.iter().filter(|m| !wanted.contains(m)).cloned().collect();
    let joined: Vec<String> = wanted.iter().filter(|w| !state.zones[n].members.contains(w)).cloned().collect();
    let rammed: Option<String> = match ram {
        Some(named) => wanted.iter().find(|w| w.as_str() == named).cloned(),
        None => rammed_by(state, &state.zones[n], &wanted),
    }
    .filter(|_| state.zones[n].zone.on.contains(&ZoneMoment::MovedInto));
    if dropped.is_empty() && joined.is_empty() && rammed.is_none() {
        return Ok(events);
    }
    state.zones[n].members.retain(|m| wanted.contains(m));
    for id in &dropped {
        events.push(event("zone_leave", format!("ZONE {name}: {id} leaves the zone"), &source, id));
    }
    state.zones[n].members.extend(joined.iter().cloned());
    let roster = if state.zones[n].members.is_empty() { "none".to_string() } else { state.zones[n].members.join(", ") };
    events.push(event("zone_move", format!("ZONE {name} follows {source}; members {roster}"), &source, &source));
    on_stream(state, |state, stream| {
        for id in &joined {
            events.push(event("zone_enter", format!("ZONE {name}: {id} enters the zone"), id, id));
            fire(state, stream, zone_id, id, ZoneMoment::Enter, &mut events)?;
        }
        if let Some(id) = &rammed {
            fire(state, stream, zone_id, id, ZoneMoment::MovedInto, &mut events)?;
        }
        Ok(())
    })?;
    Ok(events)
}

/// The zone `zone` names, an id or a spell id, with every zone of its cast.
fn cast_group(state: &EncounterState, zone: &str) -> Result<(usize, Vec<usize>), EngineError> {
    let matches: Vec<usize> = state.zones.iter().enumerate().filter(|(_, z)| z.id == zone || z.spell_id == zone).map(|(i, _)| i).collect();
    let Some(&named) = matches.first() else { return Err(EngineError::NotFound(format!("no zone {zone}"))) };
    let cast = state.zones[named].cast;
    if matches.iter().any(|&n| state.zones[n].cast != cast) {
        return Err(EngineError::Invalid(format!("{zone} names more than one zone; use a zone id")));
    }
    Ok((named, state.zones.iter().enumerate().filter(|(_, z)| z.cast == cast).map(|(n, _)| n).collect()))
}

/// Spend the caster's granted action on moving every movable zone of one cast, refused until a later turn than the
/// cast (ADR 0025). Each zone takes `rosters` its own, with the creature it rams; see [`repick`].
pub(crate) fn move_granted(state: &mut EncounterState, rosters: &[ZoneRoster]) -> Result<Vec<EngineEvent>, EngineError> {
    let Some(first) = rosters.first() else { return Err(EngineError::NotFound("no zone to move".into())) };
    let zone = state.zones.iter().find(|z| z.id == first.zone_id).ok_or_else(|| EngineError::NotFound(format!("no zone {}", first.zone_id)))?;
    let cost = move_cost(&zone.zone).ok_or_else(|| EngineError::Invalid(format!("{} cannot be moved with an action", zone_name(zone))))?;
    let (source, spell_id, armed) = (zone.source.clone(), zone.spell_id.clone(), zone.armed);
    action::spend_granted(state, &source, cost, armed)?;
    let mut events = vec![EngineEvent {
        source_spell: Some(spell_id.clone()),
        ..event("zone_command", format!("{source} moves {spell_id}"), &source, &source)
    }];
    for roster in rosters {
        // An earlier zone's moments can break the caster's concentration, ending the rest.
        if !state.zones.iter().any(|z| z.id == roster.zone_id) {
            continue;
        }
        events.extend(repick(state, &roster.zone_id, &roster.members, roster.ram.as_deref())?);
    }
    Ok(events)
}

/// The live `zone move` command: the creatures named become the roster of every zone of the cast, and the first
/// is the one a `moved_into` zone rams (ADR 0025).
pub(super) fn command_move(state: &mut EncounterState, zone: &str, creatures: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    prune(state, &mut events);
    let (named, mut group) = cast_group(state, zone)?;
    group.retain(|&n| move_cost(&state.zones[n].zone).is_some());
    if group.is_empty() {
        return Err(EngineError::Invalid(format!("{} cannot be moved with an action", zone_name(&state.zones[named]))));
    }
    for creature in creatures {
        let i = index_of(state, creature)?;
        let side = Some(state.combatants[i].side_id.as_str());
        if state.combatants[i].end_state != EndState::Active {
            return Err(EngineError::Illegal(format!("{creature} cannot be affected: it is down")));
        }
        if group.iter().all(|&n| spares_side(&state.zones[n].zone, side_of(state, &state.zones[n].source), side)) {
            return Err(EngineError::Illegal(format!("{} spares {creature}'s side", zone_name(&state.zones[group[0]]))));
        }
    }
    let rosters: Vec<ZoneRoster> = group
        .iter()
        .map(|&n| ZoneRoster { zone_id: state.zones[n].id.clone(), members: creatures.to_vec(), ram: creatures.first().cloned() })
        .collect();
    events.extend(move_granted(state, &rosters)?);
    Ok(events)
}

/// The live `zone` command: the DM puts `creature` into a zone or takes it out (ADR 0025).
/// `enter` fires the trigger. On an aura the change holds until the creature or the bearer next changes band or engagement.
pub(super) fn command(state: &mut EncounterState, zone: &str, creature: &str, enter: bool) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    prune(state, &mut events);
    let (named, group) = cast_group(state, zone)?;
    let i = index_of(state, creature)?;
    if enter && state.zones[named].lapsed {
        return Err(EngineError::Illegal(format!("{} holds nobody while {} is down", zone_name(&state.zones[named]), state.zones[named].source)));
    }
    let spares = |state: &EncounterState, n: usize| spares_side(&state.zones[n].zone, side_of(state, &state.zones[n].source), Some(state.combatants[i].side_id.as_str()));
    if enter {
        if group.iter().all(|&n| spares(state, n)) {
            return Err(EngineError::Illegal(format!("{} spares {creature}'s side", zone_name(&state.zones[group[0]]))));
        }
        if state.combatants[i].end_state != EndState::Active {
            return Err(EngineError::Illegal(format!("{creature} cannot be affected: it is down")));
        }
    } else if !group.iter().any(|&n| is_member(&state.zones[n], creature)) {
        return Err(EngineError::Illegal(format!("{creature} is not in {}", zone_name(&state.zones[group[0]]))));
    }
    let group_ids: Vec<String> = group.iter().map(|&n| state.zones[n].id.clone()).collect();
    for zone_id in group_ids {
        let Some(n) = state.zones.iter().position(|z| z.id == zone_id) else { continue };
        let name = zone_name(&state.zones[n]);
        let aura = state.zones[n].zone.origin == ZoneOrigin::Self_;
        if enter {
            if spares(state, n) {
                continue;
            }
            let z = &mut state.zones[n];
            if !is_member(z, creature) {
                z.members.push(creature.to_string());
            }
            if aura {
                z.removed.retain(|id| id != creature);
                if !z.added.iter().any(|id| id == creature) {
                    z.added.push(creature.to_string());
                }
                z.fill.retain(|id| id != creature);
                if !z.members.iter().any(|id| id == creature) {
                    z.members.push(creature.to_string());
                }
            }
            events.push(event("zone_enter", format!("ZONE {name}: {creature} enters the zone"), creature, creature));
            on_stream(state, |state, stream| fire(state, stream, &zone_id, creature, ZoneMoment::Enter, &mut events))?;
        } else {
            let z = &mut state.zones[n];
            if !is_member(z, creature) {
                continue;
            }
            z.members.retain(|id| id != creature);
            z.fill.retain(|id| id != creature);
            if aura {
                z.added.retain(|id| id != creature);
                if !z.removed.iter().any(|id| id == creature) {
                    z.removed.push(creature.to_string());
                }
            }
            events.push(event("zone_leave", format!("ZONE {name}: {creature} leaves the zone"), creature, creature));
        }
    }
    Ok(events)
}

/// A cast before the fight's first turn leaves the granted move usable at once.
pub(super) fn on_pre_cast(state: &mut EncounterState, i: usize) {
    arm(state, &state.combatants[i].id.clone());
}

fn arm(state: &mut EncounterState, source: &str) {
    for zone in state.zones.iter_mut().filter(|z| z.source == source && move_cost(&z.zone).is_some()) {
        zone.armed = true;
    }
}

pub(super) fn on_turn_end(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::EndOpen {
        arm(state, ctx.subject);
    }
    if point == TurnPoint::EndFire {
        fire_turn(state, ctx.subject, ZoneMoment::EndTurn, events)?;
        fire_source_turn(state, ctx.subject, ZoneMoment::SourceEndTurn, events)?;
    }
    Ok(())
}

pub(super) fn on_turn_start(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    match point {
        TurnPoint::StartPrepare => new_turn(state),
        TurnPoint::StartNewRound => tick_round(state, events),
        TurnPoint::StartSlot => tick_source(state, ctx.subject, events),
        TurnPoint::StartFire => {
            fire_turn(state, ctx.subject, ZoneMoment::StartTurn, events)?;
            fire_source_turn(state, ctx.subject, ZoneMoment::SourceStartTurn, events)?;
        }
        _ => {}
    }
    Ok(())
}

/// A zone effect goes up as a zone and is consumed; every other effect passes on.
pub(super) fn on_cast_effect(state: &mut EncounterState, stream: &mut Stream, ctx: &CastCtx, effect: Effect, events: &mut Vec<EngineEvent>) -> Result<Option<Effect>, EngineError> {
    let Effect::Zone(zone) = effect else { return Ok(Some(effect)) };
    register(state, stream, ctx.actor_id, ctx.spell, ctx.level, ctx.cast, zone, ctx.target_ids, events)?;
    Ok(None)
}
