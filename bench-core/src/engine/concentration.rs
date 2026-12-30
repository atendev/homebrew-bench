//! Concentration: breaking it, and ending what a concentrating source holds.

use super::*;

/// True if the combatant is currently concentrating on a spell.
pub(super) fn is_concentrating(c: &Combatant) -> bool {
    c.concentration.is_some()
}

/// Break concentration and log it.
pub(super) fn break_concentration(
    state: &mut EncounterState,
    stream: &mut Stream,
    target_id: &str,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    hooks::on_concentration_broken(state, i);
    if let Some(spell) = state.combatants[i].concentration.take() {
        events.push(event("concentration", format!("{target_id} loses concentration"), target_id, target_id));
        end_held(state, stream, target_id, events)?;
        vanish_summons(state, stream, target_id, Some(&spell), events)?;
    }
    Ok(())
}

pub(super) fn end_held(state: &mut EncounterState, stream: &mut Stream, source_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let held = |d: &Duration, source: &Option<String>| d.held_by_concentration() && source.as_deref() == Some(source_id);
    for c in &mut state.combatants {
        c.conditions.retain(|x| !held(&x.duration, &x.source));
    }
    state.pending_delayed.retain(|p| !(p.concentration && p.source == source_id));
    zone::end_concentration(state, source_id, events);
    let ended = take_modifiers(state, |m| held(&m.remaining, &m.source));
    fire_on_end(state, stream, ended, events)
}

pub(super) fn holds_by_concentration(state: &EncounterState, source_id: &str) -> bool {
    let held = |d: &Duration, source: &Option<String>| d.held_by_concentration() && source.as_deref() == Some(source_id);
    state.combatants.iter().any(|c| c.conditions.iter().any(|x| held(&x.duration, &x.source)))
        || state.active_modifiers.iter().any(|m| held(&m.remaining, &m.source))
        || state.pending_delayed.iter().any(|p| p.concentration && p.source == source_id)
        || zone::held_by(state, source_id)
}

/// [`holds_by_concentration`], or a summon of the spell `source_id` concentrates on.
pub(super) fn holds_anything_by_concentration(state: &EncounterState, source_id: &str) -> bool {
    let spell = state.combatants.iter().find(|c| c.id == source_id).and_then(|c| c.concentration.as_deref());
    holds_by_concentration(state, source_id)
        || state.combatants.iter().any(|c| {
            c.end_state != EndState::Vanished && c.summon.as_ref().is_some_and(|l| l.summoner == source_id && Some(l.spell_id.as_str()) == spell)
        })
}

/// End everything each listed combatant holds before it leaves the encounter:
/// its concentration, logged as `<id> loses concentration`, and any
/// concentration-duration condition or modifier it is still the source of,
/// logged as `<id> leaves; the effects it held by concentration end` when its
/// concentration was already cleared.
/// A DM engagement change: recompute every aura around `creatures`, firing `enter` on a new member, and drop
/// any `zone enter` or `zone leave` hold on them (ADR 0025).
pub fn zone_engagement_changed(state: &mut EncounterState, creatures: &[&str]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    zone::after_change_own(state, creatures, creatures, &mut events)?;
    Ok(events)
}

pub fn end_concentration_on_leaving(state: &mut EncounterState, ids: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    on_stream_ok(state, |state, stream| {
        for id in ids {
            let i = index_of(state, id)?;
            if state.combatants[i].concentration.is_some() {
                break_concentration(state, stream, id, &mut events)?;
            } else if holds_by_concentration(state, id) {
                events.push(event("concentration", format!("{id} leaves; the effects it held by concentration end"), id, id));
                end_held(state, stream, id, &mut events)?;
            }
            vanish_summons(state, stream, id, None, &mut events)?;
            zone::end_auras(state, id, &mut events);
        }
        Ok(())
    })?;
    Ok(events)
}

/// True if the combatant holds a condition that incapacitates it.
pub(super) fn is_incapacitated_by_condition(c: &Combatant) -> bool {
    c.conditions.iter().any(|x| incapacitates(x.condition))
}

/// True if the combatant can't hold concentration: it is down or dead, or an
/// incapacitating condition is on it.
pub(crate) fn cannot_concentrate(c: &Combatant) -> bool {
    c.end_state != EndState::Active || is_incapacitated_by_condition(c)
}

/// Break the concentration of each listed combatant that still concentrates.
/// `bench override` calls this after it leaves a concentrating creature unable
/// to concentrate, which skips the engine's own paths.
pub fn end_concentration(state: &mut EncounterState, ids: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    on_stream_ok(state, |state, stream| {
        for id in ids {
            break_concentration(state, stream, id, &mut events)?;
        }
        Ok(())
    })?;
    Ok(events)
}

/// Damage that leaves a concentrating combatant standing asks it for a Constitution save.
pub(super) fn on_damage(state: &mut EncounterState, stream: &mut Stream, ctx: &DamageCtx, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    if ctx.remaining > 0 && !ctx.drops && is_concentrating(&state.combatants[ctx.i]) {
        concentration_check(state, stream, ctx.i, ctx.target_id, ctx.remaining, ctx.source_id, events)?;
    }
    Ok(false)
}

/// The DC of a concentration save against `damage`: half of it, at least 10 and at most 30.
pub(crate) fn concentration_dc(damage: i32) -> i32 {
    (damage / 2).clamp(10, 30)
}

/// The Constitution save that keeps a concentrating combatant's spell, against half the damage taken.
fn concentration_check(
    state: &mut EncounterState,
    stream: &mut Stream,
    i: usize,
    target_id: &str,
    remaining: i32,
    source_id: Option<&str>,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let dc = if state.settings.rules_vintage >= RulesVintage::DamageEvents { concentration_dc(remaining) } else { (remaining / 2).max(10) };
    let modifier = lasting_save_modifier(state, &state.combatants[i], Ability::Con)?;
    let save = roll_save(state, stream, target_id, Ability::Con, modifier, false)?;
    let success = save.total >= dc;
    events.push(EngineEvent {
        kind: "concentration_save".into(),
        message: format!("{target_id} {} concentration save DC {dc}{}", if success { "passes" } else { "fails" }, save.notes),
        actor_id: source_id.map(|s| s.into()),
        target_id: Some(target_id.into()),
        roll: Some(save.roll),
        total: Some(save.total),
        damage: None,
        player_dice: save.marked,
        ..Default::default()
    });
    let failed = FailedSave { source_id: source_id.unwrap_or("damage"), target_id, ability: Ability::Con, dc, total: Some(save.total), later_targets: &[] };
    let success = success || resisted(state, failed, |_| SaveStakes::Concentration, events)?;
    if !success {
        break_concentration(state, stream, target_id, events)?;
    }
    Ok(())
}
