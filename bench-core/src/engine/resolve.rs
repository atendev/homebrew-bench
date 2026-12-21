//! Effect resolution: one effect, its saves, and the multiattack steps that run actions.

use super::*;

/// Resolves one effect a spell makes outside its cast turn (a zone moment, a delayed effect), so
/// an attack roll inside it counts as a spell's (`weapon` riders skip it, ADR 0031).
pub(super) fn resolve_spell_effect(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    effect: Effect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let was_spell = std::mem::replace(&mut state.by_spell, true);
    let resolved = resolve_effect(state, stream, actor_id, effect, target_ids, events);
    state.by_spell = was_spell;
    resolved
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
        Effect::Attack(attack) => {
            for target_id in target_ids.iter().take(attack.target_count.max(1) as usize) {
                let retargeted = retarget_if_down(state, actor_id, target_id);
                let target_id = &retargeted;
                let target_index = index_of(state, target_id)?;
                let target = state.combatants[target_index].clone();
                let actor = state.combatants[index_of(state, actor_id)?].clone();
                let advantage = disposition(state, &actor, &target, &attack);
                let mut sources = lighting_sources(state, &actor, Roll::Attack);
                if in_close_combat(state, &actor, &target, &attack, Within::Held) {
                    sources.push((RollDisposition::Disadvantage, CLOSE_COMBAT.into()));
                }
                let note = disposition_note(advantage, sources);
                let d20a = stream.roll_die(20);
                let d20a = player_roll(state, actor_id, 20, d20a);
                let d20b = stream.roll_die(20);
                let d20b = if matches!(advantage, RollDisposition::Normal) { d20b } else { player_roll_in(state, actor_id, 20, d20b, false) };
                let natural = match advantage {
                    RollDisposition::Advantage => d20a.max(d20b),
                    RollDisposition::Disadvantage => d20a.min(d20b),
                    RollDisposition::Normal => d20a,
                };
                let (die, die_note) = bonus_dice(state, stream, actor_id, |t| *t == ModifierTarget::AttackRolls)?;
                let note = note + &die_note;
                let total = natural as i32 + attack.modifier + attack_modifier(state, &actor)? + die;
                let base_ac = stat_block(state, &target)?.armor_class.first().map(|a| a.value).unwrap_or(10);
                let ac = base_ac + ac_modifier(state, &target);
                let natural_20 = natural == 20;
                let mut hit = natural_20 || (natural != 1 && total >= ac);
                let automatic = automatic_critical(&actor, &target);
                let critical = natural_20 || automatic.is_some();
                let why_critical = match automatic {
                    Some(why) if hit && !natural_20 => format!(" (critical: {why}, within 5 feet)"),
                    _ => String::new(),
                };
                let marked = state.player_dice.all_entered_since(actor_id);
                events.push(EngineEvent {
                    kind: "attack".into(),
                    message: format!("{} attacks {}: {} vs AC {} ({}){why_critical}{note}", actor.name, target.name, total, ac, if hit { "hit" } else { "miss" }),
                    actor_id: Some(actor_id.into()),
                    target_id: Some(target_id.clone()),
                    roll: Some(natural),
                    total: Some(total),
                    damage: None,
                    player_dice: marked,
                });
                if hit && state.settings.reaction_windows {
                    let trigger = WindowTrigger::Hit { attacker_id: actor_id.into(), total, ac, critical };
                    if let Some(window) = hit_window(state, target_index, &attack, trigger) {
                        let answer = ask(state, window.clone(), events);
                        if let Some(ReactionAnswer::Take(id)) = answer {
                            let name = window.option(&id).ok_or_else(|| EngineError::Invalid(format!("{target_id} has no reaction {id} for this hit")))?.name.clone();
                            events.push(event("reaction", format!("REACTION {target_id}: {name} (hit by {actor_id})"), target_id, actor_id));
                            state.rng = stream.state();
                            let resolved = resolve_action(state, target_id, &id, &[actor_id.to_string()], None, false, None);
                            events.extend(blame_reaction(state, target_id, &id, resolved)?);
                            *stream = Stream::from_state(state.rng.clone());
                            let ac = base_ac + ac_modifier(state, &state.combatants[target_index]);
                            hit = natural_20 || (natural != 1 && total >= ac);
                            events.push(EngineEvent {
                                kind: "attack_rechecked".into(),
                                message: format!("{} attacks {}: {} vs AC {} ({}) after {name}", actor.name, target.name, total, ac, if hit { "hit" } else { "miss" }),
                                actor_id: Some(actor_id.into()),
                                target_id: Some(target_id.clone()),
                                roll: None,
                                total: Some(total),
                                damage: None,
                                player_dice: false,
                            });
                            let clauses = stat_block(state, &state.combatants[target_index])?.reactions.iter().find(|a| a.id == id).map(|a| a.agent_clauses.clone()).unwrap_or_default();
                            for clause in clauses {
                                events.push(event("agent_clause", format!("{target_id} {name}, agent clause: {clause}"), target_id, actor_id));
                            }
                        }
                    }
                }
                note_roll(state, actor_id, target_id, DelayTrigger::Hit, hit);
                if hit {
                    let mut damage = 0;
                    for die in attack.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
                        let mut amount = roll_dice(state, stream, actor_id, &die.dice)? as i32 + die.modifier;
                        if critical {
                            amount += roll_dice(state, stream, actor_id, &die.dice)? as i32;
                        }
                        damage += adjust_damage(state, &target, amount, die.damage_type);
                    }
                    let engaged = Within::Held.reaches(&actor, &target);
                    for rider in hit_riders(state, actor_id, &target.id, &attack, engaged) {
                        let mut amount = roll_dice(state, stream, actor_id, &rider.dice)? as i32;
                        if critical {
                            amount += roll_dice(state, stream, actor_id, &rider.dice)? as i32;
                        }
                        let amount = adjust_damage(state, &target, amount, rider.damage_type);
                        damage += amount;
                        let name = rider.name.as_deref().unwrap_or("a damage rider");
                        events.push(event("rider", format!("{name} adds {amount} {:?} damage to {}'s hit on {}", rider.damage_type, actor.name, target.name), actor_id, &target.id));
                    }
                    let marked = state.player_dice.all_entered_since(actor_id);
                    apply_damage(state, stream, &target.id, damage, Some(actor_id), marked, critical, events)?;
                    for effect in &attack.on_hit {
                        resolve_effect(state, stream, actor_id, effect.clone(), &[target_id.clone()], events)?;
                    }
                }
                end_triggering_attack(state, stream, target_id, events)?;
            }
        }
        Effect::Damage(damage) => {
            let amount = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let marked = state.player_dice.all_entered_since(actor_id);
            for target_id in target_ids {
                let target = state.combatants[index_of(state, target_id)?].clone();
                if !damage_applies(&target, actor_id, &damage) {
                    continue;
                }
                let amount = adjust_damage(state, &target, amount, damage.damage_type);
                apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
            }
        }
        Effect::SavingThrow(save) => {
            for target_id in target_ids {
                resolve_save(state, stream, actor_id, target_id, &save, events)?;
            }
        }
        Effect::Condition(condition) => {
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
                        source_ability: condition.source_ability.clone().filter(|_| state.settings.repeat_saves),
                        zone: None,
                        escape: condition.escape,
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
                            started_round: state.round,
                            while_condition: Some(condition.condition),
                        });
                    }
                    if incapacitates(condition.condition) {
                        break_concentration(state, stream, target_id, events)?;
                    }
                }
            }
        }
        Effect::TimedModifier(modifier) => {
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
                    started_round: state.round,
                    while_condition: None,
                });
            }
        }
        Effect::ForcedMove(movement) => {
            for target_id in target_ids {
                apply_forced_move(state, actor_id, target_id, movement.feet, &movement.direction, events)?;
                zone::after_change(state, stream, &[target_id.as_str()], &[target_id.as_str(), actor_id], events)?;
            }
        }
        Effect::Heal(heal) => {
            let rolled = match &heal.dice {
                Some(dice) => roll_dice(state, stream, actor_id, dice)? as i32,
                None => 0,
            };
            let amount = rolled + heal.modifier;
            let marked = state.player_dice.all_entered_since(actor_id);
            for target_id in target_ids {
                let i = index_of(state, target_id)?;
                state.combatants[i].hp = (state.combatants[i].hp.max(0) + amount).min(state.combatants[i].max_hp);
                // Restore from unconscious if healed above 0
                if state.combatants[i].hp > 0 && state.combatants[i].end_state == EndState::Unconscious {
                    state.combatants[i].end_state = EndState::Active;
                    state.combatants[i].death_saves = DeathSaves::default();
                    events.push(EngineEvent { player_dice: marked, ..event("revive", format!("{target_id} regains consciousness"), actor_id, target_id) });
                }
                events.push(EngineEvent { player_dice: marked, ..event("heal", format!("{target_id} regains {amount} HP"), actor_id, target_id) });
            }
        }
        Effect::TempHp(temp) => {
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
        }
        Effect::Teleport(teleport) => {
            let subjects = match teleport.subject {
                TeleportSubject::Actor => vec![actor_id.to_string()],
                TeleportSubject::Target => target_ids.to_vec(),
            };
            if subjects.is_empty() {
                return Err(EngineError::Illegal("a teleport of its target needs a target".into()));
            }
            for subject in subjects {
                let i = index_of(state, &subject)?;
                if state.settings.teleport_near {
                    let mut freed = state.combatants[i].engagement.clone();
                    freed.extend(state.combatants.iter().filter(|c| c.engagement.contains(&subject)).map(|c| c.id.clone()));
                    for other in freed {
                        if let Some(band) = state.combatants[i].ranges.get_mut(&other) {
                            *band = RangeBand::Near;
                        }
                        if let Some(band) = state.combatants.iter_mut().find(|c| c.id == other).and_then(|c| c.ranges.get_mut(&subject)) {
                            *band = RangeBand::Near;
                        }
                    }
                }
                state.combatants[i].engagement.clear();
                for c in &mut state.combatants {
                    c.engagement.retain(|id| id != &subject);
                }
                events.push(event("teleport", format!("{subject} teleports up to {} feet", teleport.range), actor_id, &subject));
                zone::after_change(state, stream, &[subject.as_str()], &[subject.as_str()], events)?;
            }
        }
        Effect::MoveThenAttack(movement) => {
            let i = index_of(state, actor_id)?;
            if !movement_affordable(state, i, movement.move_feet) {
                return Err(EngineError::Illegal(MOVEMENT_UNAFFORDABLE.into()));
            }
            state.combatants[i].action_economy.movement_used_feet += movement.move_feet;
            resolve_nested_action(state, stream, actor_id, &movement.attack_id, target_ids, events)?;
        }
        Effect::ChooseOne(_) => return Err(EngineError::Invalid("an effect choice reached resolution with no option picked".into())),
        Effect::Multiattack(multi) => {
            resolve_multiattack_steps(state, stream, actor_id, multi.steps, target_ids, events)?;
        }
        Effect::UseAction(use_action) => {
            resolve_nested_action(state, stream, actor_id, &use_action.action_id, target_ids, events)?;
        }
        Effect::Cast(cast) => {
            events.push(event("cast", format!("{} casts {}", actor_id, cast.spell_id), actor_id, actor_id));
            cast_spell(state, stream, actor_id, &cast, target_ids, events)?;
        }
        Effect::RollModifier(_) | Effect::NoProvoke | Effect::SeeInvisible => {}
        Effect::BreakConcentration => {
            for id in target_ids {
                break_concentration(state, stream, id, events)?;
            }
        }
        Effect::CounterSpell(counter) => {
            for target_id in target_ids {
                if !save_succeeds(state, stream, actor_id, target_id, Ability::Con, counter.dc, events)? {
                    let spell = state.reactions.casting.clone().unwrap_or_else(|| "the spell".into());
                    events.push(event("spell_countered", format!("{target_id}'s {spell} is countered by {actor_id} (slot not expended)"), actor_id, target_id));
                    state.reactions.countered = true;
                }
            }
        }
        Effect::Summon(summon) => resolve_summon(state, actor_id, &summon, events)?,
        Effect::Disengage => events.push(set_disengaged(state, actor_id, None)?),
        Effect::Area(area) => {
            events.push(event("area", format!("{} creates an area effect", actor_id), actor_id, actor_id));
            let count = area.target_count.map_or(target_ids.len(), |n| n.max(1) as usize);
            let hit: Vec<String> = target_ids.iter().take(count).cloned().collect();
            resolve_effect(state, stream, actor_id, *area.effect, &hit, events)?;
        }
        Effect::Zone(_) => return Err(EngineError::Invalid("a zone resolves only as a top-level effect of a spell".into())),
        Effect::HitPointBands(bands) => {
            for target_id in target_ids {
                let target = &state.combatants[index_of(state, target_id)?];
                if matches!(target.end_state, EndState::Dead | EndState::Vanished) {
                    continue;
                }
                for effect in bands.applying(target.hp).to_vec() {
                    resolve_effect(state, stream, actor_id, effect, std::slice::from_ref(target_id), events)?;
                }
            }
        }
        Effect::Dies => {
            for target_id in target_ids {
                die_outright(state, stream, target_id, events)?;
            }
        }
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
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let target = state.combatants[index_of(state, target_id)?].clone();
    let block = stat_block(state, &target)?;
    let modifier = block.saving_throws.get(&ability).copied()
        .unwrap_or_else(|| block.ability_scores.modifier(ability))
        + save_modifier(state, &target, ability);
    if let Some(message) = automatic_save_failure(&target, ability) {
        events.push(event("save", message, actor_id, target_id));
        return Ok(false);
    }
    let (roll, note) = save_d20(state, stream, target_id, ability)?;
    let (die, die_note) = save_dice(state, stream, target_id, ability)?;
    let modifier = modifier + die;
    let success = roll as i32 + modifier >= dc;
    let marked = state.player_dice.all_entered_since(target_id);
    events.push(EngineEvent {
        kind: "save".into(),
        message: format!("{target_id} {} the save{note}{die_note}", if success { "passes" } else { "fails" }),
        actor_id: Some(actor_id.into()),
        target_id: Some(target_id.into()),
        roll: Some(roll),
        total: Some(roll as i32 + modifier),
        damage: None,
        player_dice: marked,
    });
    Ok(success)
}

pub(super) fn resolve_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    target_id: &str,
    save: &crate::effect::SavingThrow,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let target = state.combatants[index_of(state, target_id)?].clone();
    let creature_type = stat_block(state, &target)?.creature_type.clone();
    if !save.reaches(&creature_type) {
        events.push(event("no_effect", format!("{target_id} is {creature_type}, which this effect does not reach"), actor_id, target_id));
        return Ok(());
    }
    let success = save_succeeds(state, stream, actor_id, target_id, save.ability, save.dc, events)?;
    note_roll(state, actor_id, target_id, DelayTrigger::FailedSave, !success);
    if !success {
        for effect in &save.on_failure {
            let mut effect = effect.clone();
            if state.settings.repeat_saves {
                bind_repeat_dc(&mut effect, save.dc);
            }
            bind_escape_dc(&mut effect, save.dc);
            resolve_effect(state, stream, actor_id, effect, &[target_id.to_string()], events)?;
        }
        record_repeat_damage(state, actor_id, target_id, save);
        record_save_count(state, actor_id, target_id, save);
        for damage in save.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
            let amount = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, amount, damage.damage_type);
            let marked = state.player_dice.all_entered_since(actor_id);
            apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
        }
    } else if save.no_damage_on_success {
        // no damage on success
    } else if save.half_on_success {
        for damage in save.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
            let rolled = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, rolled, damage.damage_type) / 2;
            let marked = state.player_dice.all_entered_since(actor_id);
            apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
        }
    } else {
        for damage in save.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
            let amount = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, amount, damage.damage_type);
            let marked = state.player_dice.all_entered_since(actor_id);
            apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
        }
    }
    Ok(())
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
                for _ in 0..count {
                    resolve_multiattack_slot(state, stream, actor_id, &action_id, cast.as_ref(), target_ids, events)?;
                }
            }
            MultiattackStep::Choice { options, pick } => {
                // Phase 1 default: pick the first `pick` distinct options deterministically.
                // Live mode will later pause with a pending prompt for these picks; the batch
                // tactics policy will supply them as part of its plan. When that lands, the
                // engine will use those picks instead of this deterministic fallback.
                let pick = pick.min(options.len() as u32);
                let chosen: Vec<usize> = match state.player_dice.picks.pop_front() {
                    Some(indexes) => indexes.into_iter().filter(|i| *i < options.len()).take(pick as usize).collect(),
                    None => (0..pick as usize).collect(),
                };
                for opt in chosen.into_iter().map(|i| options[i].clone()) {
                    let label = opt.cast.as_ref().map_or(opt.action_id.as_str(), |c| c.spell_id.as_str());
                    events.push(multiattack_choice_event(actor_id, label));
                    for _ in 0..opt.count {
                        resolve_multiattack_slot(state, stream, actor_id, &opt.action_id, opt.cast.as_ref(), target_ids, events)?;
                    }
                }
            }
            MultiattackStep::Alternatives { sets } => {
                // Same deterministic fallback as `Choice`: the first set, until live prompts
                // and the batch tactics policy supply the pick.
                let index = state.player_dice.picks.pop_front().and_then(|v| v.first().copied()).unwrap_or(0);
                let Some(set) = sets.into_iter().nth(index) else { continue };
                events.push(multiattack_choice_event(actor_id, &format!("alternative {}", index + 1)));
                resolve_multiattack_steps(state, stream, actor_id, set, target_ids, events)?;
            }
        }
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
    let Some(cast) = cast else {
        return resolve_nested_action(state, stream, actor_id, action_id, target_ids, events);
    };
    let i = index_of(state, actor_id)?;
    if !stat_block(state, &state.combatants[i])?.actions.iter().any(|a| a.id == action_id) {
        return Err(EngineError::NotFound(format!("action {action_id} not found")));
    }
    resolve_effect(state, stream, actor_id, Effect::Cast(cast.clone()), target_ids, events)
}

/// Batch fights let the remaining attacks of a multiattack move to a living opponent once the
/// chosen target is down. Live mode leaves the choice to the caller.
pub(super) fn retarget_if_down(state: &EncounterState, actor_id: &str, target_id: &str) -> String {
    if !state.player_dice.retarget_downed {
        return target_id.to_string();
    }
    let down = |c: &Combatant| c.end_state != EndState::Active;
    let Ok(t) = index_of(state, target_id) else { return target_id.to_string() };
    if !down(&state.combatants[t]) {
        return target_id.to_string();
    }
    let Some(actor_side) = state.combatants.iter().find(|c| c.id == actor_id).map(|c| c.side_id.clone()) else {
        return target_id.to_string();
    };
    state
        .combatants
        .iter()
        .find(|c| c.side_id != actor_side && !down(c))
        .map_or_else(|| target_id.to_string(), |c| c.id.clone())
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
    let effects = match &state.choice {
        Some(id) => crate::effect::splice(&action.effects, id),
        None => action.effects,
    };
    for effect in effects {
        resolve_effect(state, stream, actor_id, effect, target_ids, events)?;
    }
    Ok(())
}
