//! Damage riders: marks and bearer riders on an attack roll's hit (ADR 0031).
use super::*;
use crate::effect::{AttackFilter, RiderFrom};

fn rider(dice: &str, damage_type: DamageType, from: RiderFrom, attack: AttackFilter) -> ModifierTarget {
    ModifierTarget::ExtraDamage { dice: dice.into(), damage_type, from, attack, spell_damage: false }
}

fn curse() -> ActiveModifier {
    let mark = ModifierTarget::ExtraDamage { dice: "4d1".into(), damage_type: DamageType::Necrotic, from: RiderFrom::Source, attack: AttackFilter::Any, spell_damage: true };
    borne("goblin", "fighter", Some("bestow-curse"), mark, ModifierChange::None)
}

fn attack_roll(reach: Option<u32>, range: Option<(u32, u32)>) -> Attack {
    Attack { modifier: 100, reach, range, target_count: 1, damage: vec![], on_hit: vec![] }
}

/// A duel with a tough goblin, the fighter hitting it with `attack` under `seed`. Returns the log
/// messages of the rider events and whether the roll was a natural 20.
fn swing(modifiers: Vec<ActiveModifier>, attack: Attack, by_spell: bool, seed: u64, setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> (Vec<String>, bool, EncounterState) {
    let mut state = duel(|b, c| {
        c[1].hp = 500;
        c[1].max_hp = 500;
        c[0].engagement.push("goblin".into());
        c[1].engagement.push("fighter".into());
        setup(b, c);
    });
    state.active_modifiers.extend(modifiers);
    state.rng = RngState::new(seed);
    let effect = if by_spell {
        let spell = crate::testing::homebrew_spell("test-bolt", 1, "action", serde_json::json!({"effects": [Effect::Attack(attack)]}));
        state.homebrew_spells.push(spell);
        Effect::Cast(crate::effect::Cast { spell_id: "test-bolt".into(), slot_level: None, upcast: false })
    } else {
        Effect::Attack(attack)
    };
    let events = cast_effect(&mut state, "fighter", effect, &["goblin"]).unwrap();
    let natural_20 = events.iter().any(|e| e.kind == "attack" && e.roll == Some(20));
    let riders = events.iter().filter(|e| e.kind == "rider").map(|e| e.message.clone()).collect();
    (riders, natural_20, state)
}

fn hex(from: &str, on: &str) -> ActiveModifier {
    borne(on, from, Some("hex"), rider("1d1", DamageType::Necrotic, RiderFrom::Source, AttackFilter::Any), ModifierChange::None)
}

#[test]
fn a_mark_fires_when_its_source_hits_the_marked_creature() {
    let (riders, _, state) = swing(vec![hex("fighter", "goblin")], attack_roll(Some(5), None), false, 1, |_, _| {});
    assert_eq!(riders.len(), 1, "{riders:?}");
    assert_eq!(state.combatants[1].hp, 499);
}

#[test]
fn a_mark_does_not_fire_for_a_hit_by_anyone_but_its_source() {
    let (riders, _, _) = swing(vec![hex("goblin", "goblin")], attack_roll(Some(5), None), false, 1, |_, _| {});
    assert!(riders.is_empty(), "{riders:?}");
    let (riders, _, _) = swing(vec![hex("fighter", "fighter")], attack_roll(Some(5), None), false, 1, |_, _| {});
    assert!(riders.is_empty(), "a mark on the attacker is not on the target: {riders:?}");
}

#[test]
fn a_mark_never_fires_on_a_miss_or_a_save() {
    let mut miss = attack_roll(Some(5), None);
    miss.modifier = -100;
    let (riders, _, state) = swing(vec![hex("fighter", "goblin")], miss, false, 1, |_, _| {});
    assert!(riders.is_empty());
    assert_eq!(state.combatants[1].hp, 500);
}

#[test]
fn a_rider_doubles_its_dice_on_a_critical_hit() {
    let mut seen = (false, false);
    for seed in 0..200 {
        let (riders, critical, _) = swing(vec![hex("fighter", "goblin")], attack_roll(Some(5), None), false, seed, |_, _| {});
        if riders.is_empty() {
            continue;
        }
        let expect = if critical { " adds 2 " } else { " adds 1 " };
        assert!(riders[0].contains(expect), "seed {seed}: {}", riders[0]);
        if critical { seen.0 = true } else { seen.1 = true }
    }
    assert_eq!(seen, (true, true), "both a critical and an ordinary hit were checked");
}

#[test]
fn a_rider_goes_through_the_targets_resistance_on_its_own_type() {
    let marks = || vec![borne("goblin", "fighter", Some("hex"), rider("4d1", DamageType::Necrotic, RiderFrom::Source, AttackFilter::Any), ModifierChange::None)];
    let (_, _, state) = swing(marks(), attack_roll(Some(5), None), false, 3, |b, _| b[1].damage_resistances.push(DamageType::Necrotic));
    assert_eq!(state.combatants[1].hp, 500 - 2, "4 halves to 2 (a critical hit would roll 8 and halve to 4)");
}

#[test]
fn marks_roll_before_riders_the_attacker_carries() {
    let favor = borne("fighter", "fighter", Some("favor"), rider("1d1", DamageType::Radiant, RiderFrom::Bearer, AttackFilter::Any), ModifierChange::None);
    let (riders, _, _) = swing(vec![favor, hex("fighter", "goblin")], attack_roll(Some(5), None), false, 1, |_, _| {});
    assert_eq!(riders.len(), 2);
    assert!(riders[0].starts_with("hex") && riders[1].starts_with("favor"), "{riders:?}");
}

#[test]
fn a_weapon_rider_skips_a_spell_attack_and_an_any_rider_does_not() {
    let weapon = |filter| borne("goblin", "fighter", Some("hex"), rider("1d1", DamageType::Necrotic, RiderFrom::Source, filter), ModifierChange::None);
    let bolt = || attack_roll(None, Some((120, 120)));
    let (riders, _, state) = swing(vec![weapon(AttackFilter::Weapon)], bolt(), true, 1, |_, _| {});
    assert!(riders.is_empty());
    assert!(!state.by_spell, "the spell flag is put back");
    assert_eq!(swing(vec![weapon(AttackFilter::Any)], bolt(), true, 1, |_, _| {}).0.len(), 1);
    assert_eq!(swing(vec![weapon(AttackFilter::Weapon)], bolt(), false, 1, |_, _| {}).0.len(), 1);
}

#[test]
fn the_attack_filters_tell_weapons_from_spells_and_thrown_from_melee() {
    let dagger = attack_roll(Some(5), Some((20, 60)));
    let unarmed = attack_roll(Some(5), None);
    let fire_bolt = attack_roll(None, Some((120, 120)));
    let grasp = attack_roll(Some(5), None);
    let (melee, any_weapon) = (AttackFilter::MeleeWeapon, AttackFilter::Weapon);
    assert!(melee.matches_roll(&dagger, false, true), "a dagger at an engaged target");
    assert!(!melee.matches_roll(&dagger, false, false), "a thrown dagger at range");
    assert!(any_weapon.matches_roll(&dagger, false, false), "a thrown dagger is still a weapon attack");
    assert!(melee.matches_roll(&unarmed, false, true) && any_weapon.matches_roll(&unarmed, false, true));
    assert!(!any_weapon.matches_roll(&fire_bolt, true, false) && !melee.matches_roll(&fire_bolt, true, false));
    assert!(!any_weapon.matches_roll(&grasp, true, true) && !melee.matches_roll(&grasp, true, true), "a melee spell attack");
}

#[test]
fn upcast_dice_reach_a_riders_dice() {
    let mut effect = fx(serde_json::json!({"timed_modifier": {
        "target": {"extra_damage": {"dice": "1d6", "type": "force", "from": "source"}}, "change": "none", "duration": "concentration"}}));
    assert!(add_dice(&mut effect, "1d6", None, 2, RulesVintage::CURRENT).is_some());
    let Effect::TimedModifier(m) = &effect else { panic!() };
    assert!(matches!(&m.target, ModifierTarget::ExtraDamage { dice, .. } if dice == "3d6"));
    assert!(add_dice(&mut effect, "1d6", Some(DamageType::Fire), 1, RulesVintage::CURRENT).is_none(), "a different type finds no dice to grow");
    assert!(add_dice(&mut effect, "1d8", None, 1, RulesVintage::CURRENT).is_none(), "a different die size cannot grow");
}

#[test]
fn a_rider_takes_only_the_change_none() {
    let bad = serde_json::json!({"timed_modifier": {
        "target": {"extra_damage": {"dice": "1d6", "type": "force", "from": "source"}}, "change": {"add": 2}, "duration": "concentration"}});
    assert!(serde_json::from_value::<Effect>(bad).unwrap().check_dice().is_err());
    let bad_dice = serde_json::json!({"timed_modifier": {
        "target": {"extra_damage": {"dice": "lots", "type": "force", "from": "source"}}, "change": "none", "duration": "concentration"}});
    assert!(serde_json::from_value::<Effect>(bad_dice).is_err());
}

fn hexer() -> EncounterState {
    let mut mage = caster_block(5);
    let cast = |spell: &str, slot: Option<u8>| ability(spell, vec![Effect::Cast(crate::effect::Cast { spell_id: spell.into(), slot_level: slot, upcast: false })], None);
    mage.bonus_actions.push(cast("hex", Some(1)));
    mage.actions.push(cast("fire-bolt", None));
    mage.spell_slots = Some(vec![4, 2]);
    let mut state = test_encounter(
        vec![mage, test_stat_block("ogre1", "Ogre", 500, 1)],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("ogre1", "ogre1", 500, "enemy")],
    );
    state.active_turn = Some("mage".into());
    state
}

#[test]
fn hex_cast_through_the_engine_rides_on_the_casters_fire_bolt_but_a_weapon_mark_does_not() {
    let mut state = hexer();
    act(&mut state, "mage", "hex", &["ogre1"]).unwrap();
    assert!(state.active_modifiers.iter().any(|m| m.source.as_deref() == Some("mage") && matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. })));
    state.active_modifiers.push(borne("ogre1", "mage", Some("hunters-mark"), rider("1d1", DamageType::Force, RiderFrom::Source, AttackFilter::Weapon), ModifierChange::None));
    let events = act(&mut state, "mage", "fire-bolt", &["ogre1"]).unwrap();
    let hit = events.iter().any(|e| e.kind == "attack" && e.message.contains("hit"));
    let riders: Vec<&str> = events.iter().filter(|e| e.kind == "rider").map(|e| e.message.as_str()).collect();
    assert!(hit, "{events:?}");
    assert_eq!(riders.len(), 1, "only the any-mark fires on a spell attack: {riders:?}");
    assert!(riders[0].contains("necrotic") || riders[0].contains("Necrotic"), "{riders:?}");
}

#[test]
fn a_save_that_deals_damage_never_carries_a_rider() {
    let mut state = duel(|_, c| {
        c[1].hp = 500;
        c[1].max_hp = 500;
    });
    state.active_modifiers.push(hex("fighter", "goblin"));
    let save: Effect = serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "dex", "dc": 40, "half_on_success": false, "no_damage_on_success": false,
        "damage": [{"dice": "1d4", "modifier": 0, "type": "fire"}], "on_failure": []}}))
    .unwrap();
    let events = cast_effect(&mut state, "fighter", save, &["goblin"]).unwrap();
    assert!(state.combatants[1].hp < 500, "the save hurt the goblin");
    assert!(!events.iter().any(|e| e.kind == "rider"), "a save carried a rider");
}

#[test]
fn a_hit_on_a_creature_at_zero_hit_points_still_carries_the_rider() {
    let (riders, _, _) = swing(vec![hex("fighter", "goblin")], attack_roll(Some(5), None), false, 1, |_, c| c[1].hp = 0);
    assert_eq!(riders.len(), 1, "{riders:?}");
}

fn fire_save(dc: i32, amount: &str, half: bool, none: bool) -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "dex", "dc": dc, "half_on_success": half, "no_damage_on_success": none,
        "damage": [{"dice": amount, "modifier": 0, "type": "fire"}], "on_failure": []}})
}

/// The cursing fighter casts a spell of `effects` on the goblin, or uses them outside a spell.
/// Returns the Hit Points the goblin lost and how often the mark fired.
fn hurt(effects: Vec<serde_json::Value>, by_spell: bool, setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> (i32, usize) {
    let mut state = duel(|b, c| {
        c[1].hp = 500;
        c[1].max_hp = 500;
        setup(b, c);
    });
    state.active_modifiers.push(curse());
    let events = if by_spell {
        state.homebrew_spells.push(crate::testing::homebrew_spell("test-blast", 1, "action", serde_json::json!({"effects": effects})));
        cast_effect(&mut state, "fighter", Effect::Cast(crate::effect::Cast { spell_id: "test-blast".into(), slot_level: None, upcast: false }), &["goblin"]).unwrap()
    } else {
        effects.into_iter().flat_map(|e| cast_effect(&mut state, "fighter", serde_json::from_value(e).unwrap(), &["goblin"]).unwrap()).collect()
    };
    (500 - state.combatants[1].hp, events.iter().filter(|e| e.kind == "rider").count())
}

#[test]
fn a_spell_damage_mark_fires_on_a_spells_save_damage_and_is_not_halved() {
    assert_eq!(hurt(vec![fire_save(40, "10d1", true, false)], true, |_, _| {}), (14, 1));
    assert_eq!(hurt(vec![fire_save(-20, "10d1", true, false)], true, |_, _| {}), (9, 1), "half of 10 plus the whole rider");
}

#[test]
fn a_spell_damage_mark_fires_once_per_target_for_one_cast() {
    let dart = || serde_json::json!({"damage": {"dice": "2d1", "type": "force"}});
    assert_eq!(hurt(vec![dart(), dart(), dart()], true, |_, _| {}), (10, 1));
}

#[test]
fn a_spell_damage_mark_needs_a_spell_and_damage_above_zero() {
    assert_eq!(hurt(vec![fire_save(40, "10d1", false, false)], false, |_, _| {}), (10, 0), "a breath weapon");
    assert_eq!(hurt(vec![fire_save(-20, "10d1", false, true)], true, |_, _| {}), (0, 0), "a passed save that deals none");
    assert_eq!(hurt(vec![fire_save(40, "10d1", false, false)], true, |b, _| b[1].damage_immunities.push(DamageType::Fire)), (0, 0));
}

#[test]
fn a_spell_attack_hit_carries_a_spell_damage_mark_once() {
    let (riders, critical, _) = swing(vec![curse()], attack_roll(Some(5), None), true, 1, |_, _| {});
    assert_eq!((riders.len(), critical), (1, false), "{riders:?}");
}

#[test]
fn a_repeat_save_tick_carries_a_spell_damage_mark_only_when_a_spell_made_it() {
    for (by_spell, lost) in [(true, 6), (false, 2)] {
        let mut state = duel(|_, c| c[1].hp = 500);
        state.active_modifiers.push(curse());
        state.repeat_damage.push(crate::encounter::RepeatDamage {
            bearer: "goblin".into(),
            source: "fighter".into(),
            source_ability: "rot".into(),
            ability: Ability::Con,
            dc: 10,
            damage: vec![serde_json::from_value(serde_json::json!({"dice": "2d1", "type": "fire"})).unwrap()],
            by_spell,
            source_spell: None,
        });
        let failed = [(Some("fighter".to_string()), "rot".to_string(), Ability::Con, Some(10))];
        crate::engine::repeat_save::deal_repeat_damage(&mut state, &mut Stream::from_seed(1), "goblin", &failed, &[], &mut Vec::new()).unwrap();
        assert_eq!(500 - state.combatants[1].hp, lost, "by_spell {by_spell}");
    }
}

#[test]
fn a_cursed_creature_attacks_its_curser_with_disadvantage_and_others_normally() {
    for (source, expected) in [("goblin", RollDisposition::Disadvantage), ("someone-else", RollDisposition::Normal)] {
        let mut state = duel(|_, _| {});
        state.active_modifiers.push(borne("fighter", source, Some("bestow-curse"), ModifierTarget::AttackRollsAgainstSource, ModifierChange::Disadvantage));
        assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &sword()), expected, "{source}");
    }
}

#[test]
fn the_new_keys_are_refused_where_they_mean_nothing() {
    let parse = |target: serde_json::Value, change: &str| {
        serde_json::from_value::<Effect>(serde_json::json!({"timed_modifier": {"target": target, "change": change, "duration": "concentration"}}))
            .map(|e| match e {
                Effect::TimedModifier(m) => crate::effect::check_die_target(&m.target, &m.change),
                _ => unreachable!(),
            })
            .unwrap()
    };
    assert!(parse("attack_rolls_against_source".into(), "none").is_err());
    assert!(parse("attack_rolls_against_source".into(), "disadvantage").is_ok());
    let rider = |from: &str| serde_json::json!({"extra_damage": {"dice": "1d8", "type": "necrotic", "from": from, "spell_damage": true}});
    assert!(parse(rider("bearer"), "none").is_err());
    assert!(parse(rider("source"), "none").is_ok());
}
