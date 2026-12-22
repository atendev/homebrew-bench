use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn a_die_on_attack_rolls_is_drawn_after_the_d20s_and_added() {
    for seed in 0..8 {
        let mut state = duel(|_, _| {});
        state.active_modifiers.push(bless_on("fighter", ModifierTarget::AttackRolls));
        let (event, after) = fighter_swings(&mut state, seed);
        let mut probe = Stream::from_seed(seed);
        let (d20, _, d4) = (probe.roll_die(20), probe.roll_die(20), probe.roll_die(4));
        assert_eq!(after, probe.state());
        assert_eq!((event.roll, event.total), (Some(d20), Some(d20 as i32 + d4 as i32)));
        assert!(event.message.ends_with(&format!(" (+1d4 bless: {d4})")), "{}", event.message);
    }
}

#[test]
fn an_attack_without_a_die_draws_only_its_d20s() {
    let (event, after) = fighter_swings(&mut duel(|_, _| {}), 3);
    let mut probe = Stream::from_seed(3);
    let d20 = probe.roll_die(20);
    probe.roll_die(20);
    assert_eq!((after, event.total), (probe.state(), Some(d20 as i32)));
    assert!(!event.message.contains("1d4"));
}

#[test]
fn a_natural_one_misses_and_a_natural_twenty_hits_whatever_the_die() {
    for seed in 0..60 {
        let mut state = duel(|_, _| {});
        state.active_modifiers.push(dice("fighter", "boon", ModifierTarget::AttackRolls, ModifierChange::AddDice("10d10".into())));
        state.active_modifiers.push(dice("fighter", "bane", ModifierTarget::AttackRolls, ModifierChange::SubtractDice("1d1".into())));
        let (event, _) = fighter_swings(&mut state, seed);
        match event.roll {
            Some(1) => assert!(event.message.contains("(miss)"), "{}", event.message),
            Some(20) => assert!(event.message.contains("(hit)"), "{}", event.message),
            _ => {}
        }
    }
}

#[test]
fn bless_and_bane_on_one_creature_both_roll_in_modifier_order() {
    let mut state = duel(|_, _| {});
    state.active_modifiers.push(bless_on("fighter", ModifierTarget::AttackRolls));
    state.active_modifiers.push(dice("fighter", "bane", ModifierTarget::AttackRolls, ModifierChange::SubtractDice("1d4".into())));
    let (event, after) = fighter_swings(&mut state, 9);
    let mut probe = Stream::from_seed(9);
    let (d20, _, plus, minus) = (probe.roll_die(20), probe.roll_die(20), probe.roll_die(4), probe.roll_die(4));
    assert_eq!(after, probe.state());
    assert_eq!(event.total, Some(d20 as i32 + plus as i32 - minus as i32));
    assert!(event.message.ends_with(&format!(" (+1d4 bless: {plus}) (-1d4 bane: {minus})")), "{}", event.message);
}

#[test]
fn two_blesses_on_one_creature_give_one_die() {
    let mut state = duel(|_, _| {});
    state.active_modifiers.push(bless_on("fighter", ModifierTarget::AttackRolls));
    state.active_modifiers.push(borne("fighter", "priest", Some("bless"), ModifierTarget::AttackRolls, ModifierChange::AddDice("1d4".into())));
    let (event, after) = fighter_swings(&mut state, 2);
    let mut probe = Stream::from_seed(2);
    (0..3).for_each(|_| { probe.roll_die(20); });
    assert_eq!(after, probe.state(), "two d20s and one d4");
    assert_eq!(event.message.matches("bless:").count(), 1, "{}", event.message);
}

#[test]
fn potency_reads_a_die_as_its_mean_against_flat_bonuses_from_one_source() {
    let cases = [(ModifierChange::Add(3), "add"), (ModifierChange::Add(2), "dice"), (ModifierChange::Add(-3), "add"), (ModifierChange::Add(-2), "dice")];
    for (flat, winner) in cases {
        let mut state = duel(|_, _| {});
        state.active_modifiers.push(bless_on("fighter", all_saves()));
        state.active_modifiers.push(dice("fighter", "bless", all_saves(), flat.clone()));
        let kept: Vec<_> = state.modifiers_on("fighter").collect();
        assert_eq!(kept.len(), 1);
        let dice_won = kept[0].change.die().is_some();
        assert_eq!(dice_won, winner == "dice", "{flat:?} against 1d4");
    }
}

#[test]
fn the_flat_save_setting_changes_only_concentration_repeat_and_death_saves() {
    let cases = [
        (vec![], [0, 0, 0, 0], [0, 0, 0, 0]),
        (vec![flat_on(None, 2)], [0, 0, 0, 2], [2, 2, 2, 2]),
        (vec![flat_on(Some(Ability::Con), 3)], [0, 0, 0, 3], [3, 3, 0, 3]),
        (vec![flat_on(Some(Ability::Dex), 3)], [0, 0, 0, 0], [0, 0, 0, 0]),
        (vec![flat_on(None, -2)], [0, 0, 0, -2], [-2, -2, -2, -2]),
    ];
    for seed in 0..10 {
        let d20 = Stream::from_seed(seed).roll_die(20) as i32;
        for (modifiers, off, on) in &cases {
            let (without, with) = (four_saves(false, modifiers, seed), four_saves(true, modifiers, seed));
            assert_eq!(without.clone().map(|(total, _)| total - d20), *off, "{modifiers:?} off");
            assert_eq!(with.clone().map(|(total, _)| total - d20), *on, "{modifiers:?} on");
            assert_eq!(without.map(|(_, after)| after), with.map(|(_, after)| after), "a flat bonus draws nothing");
        }
    }
}

#[test]
fn a_die_and_a_flat_from_one_spell_both_apply_only_with_the_setting_on() {
    let modifiers = [bless_on("saver", all_saves()), dice("saver", "bless", all_saves(), ModifierChange::Add(1))];
    for seed in 0..10 {
        let mut probe = Stream::from_seed(seed);
        let (d20, d4) = (probe.roll_die(20) as i32, probe.roll_die(4) as i32);
        let off = four_saves(false, &modifiers, seed).map(|(total, _)| total - d20);
        let on = four_saves(true, &modifiers, seed).map(|(total, _)| total - d20);
        assert_eq!(off, [d4; 4], "the die outweighs the +1, which is dropped");
        assert_eq!(on, [d4 + 1; 4]);
    }
}

#[test]
fn the_flat_save_setting_splits_only_flat_against_die_on_attacks_and_saves() {
    use ModifierChange::{Add, AddDice, Advantage, SubtractDice};
    let d = |n: &str| AddDice(n.into());
    let cases = [
        (all_saves(), vec![d("1d4"), Add(1)], 1, 2),
        (all_saves(), vec![d("1d4"), Add(1), d("1d4"), Add(1)], 1, 2),
        (ModifierTarget::AttackRolls, vec![SubtractDice("1d4".into()), Add(-1)], 1, 2),
        (all_saves(), vec![Add(1), Add(3)], 1, 1),
        (all_saves(), vec![d("1d4"), d("1d6")], 1, 1),
        (all_saves(), vec![Advantage, Add(1)], 1, 1),
        (all_saves(), vec![Advantage, d("1d4")], 1, 1),
        (all_saves(), vec![Advantage, d("1d4"), Add(1)], 1, 2),
        (ModifierTarget::ArmorClass, vec![Add(1), Add(2)], 1, 1),
    ];
    for (target, changes, off, on) in cases {
        for (flat, expected) in [(false, off), (true, on)] {
            let mut state = duel(|_, _| {});
            state.settings.rules_vintage = RulesVintage::FlatSaveBonuses.gate(flat);
            state.active_modifiers = changes.iter().map(|c| dice("fighter", "boon", target.clone(), c.clone())).collect();
            let kept: Vec<&ModifierChange> = state.modifiers_on("fighter").map(|m| &m.change).collect();
            assert_eq!(kept.len(), expected, "{changes:?} on {target:?}, setting {flat}: {kept:?}");
            assert!(!kept.iter().any(|c| matches!(c, Advantage)), "a bonus outweighs Advantage as before");
        }
    }
}

#[test]
fn a_die_on_saves_reaches_every_save_the_saver_rolls() {
    let mut state = saver_with(&[]);
    state.active_modifiers.push(bless_on("saver", all_saves()));
    let (event, _, after) = save_by(&mut state, save_on(Ability::Wis), 6);
    let mut probe = Stream::from_seed(6);
    let (d20, d4) = (probe.roll_die(20), probe.roll_die(4));
    assert_eq!(after, probe.state());
    assert_eq!(event.total, Some(d20 as i32 + d4 as i32));
    assert!(event.message.ends_with(&format!(" (+1d4 bless: {d4})")), "{}", event.message);

    let mut dex_only = saver_with(&[]);
    dex_only.active_modifiers.push(bless_on("saver", ModifierTarget::SavingThrows { ability: Some(Ability::Dex) }));
    let (wis, _, _) = save_by(&mut dex_only, save_on(Ability::Wis), 6);
    assert_eq!(wis.total, Some(d20 as i32), "a Dexterity die stays off a Wisdom save");
}

#[test]
fn an_automatic_save_failure_rolls_no_die() {
    let mut state = saver_with(&[Condition::Paralyzed]);
    state.active_modifiers.push(bless_on("saver", all_saves()));
    let (event, _, after) = save_by(&mut state, save_on(Ability::Dex), 5);
    assert_eq!(after, Stream::from_seed(5).state());
    assert!(!event.message.contains("1d4"), "{}", event.message);
}

#[test]
fn a_die_reaches_concentration_and_repeat_saves() {
    let mut state = saver_with(&[]);
    state.combatants[0].concentration = Some("bless".into());
    state.active_modifiers.push(bless_on("saver", all_saves()));
    let mut stream = Stream::from_seed(4);
    let mut events = vec![];
    resolve_effect(&mut state, &mut stream, "fighter", fx(serde_json::json!({"damage": {"dice": "1d1", "modifier": 1, "type": "fire"}})), &["saver".to_string()], &mut events).unwrap();
    let save = events.iter().find(|e| e.kind == "concentration_save").expect("a concentration save");
    assert_eq!(save.total, Some(save.roll.unwrap() as i32 + face_after(&save.message, "(+1d4 bless:")), "{}", save.message);

    let mut state = saver_with(&[]);
    state.active_modifiers.push(bless_on("saver", all_saves()));
    state.combatants[0].conditions.push(ConditionInstance { condition: Condition::Restrained, duration: Duration::UntilSave { ability: Ability::Str, dc: None, concentration: false }, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
    let mut events = vec![];
    process_repeat_saves(&mut state, "saver", &mut events).unwrap();
    let save = &events[0];
    assert_eq!(save.total, Some(save.roll.unwrap() as i32 + face_after(&save.message, "(+1d4 bless:")), "{}", save.message);
}
