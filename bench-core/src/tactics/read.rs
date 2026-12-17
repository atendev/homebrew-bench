use super::*;

/// Rounds of benefit over a horizon of `h` rounds when each round holds with chance `keep`:
/// `Σ_{i=1..ceil(h)} keep^(i - f) × clamp(h - (i - 1), 0, 1)`, with `f` 1 when the first
/// round's benefit lands before any opponent acts.
pub(super) fn weighted_rounds(h: f64, keep: f64, first_is_safe: bool) -> f64 {
    let f = i32::from(first_is_safe);
    (1..=h.ceil() as i32).map(|i| keep.powi(i - f) * (h - f64::from(i - 1)).clamp(0.0, 1.0)).sum()
}

/// Damage that can still land; anything past this is wasted.
pub(super) fn hit_points(c: &Combatant) -> f64 {
    f64::from(c.hp.max(1) + c.temp_hp)
}

pub(super) fn hp_fraction(c: &Combatant) -> f64 {
    if c.max_hp <= 0 {
        return 0.0;
    }
    f64::from(c.hp.max(0)) / f64::from(c.max_hp)
}

/// A consumable is carried gear with a per-day or per-rest limit, such as a potion.
pub(super) fn is_consumable(block: &StatBlock, ability: &AbilityEntry) -> bool {
    block.gear.contains(&ability.id) && matches!(ability.usage, Some(Usage::PerDay { .. } | Usage::PerRest { .. }))
}

/// The most target ids a plan fills for `ability`: the largest cap of a capped spell it casts at its
/// cast level, read through the engine as `bench action` reads it (ADR 0023). 1 when it casts none,
/// and 1 when it mixes an Attack with the cast (a homebrew shape that keeps one id).
pub(super) fn fill_cap(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> usize {
    if ability.effects.iter().any(|e| matches!(e, Effect::Attack(_))) {
        return 1;
    }
    ability
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::Cast(cast) => {
                let spell = book.get(&cast.spell_id)?;
                let resolved = engine::cast_effects(spell, engine::cast_level(spell, cast).ok()?, Some(block)).ok()?;
                resolved.target_cap?;
                crate::cast_card::TargetCount::of(&resolved).max
            }
            _ => None,
        })
        .max()
        .map_or(1, |max| max.max(1) as usize)
}

/// The start of a filled plan's reason: every target and the count against the cap.
pub(super) fn fill_note(ability_id: &str, targets: &[String], cap: usize) -> String {
    format!("{ability_id} on {} ({} of {cap})", targets.join(", "), targets.len())
}

pub(super) fn is_limited(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> bool {
    slot_level(block, book, ability) > 0 || !matches!(ability.usage, None | Some(Usage::AtWill))
}

/// The slot a cast uses: its named slot level, or, when it names none and the caster has
/// spell slots, the spell's own level, as the engine's `cast_level` and `spend_slot` read it.
pub(super) fn cast_slot(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast) -> Option<u8> {
    let level = match cast.slot_level {
        Some(level) => level,
        None if block.spell_slots.is_some() => book.get(&cast.spell_id)?.level,
        None => 0,
    };
    (level > 0).then_some(level)
}

/// The AC bonus n a hit-trigger reaction gives: its `armor_class` timed
/// modifiers, read through a cast's bound effects. 0 when it gives none.
pub(crate) fn ac_bonus(block: &StatBlock, book: &SpellBook, reaction: &AbilityEntry) -> i32 {
    fn walk(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> i32 {
        if depth > 4 {
            return 0;
        }
        effects
            .iter()
            .map(|e| match e {
                Effect::TimedModifier(m) if m.target == ModifierTarget::ArmorClass => match m.change {
                    ModifierChange::Add(n) => n,
                    _ => 0,
                },
                Effect::Cast(c) => engine::bound_cast_effects(block, book, c).map_or(0, |(fx, _)| walk(block, book, &fx, depth + 1)),
                _ => 0,
            })
            .sum()
    }
    walk(block, book, &reaction.effects, 0)
}

pub(super) fn slot_level(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> u8 {
    ability
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::Cast(c) => cast_slot(block, book, c),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

pub(super) fn usage_word(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> Option<String> {
    let slot = ability.effects.iter().find_map(|e| match e {
        Effect::Cast(c) => cast_slot(block, book, c).map(|l| format!("level {l} slot")),
        _ => None,
    });
    let usage = match &ability.usage {
        None | Some(Usage::AtWill) => None,
        Some(Usage::Recharge { dice, .. }) => Some(format!("recharge {dice}")),
        Some(Usage::PerDay { uses, .. }) => Some(format!("{uses}/day")),
        Some(Usage::PerRest { uses, .. }) => Some(format!("{uses}/rest")),
        Some(Usage::CooldownUntilNextTurn) => Some("cooldown".into()),
    };
    match (slot, usage) {
        (Some(s), Some(u)) => Some(format!("{s}, {u}")),
        (s, u) => s.or(u),
    }
}

/// The effects of `list` with each cast resolved and each area replaced by its own effect, so a
/// saving throw inside either is seen. `resolved` goes false when a cast does not bind.
pub(super) fn flatten_save_effects(block: &StatBlock, book: &SpellBook, list: &[Effect], out: &mut Vec<Effect>, resolved: &mut bool) {
    for effect in list {
        match effect {
            Effect::Cast(cast) => match engine::bound_cast_effects(block, book, cast) {
                Some((fx, _)) => flatten_save_effects(block, book, &fx, out, resolved),
                None => *resolved = false,
            },
            Effect::Area(area) => flatten_save_effects(block, book, std::slice::from_ref(&*area.effect), out, resolved),
            other => out.push(other.clone()),
        }
    }
}

/// The ability's top-level area effect, looking through casts.
pub(super) fn area_of(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<(Area, Effect)> {
    effects.iter().find_map(|e| match e {
        Effect::Area(a) => Some((a.area.clone(), (*a.effect).clone())),
        Effect::Cast(c) => engine::bound_cast_effects(block, book, c).and_then(|(fx, _)| area_of(block, book, &fx)),
        _ => None,
    })
}

/// Area for a saving-throw ability whose effects carry no shape but whose
/// text says "each creature in a 60-foot Cone", as imported SRD breath weapons do.
pub(super) fn prose_area(ability: &AbilityEntry) -> Option<(Area, Effect)> {
    let effect = match ability.effects.as_slice() {
        [e @ Effect::SavingThrow(_)] => e.clone(),
        _ => return None,
    };
    let desc = ability.desc.as_deref()?;
    let words: Vec<&str> = desc.split_whitespace().collect();
    for pair in words.windows(2) {
        let size = pair[0].strip_suffix("-foot").or_else(|| pair[0].strip_suffix("-foot-radius"));
        let Some(feet) = size.and_then(|n| n.parse::<u32>().ok()) else { continue };
        let shape = pair[1].trim_end_matches(|c: char| !c.is_ascii_alphabetic());
        let area = match shape {
            "Cone" => Area::Cone { size: feet },
            "Line" => Area::Line { length: feet, width: 5 },
            "Emanation" => Area::Emanation { radius: feet },
            "Sphere" => Area::Sphere { radius: feet },
            "Cube" => Area::Cube { size: feet },
            "Cylinder" => Area::Cylinder { radius: feet, height: feet },
            _ => continue,
        };
        return Some((area, effect));
    }
    None
}

/// Whether the ability's attacks are all melee, so the actor must be engaged.
pub(super) fn needs_engaged(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> bool {
    let mut melee = false;
    let mut other = false;
    walk_attacks(block, book, effects, depth, &mut |a| {
        if a.range.is_none() {
            melee = true;
        } else {
            other = true;
        }
    });
    melee && !other
}

pub(super) fn melee_only(block: &StatBlock, book: &SpellBook) -> bool {
    let effects: Vec<Effect> = block.actions.iter().chain(&block.bonus_actions).flat_map(|a| a.effects.iter().cloned()).collect();
    needs_engaged(block, book, &effects, 0)
}

pub(super) fn has_ranged_attack(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> bool {
    let mut ranged = false;
    walk_attacks(block, book, effects, depth, &mut |a| ranged |= a.range.is_some());
    ranged
}

pub(super) fn walk_attacks(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8, f: &mut dyn FnMut(&crate::effect::Attack)) {
    if depth > 4 {
        return;
    }
    let nested = |id: &str| block.actions.iter().find(|a| a.id == id).map(|a| a.effects.clone()).unwrap_or_default();
    for e in effects {
        match e {
            Effect::Attack(a) => f(a),
            Effect::UseAction(u) => walk_attacks(block, book, &nested(&u.action_id), depth + 1, f),
            Effect::MoveThenAttack(m) => walk_attacks(block, book, &nested(&m.attack_id), depth + 1, f),
            Effect::Cast(c) => {
                if let Some((fx, _)) = engine::bound_cast_effects(block, book, c) {
                    walk_attacks(block, book, &fx, depth + 1, f);
                }
            }
            Effect::Multiattack(m) => {
                for step in &m.steps {
                    match step {
                        MultiattackStep::Action { action_id, cast: None, .. } => walk_attacks(block, book, &nested(action_id), depth + 1, f),
                        MultiattackStep::Action { cast: Some(c), .. } => walk_attacks(block, book, &[Effect::Cast(c.clone())], depth + 1, f),
                        MultiattackStep::Choice { options, .. } => {
                            for o in options {
                                match &o.cast {
                                    Some(c) => walk_attacks(block, book, &[Effect::Cast(c.clone())], depth + 1, f),
                                    None => walk_attacks(block, book, &nested(&o.action_id), depth + 1, f),
                                }
                            }
                        }
                        MultiattackStep::Alternatives { sets } => {
                            for set in sets {
                                walk_attacks(block, book, &[Effect::Multiattack(crate::effect::Multiattack { steps: set.clone() })], depth + 1, f);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

pub(super) fn area_class(area: &Area) -> AreaClass {
    let (feet, small, medium) = match area {
        Area::Cone { size } => (*size, 15, 30),
        Area::Line { length, .. } => (*length, 30, 90),
        Area::Emanation { radius } | Area::Sphere { radius } | Area::Cylinder { radius, .. } => (*radius, 10, 20),
        Area::Cube { size } => (*size, 10, 20),
    };
    if feet <= small {
        AreaClass::Small
    } else if feet <= medium {
        AreaClass::Medium
    } else {
        AreaClass::Large
    }
}

pub(super) fn class_word(class: AreaClass) -> &'static str {
    match class {
        AreaClass::Small => "small",
        AreaClass::Medium => "medium",
        AreaClass::Large => "large",
    }
}

/// Share of a creature's next-turn threat a condition removes.
pub(super) fn condition_factor(condition: Condition) -> f64 {
    match condition {
        Condition::Incapacitated | Condition::Paralyzed | Condition::Petrified | Condition::Stunned | Condition::Unconscious => 1.0,
        Condition::Restrained | Condition::Blinded | Condition::Frightened | Condition::Poisoned | Condition::Prone | Condition::Grappled => 0.25,
        Condition::Charmed => 0.5,
        _ => 0.0,
    }
}

pub(super) fn damage_applies(target: &Combatant, actor_id: &str, d: &crate::effect::Damage) -> bool {
    match d.if_target {
        None => true,
        Some(condition) => target
            .conditions
            .iter()
            .any(|c| c.condition == condition && (!d.if_target_from_actor || c.source.as_deref() == Some(actor_id))),
    }
}

pub(super) fn adjusted(block: &StatBlock, kind: crate::stat_block::DamageType, amount: f64) -> f64 {
    if block.damage_immunities.contains(&kind) {
        0.0
    } else if block.damage_vulnerabilities.contains(&kind) {
        amount * 2.0
    } else if block.damage_resistances.contains(&kind) {
        amount / 2.0
    } else {
        amount
    }
}

/// Average of an `NdM` expression; anything else averages to 0.
pub fn dice_average(expr: &str) -> f64 {
    let Some((n, m)) = expr.split_once('d') else { return 0.0 };
    match (n.parse::<u32>(), m.parse::<u32>()) {
        (Ok(n), Ok(m)) if m > 0 => f64::from(n) * (f64::from(m) + 1.0) / 2.0,
        _ => 0.0,
    }
}

pub(super) fn band_cost(from: RangeBand, to: RangeBand) -> u32 {
    match (from, to) {
        (a, b) if a == b => 0,
        (RangeBand::Engaged, RangeBand::Near) | (RangeBand::Near, RangeBand::Engaged) => 5,
        (RangeBand::Near, RangeBand::Far) | (RangeBand::Far, RangeBand::Near) => 30,
        _ => 35,
    }
}

pub(super) fn band_word(band: RangeBand) -> &'static str {
    match band {
        RangeBand::Engaged => "engaged",
        RangeBand::Near => "near",
        RangeBand::Far => "far",
    }
}

pub(super) fn section_word(section: Section) -> &'static str {
    match section {
        Section::Action => "action",
        Section::Bonus => "bonus action",
        Section::Legendary => "legendary action",
        Section::Extra => "extra action",
    }
}

/// Rounds of a modifier's duration that count toward its value, at most [`BUFF_HORIZON`].
pub(super) fn horizon(duration: &Duration) -> u32 {
    match duration {
        Duration::Rounds(n) => (*n).min(BUFF_HORIZON),
        Duration::UntilEndOfNextTurn | Duration::UntilEndOfSourceNextTurn => 1.min(BUFF_HORIZON),
        Duration::Instant | Duration::TriggeringAttack | Duration::UntilEndOfTurn | Duration::UntilEndOfSourceTurn => 0,
        Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_) | Duration::UntilSave { .. } | Duration::Concentration | Duration::Permanent => BUFF_HORIZON,
    }
}

pub(super) fn ability_word(ability: crate::stat_block::Ability) -> String {
    serde_json::to_value(ability).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

pub(super) fn bonus_word(change: &ModifierChange) -> String {
    match change.die() {
        Some((sign, dice)) => format!("{}{dice}", if sign < 0 { '-' } else { '+' }),
        None => format!("{:+}", change.mean_bonus()),
    }
}

/// A Nimble Escape-style ability: it does nothing but Disengage, so it is never planned alone.
pub(super) fn only_disengages(effects: &[Effect]) -> bool {
    !effects.is_empty() && effects.iter().all(|e| matches!(e, Effect::Disengage))
}

/// True when every effect, read through a cast's bound effects, teleports the creature using
/// the ability.
pub(super) fn only_self_teleports(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> bool {
    !effects.is_empty()
        && effects.iter().all(|e| match e {
            Effect::Teleport(t) => t.subject == TeleportSubject::Actor,
            Effect::Cast(c) if depth < 4 => engine::bound_cast_effects(block, book, c).is_some_and(|(fx, _)| only_self_teleports(block, book, &fx, depth + 1)),
            _ => false,
        })
}

/// The top-level zone of an ability, read through a cast: the zone as cast, whether its spell takes concentration
/// and the spell id. An ally-only zone (`spares: opponents`) is left to the generic plan.
pub(super) fn top_zone(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<(ZoneEffect, bool, String)> {
    effects.iter().find_map(|e| {
        let Effect::Cast(c) = e else { return None };
        let (fx, conc) = engine::bound_cast_effects(block, book, c)?;
        fx.into_iter().find_map(|f| match f {
            Effect::Zone(z) if z.spares != Some(ZoneSpares::Opponents) => Some((z, conc, c.spell_id.clone())),
            _ => None,
        })
    })
}

/// The summons among an ability's effects, read through a cast's bound effects, and whether the
/// cast holds concentration, when every effect is a summon. Otherwise `None`.
pub(super) fn top_summons(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> Option<(Vec<crate::summon::Summon>, bool)> {
    let mut found = Vec::new();
    let mut concentration = false;
    for e in effects {
        match e {
            Effect::Summon(s) => found.push(s.clone()),
            Effect::Cast(c) if depth < 4 => {
                let (fx, conc) = engine::bound_cast_effects(block, book, c)?;
                let (inner, _) = top_summons(block, book, &fx, depth + 1)?;
                found.extend(inner);
                concentration |= conc;
            }
            _ => return None,
        }
    }
    (!found.is_empty()).then_some((found, concentration))
}

/// The timed modifiers among an ability's top-level effects, read through a cast's bound
/// effects, and whether those are all its effects. Modifiers under a save, attack or area
/// land on that effect's targets and are left out.
pub(super) fn top_modifiers(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> (Vec<TimedModifier>, bool) {
    let mut found = Vec::new();
    let mut only = true;
    for e in effects {
        match e {
            Effect::TimedModifier(m) => found.push(m.clone()),
            Effect::Cast(c) if depth < 4 => match engine::bound_cast_effects(block, book, c) {
                Some((fx, _)) => {
                    let (inner, inner_only) = top_modifiers(block, book, &fx, depth + 1);
                    found.extend(inner);
                    only &= inner_only;
                }
                None => only = false,
            },
            _ => only = false,
        }
    }
    (found, only)
}
