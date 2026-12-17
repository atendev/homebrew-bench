use super::*;

#[test]
fn a_kobold_attacks_with_disadvantage_only_in_sunlight() {
    use crate::effect::Lighting::*;
    assert_eq!(attack_disposition("kobold-warrior", Sunlight), RollDisposition::Disadvantage);
    for lighting in [Unspecified, DimLight, BrightLight] {
        assert_eq!(attack_disposition("kobold-warrior", lighting), RollDisposition::Normal, "{lighting:?}");
    }
}

#[test]
fn a_cloaker_attacks_with_disadvantage_in_bright_light_and_sunlight() {
    use crate::effect::Lighting::*;
    assert_eq!(attack_disposition("cloaker", BrightLight), RollDisposition::Disadvantage);
    assert_eq!(attack_disposition("cloaker", Sunlight), RollDisposition::Disadvantage);
    assert_eq!(attack_disposition("cloaker", DimLight), RollDisposition::Normal);
}

#[test]
fn a_lighting_attack_names_the_trait_and_others_do_not() {
    let dagger = |state: &mut EncounterState| {
        let effect = stat_block(state, &state.combatants[0]).unwrap().actions[0].effects[0].clone();
        let mut events = vec![];
        resolve_effect(state, &mut Stream::from_seed(3), "kobold-warrior", effect, &["fighter".into()], &mut events).unwrap();
        events.into_iter().find(|e| e.kind == "attack").unwrap().message
    };
    let sunlit = dagger(&mut lit(fixture_block("kobold-warrior"), crate::effect::Lighting::Sunlight));
    assert!(sunlit.ends_with("(Disadvantage: Sunlight Sensitivity, sunlight)"), "{sunlit}");
    let plain = dagger(&mut lit(fixture_block("kobold-warrior"), crate::effect::Lighting::Unspecified));
    assert!(!plain.contains("Sunlight"), "{plain}");
}

#[test]
fn darkness_blinds_a_creature_without_darkvision_to_everyone() {
    let state = dark(true);
    let (monster, fighter) = (&state.combatants[0], &state.combatants[1]);
    assert!(sees(&state, monster, fighter));
    assert_eq!(unseen_reason(&state, fighter, monster).unwrap(), "fighter cannot see kobold-warrior in darkness");
    assert_eq!(disposition(&state, monster, fighter, &sword()), RollDisposition::Advantage);
    assert_eq!(disposition(&state, fighter, monster, &sword()), RollDisposition::Disadvantage);
    let blind = dark(false);
    assert_eq!(disposition(&blind, &blind.combatants[0], &blind.combatants[1], &sword()), RollDisposition::Normal);
    assert_eq!(disposition(&blind, &blind.combatants[1], &blind.combatants[0], &sword()), RollDisposition::Normal);
}

#[test]
fn darkness_names_one_reason_after_invisible_and_blinded() {
    let mut state = dark(false);
    let cond = |condition| ConditionInstance { condition, duration: Duration::Rounds(1), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None };
    state.combatants[0].conditions.push(cond(Condition::Invisible));
    assert!(unseen_reason(&state, &state.combatants[1], &state.combatants[0]).unwrap().ends_with("who is invisible"));
    state.combatants[1].conditions.push(cond(Condition::Blinded));
    state.combatants[0].conditions.clear();
    assert!(unseen_reason(&state, &state.combatants[1], &state.combatants[0]).unwrap().contains("is blinded"));
    state.combatants[1].conditions.clear();
    state.stat_blocks[1].stat_block.senses.truesight = Some(30);
    assert!(sees(&state, &state.combatants[1], &state.combatants[0]));
}

#[test]
fn darkness_stops_an_opportunity_attack_from_a_reactor_without_sight() {
    let mut state = provoking_encounter(0);
    state.settings.lighting = crate::effect::Lighting::Darkness;
    let err = opportunity_eligibility(&state, 1, 0).unwrap_err();
    assert!(matches!(&err, Ineligible::Unseen(why) if why.contains("in darkness")));
    state.stat_blocks.iter_mut().for_each(|b| b.stat_block.senses.darkvision = Some(60));
    assert!(opportunity_eligibility(&state, 1, 0).is_ok());
}

#[test]
fn darkness_frees_a_ranged_attacker_whose_adjacent_enemy_cannot_see() {
    let mut state = dark(false);
    state.combatants[0].engagement.push("fighter".into());
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &bow()), RollDisposition::Normal);
    state.stat_blocks[1].stat_block.senses.darkvision = Some(60);
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &bow()), RollDisposition::Disadvantage);
}

#[test]
fn a_shadow_saves_with_disadvantage_in_sunlight_keeping_the_lower_of_two_d20s() {
    for seed in 0..20 {
        let mut probe = Stream::from_seed(seed);
        let (a, b) = (probe.roll_die(20), probe.roll_die(20));
        let (event, after) = save_of(&mut lit(fixture_block("shadow"), crate::effect::Lighting::Sunlight), "shadow", seed);
        assert_eq!(event.roll, Some(a.min(b)));
        assert_eq!(after, probe.state());
        assert!(event.message.ends_with("(Disadvantage: Sunlight Weakness, sunlight)"), "{}", event.message);
    }
}

#[test]
fn a_straight_save_draws_one_d20() {
    for lighting in [crate::effect::Lighting::Unspecified, crate::effect::Lighting::BrightLight] {
        let mut probe = Stream::from_seed(9);
        let a = probe.roll_die(20);
        let (event, after) = save_of(&mut lit(fixture_block("shadow"), lighting), "shadow", 9);
        assert_eq!((event.roll, after), (Some(a), probe.state()));
        assert_eq!(event.message, format!("shadow {} the save", if event.total.unwrap() >= 15 { "passes" } else { "fails" }));
    }
}

#[test]
fn save_sources_cancel_whatever_their_count_or_order() {
    let traits = [("a", "disadvantage"), ("b", "disadvantage"), ("c", "advantage")];
    for flip in [false, true] {
        for rotation in 0..3 {
            let mut block = test_stat_block("saver", "Saver", 20, 10);
            block.traits = traits.iter().map(|(n, d)| {
                let other = if *d == "advantage" { "disadvantage" } else { "advantage" };
                save_trait(n, if flip { other } else { d })
            }).collect();
            block.traits.rotate_left(rotation);
            let state = lit(block, crate::effect::Lighting::Sunlight);
            assert_eq!(save_disposition(&state, &state.combatants[0], Ability::Dex), RollDisposition::Normal, "flip {flip} rotation {rotation}");
        }
    }
}

#[test]
fn a_pc_save_with_disadvantage_asks_for_two_d20s() {
    let mut block = pc_block("pc", 20);
    block.traits.push(save_trait("Glare", "disadvantage"));
    let mut state = lit(block, crate::effect::Lighting::Sunlight);
    state.settings.pc_dice = PcDice::Ask;
    save_of(&mut state, "pc", 1);
    assert_eq!(state.player_dice.next_prompt(), Some((20, "pc".to_string(), 2)));
}

#[test]
fn a_sunlight_sensitive_concentration_save_rolls_with_disadvantage() {
    let concentration_save = |lighting: crate::effect::Lighting, seed: u64| {
        let mut block = test_stat_block("adept", "Adept", 50, 10);
        block.traits.push(save_trait("Sunlight Sensitivity", "disadvantage"));
        let mut state = lit(block, lighting);
        state.combatants[0].concentration = Some("bless".into());
        let mut stream = Stream::from_seed(seed);
        let mut events = vec![];
        apply_damage(&mut state, &mut stream, "adept", 5, Some("fighter"), false, false, &mut events).unwrap();
        (events.into_iter().find(|e| e.kind == "concentration_save").unwrap(), stream.state())
    };
    for seed in 0..10 {
        let mut probe = Stream::from_seed(seed);
        let (a, b) = (probe.roll_die(20), probe.roll_die(20));
        let (event, after) = concentration_save(crate::effect::Lighting::Sunlight, seed);
        assert_eq!((event.roll, after), (Some(a.min(b)), probe.state()));
        assert!(event.message.ends_with("(Disadvantage: Sunlight Sensitivity, sunlight)"), "{}", event.message);
        let mut probe = Stream::from_seed(seed);
        let a = probe.roll_die(20);
        let (event, after) = concentration_save(crate::effect::Lighting::Unspecified, seed);
        assert_eq!((event.roll, after), (Some(a), probe.state()));
    }
}
