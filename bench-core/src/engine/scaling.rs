use super::*;
use crate::rules_vintage::RulesVintage;
use crate::spell::scaling as spell_scaling;
pub(super) use spell_scaling::target_cap;
#[cfg(test)]
pub(super) use spell_scaling::{add_dice, add_modifier};

/// The level a cast resolves at: its slot level, or the spell's own level when it names none.
pub fn cast_level(
    spell: &crate::spell::SpellEffect,
    cast: &crate::effect::Cast,
) -> Result<u8, EngineError> {
    match cast.slot_level {
        None => Ok(spell.level),
        Some(_) if spell.level == 0 => Err(EngineError::Invalid(format!(
            "{} is a cantrip and takes no spell slot",
            spell.id
        ))),
        Some(slot) if slot < spell.level => Err(EngineError::Invalid(format!(
            "{} is a level {} spell and cannot be cast with a level {slot} slot",
            spell.id, spell.level
        ))),
        Some(slot) => Ok(slot),
    }
}

/// Cast level of a cast the effects file may not hold; an unknown spell keeps its slot level.
pub fn cast_level_of(book: &SpellBook, cast: &crate::effect::Cast) -> Result<u8, EngineError> {
    match book.get(&cast.spell_id) {
        Some(spell) => cast_level(spell, cast),
        None => Ok(cast.slot_level.unwrap_or(0)),
    }
}

#[cfg(test)]
pub(super) fn scaled_effects(spell: &crate::spell::SpellEffect, cast_level: u8) -> Result<Vec<Effect>, EngineError> {
    spell_scaling::scaled_effects(spell, cast_level, RulesVintage::CURRENT).map_err(EngineError::Invalid)
}

/// The delayed effects of a cast at `level`, scaled by `delayed_index` rules and bound to the
/// caster as [`cast_effects`] binds the immediate ones.
pub fn cast_delayed(spell: &crate::spell::SpellEffect, level: u8, block: Option<&StatBlock>) -> Result<Vec<crate::spell::DelayedEffect>, EngineError> {
    cast_delayed_under(RulesVintage::CURRENT, spell, level, block)
}

/// [`cast_delayed`] as an encounter of `vintage` runs it.
pub(super) fn cast_delayed_under(vintage: RulesVintage, spell: &crate::spell::SpellEffect, level: u8, block: Option<&StatBlock>) -> Result<Vec<crate::spell::DelayedEffect>, EngineError> {
    let cantrip = spell.level == 0;
    let steps = u32::from(level.saturating_sub(spell.level));
    let mut delayed = spell.delayed.clone();
    if steps > 0 {
        for rule in &spell.scaling {
            let Some(index) = rule.delayed_index else { continue };
            let entry = delayed.get_mut(index).ok_or_else(|| EngineError::Invalid(spell_scaling::missing_effect(spell, index)))?;
            spell_scaling::scale(spell, &mut entry.effect, &rule.per_slot, steps, vintage).map_err(EngineError::Invalid)?;
        }
    }
    if let Some(ctx) = block.and_then(|b| cast_context(b, cantrip, level)) {
        for entry in &mut delayed {
            entry.effect = bind_effect(entry.effect.clone(), &ctx, cantrip, vintage);
        }
    }
    Ok(delayed)
}

pub(super) fn casts_in(block: &StatBlock) -> Vec<crate::effect::Cast> {
    block.casts()
}

/// Spell ids a stat block casts that the spell effects file does not hold. A cast
/// of one is logged but does nothing, so a batch names each one.
pub fn missing_spells(block: &StatBlock, book: &SpellBook) -> Vec<String> {
    let missing: std::collections::BTreeSet<String> = casts_in(block)
        .into_iter()
        .map(|c| c.spell_id)
        .filter(|id| !book.contains(id))
        .collect();
    missing.into_iter().collect()
}

/// Upcasts in a stat block whose spell has an `upcast_clause` the engine does not
/// apply: spell id, cast level and clause, once each.
pub fn unapplied_upcasts(block: &StatBlock, book: &SpellBook) -> Vec<(String, u8, String)> {
    let found: std::collections::BTreeSet<(String, u8, String)> = casts_in(block)
        .into_iter()
        .filter_map(|cast| {
            let spell = book.get(&cast.spell_id)?;
            let level = cast_level(spell, &cast).ok()?;
            let clause = spell
                .upcast_clause
                .clone()
                .filter(|_| level > spell.level)?;
            Some((cast.spell_id, level, clause))
        })
        .collect();
    found.into_iter().collect()
}

/// The [`cast_delayed`] effects of a stat block's cast, empty when the spell has none or is unknown.
pub fn bound_cast_delayed(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast) -> Vec<crate::spell::DelayedEffect> {
    book.get(&cast.spell_id)
        .and_then(|spell| cast_delayed(spell, cast_level(spell, cast).ok()?, Some(block)).ok())
        .unwrap_or_default()
}

/// Effects of a cast with the caster's numbers bound in, and whether the spell needs concentration.
pub fn bound_cast_effects(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast) -> Option<(Vec<Effect>, bool)> {
    let spell = book.get(&cast.spell_id)?;
    let effects = cast_effects(spell, cast_level(spell, cast).ok()?, Some(block)).ok()?.effects;
    Some((effects, spell.concentration))
}

/// What a cast at one level resolves: its effects, and the most target ids it takes when the
/// entry has a `target_count`.
pub struct ResolvedCast {
    pub effects: Vec<Effect>,
    pub target_cap: Option<u32>,
}

/// The effects a spell resolves at `level`, as a cast runs them: scaled per level above its own,
/// then bound to the caster's save DC, attack bonus and cantrip dice when `block` has a
/// `spellcasting` block.
pub fn cast_effects(spell: &crate::spell::SpellEffect, level: u8, block: Option<&StatBlock>) -> Result<ResolvedCast, EngineError> {
    cast_effects_under(RulesVintage::CURRENT, spell, level, block)
}

/// [`cast_effects`] as an encounter of `vintage` runs it.
pub(super) fn cast_effects_under(vintage: RulesVintage, spell: &crate::spell::SpellEffect, level: u8, block: Option<&StatBlock>) -> Result<ResolvedCast, EngineError> {
    let cantrip = spell.level == 0;
    let effects = spell_scaling::scaled_effects(spell, level, vintage).map_err(EngineError::Invalid)?;
    let effects = match block.and_then(|b| cast_context(b, cantrip, level)) {
        Some(ctx) => effects.into_iter().map(|e| bind_effect(e, &ctx, cantrip, vintage)).collect(),
        None => effects,
    };
    Ok(ResolvedCast { effects, target_cap: target_cap(spell, level) })
}

/// A cast of a capped spell takes 1 to its cap of target ids (ADR 0023).
pub(super) fn check_target_cap(actor_id: &str, spell: &crate::spell::SpellEffect, level: u8, given: usize) -> Result<(), EngineError> {
    if spell.target_count.is_none() {
        return Ok(());
    }
    let cast = cast_effects(spell, level, None)?;
    let count = TargetCount::of(&cast);
    if !count.accepts(given) {
        return Err(EngineError::Invalid(format!("{actor_id} casts {} at level {level}, which {count}; {given} given", spell.id)));
    }
    Ok(())
}

/// Spellcasting numbers a caster's stat block lends to the spells it casts.
pub(super) struct CastContext {
    pub(super) save_dc: i32,
    pub(super) attack_bonus: i32,
    pub(super) heal_bonus: i32,
    pub(super) dice_multiplier: u32,
    pub(super) level: u8,
    pub(super) proficiency_bonus: i32,
}

pub(super) fn cast_context(block: &StatBlock, cantrip: bool, level: u8) -> Option<CastContext> {
    let sc = block.spellcasting.as_ref()?;
    let dice_multiplier = match (cantrip, block.level) {
        (true, Some(l)) => 1 + u32::from(l >= 5) + u32::from(l >= 11) + u32::from(l >= 17),
        _ => 1,
    };
    Some(CastContext {
        save_dc: sc.save_dc,
        attack_bonus: sc.attack_bonus,
        heal_bonus: block.ability_scores.modifier(sc.ability),
        dice_multiplier,
        level,
        proficiency_bonus: block.proficiency_bonus,
    })
}

pub(super) fn scale_dice(expr: &str, multiplier: u32) -> String {
    if multiplier <= 1 {
        return expr.to_string();
    }
    match expr.split_once('d').and_then(|(n, rest)| n.parse::<u32>().ok().map(|n| (n, rest))) {
        Some((n, rest)) => format!("{}d{rest}", n * multiplier),
        None => expr.to_string(),
    }
}

pub(super) fn bind_effect(mut effect: Effect, ctx: &CastContext, cantrip_damage: bool, vintage: RulesVintage) -> Effect {
    bind_in_place(&mut effect, ctx, cantrip_damage, vintage);
    effect
}

fn bind_in_place(effect: &mut Effect, ctx: &CastContext, cantrip_damage: bool, vintage: RulesVintage) {
    let scale = |damage: &mut Vec<crate::effect::Damage>| {
        if cantrip_damage {
            for d in damage.iter_mut() {
                d.dice = scale_dice(&d.dice, ctx.dice_multiplier);
            }
        }
    };
    match effect {
        Effect::Attack(a) => {
            a.modifier += ctx.attack_bonus;
            scale(&mut a.damage);
        }
        Effect::SavingThrow(st) => {
            if st.dc == 0 {
                st.dc = ctx.save_dc;
            }
            scale(&mut st.damage);
        }
        Effect::CounterSpell(counter) => {
            if counter.dc == 0 {
                counter.dc = ctx.save_dc;
            }
        }
        Effect::Heal(h) => {
            if h.spellcasting_modifier {
                h.modifier += ctx.heal_bonus;
            }
        }
        Effect::Summon(summon) => {
            let inputs = crate::summon::Inputs {
                cast_level: i64::from(ctx.level),
                spell_attack_bonus: i64::from(ctx.attack_bonus),
                spell_save_dc: i64::from(ctx.save_dc),
                spellcasting_modifier: i64::from(ctx.heal_bonus),
                proficiency_bonus: i64::from(ctx.proficiency_bonus),
            };
            if let (Ok(count), Ok(block)) = (crate::summon::number(&summon.count, &inputs), crate::summon::resolve(&summon.stat_block, &inputs)) {
                summon.count = count.into();
                summon.stat_block = block;
            }
        }
        _ => {}
    }
    for child in effect.cast_children_mut(vintage) {
        bind_in_place(child, ctx, cantrip_damage, vintage);
    }
}
