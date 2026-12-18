//! Repeat saves at the end of a bearer's turn, single and grouped.

use super::*;

/// Leaves the save's `repeat_damage` on `target_id` for its repeat-save group (ADR 0032), replacing an
/// earlier record of the same group. Nothing is left without `settings.repeat_saves` or when no instance
/// of the group landed.
pub(super) fn record_repeat_damage(state: &mut EncounterState, actor_id: &str, target_id: &str, save: &crate::effect::SavingThrow) {
    if !state.settings.repeat_saves || save.repeat_damage.is_empty() {
        return;
    }
    let Ok((ability, name)) = save.repeat_group() else { return };
    let Ok(i) = index_of(state, target_id) else { return };
    let same = |duration: &Duration, source: &Option<String>, source_ability: &Option<String>| {
        matches!(duration, Duration::UntilSave { ability: a, dc: Some(dc), .. } if *a == ability && *dc == save.dc)
            && source.as_deref() == Some(actor_id)
            && source_ability.as_deref() == Some(name)
    };
    let landed = state.combatants[i].conditions.iter().any(|c| same(&c.duration, &c.source, &c.source_ability))
        || state.active_modifiers.iter().any(|m| m.bearer() == Some(target_id) && same(&m.remaining, &m.source, &m.source_ability));
    if !landed {
        return;
    }
    state.repeat_damage.retain(|r| !r.is_group(target_id, Some(actor_id), name, ability, Some(save.dc)));
    state.repeat_damage.push(crate::encounter::RepeatDamage {
        bearer: target_id.into(),
        source: actor_id.into(),
        source_ability: name.into(),
        ability,
        dc: save.dc,
        damage: save.repeat_damage.clone(),
    });
}

/// Writes `dc` into a condition or timed modifier that ends on a save and names no DC of its own.
pub(super) fn bind_repeat_dc(effect: &mut Effect, dc: i32) {
    let duration = match effect {
        Effect::Condition(c) => &mut c.duration,
        Effect::TimedModifier(m) => &mut m.duration,
        _ => return,
    };
    if let Duration::UntilSave { dc: stored @ None, .. } = duration {
        *stored = Some(dc);
    }
}

/// Writes `dc` into a condition's escape that takes the spell's DC.
pub(super) fn bind_escape_dc(effect: &mut Effect, dc: i32) {
    if let Effect::Condition(ConditionEffect { escape: Some(escape), .. }) = effect {
        if escape.dc == EscapeDc::Spell {
            escape.dc = EscapeDc::Fixed(dc);
        }
    }
}

/// One repeat save and its event; true on a success. A `dc` of `None` rolls at DC 10.
pub(super) fn roll_repeat_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    combatant_id: &str,
    ability: Ability,
    dc: Option<i32>,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let i = index_of(state, combatant_id)?;
    if let Some(message) = automatic_save_failure(&state.combatants[i], ability) {
        events.push(event("repeat_save", message, combatant_id, combatant_id));
        return Ok(false);
    }
    let modifier = lasting_save_modifier(state, &state.combatants[i], ability)?;
    let (roll, note) = save_d20(state, stream, combatant_id, ability)?;
    let (die, die_note) = save_dice(state, stream, combatant_id, ability)?;
    let total = roll as i32 + modifier + die;
    let (dc, against) = match dc {
        Some(dc) => (dc, format!("DC {dc}")),
        None => (10, "(no DC recorded, DC 10)".to_string()),
    };
    let success = total >= dc;
    let marked = state.player_dice.all_entered_since(combatant_id);
    let message = format!("{combatant_id} {} repeat save {against}{note}{die_note}", if success { "passes" } else { "fails" });
    events.push(EngineEvent { roll: Some(roll), total: Some(total), player_dice: marked, ..event("repeat_save", message, combatant_id, combatant_id) });
    Ok(success)
}

/// The creature's repeat saves. Returns the modifiers they ended, whose `on_end` the caller fires.
pub(super) fn process_repeat_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<Vec<ActiveModifier>, EngineError> {
    if state.settings.repeat_saves {
        return grouped_repeat_saves(state, combatant_id, events);
    }
    let i = index_of(state, combatant_id)?;
    let conditions_to_check: Vec<usize> = state.combatants[i].conditions.iter().enumerate()
        .filter(|(_, c)| matches!(c.duration, Duration::UntilSave { .. }))
        .map(|(idx, _)| idx)
        .collect();
    let mut stream = Stream::from_state(state.rng.clone());
    for idx in conditions_to_check.into_iter().rev() {
        if let Duration::UntilSave { ability, .. } = state.combatants[i].conditions[idx].duration {
            let saved = roll_repeat_save(state, &mut stream, combatant_id, ability, Some(10), events)?;
            if let Some(zone_id) = state.combatants[i].conditions[idx].zone.clone() {
                zone::note_repeat_save(state, combatant_id, &[zone_id]);
            }
            if saved {
                state.combatants[i].conditions.remove(idx);
            }
        }
    }
    state.rng = stream.state();
    Ok(Vec::new())
}

/// The save-ended instances on one creature that one repeat save decides.
pub(super) struct RepeatGroup {
    ability: Ability,
    dc: Option<i32>,
    /// `source` and `source_ability`; `None` for an instance that names no ability and rolls alone.
    shared: Option<(Option<String>, String)>,
    conditions: Vec<usize>,
    modifiers: Vec<usize>,
}

/// Repeat saves with `settings.repeat_saves` (ADR 0005): every group rolls, in order of its
/// first member, before anything ends.
pub(super) fn grouped_repeat_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<Vec<ActiveModifier>, EngineError> {
    let i = index_of(state, combatant_id)?;
    let conditions = state.combatants[i].conditions.iter().enumerate()
        .map(|(idx, c)| (false, idx, &c.duration, &c.source, &c.source_ability));
    let modifiers = state.active_modifiers.iter().enumerate()
        .filter(|(_, m)| m.bearer() == Some(combatant_id))
        .map(|(idx, m)| (true, idx, &m.remaining, &m.source, &m.source_ability));
    let mut groups: Vec<RepeatGroup> = Vec::new();
    for (is_modifier, idx, duration, source, source_ability) in conditions.chain(modifiers) {
        let &Duration::UntilSave { ability, dc, .. } = duration else { continue };
        let shared = source_ability.clone().map(|name| (source.clone(), name));
        let at = groups.iter().position(|g| shared.is_some() && g.shared == shared && g.ability == ability && g.dc == dc);
        let at = at.unwrap_or_else(|| {
            groups.push(RepeatGroup { ability, dc, shared, conditions: Vec::new(), modifiers: Vec::new() });
            groups.len() - 1
        });
        let members = if is_modifier { &mut groups[at].modifiers } else { &mut groups[at].conditions };
        members.push(idx);
    }

    let mut stream = Stream::from_state(state.rng.clone());
    let (mut conditions_over, mut modifiers_over) = (Vec::new(), Vec::new());
    let mut failed: Vec<(Option<String>, String, Ability, Option<i32>)> = Vec::new();
    for group in groups {
        let saved = roll_repeat_save(state, &mut stream, combatant_id, group.ability, group.dc, events)?;
        let zone_ids: Vec<String> = group.conditions.iter().filter_map(|&n| state.combatants[i].conditions[n].zone.clone()).collect();
        zone::note_repeat_save(state, combatant_id, &zone_ids);
        if saved {
            conditions_over.extend(group.conditions);
            modifiers_over.extend(group.modifiers);
        } else if let Some((source, name)) = group.shared {
            failed.push((source, name, group.ability, group.dc));
        }
    }
    let mut idx = 0;
    state.combatants[i].conditions.retain(|_| {
        let keep = !conditions_over.contains(&idx);
        idx += 1;
        keep
    });
    let (mut ended, mut kept) = (Vec::new(), Vec::new());
    for (idx, modifier) in std::mem::take(&mut state.active_modifiers).into_iter().enumerate() {
        if modifiers_over.contains(&idx) { ended.push(modifier) } else { kept.push(modifier) }
    }
    state.active_modifiers = kept;
    deal_repeat_damage(state, &mut stream, combatant_id, &failed, events)?;
    state.rng = stream.state();
    Ok(ended)
}

/// The repeat-save damage of each failed group, in group order (ADR 0032). Records of this bearer whose
/// group did not fail are dropped. A bearer that is down, or goes down on an earlier group, takes none.
pub(super) fn deal_repeat_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    bearer: &str,
    failed: &[(Option<String>, String, Ability, Option<i32>)],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let held = |r: &crate::encounter::RepeatDamage| failed.iter().any(|(source, name, ability, dc)| r.is_group(bearer, source.as_deref(), name, *ability, *dc));
    state.repeat_damage.retain(|r| r.bearer != bearer || held(r));
    for (source, name, ability, dc) in failed {
        let Some(record) = state.repeat_damage.iter().find(|r| r.is_group(bearer, source.as_deref(), name, *ability, *dc)).cloned() else { continue };
        let i = index_of(state, bearer)?;
        if state.combatants[i].end_state != EndState::Active {
            return Ok(());
        }
        let target = state.combatants[i].clone();
        events.push(event("repeat_damage", format!("{bearer} takes repeat-save damage from {name}"), &record.source, bearer));
        for damage in record.damage.iter().filter(|d| damage_applies(&target, &record.source, d)) {
            let amount = roll_dice(state, stream, &record.source, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, amount, damage.damage_type);
            let marked = state.player_dice.all_entered_since(&record.source);
            apply_damage(state, stream, bearer, amount, Some(&record.source), marked, false, events)?;
        }
    }
    Ok(())
}
