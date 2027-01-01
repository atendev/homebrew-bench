//! Effect resolution: one effect, its saves, and the multiattack steps that run actions.

use super::*;
use crate::rules_vintage::RulesVintage;

/// The saving throw a trait aura makes `target_id` roll; `Some` holds whether it succeeded.
pub(super) fn resolve_aura_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    trait_id: &str,
    target_id: &str,
    save: &crate::effect::SavingThrow,
    events: &mut Vec<EngineEvent>,
) -> Result<Option<bool>, EngineError> {
    let magic = ability_magic(state, actor_id, trait_id);
    in_magic(state, magic, |state| in_resolution(state, true, None, |state| resolve_save(state, stream, actor_id, target_id, save, &[], events)))
}

/// Resolves one effect a spell makes outside its cast turn (a zone moment, a delayed effect), so
/// an attack roll inside it counts as a spell's (`weapon` riders skip it, ADR 0031).
pub(super) fn resolve_spell_effect(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    spell_id: Option<&str>,
    magic: Magic,
    effect: Effect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    in_magic(state, magic, |state| in_resolution(state, true, spell_id, |state| resolve_effect(state, stream, actor_id, effect, target_ids, events)))
}

pub(super) fn resolve_effect(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    effect: Effect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    match effect {
        Effect::Attack(attack) => resolve_attack(state, stream, actor_id, attack, target_ids, events)?,
        Effect::Damage(damage) => resolve_damage(state, stream, actor_id, damage, target_ids, events)?,
        Effect::SavingThrow(save) => resolve_saving_throw(state, stream, actor_id, save, target_ids, events)?,
        Effect::Condition(condition) => resolve_condition(state, stream, actor_id, condition, target_ids, events)?,
        Effect::Grapple(grapple) => grapple::land(state, stream, actor_id, &grapple, None, target_ids, events)?,
        Effect::TimedModifier(modifier) => resolve_timed_modifier(state, actor_id, modifier, target_ids, events)?,
        Effect::ForcedMove(movement) => resolve_forced_move(state, stream, actor_id, movement, target_ids, events)?,
        Effect::Heal(heal) => resolve_heal(state, stream, actor_id, heal, target_ids, events)?,
        Effect::TempHp(temp) => resolve_temp_hp(state, stream, actor_id, temp, target_ids, events)?,
        Effect::Teleport(teleport) => resolve_teleport(state, stream, actor_id, teleport, target_ids, events)?,
        Effect::MoveThenAttack(movement) => resolve_move_then_attack(state, stream, actor_id, movement, target_ids, events)?,
        Effect::ForcedDodge => {
            for target_id in target_ids {
                turn_start::force_dodge(state, actor_id, target_id, events)?;
            }
        }
        Effect::ChooseOne(_) => return Err(EngineError::Invalid("an effect choice reached resolution with no option picked".into())),
        Effect::Multiattack(multi) => resolve_multiattack(state, stream, actor_id, multi, target_ids, events)?,
        Effect::UseAction(use_action) => resolve_use_action(state, stream, actor_id, use_action, target_ids, events)?,
        Effect::Cast(cast) => resolve_cast(state, stream, actor_id, cast, target_ids, events)?,
        Effect::RollModifier(_) | Effect::NoProvoke | Effect::SeeInvisible | Effect::MagicResistance(_) | Effect::LegendaryResistance(_) => {}
        Effect::BreakConcentration => resolve_break_concentration(state, stream, target_ids, events)?,
        Effect::CounterSpell(counter) => resolve_counter_spell(state, stream, actor_id, counter, target_ids, events)?,
        Effect::Summon(summon) => resolve_summon(state, actor_id, &summon, events)?,
        Effect::Disengage => events.push(set_disengaged(state, actor_id, None)?),
        Effect::Area(area) => resolve_area(state, stream, actor_id, area, target_ids, events)?,
        Effect::Zone(_) => return Err(EngineError::Invalid("a zone resolves only as a top-level effect of a spell".into())),
        Effect::HitPointBands(bands) => resolve_hit_point_bands(state, stream, actor_id, bands, target_ids, events)?,
        Effect::Dies => resolve_dies(state, stream, target_ids, events)?,
        Effect::Vanishes(vanishes) => resolve_vanishes(state, stream, vanishes, target_ids, events)?,
        Effect::DropToZero => {
            for target_id in target_ids {
                drop_to_zero(state, stream, target_id, events)?;
            }
        }
    }
    settle(state, events);
    Ok(())
}

fn resolve_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    damage: crate::effect::DamageEffect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let mut rolled = Vec::new();
    for entry in damage.entries() {
        rolled.push((entry, roll_dice(state, stream, actor_id, &entry.dice)? as i32 + entry.modifier));
    }
    let marked = state.player_dice.all_entered_since(actor_id);
    for target_id in target_ids {
        let target = state.combatants[index_of(state, target_id)?].clone();
        let total = rolled
            .iter()
            .filter(|(entry, _)| damage_applies(&target, actor_id, entry))
            .map(|&(entry, amount)| adjust_damage(state, &target, amount, entry.damage_type))
            .reduce(|total, amount| total.max(0) + amount.max(0));
        if let Some(mut total) = total {
            total += spell_mark_damage(state, stream, actor_id, target_id, total, events)?;
            apply_damage(state, stream, target_id, total, Some(actor_id), marked, false, events)?;
        }
    }
    Ok(())
}

fn resolve_saving_throw(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    save: crate::effect::SavingThrow,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for (i, target_id) in target_ids.iter().enumerate() {
        resolve_save(state, stream, actor_id, target_id, &save, &target_ids[i + 1..], events)?;
    }
    Ok(())
}

fn resolve_condition(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    condition: crate::effect::ConditionEffect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for target_id in target_ids {
        let index = index_of(state, target_id)?;
        let immune = stat_block(state, &state.combatants[index])?.condition_immunities.contains(&condition.condition);
        if !immune {
            state.combatants[index].conditions.push(ConditionInstance {
                condition: condition.condition,
                duration: condition.duration.clone(),
                source: Some(actor_id.into()),
                ends_on_damage: condition.ends_on_damage,
                started_round: state.round,
                source_ability: condition.source_ability.clone().filter(|_| state.settings.rules_vintage >= RulesVintage::RepeatSaves),
                zone: None,
                escape: condition.escape,
                grapple: None,
                magic: if matches!(condition.duration, Duration::UntilSave { .. }) { state.magic } else { Magic::None },
            });
            events.push(event("condition",format!("{target_id} is {}", format!("{:?}", condition.condition).to_lowercase()), actor_id, target_id));
            for held in &condition.while_ {
                state.active_modifiers.push(ActiveModifier {
                    target: held.target.clone(),
                    change: held.change.clone(),
                    remaining: Duration::Permanent,
                    source: Some(actor_id.into()),
                    bearer: Some(target_id.clone()),
                    source_ability: None,
                    ends_on_damage: false,
                    on_end: vec![],
                    on_turn_start: vec![],
                    escape: None,
                    by_spell: false,
                    source_spell: None,
                    started_round: state.round,
                    while_condition: Some(condition.condition),
                    magic: Magic::None,
                });
            }
            if incapacitates(condition.condition) {
                break_concentration(state, stream, target_id, events)?;
            }
        }
    }
    Ok(())
}

fn resolve_timed_modifier(
    state: &mut EncounterState,
    actor_id: &str,
    modifier: crate::effect::TimedModifier,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let on_actor = modifier.bearer == ModifierBearer::Actor || matches!(modifier.duration, Duration::TriggeringAttack);
    let bearers = if on_actor { vec![actor_id.to_string()] } else { target_ids.to_vec() };
    if bearers.is_empty() {
        let ability = modifier.source_ability.as_deref().unwrap_or("this ability");
        return Err(EngineError::Illegal(format!("{ability} needs a target for its modifier")));
    }
    let what = modifier.source_ability.as_deref().unwrap_or("a timed modifier");
    for bearer in bearers {
        index_of(state, &bearer)?;
        events.push(event("modifier", format!("{bearer} gains {what} from {actor_id}"), actor_id, &bearer));
        state.active_modifiers.push(ActiveModifier {
            target: modifier.target.clone(),
            change: modifier.change.clone(),
            remaining: modifier.duration.clone(),
            source: Some(actor_id.into()),
            bearer: Some(bearer),
            source_ability: modifier.source_ability.clone(),
            ends_on_damage: modifier.ends_on_damage,
            on_end: modifier.on_end.clone(),
            on_turn_start: modifier.on_turn_start.clone(),
            escape: modifier.escape,
            by_spell: state.by_spell && !modifier.on_turn_start.is_empty(),
            source_spell: state.source_spell.clone().filter(|_| !modifier.on_turn_start.is_empty() || !modifier.on_end.is_empty()),
            started_round: state.round,
            while_condition: None,
            magic: if matches!(modifier.duration, Duration::UntilSave { .. }) || !modifier.on_end.is_empty() || !modifier.on_turn_start.is_empty() {
                state.magic
            } else {
                Magic::None
            },
        });
    }
    Ok(())
}

fn resolve_forced_move(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    movement: crate::effect::ForcedMove,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for target_id in target_ids {
        // A push by a creature the target carries moves them both, so their band stays.
        let kept = grapple::carried(state, target_id).iter().any(|(held, _)| held == actor_id);
        let band = movement::band_between(&state.combatants[index_of(state, target_id)?], &state.combatants[index_of(state, actor_id)?]);
        apply_forced_move(state, actor_id, target_id, movement.feet, &movement.direction, events)?;
        if kept {
            let i = index_of(state, target_id)?;
            movement::set_band(state, i, target_id, actor_id, band)?;
        }
        let came = grapple::carry(state, target_id)?;
        let movers: Vec<&str> = std::iter::once(target_id.as_str()).chain(came.iter().map(String::as_str)).collect();
        let touched: Vec<&str> = movers.iter().copied().chain([actor_id]).collect();
        zone::after_change(state, stream, &movers, &touched, events)?;
    }
    Ok(())
}

fn resolve_heal(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    heal: crate::effect::Heal,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let rolled = match &heal.dice {
        Some(dice) => roll_dice(state, stream, actor_id, dice)? as i32,
        None => 0,
    };
    let amount = rolled + heal.modifier;
    let marked = state.player_dice.all_entered_since(actor_id);
    for target_id in target_ids {
        let i = index_of(state, target_id)?;
        if summoned::departed(&state.combatants[i], state.settings.rules_vintage) {
            events.push(event("no_effect", format!("{target_id} has left the fight"), actor_id, target_id));
            continue;
        }
        state.combatants[i].hp = (state.combatants[i].hp.max(0) + amount).min(state.combatants[i].max_hp);
        // Restore from unconscious if healed above 0
        if state.combatants[i].hp > 0 && state.combatants[i].end_state == EndState::Unconscious {
            state.combatants[i].end_state = EndState::Active;
            state.combatants[i].death_saves = DeathSaves::default();
            events.push(EngineEvent { player_dice: marked, ..event("revive", format!("{target_id} regains consciousness"), actor_id, target_id) });
        }
        events.push(EngineEvent { player_dice: marked, amount: Some(amount), ..event("heal", format!("{target_id} regains {amount} HP"), actor_id, target_id) });
    }
    Ok(())
}

fn resolve_temp_hp(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    temp: crate::effect::TempHp,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let amount = roll_dice(state, stream, actor_id, &temp.dice)? as i32 + temp.modifier;
    let marked = state.player_dice.all_entered_since(actor_id);
    for target_id in if target_ids.is_empty() {
        vec![actor_id.to_string()]
    } else {
        target_ids.to_vec()
    } {
        let i = index_of(state, &target_id)?;
        state.combatants[i].temp_hp = state.combatants[i].temp_hp.max(amount);
        let message = format!("{target_id} gains {amount} temporary HP");
        events.push(EngineEvent { player_dice: marked, ..event("temp_hp", message, actor_id, &target_id) });
    }
    Ok(())
}

fn resolve_teleport(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    teleport: crate::effect::Teleport,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let subjects = match teleport.subject {
        TeleportSubject::Actor => vec![actor_id.to_string()],
        TeleportSubject::Target => target_ids.to_vec(),
    };
    if subjects.is_empty() {
        return Err(EngineError::Illegal("a teleport of its target needs a target".into()));
    }
    if let Some(reason) = sight::teleport_blocked(state, &state.combatants[index_of(state, actor_id)?], &teleport) {
        events.push(event("no_effect", format!("{reason}, so the teleport is skipped"), actor_id, actor_id));
        return Ok(());
    }
    for subject in subjects {
        let i = index_of(state, &subject)?;
        near_after_teleport(state, i, &subject);
        grapple::release_teleported(state, &subject, events);
        state.combatants[i].engagement.clear();
        for c in &mut state.combatants {
            c.engagement.retain(|id| id != &subject);
        }
        events.push(event("teleport", format!("{subject} teleports up to {} feet", teleport.range), actor_id, &subject));
        zone::after_change(state, stream, &[subject.as_str()], &[subject.as_str()], events)?;
    }
    Ok(())
}

fn resolve_move_then_attack(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    movement: crate::effect::MoveThenAttack,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, actor_id)?;
    if !movement_affordable(state, i, movement.move_feet) {
        return Err(EngineError::Illegal(MOVEMENT_UNAFFORDABLE.into()));
    }
    let targets = || target_ids.iter().map(String::as_str);
    events.extend(fear_approach(state, i, targets(), RangeBand::Engaged)?);
    state.combatants[i].action_economy.movement_used_feet += movement.move_feet;
    resolve_nested_action(state, stream, actor_id, &movement.attack_id, target_ids, events)?;
    Ok(())
}

fn resolve_multiattack(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    multi: crate::effect::Multiattack,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    resolve_multiattack_steps(state, stream, actor_id, multi.steps, target_ids, events)?;
    Ok(())
}

fn resolve_use_action(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    use_action: crate::effect::UseAction,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    resolve_nested_action(state, stream, actor_id, &use_action.action_id, target_ids, events)?;
    Ok(())
}

fn resolve_cast(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    cast: crate::effect::Cast,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    events.push(EngineEvent { source_spell: Some(cast.spell_id.clone()), ..event("cast", format!("{} casts {}", actor_id, cast.spell_id), actor_id, actor_id) });
    let outer = state.resolving.take();
    let resolved = cast_spell(state, stream, actor_id, &cast, target_ids, events);
    state.resolving = outer;
    resolved?;
    Ok(())
}

fn resolve_break_concentration(
    state: &mut EncounterState,
    stream: &mut Stream,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for id in target_ids {
        break_concentration(state, stream, id, events)?;
    }
    Ok(())
}

fn resolve_area(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    area: crate::effect::AreaEffect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    events.push(event("area", format!("{} creates an area effect", actor_id), actor_id, actor_id));
    let count = area.target_count.map_or(target_ids.len(), |n| n.max(1) as usize);
    let hit: Vec<String> = target_ids.iter().take(count).cloned().collect();
    resolve_effect(state, stream, actor_id, *area.effect, &hit, events)?;
    Ok(())
}

fn resolve_hit_point_bands(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    bands: crate::effect::HitPointBands,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for target_id in target_ids {
        let target = &state.combatants[index_of(state, target_id)?];
        if matches!(target.end_state, EndState::Dead | EndState::Vanished) {
            continue;
        }
        for effect in bands.applying(target.hp).to_vec() {
            resolve_effect(state, stream, actor_id, effect, std::slice::from_ref(target_id), events)?;
        }
    }
    Ok(())
}

fn resolve_dies(
    state: &mut EncounterState,
    stream: &mut Stream,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for target_id in target_ids {
        die_outright(state, stream, target_id, events)?;
    }
    Ok(())
}

fn resolve_vanishes(
    state: &mut EncounterState,
    stream: &mut Stream,
    vanishes: crate::effect::Vanishes,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for target_id in target_ids {
        let target = &state.combatants[index_of(state, target_id)?];
        if target.end_state.is_gone() || !vanishes.reaches(&stat_block(state, target)?.creature_type) {
            continue;
        }
        summoned::vanish(state, stream, target_id, format!("{target_id} is sent away"), events)?;
        summoned::vanish_summons(state, stream, target_id, None, events)?;
    }
    Ok(())
}

/// One saving throw by `target_id` against `dc`, logged as a `save` event.
pub(super) fn save_succeeds(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    target_id: &str,
    ability: Ability,
    dc: i32,
    later_targets: &[String],
    stakes: impl FnOnce(&EncounterState) -> SaveStakes,
    extra: Option<(RollDisposition, String)>,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let target = state.combatants[index_of(state, target_id)?].clone();
    let block = stat_block(state, &target)?;
    let modifier = block.saving_throws.get(&ability).copied()
        .unwrap_or_else(|| block.ability_scores.modifier(ability))
        + save_modifier(state, &target, ability);
    let magical = state.magic.is_magical();
    if magical && block.succeeds_against_magic() {
        events.push(event("save", format!("{target_id} succeeds on the save without rolling (magic resistance)"), actor_id, target_id));
        return Ok(true);
    }
    if let Some(message) = automatic_save_failure(&target, ability) {
        events.push(event("save", message, actor_id, target_id));
        let failed = FailedSave { source_id: actor_id, target_id, ability, dc, total: None, later_targets };
        return resisted(state, failed, stakes, events);
    }
    let save = roll_save_with(state, stream, target_id, ability, modifier, magical, extra)?;
    let success = save.total >= dc;
    events.push(EngineEvent {
        kind: "save".into(),
        message: format!("{target_id} {} the save{}", if success { "passes" } else { "fails" }, save.notes),
        actor_id: Some(actor_id.into()),
        target_id: Some(target_id.into()),
        roll: Some(save.roll),
        total: Some(save.total),
        damage: None,
        player_dice: save.marked,
        ..Default::default()
    });
    let failed = FailedSave { source_id: actor_id, target_id, ability, dc, total: Some(save.total), later_targets };
    Ok(success || resisted(state, failed, stakes, events)?)
}

pub(super) fn resolve_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    target_id: &str,
    save: &crate::effect::SavingThrow,
    later_targets: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<Option<bool>, EngineError> {
    let target = state.combatants[index_of(state, target_id)?].clone();
    let creature_type = stat_block(state, &target)?.creature_type.clone();
    if let Some(skip) = save_skip(save, SaveSource::resolving(state, actor_id), &target, &creature_type) {
        let message = match skip {
            SaveSkip::Immune => format!("{target_id} is immune to it after a successful save"),
            SaveSkip::Type => format!("{target_id} is {creature_type}, which this effect does not reach"),
            SaveSkip::Requirement(requirement) => {
                let because = if requirement.from_actor { format!(" because of {actor_id}") } else { String::new() };
                format!("{target_id} is not {}{because}, which this effect needs", requirement.conditions())
            }
            SaveSkip::Unseen(reason) => format!("{reason}, so it does nothing to it"),
        };
        events.push(event("no_effect", message, actor_id, target_id));
        return Ok(None);
    }
    let stakes = |state: &EncounterState| SaveStakes::Effect { save: Box::new(save.clone()), magic: state.magic };
    // A zone outlives a source that left the fight, and nobody fights on a departed caster's side.
    let source = state.combatants.iter().find(|c| c.id == actor_id);
    let extra = source.and_then(|s| save_advantage(save, s, &target)).map(|d| (d, "fighting".to_string()));
    let success = save_succeeds(state, stream, actor_id, target_id, save.ability, save.dc, later_targets, stakes, extra, events)?;
    note_roll(state, actor_id, target_id, DelayTrigger::FailedSave, !success);
    if success && save.immunity_after_success {
        record_save_immunity(state, actor_id, target_id);
    }
    if !success {
        // A save's own damage must not trigger the repeat save it is about to land, so it goes first.
        let damage_first = state.settings.rules_vintage >= RulesVintage::DamageRepeatSaves && save.lands_damage_trigger();
        if damage_first {
            deal_damage_list(state, stream, actor_id, target_id, &target, &save.damage, false, events)?;
        }
        for effect in &save.on_failure {
            let mut effect = effect.clone();
            if state.settings.rules_vintage >= RulesVintage::RepeatSaves {
                bind_repeat_dc(&mut effect, save.dc);
            }
            bind_escape_dc(&mut effect, save.dc);
            resolve_effect(state, stream, actor_id, effect, &[target_id.to_string()], events)?;
        }
        record_repeat_damage(state, actor_id, target_id, save);
        record_save_count(state, actor_id, target_id, save);
        if !damage_first {
            deal_damage_list(state, stream, actor_id, target_id, &target, &save.damage, false, events)?;
        }
    } else if save.no_damage_on_success {
        // no damage on success
    } else {
        deal_damage_list(state, stream, actor_id, target_id, &target, &save.damage, save.half_on_success, events)?;
    }
    Ok(Some(success))
}

/// Records `target_id`'s success against the ability `actor_id` is using. A zone or a spell resolves
/// with no ability, so an aura's own record is written by its zone.
fn record_save_immunity(state: &mut EncounterState, actor_id: &str, target_id: &str) {
    if state.settings.rules_vintage < RulesVintage::SaveImmunity {
        return;
    }
    let Some(ability) = SaveSource::resolving(state, actor_id).ability else { return };
    let record = SaveImmunity { creature: target_id.to_string(), bearer: actor_id.to_string(), trait_id: ability.to_string() };
    if !state.aura_immunities.contains(&record) {
        state.aura_immunities.push(record);
    }
}

pub(super) fn resolve_multiattack_steps(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    steps: Vec<crate::effect::MultiattackStep>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    use crate::effect::MultiattackStep;
    for step in steps {
        match step {
            MultiattackStep::Action { action_id, count, cast } => {
                resolve_multiattack_uses(state, stream, actor_id, &action_id, count, cast.as_ref(), None, target_ids, events)?;
            }
            MultiattackStep::Choice { options, pick } => {
                // Phase 1 default: pick the first `pick` distinct options deterministically.
                // Live mode will later pause with a pending prompt for these picks; the batch
                // tactics policy will supply them as part of its plan. When that lands, the
                // engine will use those picks instead of this deterministic fallback.
                for i in sight::chosen_options(&mut state.player_dice.picks, options.len(), pick) {
                    let opt = &options[i];
                    let label = opt.cast.as_ref().map_or(opt.action_id.as_str(), |c| c.spell_id.as_str());
                    resolve_multiattack_uses(state, stream, actor_id, &opt.action_id, opt.count, opt.cast.as_ref(), Some(label), target_ids, events)?;
                }
            }
            MultiattackStep::Alternatives { sets } => {
                // Same deterministic fallback as `Choice`: the first set, until live prompts
                // and the batch tactics policy supply the pick.
                let index = sight::chosen_set(&mut state.player_dice.picks);
                let Some(set) = sets.into_iter().nth(index) else { continue };
                events.push(multiattack_choice_event(actor_id, &format!("alternative {}", index + 1)));
                resolve_multiattack_steps(state, stream, actor_id, set, target_ids, events)?;
            }
        }
    }
    Ok(())
}

/// One step's uses, judged for sight before each. `announce` names a picked option, said once
/// before its first use. A step that can't see is one `no_effect` line and spends nothing.
#[allow(clippy::too_many_arguments)]
fn resolve_multiattack_uses(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    action_id: &str,
    count: u32,
    cast: Option<&crate::effect::Cast>,
    announce: Option<&str>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let step = cast.map_or(action_id, |c| c.spell_id.as_str());
    let mut announce = announce;
    let mut said_dropped = Vec::new();
    for _ in 0..count {
        let targets = match sight::step_sight(state, index_of(state, actor_id)?, action_id, cast, target_ids)? {
            sight::StepSight::Skipped(reason) => {
                events.push(event("no_effect", format!("{reason}, so the {step} step is skipped"), actor_id, actor_id));
                break;
            }
            sight::StepSight::Seen(targets) => targets,
            sight::StepSight::Lost { kept, dropped } => {
                if dropped != said_dropped {
                    events.push(event("no_effect", format!("{actor_id} can no longer see {}, so the {step} step leaves them out", dropped.join(", ")), actor_id, actor_id));
                    said_dropped = dropped;
                }
                kept
            }
        };
        if let Some(label) = announce.take() {
            events.push(multiattack_choice_event(actor_id, label));
        }
        resolve_multiattack_slot(state, stream, actor_id, action_id, cast, &targets, events)?;
    }
    Ok(())
}

pub(super) fn multiattack_choice_event(actor_id: &str, choice: &str) -> EngineEvent {
    EngineEvent {
        kind: "multiattack_choice".into(),
        message: format!("{actor_id} chooses {choice} for multiattack"),
        actor_id: Some(actor_id.into()),
        target_id: None,
        roll: None,
        total: None,
        damage: None,
        player_dice: false,
        ..Default::default()
    }
}

pub(super) fn resolve_multiattack_slot(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    action_id: &str,
    cast: Option<&crate::effect::Cast>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    if let Some(charmer) = slot_bars(state, actor_id, action_id, cast, target_ids)? {
        events.push(charm::skipped(actor_id, &charmer));
        return Ok(());
    }
    let Some(cast) = cast else {
        return resolve_nested_action(state, stream, actor_id, action_id, target_ids, events);
    };
    let i = index_of(state, actor_id)?;
    if !stat_block(state, &state.combatants[i])?.actions.iter().any(|a| a.id == action_id) {
        return Err(EngineError::NotFound(format!("action {action_id} not found")));
    }
    resolve_effect(state, stream, actor_id, Effect::Cast(cast.clone()), target_ids, events)
}

/// The charmer a Multiattack slot would harm, when the actor was Charmed partway through.
fn slot_bars(
    state: &EncounterState,
    actor_id: &str,
    action_id: &str,
    cast: Option<&crate::effect::Cast>,
    target_ids: &[String],
) -> Result<Option<String>, EngineError> {
    let i = index_of(state, actor_id)?;
    let charmers = charm::charmers(state, &state.combatants[i]);
    let Some(charmer) = target_ids.iter().find(|id| charmers.contains(&id.as_str())) else { return Ok(None) };
    let effect = match cast {
        Some(cast) => Effect::Cast(cast.clone()),
        None => Effect::UseAction(crate::effect::UseAction { action_id: action_id.into() }),
    };
    let refused = charm::refusal(state, i, std::slice::from_ref(&effect), state.choice.as_deref(), target_ids).is_err();
    Ok(refused.then(|| charmer.clone()))
}

/// Batch fights let the remaining attacks of a multiattack move to a living opponent once the
/// chosen target is down. Live mode leaves the choice to the caller. `Err` names a standing charmer
/// when the only living opponents left are creatures the attacker is Charmed by.
pub(super) fn retarget_if_down(state: &EncounterState, actor_id: &str, target_id: &str) -> Result<String, String> {
    let keep = Ok(target_id.to_string());
    if !state.player_dice.retarget_downed {
        return keep;
    }
    let down = |c: &Combatant| c.end_state != EndState::Active;
    let Ok(t) = index_of(state, target_id) else { return keep };
    if !down(&state.combatants[t]) {
        return keep;
    }
    let Some(actor) = state.combatants.iter().find(|c| c.id == actor_id) else { return keep };
    let charmers = charm::charmers(state, actor);
    let side = state.acting_side(actor);
    let mut up = state.combatants.iter().filter(|c| c.id != actor.id && c.side_id != side && !down(c));
    if let Some(c) = up.clone().find(|c| !charmers.contains(&c.id.as_str())) {
        return Ok(c.id.clone());
    }
    match up.next() {
        Some(c) if !charmers.is_empty() => Err(c.id.clone()),
        _ => keep,
    }
}

pub(super) fn resolve_nested_action(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    action_id: &str,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, actor_id)?;
    let action = stat_block(state, &state.combatants[i])?
        .actions
        .iter()
        .find(|a| a.id == action_id)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(format!("action {action_id} not found")))?;
    let magic = Magic::of(&action);
    let effects = match &state.choice {
        Some(id) => crate::effect::splice(&action.effects, id),
        None => action.effects,
    };
    in_ability(state, actor_id, action_id, magic, |state| {
        effects.into_iter().try_for_each(|effect| resolve_effect(state, stream, actor_id, effect, target_ids, events))
    })
}
