use super::*;
use crate::effect::HitPointBand;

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
                let resolved = query::cast_effects(book.vintage(), spell, query::cast_level(spell, cast).ok()?, Some(block)).ok()?;
                resolved.target_cap?;
                query::TargetCount::of(&resolved).max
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
    if cast.slot_level.is_none() && block.spell_slots.is_none() {
        return None;
    }
    query::cast_level_of(book, cast).ok().filter(|&level| level > 0)
}

/// The AC bonus n a hit-trigger reaction gives: its `armor_class` timed
/// modifiers, read through a cast's bound effects. 0 when it gives none.
pub(crate) fn ac_bonus(block: &StatBlock, book: &SpellBook, reaction: &AbilityEntry) -> i32 {
    through_casts(block, book, &reaction.effects, CAST_DEPTH)
        .map(|r| match r.look {
            Look::Effect(e) => match &*e {
                Effect::TimedModifier(m) if m.target == ModifierTarget::ArmorClass => match m.change {
                    ModifierChange::Add(n) => n,
                    _ => 0,
                },
                _ => 0,
            },
            _ => 0,
        })
        .sum()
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
    for reached in through_casts(block, book, list, usize::MAX) {
        match reached.look {
            Look::Unbound => *resolved = false,
            Look::Empty => {}
            Look::Effect(effect) => match &*effect {
                Effect::Area(area) => flatten_save_effects(block, book, std::slice::from_ref(&*area.effect), out, resolved),
                _ => out.push(effect.into_owned()),
            },
        }
    }
}

/// The ability's top-level area effect, looking through casts.
pub(super) fn area_of(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<AreaEffect> {
    through_casts(block, book, effects, usize::MAX).find_map(|r| match r.look {
        Look::Effect(e) => match &*e {
            Effect::Area(a) => Some(a.clone()),
            _ => None,
        },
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
    (1..words.len()).find_map(|i| prose_shape(&words[..i], words[i])).map(|area| (area, effect))
}

/// The area `shape` names with the sizes in the words `before` it: one, as in "60-foot Cone", or two,
/// as in "90-foot-long, 5-footwide Line" (the import dropped that hyphen) and
/// "10-foot-radius, 40-foot-high Cylinder".
fn prose_shape(before: &[&str], shape: &str) -> Option<Area> {
    let feet = |back: usize, suffixes: &[&str]| -> Option<u32> {
        let word = before.get(before.len().checked_sub(back)?)?.trim_end_matches(',');
        suffixes.iter().find_map(|s| word.strip_suffix(s))?.parse().ok()
    };
    let one = || feet(1, &["-foot", "-foot-radius"]);
    let two = |first: &str, second: &[&str]| Some((feet(2, &[first])?, feet(1, second)?));
    Some(match shape.trim_end_matches(|c: char| !c.is_ascii_alphabetic()) {
        "Cone" => Area::Cone { size: one()? },
        "Line" => {
            let (length, width) = two("-foot-long", &["-foot-wide", "-footwide"]).or_else(|| Some((one()?, 5)))?;
            Area::Line { length, width }
        }
        "Emanation" => Area::Emanation { radius: one()? },
        "Sphere" => Area::Sphere { radius: one()? },
        "Cube" => Area::Cube { size: one()? },
        "Cylinder" => {
            let (radius, height) = two("-foot-radius", &["-foot-high"]).or_else(|| one().map(|n| (n, n)))?;
            Area::Cylinder { radius, height }
        }
        _ => return None,
    })
}

/// The rolls that pick out `ability`'s saves inside areas. A save that names its area only in
/// prose has no `area` effect, so any save of its counts.
pub(super) fn area_save_rolls(ability: &AbilityEntry) -> Rolls {
    if prose_area(ability).is_some() {
        Rolls::Saves(None)
    } else {
        Rolls::AreaSaves
    }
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

/// Whether any part of `effects` holds a kill band, whichever parts a plan then picks.
pub(super) fn holds_kill_band(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> bool {
    fn holds(effect: &Effect) -> bool {
        matches!(effect, Effect::HitPointBands(h) if h.bands.iter().any(HitPointBand::is_kill)) || effect.children().any(holds)
    }
    let mut found = false;
    walk_effects(block, book, effects, 0, &mut |e| found |= holds(e));
    found
}

pub(super) fn walk_attacks(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8, f: &mut dyn FnMut(&crate::effect::Attack)) {
    walk_effects(block, book, effects, depth, &mut |e| {
        if let Effect::Attack(a) = e {
            f(a)
        }
    });
}

/// Every effect of one use, following its casts and the actions it names.
fn walk_effects(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8, f: &mut dyn FnMut(&Effect)) {
    if depth > 4 {
        return;
    }
    let nested = |id: &str| block.actions.iter().find(|a| a.id == id).map(|a| a.effects.clone()).unwrap_or_default();
    for reached in through_casts(block, book, effects, usize::from(4 - depth)) {
        let Look::Effect(e) = reached.look else { continue };
        let depth = depth + reached.depth as u8;
        match &*e {
            Effect::UseAction(u) => walk_effects(block, book, &nested(&u.action_id), depth + 1, f),
            Effect::MoveThenAttack(m) => walk_effects(block, book, &nested(&m.attack_id), depth + 1, f),
            Effect::Multiattack(m) => {
                for step in &m.steps {
                    match step {
                        MultiattackStep::Action { action_id, cast: None, .. } => walk_effects(block, book, &nested(action_id), depth + 1, f),
                        MultiattackStep::Action { cast: Some(c), .. } => walk_effects(block, book, &[Effect::Cast(c.clone())], depth + 1, f),
                        MultiattackStep::Choice { options, .. } => {
                            for o in options {
                                match &o.cast {
                                    Some(c) => walk_effects(block, book, &[Effect::Cast(c.clone())], depth + 1, f),
                                    None => walk_effects(block, book, &nested(&o.action_id), depth + 1, f),
                                }
                            }
                        }
                        MultiattackStep::Alternatives { sets } => {
                            for set in sets {
                                walk_effects(block, book, &[Effect::Multiattack(crate::effect::Multiattack { steps: set.clone() })], depth + 1, f);
                            }
                        }
                    }
                }
            }
            other => f(other),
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

/// What a condition whose `while` list takes the actor's `actions` is worth to the planner: the
/// larger of the condition's own factor and this one, never the sum.
pub(super) const NO_ACTION_FACTOR: f64 = 0.75;

/// Share of a creature's next-turn threat a condition removes.
pub(super) fn condition_factor(condition: Condition) -> f64 {
    match condition {
        Condition::Incapacitated | Condition::Paralyzed | Condition::Petrified | Condition::Stunned | Condition::Unconscious => 1.0,
        Condition::Restrained | Condition::Blinded => AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS,
        Condition::Frightened | Condition::Poisoned | Condition::Prone | Condition::Grappled => 0.25,
        Condition::Charmed => 0.5,
        _ => 0.0,
    }
}

pub(super) fn takes_actions(c: &crate::effect::ConditionEffect) -> bool {
    c.while_.iter().any(|w| w.target == crate::effect::ModifierTarget::Actions)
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
        Duration::UntilEndOfNextTurn | Duration::UntilStartOfNextTurn | Duration::UntilEndOfSourceNextTurn => 1.min(BUFF_HORIZON),
        Duration::Instant | Duration::TriggeringAttack | Duration::UntilEndOfTurn | Duration::UntilEndOfSourceTurn => 0,
        Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_) | Duration::UntilSave { .. } | Duration::Concentration | Duration::Permanent => BUFF_HORIZON,
    }
}

/// The horizon a turn-start modifier's firings span. A `rounds` count ticks at the source's turn
/// start, before that firing, so a modifier already in place loses its last one. With `cast_now`
/// the span is a `source_turn_start` modifier's from the turn that casts it, where it never fires.
pub(super) fn firing_span(duration: &Duration, cast_now: bool) -> u32 {
    match *duration {
        Duration::Rounds(n) if !cast_now => n.saturating_sub(1).min(BUFF_HORIZON),
        // Cast on this turn, it lasts through the source's next one, where it still fires.
        Duration::UntilEndOfSourceNextTurn if cast_now => BUFF_HORIZON,
        _ => horizon(duration),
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
pub(super) fn only_self_teleports(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> bool {
    !effects.is_empty()
        && through_casts(block, book, effects, CAST_DEPTH).all(|r| match r.look {
            Look::Effect(e) => matches!(&*e, Effect::Teleport(t) if t.subject == TeleportSubject::Actor),
            _ => false,
        })
}

/// The zones of the first cast among an ability's effects that puts any up, whether that cast holds
/// concentration, and its spell id. Ally-only zones are not planned.
pub(super) fn top_zones(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<(Vec<ZoneEffect>, bool, String)> {
    let mut found: Option<(Vec<ZoneEffect>, bool, String)> = None;
    for r in through_casts(block, book, effects, 1) {
        let (Look::Effect(e), Some((cast, conc))) = (r.look, r.root) else { continue };
        let Effect::Zone(z) = e.into_owned() else { continue };
        if z.spares == Some(ZoneSpares::Opponents) {
            continue;
        }
        let (zones, _, spell_id) = found.get_or_insert_with(|| (Vec::new(), conc, cast.spell_id.clone()));
        if *spell_id == cast.spell_id {
            zones.push(z);
        }
    }
    found
}

/// The summons among an ability's effects, read through a cast's bound effects, and whether the
/// cast holds concentration, when every effect is a summon. Otherwise `None`.
pub(super) fn top_summons(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<(Vec<crate::summon::Summon>, bool)> {
    let mut found = Vec::new();
    let mut concentration = false;
    for r in through_casts(block, book, effects, CAST_DEPTH) {
        let Look::Effect(e) = r.look else { return None };
        let Effect::Summon(s) = &*e else { return None };
        found.push(s.clone());
        concentration |= r.root.is_some_and(|(_, conc)| conc);
    }
    (!found.is_empty()).then_some((found, concentration))
}

/// The timed modifiers among an ability's top-level effects, read through a cast's bound
/// effects, and whether those are all its effects. Modifiers under a save, attack or area
/// land on that effect's targets and are left out.
pub(super) fn top_modifiers(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> (Vec<TimedModifier>, bool) {
    let mut found = Vec::new();
    let mut only = true;
    for r in through_casts(block, book, effects, CAST_DEPTH) {
        match r.look {
            Look::Effect(e) => match &*e {
                Effect::TimedModifier(m) => found.push(m.clone()),
                _ => only = false,
            },
            Look::Unbound => only = false,
            Look::Empty => {}
        }
    }
    (found, only)
}

/// Whether the damage an action deals now reaches `target`'s Hit Points, read before any cap.
pub(super) fn drops(value: Value, target: &Combatant) -> bool {
    value.damage >= hit_points(target)
}
