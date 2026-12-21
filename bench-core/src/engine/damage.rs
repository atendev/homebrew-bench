use super::*;

pub(crate) fn apply_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    target_id: &str,
    amount: i32,
    source_id: Option<&str>,
    marked: bool,
    critical: bool,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    let down = matches!(state.combatants[i].end_state, EndState::Unconscious | EndState::Stable);
    if down && amount > 0 {
        return damage_while_down(state, stream, i, target_id, amount, source_id, marked, critical, events);
    }
    if amount > 0 {
        wake_on_damage(state, stream, i, target_id, events)?;
    }
    let remaining = soak_temp_hp(&mut state.combatants[i], amount.max(0));
    state.combatants[i].hp -= remaining;
    let drops = state.combatants[i].hp <= 0 && state.combatants[i].end_state == EndState::Active;
    if amount > 0 {
        events.push(EngineEvent {
            kind: "damage".into(),
            message: format!("{target_id} takes {amount} damage"),
            actor_id: source_id.map(|s| s.into()),
            target_id: Some(target_id.into()),
            roll: None,
            total: None,
            damage: Some(amount),
            player_dice: marked,
            ..Default::default()
        });
    }
    if remaining > 0 && !drops && is_concentrating(&state.combatants[i]) {
        concentration_check(state, stream, i, target_id, remaining, source_id, events)?;
    }
    if drops && state.combatants[i].summon.is_some() {
        return vanish(state, stream, target_id, "it drops to 0 hit points", events);
    }
    if drops {
        fall_at_zero(state, stream, i, target_id, events)?;
    }
    Ok(())
}

/// A hit on a combatant that is already down: temporary Hit Points soak it, a massive hit kills, anything
/// else is a death save failure.
#[allow(clippy::too_many_arguments)]
fn damage_while_down(
    state: &mut EncounterState,
    stream: &mut Stream,
    i: usize,
    target_id: &str,
    amount: i32,
    source_id: Option<&str>,
    marked: bool,
    critical: bool,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    if state.combatants[i].end_state == EndState::Stable {
        state.combatants[i].end_state = EndState::Unconscious;
        events.push(event("destabilize", format!("{target_id} is no longer stable"), source_id.unwrap_or(target_id), target_id));
    }
    let remaining = soak_temp_hp(&mut state.combatants[i], amount);
    events.push(EngineEvent {
        kind: "damage".into(),
        message: format!("{target_id} takes {amount} damage while down"),
        actor_id: source_id.map(|s| s.into()),
        target_id: Some(target_id.into()),
        roll: None,
        total: None,
        damage: Some(amount),
        player_dice: marked,
        ..Default::default()
    });
    if remaining >= state.combatants[i].max_hp {
        return die_from_massive_damage(state, stream, target_id, events);
    }
    let failures = if critical { 2 } else { 1 };
    state.combatants[i].death_saves.failures += failures;
    events.push(event("death_save", format!("{target_id} suffers {failures} death save failure(s) from the hit"), source_id.unwrap_or(target_id), target_id));
    if state.combatants[i].death_saves.failures >= 3 {
        state.combatants[i].end_state = EndState::Dead;
        events.push(event("dies", format!("{target_id} dies"), target_id, target_id));
        vanish_summons(state, stream, target_id, None, events)?;
    }
    Ok(())
}

/// Damage ends the conditions and timed modifiers that end on damage.
fn wake_on_damage(state: &mut EncounterState, stream: &mut Stream, i: usize, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let before = state.combatants[i].conditions.len();
    state.combatants[i].conditions.retain(|c| !c.ends_on_damage);
    let ended = take_modifiers(state, |m| m.ends_on_damage && m.bearer() == Some(target_id));
    if state.combatants[i].conditions.len() < before {
        events.push(event("condition_expire", format!("{target_id} is roused by the damage"), target_id, target_id));
    } else if !ended.is_empty() {
        events.push(event("modifier_expire", format!("the damage ends a timed modifier on {target_id}"), target_id, target_id));
    }
    fire_on_end(state, stream, ended, events)?;
    Ok(())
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
    // Constitution save DC = max(10, damage / 2) to maintain concentration
    let dc = (remaining / 2).max(10);
    let modifier = lasting_save_modifier(state, &state.combatants[i], Ability::Con)?;
    let save = roll_save(state, stream, target_id, Ability::Con, modifier)?;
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
    if !success {
        break_concentration(state, stream, target_id, events)?;
    }
    Ok(())
}

/// What a combatant that drops to 0 Hit Points becomes: dead, unconscious or gone, and what that ends.
fn fall_at_zero(state: &mut EncounterState, stream: &mut Stream, i: usize, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let dying = stat_block(state, &state.combatants[i])?.dying;
    if dying && -state.combatants[i].hp >= state.combatants[i].max_hp {
        return die_from_massive_damage(state, stream, target_id, events);
    } else if dying {
        state.combatants[i].hp = 0;
        state.combatants[i].end_state = EndState::Unconscious;
        state.combatants[i].death_saves = DeathSaves::default();
        events.push(event("unconscious", format!("{target_id} falls unconscious"), target_id, target_id));
    } else {
        state.combatants[i].end_state = EndState::Dead;
        events.push(event("dies", format!("{target_id} dies"), target_id, target_id));
    }
    break_concentration(state, stream, target_id, events)?;
    if state.combatants[i].end_state == EndState::Dead {
        vanish_summons(state, stream, target_id, None, events)?;
    }
    Ok(())
}

pub(super) fn soak_temp_hp(c: &mut Combatant, amount: i32) -> i32 {
    let absorbed = amount.min(c.temp_hp);
    c.temp_hp -= absorbed;
    amount - absorbed
}

pub(super) fn die_from_massive_damage(state: &mut EncounterState, stream: &mut Stream, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    end_life(state, stream, target_id, format!("{target_id} dies from massive damage"), events)
}

/// The `dies` effect: not damage, so no resistance, massive damage or death saves.
pub(super) fn die_outright(state: &mut EncounterState, stream: &mut Stream, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    let target = &mut state.combatants[i];
    if matches!(target.end_state, EndState::Dead | EndState::Vanished) {
        return Ok(());
    }
    target.hp = 0;
    target.temp_hp = 0;
    if target.summon.is_some() {
        return vanish(state, stream, target_id, "it dies", events);
    }
    end_life(state, stream, target_id, format!("{target_id} dies"), events)
}

fn end_life(state: &mut EncounterState, stream: &mut Stream, target_id: &str, message: String, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    state.combatants[i].end_state = EndState::Dead;
    events.push(event("dies", message, target_id, target_id));
    break_concentration(state, stream, target_id, events)?;
    vanish_summons(state, stream, target_id, None, events)
}

/// Whether a damage entry applies to this target: unconditional entries always do, gated entries need the
/// condition on the target (and, for `if_target_from_actor`, applied by the damaging creature).
pub(super) fn damage_applies(target: &Combatant, actor_id: &str, damage: &crate::effect::Damage) -> bool {
    match damage.if_target {
        None => true,
        Some(condition) => target.conditions.iter().any(|c| {
            c.condition == condition && (!damage.if_target_from_actor || c.source.as_deref() == Some(actor_id))
        }),
    }
}

pub(super) fn adjust_damage(state: &EncounterState, target: &Combatant, amount: i32, damage_type: DamageType) -> i32 {
    let block = stat_block(state, target).expect("combatant references a stat block");
    if block.damage_immunities.contains(&damage_type) { 0 }
    else if block.damage_vulnerabilities.contains(&damage_type) { amount * 2 }
    else if block.damage_resistances.contains(&damage_type) { amount / 2 }
    else { amount }
}

/// Rolls `dice` plus `modifier`, adds a second roll of `dice` on a critical hit, and returns the amount after the target's resistances.
pub(super) fn adjusted_damage_roll(
    state: &mut EncounterState,
    stream: &mut Stream,
    owner: &str,
    target: &Combatant,
    dice: &str,
    modifier: i32,
    critical: bool,
    damage_type: DamageType,
) -> Result<i32, EngineError> {
    let mut amount = roll_dice(state, stream, owner, dice)? as i32 + modifier;
    if critical {
        amount += roll_dice(state, stream, owner, dice)? as i32;
    }
    Ok(adjust_damage(state, target, amount, damage_type))
}

/// Rolls, adjusts and applies each damage in `damages` that applies to `target`, one at a time. `half` halves each adjusted amount.
pub(super) fn deal_damage_list(
    state: &mut EncounterState,
    stream: &mut Stream,
    owner: &str,
    target_id: &str,
    target: &Combatant,
    damages: &[crate::effect::Damage],
    half: bool,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for damage in damages.iter().filter(|d| damage_applies(target, owner, d)) {
        let mut amount = adjusted_damage_roll(state, stream, owner, target, &damage.dice, damage.modifier, false, damage.damage_type)?;
        if half {
            amount /= 2;
        }
        let marked = state.player_dice.all_entered_since(owner);
        apply_damage(state, stream, target_id, amount, Some(owner), marked, false, events)?;
    }
    Ok(())
}
