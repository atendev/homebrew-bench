//! How a spell's scaling rules change its effects at a higher slot (ADR 0014). Plain spell data, so the loader can check a spell without the engine.

use super::{Scaling, SpellEffect};
use crate::effect::{Effect, ModifierTarget};
use crate::rules_vintage::RulesVintage;
use crate::stat_block::DamageType;

/// The effects a spell resolves at `cast_level`, with each scaling rule applied once
/// per level above the spell's own (ADR 0014).
pub(crate) fn scaled_effects(
    spell: &SpellEffect,
    cast_level: u8,
    vintage: RulesVintage,
) -> Result<Vec<Effect>, String> {
    let steps = u32::from(cast_level.saturating_sub(spell.level));
    let mut effects = spell.effects.clone();
    if steps == 0 {
        return Ok(effects);
    }
    for rule in &spell.scaling {
        let Some(index) = rule.effect_index else { continue };
        let effect = effects.get_mut(index).ok_or_else(|| missing_effect(spell, index))?;
        scale(spell, effect, &rule.per_slot, steps, vintage)?;
    }
    for rule in &spell.scaling {
        if let (Scaling::ExtraEffects { count }, Some(index)) = (&rule.per_slot, rule.effect_index) {
            let copy = effects.get(index).cloned().ok_or_else(|| missing_effect(spell, index))?;
            effects.extend(std::iter::repeat(copy).take((count * steps) as usize));
        }
    }
    Ok(effects)
}

pub(crate) fn missing_effect(spell: &SpellEffect, index: usize) -> String {
    format!("{} scaling names missing effect {index}", spell.id)
}

pub(crate) fn scale(
    spell: &SpellEffect,
    effect: &mut Effect,
    per_slot: &Scaling,
    steps: u32,
    vintage: RulesVintage,
) -> Result<(), String> {
    match per_slot {
        Scaling::ExtraDice { dice, damage_type } => add_dice(effect, dice, *damage_type, steps, vintage)
            .ok_or_else(|| format!("{} cannot add {dice} to an effect", spell.id))?,
        Scaling::ExtraModifier { amount } => {
            add_modifier(effect, amount * steps as i32, vintage);
        }
        Scaling::ExtraTargets { count } => add_targets(effect, count * steps),
        Scaling::ExtraEffects { .. } => {}
    }
    Ok(())
}

pub(crate) fn grow_dice(base: &str, extra: &str, times: u32) -> Option<String> {
    let (count, sides) = crate::effect::parse_dice(base)?;
    let (more, extra_sides) = crate::effect::parse_dice(extra)?;
    (sides == extra_sides).then(|| format!("{}d{sides}", count + more * times))
}

/// Grows the dice of `effect` and of every effect below it that a cast scales; `None` when none has
/// dice to grow.
pub(crate) fn add_dice(
    effect: &mut Effect,
    dice: &str,
    damage_type: Option<DamageType>,
    times: u32,
    vintage: RulesVintage,
) -> Option<()> {
    add_dice_at(effect, true, dice, damage_type, times, vintage)
}

/// `named` holds for the effect the rule names and for what its area or zone wraps.
fn add_dice_at(
    effect: &mut Effect,
    named: bool,
    dice: &str,
    damage_type: Option<DamageType>,
    times: u32,
    vintage: RulesVintage,
) -> Option<()> {
    let own = add_own_dice(effect, named, dice, damage_type, times, vintage);
    let named = named && matches!(effect, Effect::Area(_) | Effect::Zone(_));
    effect
        .cast_children_mut(vintage)
        .into_iter()
        .fold(own, |grown, child| add_dice_at(child, named, dice, damage_type, times, vintage).or(grown))
}

fn add_own_dice(
    effect: &mut Effect,
    named: bool,
    dice: &str,
    damage_type: Option<DamageType>,
    times: u32,
    vintage: RulesVintage,
) -> Option<()> {
    let typed_upcast = vintage >= RulesVintage::TypedUpcast;
    let only_its_type = typed_upcast && damage_type.is_some();
    let of_type = |d: &crate::effect::Damage| Some(d.damage_type) == damage_type;
    let pick = |damage: &mut Vec<crate::effect::Damage>| -> Option<()> {
        let index = match damage.iter().position(of_type) {
            Some(index) => index,
            None if only_its_type => return None,
            None => 0,
        };
        let entry = damage.get_mut(index)?;
        entry.dice = grow_dice(&entry.dice, dice, times)?;
        Some(())
    };
    match effect {
        Effect::Attack(a) => pick(&mut a.damage),
        Effect::SavingThrow(s) => {
            let landing = pick(&mut s.damage);
            let repeat = pick(&mut s.repeat_damage);
            landing.or(repeat)
        }
        Effect::Damage(d) => {
            let entry = match d.plus.iter().position(of_type) {
                Some(index) if !of_type(&d.first) => &mut d.plus[index],
                None if only_its_type && !of_type(&d.first) => return None,
                _ => &mut d.first,
            };
            entry.dice = grow_dice(&entry.dice, dice, times)?;
            Some(())
        }
        Effect::Heal(_) | Effect::TempHp(_) if only_its_type => None,
        Effect::Heal(h) => {
            h.dice = Some(match &h.dice {
                Some(base) => grow_dice(base, dice, times)?,
                None if typed_upcast && !named => return None,
                None => grow_dice(dice, dice, times - 1)?,
            });
            Some(())
        }
        Effect::TempHp(t) => {
            t.dice = grow_dice(&t.dice, dice, times)?;
            Some(())
        }
        Effect::TimedModifier(m) => match &mut m.target {
            ModifierTarget::ExtraDamage { dice: rider, damage_type: kind, .. } if damage_type.map_or(true, |t| t == *kind) => {
                *rider = grow_dice(rider, dice, times)?;
                Some(())
            }
            _ => None,
        },
        _ => None,
    }
}

/// Adds `amount` to `effect` and to every effect below it that a cast scales; false when nothing
/// there takes a modifier.
pub(crate) fn add_modifier(effect: &mut Effect, amount: i32, vintage: RulesVintage) -> bool {
    let own = match effect {
        Effect::Heal(h) => {
            h.modifier += amount;
            true
        }
        Effect::TempHp(t) => {
            t.modifier += amount;
            true
        }
        Effect::Damage(d) => {
            d.first.modifier += amount;
            true
        }
        Effect::Attack(crate::effect::Attack { damage, .. })
        | Effect::SavingThrow(crate::effect::SavingThrow { damage, .. }) => {
            damage.first_mut().map(|first| first.modifier += amount).is_some()
        }
        _ => false,
    };
    effect
        .cast_children_mut(vintage)
        .into_iter()
        .fold(own, |reached, child| add_modifier(child, amount, vintage) | reached)
}

pub(crate) fn add_targets(effect: &mut Effect, count: u32) {
    match effect {
        Effect::Attack(a) => a.target_count += count,
        Effect::Area(area) => {
            if let Some(n) = area.target_count.as_mut() {
                *n += count;
            }
        }
        _ => {}
    }
}

pub(crate) fn target_cap(spell: &SpellEffect, level: u8) -> Option<u32> {
    let steps = u32::from(level.saturating_sub(spell.level));
    let per_slot: u32 = spell
        .scaling
        .iter()
        .filter(|r| spell.raises_cap(r))
        .filter_map(|r| match r.per_slot {
            Scaling::ExtraTargets { count } => Some(count),
            _ => None,
        })
        .sum();
    spell.target_count.map(|cap| cap.saturating_add(per_slot.saturating_mul(steps)))
}
