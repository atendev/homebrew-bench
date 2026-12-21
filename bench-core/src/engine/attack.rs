//! Attack helpers: the damage riders a hit carries (ADR 0031).

use super::*;

/// A damage rider that a hit carries: the dice, their type, and the ability that made it.
pub(super) struct HitRider {
    pub(super) dice: String,
    pub(super) damage_type: DamageType,
    pub(super) name: Option<String>,
}

/// The damage riders on a hit by `actor_id` on `target_id` (ADR 0031), in the order they roll:
/// marks the target carries from `actor_id`, then riders `actor_id` carries. Only an attack roll
/// the rider's filter matches carries one.
pub(super) fn hit_riders(state: &EncounterState, actor_id: &str, target_id: &str, attack: &Attack, engaged: bool) -> Vec<HitRider> {
    let carried = |bearer: &str, wanted: RiderFrom, from_actor: bool| -> Vec<HitRider> {
        state
            .modifiers_on(bearer)
            .filter(|m| !from_actor || m.source.as_deref() == Some(actor_id))
            .filter_map(|m| match &m.target {
                ModifierTarget::ExtraDamage { dice, damage_type, from, attack: filter }
                    if *from == wanted && filter.matches_roll(attack, state.by_spell, engaged) =>
                {
                    Some(HitRider { dice: dice.clone(), damage_type: *damage_type, name: m.source_ability.clone() })
                }
                _ => None,
            })
            .collect()
    };
    let mut riders = carried(target_id, RiderFrom::Source, true);
    riders.extend(carried(actor_id, RiderFrom::Bearer, false));
    riders
}

pub(super) fn resolve_attack(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    attack: crate::effect::Attack,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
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
            ..Default::default()
        });
        if hit && state.settings.reaction_windows {
            let trigger = WindowTrigger::Hit { attacker_id: actor_id.into(), total, ac, critical };
            if let Some(window) = hit_window(state, target_index, &attack, trigger) {
                let answer = ask(state, window.clone(), events);
                if let Some(ReactionAnswer::Take(id)) = answer {
                    let name = take_reaction(state, stream, &window, &id, actor_id, "hit", None, events)?;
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
                        ..Default::default()
                    });
                    push_agent_clauses(state, target_id, &id, &name, actor_id, events)?;
                }
            }
        }
        note_roll(state, actor_id, target_id, DelayTrigger::Hit, hit);
        if hit {
            let mut damage = 0;
            for die in attack.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
                damage += adjusted_damage_roll(state, stream, actor_id, &target, &die.dice, die.modifier, critical, die.damage_type)?;
            }
            let engaged = Within::Held.reaches(&actor, &target);
            for rider in hit_riders(state, actor_id, &target.id, &attack, engaged) {
                let amount = adjusted_damage_roll(state, stream, actor_id, &target, &rider.dice, 0, critical, rider.damage_type)?;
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
    Ok(())
}
