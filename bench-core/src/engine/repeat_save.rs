//! Repeat saves at the end of a bearer's turn and on damage, single and grouped.

use super::*;
use crate::effect::OnDamage;
use crate::rules_vintage::RulesVintage;

/// Whether an instance with this duration, source and `source_ability` belongs to the repeat-save group.
fn in_group(duration: &Duration, source: &Option<String>, source_ability: &Option<String>, group: (Ability, i32, &str, &str)) -> bool {
    let (ability, dc, source_id, name) = group;
    matches!(duration, Duration::UntilSave { ability: a, dc: Some(d), .. } if *a == ability && *d == dc)
        && source.as_deref() == Some(source_id)
        && source_ability.as_deref() == Some(name)
}

/// The repeat-save group of `save` as it landed on `target_id` (the one `repeat_group` finds), or `None`
/// Before the `RepeatSaves` rules vintage, with no group, or when no instance of it landed (an immune bearer).
fn landed_group<'a>(state: &EncounterState, actor_id: &str, target_id: &str, save: &'a crate::effect::SavingThrow) -> Option<(Ability, &'a str)> {
    if state.settings.rules_vintage < RulesVintage::RepeatSaves {
        return None;
    }
    let (ability, name) = save.repeat_group().ok()?;
    let i = index_of(state, target_id).ok()?;
    let group = (ability, save.dc, actor_id, name);
    let landed = state.combatants[i].conditions.iter().any(|c| in_group(&c.duration, &c.source, &c.source_ability, group))
        || state.active_modifiers.iter().any(|m| m.bearer() == Some(target_id) && in_group(&m.remaining, &m.source, &m.source_ability, group));
    landed.then_some((ability, name))
}

/// Leaves the save's `repeat_damage` on `target_id` for its repeat-save group (ADR 0032), replacing an
/// earlier record of the same group. Nothing is left before the `RepeatSaves` rules vintage or when no instance
/// of the group landed.
pub(super) fn record_repeat_damage(state: &mut EncounterState, actor_id: &str, target_id: &str, save: &crate::effect::SavingThrow) {
    if save.repeat_damage.is_empty() {
        return;
    }
    let Some((ability, name)) = landed_group(state, actor_id, target_id, save) else { return };
    state.repeat_damage.retain(|r| !r.is_group(target_id, Some(actor_id), name, ability, Some(save.dc)));
    state.repeat_damage.push(crate::encounter::RepeatDamage {
        bearer: target_id.into(),
        source: actor_id.into(),
        source_ability: name.into(),
        ability,
        dc: save.dc,
        damage: save.repeat_damage.clone(),
        by_spell: state.by_spell,
        source_spell: state.source_spell.clone(),
    });
}

/// Starts the tally of the save's `save_count` on `target_id` for its repeat-save group (ADR 0005): one
/// failure, the landing one, and no successes. It replaces an earlier tally of the same group.
pub(super) fn record_save_count(state: &mut EncounterState, actor_id: &str, target_id: &str, save: &crate::effect::SavingThrow) {
    let Some(count) = &save.save_count else { return };
    let Some((ability, name)) = landed_group(state, actor_id, target_id, save) else { return };
    state.save_tallies.retain(|t| !t.is_group(target_id, Some(actor_id), name, ability, Some(save.dc)));
    state.save_tallies.push(crate::encounter::SaveTally {
        bearer: target_id.into(),
        source: actor_id.into(),
        source_ability: name.into(),
        ability,
        dc: save.dc,
        successes: 0,
        failures: 1,
        count: count.clone(),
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

/// Writes `dc` into a condition's or modifier's escape that takes the spell's DC.
pub(super) fn bind_escape_dc(effect: &mut Effect, dc: i32) {
    let escape = match effect {
        Effect::Condition(c) => c.escape.as_mut(),
        Effect::TimedModifier(m) => m.escape.as_mut(),
        _ => None,
    };
    if let Some(escape) = escape.filter(|e| e.dc == EscapeDc::Spell) {
        escape.dc = EscapeDc::Fixed(dc);
    }
}

/// One repeat save and its event; true on a success. A `dc` of `None` rolls at DC 10. `trigger` is
/// the damage that asked for it, `None` for the turn's own save.
pub(super) fn roll_repeat_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    combatant_id: &str,
    ability: Ability,
    dc: Option<i32>,
    trigger: Option<OnDamage>,
    magical: bool,
    stakes: impl FnOnce(&EncounterState) -> SaveStakes,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let i = index_of(state, combatant_id)?;
    let after = if trigger.is_some() { " after taking damage" } else { "" };
    if magical && stat_block(state, &state.combatants[i])?.succeeds_against_magic() {
        let message = format!("{combatant_id} succeeds on the repeat save without rolling (magic resistance){after}");
        events.push(event("repeat_save", message, combatant_id, combatant_id));
        return Ok(true);
    }
    if let Some(message) = automatic_save_failure(&state.combatants[i], ability) {
        events.push(event("repeat_save", format!("{message}{after}"), combatant_id, combatant_id));
        let failed = FailedSave { source_id: combatant_id, target_id: combatant_id, ability, dc: dc.unwrap_or(10), total: None, later_targets: &[] };
        return resisted(state, failed, stakes, events);
    }
    let modifier = lasting_save_modifier(state, &state.combatants[i], ability)?;
    let extra = (trigger == Some(OnDamage::Advantage)).then(|| (RollDisposition::Advantage, "damage".to_string()));
    let save = roll_save_with(state, stream, combatant_id, ability, modifier, magical, extra)?;
    let (dc, against) = match dc {
        Some(dc) => (dc, format!("DC {dc}")),
        None => (10, "(no DC recorded, DC 10)".to_string()),
    };
    let success = save.total >= dc;
    let message = format!("{combatant_id} {} repeat save {against}{after}{}", if success { "passes" } else { "fails" }, save.notes);
    events.push(EngineEvent { roll: Some(save.roll), total: Some(save.total), player_dice: save.marked, ..event("repeat_save", message, combatant_id, combatant_id) });
    let failed = FailedSave { source_id: combatant_id, target_id: combatant_id, ability, dc, total: Some(save.total), later_targets: &[] };
    Ok(success || resisted(state, failed, stakes, events)?)
}

/// The creature's repeat saves. Returns the modifiers they ended, whose `on_end` the caller fires.
pub(super) fn process_repeat_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<Vec<ActiveModifier>, EngineError> {
    if state.settings.rules_vintage >= RulesVintage::RepeatSaves {
        return grouped_repeat_saves(state, combatant_id, events);
    }
    let i = index_of(state, combatant_id)?;
    let conditions_to_check: Vec<usize> = state.combatants[i].conditions.iter().enumerate()
        .filter(|(_, c)| matches!(c.duration, Duration::UntilSave { turn_end: true, .. }))
        .map(|(idx, _)| idx)
        .collect();
    on_stream_ok(state, |state, stream| {
        for idx in conditions_to_check.into_iter().rev() {
            if let Duration::UntilSave { ability, .. } = state.combatants[i].conditions[idx].duration {
                let magical = state.combatants[i].conditions[idx].magic.is_magical();
                let stakes = |state: &EncounterState| repeat_stakes(state, i, &[idx], &[], Vec::new());
                let saved = roll_repeat_save(state, stream, combatant_id, ability, Some(10), None, magical, stakes, events)?;
                if let Some(zone_id) = state.combatants[i].conditions[idx].zone.clone() {
                    zone::note_repeat_save(state, combatant_id, &[zone_id]);
                }
                if saved {
                    state.combatants[i].conditions.remove(idx);
                }
            }
        }
        Ok(())
    })?;
    Ok(Vec::new())
}

/// The save-ended instances on one creature that one repeat save decides.
pub(super) struct RepeatGroup {
    ability: Ability,
    dc: Option<i32>,
    on_damage: Option<OnDamage>,
    turn_end: bool,
    /// `source` and `source_ability`; `None` for an instance that names no ability and rolls alone.
    shared: Option<(Option<String>, String)>,
    conditions: Vec<usize>,
    modifiers: Vec<usize>,
    /// The first magical member's magic.
    magic: Magic,
}

impl RepeatGroup {
    /// The stakes of one failure of this group, a save count it would complete included.
    fn stakes(&self, state: &EncounterState, i: usize, bearer: &str) -> SaveStakes {
        let converts = self.shared.as_ref().and_then(|(source, name)| {
            state.save_tallies.iter()
                .find(|t| t.is_group(bearer, source.as_deref(), name, self.ability, self.dc))
                .filter(|t| t.failures + 1 >= t.count.failures)
                .map(|t| t.count.conditions.clone())
        });
        repeat_stakes(state, i, &self.conditions, &self.modifiers, converts.unwrap_or_default())
    }
}

/// The repeat-save groups on the creature, in order of each group's first member.
fn repeat_groups(state: &EncounterState, i: usize, combatant_id: &str) -> Vec<RepeatGroup> {
    let conditions = state.combatants[i].conditions.iter().enumerate()
        .map(|(idx, c)| (false, idx, &c.duration, &c.source, &c.source_ability, c.magic));
    let modifiers = state.active_modifiers.iter().enumerate()
        .filter(|(_, m)| m.bearer() == Some(combatant_id))
        .map(|(idx, m)| (true, idx, &m.remaining, &m.source, &m.source_ability, m.magic));
    let mut groups: Vec<RepeatGroup> = Vec::new();
    for (is_modifier, idx, duration, source, source_ability, magic) in conditions.chain(modifiers) {
        let &Duration::UntilSave { ability, dc, on_damage: trigger, turn_end, .. } = duration else { continue };
        let shared = source_ability.clone().map(|name| (source.clone(), name));
        let at = groups.iter().position(|g| shared.is_some() && g.shared == shared && g.ability == ability && g.dc == dc);
        let at = at.unwrap_or_else(|| {
            groups.push(RepeatGroup { ability, dc, on_damage: trigger, turn_end, shared, conditions: Vec::new(), modifiers: Vec::new(), magic: Magic::None });
            groups.len() - 1
        });
        let members = if is_modifier { &mut groups[at].modifiers } else { &mut groups[at].conditions };
        members.push(idx);
        groups[at].magic = groups[at].magic.or(magic);
    }
    groups
}

/// Removes the conditions and modifiers at these indices; returns the modifiers.
fn end_instances(state: &mut EncounterState, i: usize, conditions_over: &[usize], modifiers_over: &[usize]) -> Vec<ActiveModifier> {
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
    ended
}

/// From the `DamageRepeatSaves` rules vintage on, damage rolls every group with `on_damage` once. A
/// bearer that is down, or that this damage drops, rolls nothing (ADR 0005).
pub(super) fn roll_on_damage(state: &mut EncounterState, stream: &mut Stream, ctx: &hooks::DamageCtx, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    if state.settings.rules_vintage < RulesVintage::DamageRepeatSaves || ctx.amount <= 0 || ctx.drops || state.combatants[ctx.i].end_state != EndState::Active {
        return Ok(false);
    }
    let (mut conditions_over, mut modifiers_over) = (Vec::new(), Vec::new());
    for group in repeat_groups(state, ctx.i, ctx.target_id) {
        let Some(trigger) = group.on_damage else { continue };
        // This save adds to no save count, so it converts nothing.
        let stakes = |state: &EncounterState| repeat_stakes(state, ctx.i, &group.conditions, &group.modifiers, Vec::new());
        if roll_repeat_save(state, stream, ctx.target_id, group.ability, group.dc, Some(trigger), group.magic.is_magical(), stakes, events)? {
            conditions_over.extend(group.conditions);
            modifiers_over.extend(group.modifiers);
        }
    }
    let ended = end_instances(state, ctx.i, &conditions_over, &modifiers_over);
    fire_on_end(state, stream, ended, events)?;
    Ok(false)
}

/// Repeat saves from the `RepeatSaves` rules vintage on (ADR 0005): every group rolls, in order of its
/// first member, before anything ends.
pub(super) fn grouped_repeat_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<Vec<ActiveModifier>, EngineError> {
    let i = index_of(state, combatant_id)?;
    let groups = repeat_groups(state, i, combatant_id);
    on_stream_ok(state, |state, stream| {
        let (mut conditions_over, mut modifiers_over) = (Vec::new(), Vec::new());
        let mut failed: Vec<(Option<String>, String, Ability, Option<i32>)> = Vec::new();
        let mut passed_but_held: Vec<(Option<String>, String, Ability, Option<i32>)> = Vec::new();
        let mut counted: Vec<(Option<String>, String, Ability, Option<i32>)> = Vec::new();
        for group in groups.into_iter().filter(|g| g.turn_end) {
            let stakes = |state: &EncounterState| group.stakes(state, i, combatant_id);
            let saved = roll_repeat_save(state, stream, combatant_id, group.ability, group.dc, None, group.magic.is_magical(), stakes, events)?;
            let zone_ids: Vec<String> = group.conditions.iter().filter_map(|&n| state.combatants[i].conditions[n].zone.clone()).collect();
            zone::note_repeat_save(state, combatant_id, &zone_ids);
            let tally = group.shared.as_ref().and_then(|(source, name)| {
                state.save_tallies.iter_mut().find(|t| t.is_group(combatant_id, source.as_deref(), name, group.ability, group.dc))
            });
            let ends = match tally {
                None => saved,
                Some(tally) => {
                    if saved { tally.successes += 1 } else { tally.failures += 1 }
                    let note = format!(" [save count: failures {} of {}, successes {} of {}]", tally.failures, tally.count.failures, tally.successes, tally.count.successes);
                    if let Some(last) = events.last_mut() {
                        last.message.push_str(&note);
                    }
                    saved && tally.successes >= tally.count.successes
                }
            };
            if ends {
                conditions_over.extend(group.conditions);
                modifiers_over.extend(group.modifiers);
            }
            if let Some((source, name)) = group.shared {
                if !saved {
                    failed.push((source.clone(), name.clone(), group.ability, group.dc));
                } else if !ends {
                    passed_but_held.push((source.clone(), name.clone(), group.ability, group.dc));
                }
                counted.push((source, name, group.ability, group.dc));
            }
        }
        let mut ended = end_instances(state, i, &conditions_over, &modifiers_over);
        deal_repeat_damage(state, stream, combatant_id, &failed, &passed_but_held, events)?;
        convert_counted_groups(state, stream, combatant_id, &counted, &mut ended, events)?;
        Ok(ended)
    })
}

/// Ends the tallied groups of `bearer` whose failures reached their count and lands their listed
/// conditions, even if this turn's repeat damage downed the bearer. Tallies whose group has no instance
/// left, or just ended on its successes, are dropped; a bearer's tally otherwise waits for its next save.
/// `ended` gains the modifiers a conversion ends, for the caller to fire their `on_end`.
fn convert_counted_groups(
    state: &mut EncounterState,
    stream: &mut Stream,
    bearer: &str,
    live: &[(Option<String>, String, Ability, Option<i32>)],
    ended: &mut Vec<ActiveModifier>,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let mut converted = Vec::new();
    let mut kept = Vec::new();
    for tally in std::mem::take(&mut state.save_tallies) {
        if tally.bearer != bearer {
            kept.push(tally);
            continue;
        }
        let rolled = live.iter().any(|(source, name, ability, dc)| tally.is_group(bearer, source.as_deref(), name, *ability, *dc));
        let group = (tally.ability, tally.dc, tally.source.as_str(), tally.source_ability.as_str());
        let i = index_of(state, bearer)?;
        let holds = state.combatants[i].conditions.iter().any(|c| in_group(&c.duration, &c.source, &c.source_ability, group))
            || state.active_modifiers.iter().any(|m| m.bearer() == Some(bearer) && in_group(&m.remaining, &m.source, &m.source_ability, group));
        if !rolled || !holds || tally.successes >= tally.count.successes {
            continue;
        }
        if tally.failures >= tally.count.failures {
            converted.push(tally);
        } else {
            kept.push(tally);
        }
    }
    state.save_tallies = kept;
    for tally in converted {
        let i = index_of(state, bearer)?;
        let group = (tally.ability, tally.dc, tally.source.as_str(), tally.source_ability.as_str());
        let magic = state.combatants[i].conditions.iter().filter(|c| in_group(&c.duration, &c.source, &c.source_ability, group)).map(|c| c.magic)
            .chain(state.active_modifiers.iter().filter(|m| m.bearer() == Some(bearer) && in_group(&m.remaining, &m.source, &m.source_ability, group)).map(|m| m.magic))
            .fold(Magic::None, Magic::or);
        state.combatants[i].conditions.retain(|c| !in_group(&c.duration, &c.source, &c.source_ability, group));
        for modifier in std::mem::take(&mut state.active_modifiers) {
            if modifier.bearer() == Some(bearer) && in_group(&modifier.remaining, &modifier.source, &modifier.source_ability, group) {
                ended.push(modifier);
            } else {
                state.active_modifiers.push(modifier);
            }
        }
        let names: Vec<String> = tally.count.conditions.iter().map(|c| format!("{:?}", c.condition)).collect();
        events.push(event(
            "save_count",
            format!("{bearer} reaches {} failures of {}: {}", tally.count.failures, tally.source_ability, names.join(", ")),
            &tally.source,
            bearer,
        ));
        for mut condition in tally.count.conditions {
            condition.source_ability.get_or_insert_with(|| tally.source_ability.clone());
            in_magic(state, magic, |state| resolve_effect(state, stream, &tally.source, Effect::Condition(condition), &[bearer.to_string()], events))?;
        }
    }
    Ok(())
}

/// The repeat-save damage of each failed group, in group order (ADR 0032). Records of this bearer whose
/// group neither failed nor is in `passed_but_held` (a save counted below its successes) are dropped. A bearer that is down, or goes down on an earlier group, takes none.
pub(super) fn deal_repeat_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    bearer: &str,
    failed: &[(Option<String>, String, Ability, Option<i32>)],
    passed_but_held: &[(Option<String>, String, Ability, Option<i32>)],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let held = |r: &crate::encounter::RepeatDamage| failed.iter().chain(passed_but_held).any(|(source, name, ability, dc)| r.is_group(bearer, source.as_deref(), name, *ability, *dc));
    state.repeat_damage.retain(|r| r.bearer != bearer || held(r));
    for (source, name, ability, dc) in failed {
        let Some(record) = state.repeat_damage.iter().find(|r| r.is_group(bearer, source.as_deref(), name, *ability, *dc)).cloned() else { continue };
        let i = index_of(state, bearer)?;
        if state.combatants[i].end_state != EndState::Active {
            return Ok(());
        }
        let target = state.combatants[i].clone();
        events.push(event("repeat_damage", format!("{bearer} takes repeat-save damage from {name}"), &record.source, bearer));
        let mark = events.len();
        in_magic(state, Magic::None, |state| in_resolution(state, record.by_spell, None, |state| deal_damage_list(state, stream, &record.source, bearer, &target, &record.damage, false, events)))?;
        if let Some(spell) = &record.source_spell {
            turn_start::credit_firing(spell, &record.source, &mut events[mark..]);
        }
    }
    Ok(())
}

/// With `end_of_turn_repeat_saves` a bearer's turn ending makes its repeat saves.
pub(super) fn on_turn_end(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point != TurnPoint::EndResolve {
        return Ok(());
    }
    let active = index_of(state, ctx.subject).is_ok_and(|i| state.combatants[i].end_state == EndState::Active);
    if state.settings.rules_vintage >= RulesVintage::EndOfTurnRepeatSaves && active {
        ctx.ended.extend(process_repeat_saves(state, ctx.subject, events)?);
    }
    Ok(())
}

/// Without `end_of_turn_repeat_saves` the saves come at the start of the bearer's turn.
pub(super) fn on_turn_start(state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if point == TurnPoint::StartBegin && state.settings.rules_vintage < RulesVintage::EndOfTurnRepeatSaves {
        ctx.ended = process_repeat_saves(state, ctx.subject, events)?;
    }
    Ok(())
}
