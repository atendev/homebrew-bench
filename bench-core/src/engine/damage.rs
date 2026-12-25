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
    let mut drops = state.combatants[i].hp <= 0 && state.combatants[i].end_state == EndState::Active;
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
    if drops && spend_ward(state, stream, target_id, Some(1), events)? {
        drops = false;
    }
    if hooks::on_damage(state, stream, &DamageCtx { i, target_id, amount, remaining, drops, source_id }, events)? {
        return Ok(());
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

/// The `drop_to_zero` effect: not damage, so no resistance, massive damage, death save failure or
/// anything that ends on damage. Temporary Hit Points stay.
pub(super) fn drop_to_zero(state: &mut EncounterState, stream: &mut Stream, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    if state.combatants[i].end_state != EndState::Active {
        return Ok(());
    }
    if spend_ward(state, stream, target_id, Some(1), events)? {
        return Ok(());
    }
    state.combatants[i].hp = 0;
    events.push(event("drop_to_zero", format!("{target_id} drops to 0 Hit Points"), target_id, target_id));
    if state.combatants[i].summon.is_some() {
        return vanish(state, stream, target_id, format!("{target_id} vanishes (it drops to 0 hit points)"), events);
    }
    fall_at_zero(state, stream, i, target_id, events)
}

/// Spends one ward on `target_id`, if it has one, setting its Hit Points to `left_at` before the
/// ward's `on_end` fires.
fn spend_ward(state: &mut EncounterState, stream: &mut Stream, target_id: &str, left_at: Option<i32>, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    let Some(ward) = state.ward_on(target_id) else { return Ok(false) };
    let at = state.active_modifiers.iter().position(|m| std::ptr::eq(m, ward)).expect("the ward is an active modifier");
    let ward = state.active_modifiers.remove(at);
    if let Some(hp) = left_at {
        let i = index_of(state, target_id)?;
        state.combatants[i].hp = hp;
    }
    let what = ward.source_ability.as_deref().unwrap_or("a ward");
    events.push(event("death_ward", format!("{what} spares {target_id}"), target_id, target_id));
    fire_on_end(state, stream, vec![ward], events)?;
    Ok(true)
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
    if matches!(state.combatants[i].end_state, EndState::Dead | EndState::Vanished) || spend_ward(state, stream, target_id, None, events)? {
        return Ok(());
    }
    let target = &mut state.combatants[i];
    target.hp = 0;
    target.temp_hp = 0;
    if hooks::on_dies_outright(state, stream, i, target_id, events)? {
        return Ok(());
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

pub(super) fn adjust_damage(state: &EncounterState, target: &Combatant, amount: i32, damage_type: DamageType) -> i32 {
    let block = stat_block(state, target).expect("combatant references a stat block");
    rules::adjust_damage(block, damage_type, amount)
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

/// Runs `resolve` as `user`'s use of `ability_id`, so its saves read and write that ability's
/// immunity records, and puts the outer ability back however it ends.
pub(super) fn in_ability<T>(state: &mut EncounterState, user: &str, ability_id: &str, resolve: impl FnOnce(&mut EncounterState) -> T) -> T {
    let outer = state.resolving.replace((user.to_string(), ability_id.to_string()));
    let magic = ability_magic(state, user, ability_id);
    let resolved = in_magic(state, magic, resolve);
    state.resolving = outer;
    resolved
}

/// The magic of the ability `user`'s stat block lists as `ability_id`.
pub(super) fn ability_magic(state: &EncounterState, user: &str, ability_id: &str) -> Magic {
    let Ok(i) = index_of(state, user) else { return Magic::None };
    let Ok(block) = stat_block(state, &state.combatants[i]) else { return Magic::None };
    block.abilities().find(|a| a.id == ability_id).map_or(Magic::None, Magic::of)
}

/// The magic a stored instance's later effects carry.
pub(super) fn stored_magic(magical: Option<bool>, source_spell: Option<&str>) -> Magic {
    match (magical, source_spell) {
        (Some(true), Some(_)) => Magic::Spell,
        (Some(true), None) => Magic::Other,
        _ => Magic::None,
    }
}

/// Runs `resolve` with `magic` as the current resolution's.
pub(super) fn in_magic<T>(state: &mut EncounterState, magic: Magic, resolve: impl FnOnce(&mut EncounterState) -> T) -> T {
    let outer = std::mem::replace(&mut state.magic, magic);
    let resolved = resolve(state);
    state.magic = outer;
    resolved
}

/// Runs `resolve` as one resolution: a spell's when `by_spell`, with no creature yet marked.
pub(super) fn in_resolution<T>(state: &mut EncounterState, by_spell: bool, magic: Magic, spell_id: Option<&str>, resolve: impl FnOnce(&mut EncounterState) -> T) -> T {
    let was_spell = std::mem::replace(&mut state.by_spell, by_spell);
    let was_id = std::mem::replace(&mut state.source_spell, spell_id.map(Into::into));
    let was_marked = std::mem::take(&mut state.spell_marked);
    let resolved = in_magic(state, magic, resolve);
    state.by_spell = was_spell;
    state.source_spell = was_id;
    state.spell_marked = was_marked;
    resolved
}

/// What `owner`'s `spell_damage` marks add to the `amount` of damage a spell deals `target_id`
/// without an attack roll (ADR 0031): nothing outside a spell, when the amount is 0, or once a mark
/// has fired on this target in this resolution.
pub(super) fn spell_mark_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    owner: &str,
    target_id: &str,
    amount: i32,
    events: &mut Vec<EngineEvent>,
) -> Result<i32, EngineError> {
    if !state.by_spell || amount <= 0 || state.spell_marked.iter().any(|id| id == target_id) {
        return Ok(0);
    }
    let marks: Vec<(String, DamageType, Option<String>)> = state
        .modifiers_on(target_id)
        .filter(|m| m.source.as_deref() == Some(owner))
        .filter_map(|m| match &m.target {
            ModifierTarget::ExtraDamage { dice, damage_type, spell_damage: true, .. } => Some((dice.clone(), *damage_type, m.source_ability.clone())),
            _ => None,
        })
        .collect();
    if marks.is_empty() {
        return Ok(0);
    }
    state.spell_marked.push(target_id.into());
    let target = state.combatants[index_of(state, target_id)?].clone();
    let mut total = 0;
    for (dice, damage_type, name) in marks {
        let added = adjusted_damage_roll(state, stream, owner, &target, &dice, 0, false, damage_type)?.max(0);
        total += added;
        let name = name.as_deref().unwrap_or("a damage rider");
        events.push(event("rider", format!("{name} adds {added} {damage_type:?} damage to {owner}'s spell on {target_id}"), owner, target_id));
    }
    Ok(total)
}

/// Rolls and adjusts each damage in `damages` that applies to `target` and applies their sum as one
/// damage event; before the `DamageEvents` rules vintage each entry is its own event. `half` halves
/// each adjusted amount.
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
    let one_event = state.settings.rules_vintage >= RulesVintage::DamageEvents;
    let mut total = None;
    for damage in damages.iter().filter(|d| damage_applies(target, owner, d)) {
        let mut amount = adjusted_damage_roll(state, stream, owner, target, &damage.dice, damage.modifier, false, damage.damage_type)?;
        if half {
            amount /= 2;
        }
        if one_event {
            *total.get_or_insert(0) += amount.max(0);
        } else {
            amount += spell_mark_damage(state, stream, owner, target_id, amount, events)?;
            let marked = state.player_dice.all_entered_since(owner);
            apply_damage(state, stream, target_id, amount, Some(owner), marked, false, events)?;
        }
    }
    if let Some(mut total) = total {
        total += spell_mark_damage(state, stream, owner, target_id, total, events)?;
        let marked = state.player_dice.all_entered_since(owner);
        apply_damage(state, stream, target_id, total, Some(owner), marked, false, events)?;
    }
    Ok(())
}
