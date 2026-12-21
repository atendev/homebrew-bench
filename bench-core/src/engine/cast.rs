//! Casting: a cast from an action, a pre-cast, and committing the slot and concentration.

use super::*;

pub(super) fn cast_spell(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    cast: &crate::effect::Cast,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let spell_id = cast.spell_id.as_str();
    // In phase 1, spell effects are resolved from the spell effects file.
    // If the spell is not found, the cast is treated as unmodeled and logged only.
    let spell_effects = match state.spell_book() {
        Ok(effects) => effects,
        Err(_) => {
            events.push(event("unmodeled_cast", format!("{} casts {} (spell effects file unavailable)", actor_id, spell_id), actor_id, actor_id));
            return Ok(());
        }
    };
    let spell = match spell_effects.get(spell_id) {
        Some(s) => s.clone(),
        None => {
            events.push(event("unmodeled_cast", format!("{} casts {} (not in effects file)", actor_id, spell_id), actor_id, actor_id));
            return Ok(());
        }
    };
    let level = cast_level(&spell, cast)?;
    check_target_cap(actor_id, &spell, level, target_ids.len())?;
    let i = index_of(state, actor_id)?;
    let effects = cast_effects(&spell, level, Some(stat_block(state, &state.combatants[i])?))?.effects;
    if spell.level > 0 && state.settings.spell_cast_windows && !state.reactions.reacting && spell_cast_countered(state, stream, i, spell_id, level, target_ids, events)? {
        return Ok(());
    }
    commit_cast(state, stream, actor_id, &spell, level, effects, target_ids, events)
}

/// Casts `spell` before the fight's first turn: the slot and concentration are taken as for any
/// cast, but no action is spent and no spell-cast window opens.
pub(crate) fn pre_cast_spell(
    state: &mut EncounterState,
    caster_id: &str,
    spell: &crate::spell::SpellEffect,
    level: u8,
    effects: Vec<Effect>,
    target_ids: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = vec![EngineEvent { source_spell: Some(spell.id.clone()), ..event("cast", format!("{caster_id} casts {}", spell.id), caster_id, caster_id) }];
    on_stream_ok(state, |state, stream| commit_cast(state, stream, caster_id, spell, level, effects, target_ids, &mut events))?;
    let i = index_of(state, caster_id)?;
    if let Some(grant) = state.combatants[i].repeat.as_mut() {
        grant.armed = true;
    }
    Ok(events)
}

/// The turn start the first in the initiative order gets when a pre-cast is already up, so a
/// `rounds: N` effect of its own ends at its Nth turn start.
pub(crate) fn open_first_turn(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    let Some(first) = state.active_turn.clone() else { return Ok(events) };
    if state.settings.round_durations {
        let ended = tick_source_rounds(state, &first, &mut events);
        zone::tick_source(state, &first, &mut events);
        if ended.iter().any(|m| !m.on_end.is_empty()) {
            on_stream_ok(state, |state, stream| fire_on_end(state, stream, ended, &mut events))?;
        }
    }
    start_of_turn(state, &first);
    Ok(events)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn commit_cast(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    spell: &crate::spell::SpellEffect,
    level: u8,
    effects: Vec<Effect>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let spell_id = spell.id.as_str();
    let i = index_of(state, actor_id)?;
    spend_slot(&state.combatants[i], stat_block(state, &state.combatants[i])?, level)?;
    if level > 0
        && stat_block(state, &state.combatants[i])?
            .spell_slots
            .is_some()
    {
        *state.combatants[i]
            .resources
            .entry(format!("{actor_id}:slot:{level}"))
            .or_insert(0) += 1;
    }
    if spell.concentration {
        if state.combatants[i].concentration.is_some() {
            break_concentration(state, stream, actor_id, events)?;
        }
        state.combatants[i].concentration = Some(spell_id.into());
        events.push(event("concentration", format!("{} begins concentrating on {}", actor_id, spell_id), actor_id, actor_id));
        if spell.repeat {
            let armed = state.active_turn.as_deref() != Some(actor_id);
            state.combatants[i].repeat = Some(crate::encounter::RepeatGrant { spell_id: spell_id.into(), level, armed });
        }
    }
    for clause in &spell.agent_clauses {
        events.push(event("agent_clause", format!("{actor_id} {spell_id}, agent clause: {clause}"), actor_id, actor_id));
    }
    if let Some(clause) = spell
        .upcast_clause
        .as_deref()
        .filter(|_| level > spell.level)
    {
        events.push(event(
            "upcast_clause",
            format!("{actor_id} casts {spell_id} at level {level}; agent clause: {clause}"),
            actor_id,
            actor_id,
        ));
    }
    let delayed = if state.settings.delayed_effects {
        cast_delayed(&spell, level, Some(stat_block(state, &state.combatants[i])?))?
    } else {
        Vec::new()
    };
    let reaches = target_ids.iter().map(|id| (id.clone(), delayed::reach(state, id))).collect();
    let mut rolled = Vec::new();
    let cast = zone::next_cast(state);
    let was_spell = std::mem::replace(&mut state.by_spell, true);
    for element in effects {
        let mark = state.rolled.len();
        let spliced = match &state.choice {
            Some(id) => element.chosen(id),
            None => vec![element],
        };
        for effect in spliced {
            let resolved = match effect {
                Effect::Zone(zone) => zone::register(state, stream, actor_id, spell, level, cast, zone, target_ids, events),
                effect => resolve_effect(state, stream, actor_id, tag_summon(effect, spell_id), target_ids, events),
            };
            if resolved.is_err() {
                state.by_spell = was_spell;
            }
            resolved?;
        }
        rolled.push(state.rolled.split_off(mark));
    }
    state.by_spell = was_spell;
    delayed::queue(state, stream, actor_id, &spell, level, delayed, &rolled, target_ids, &reaches, events)
}

/// The movable zones `source` holds that are due a re-pick at the start of its turn (ADR 0025).
pub fn movable_zones(state: &EncounterState, source: &str) -> Vec<String> {
    zone::movable(state, source)
}

/// Replace a movable zone's roster with a fresh area pick, returning what the change did (ADR 0025).
pub fn repick_zone(state: &mut EncounterState, zone_id: &str, picked: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    zone::repick(state, zone_id, picked)
}

/// The id of the Bonus Action a repeating spell gives its caster, in a plan and in the engine's action list.
pub const REPEAT_ABILITY_ID: &str = "repeat";

/// The Bonus Action a repeating spell gives its caster, bound at the cast level (ADR 0030).
/// `None` when the caster holds no grant. Whether it is usable this turn is the grant's `armed` flag.
pub fn repeat_ability(state: &EncounterState, actor_id: &str) -> Option<crate::stat_block::AbilityEntry> {
    let actor = &state.combatants[index_of(state, actor_id).ok()?];
    let grant = actor.repeat.as_ref()?;
    let book = book_of(state).ok()?;
    let spell = book.get(&grant.spell_id)?;
    let cast = cast_effects(spell, grant.level, Some(stat_block(state, actor).ok()?)).ok()?;
    Some(crate::stat_block::AbilityEntry {
        id: REPEAT_ABILITY_ID.into(),
        name: format!("Repeat {}", spell.name),
        desc: Some(format!("Repeat {} at level {}.", spell.name, grant.level)),
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: cast.effects,
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    })
}

pub(super) fn note_roll(state: &mut EncounterState, actor_id: &str, target_id: &str, kind: DelayTrigger, met: bool) {
    if state.settings.delayed_effects {
        state.rolled.push(Rolled { actor: actor_id.into(), target: target_id.into(), kind, met });
    }
}

/// A PC with spell slots can cast a leveled spell only while a slot of that level is left.
pub(super) fn spend_slot(actor: &Combatant, block: &StatBlock, level: u8) -> Result<(), EngineError> {
    let Some(slots) = block.spell_slots.as_ref().filter(|_| level > 0) else {
        return Ok(());
    };
    let max = slots.get(usize::from(level) - 1).copied().unwrap_or(0) as i32;
    let used = actor.resources.get(&format!("{}:slot:{level}", actor.id)).copied().unwrap_or(0);
    if used >= max {
        return Err(EngineError::Illegal(format!("{} has no level {level} spell slot left", actor.id)));
    }
    Ok(())
}
