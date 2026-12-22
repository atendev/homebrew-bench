use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn haste_gives_its_bearer_advantage_on_dexterity_saves_and_the_caster_none() {
    let mut state = caster_and(true, "haste");
    act(&mut state, "mage", "haste", &["other"]).unwrap();
    let disposition_of = |id: &str, ability| save_disposition(&state, &state.combatants[index_of(&state, id).unwrap()], ability);
    assert_eq!(disposition_of("other", Ability::Dex), RollDisposition::Advantage);
    assert_eq!(disposition_of("other", Ability::Str), RollDisposition::Normal);
    assert_eq!(disposition_of("mage", Ability::Dex), RollDisposition::Normal);
}

#[test]
fn a_restrained_target_has_disadvantage_on_dexterity_saves_only() {
    for seed in 0..10 {
        let mut probe = Stream::from_seed(seed);
        let (a, b) = (probe.roll_die(20), probe.roll_die(20));
        let (event, _, after) = save_by(&mut saver_with(&[Condition::Restrained]), save_on(Ability::Dex), seed);
        assert_eq!((event.roll, after), (Some(a.min(b)), probe.state()));
        let mut probe = Stream::from_seed(seed);
        let a = probe.roll_die(20);
        let (event, _, after) = save_by(&mut saver_with(&[Condition::Restrained]), save_on(Ability::Str), seed);
        assert_eq!((event.roll, after), (Some(a), probe.state()));
    }
}

#[test]
fn an_advantage_source_cancels_restrained_on_a_dexterity_save() {
    let mut sunlit = saver_with(&[Condition::Restrained]);
    sunlit.stat_blocks[0].stat_block.traits.push(save_trait("Sun Glow", "advantage"));
    sunlit.settings.lighting = crate::effect::Lighting::Sunlight;
    let mut hasted = saver_with(&[Condition::Restrained]);
    hasted.active_modifiers.push(borne("saver", "fighter", Some("haste"), ModifierTarget::SavingThrows { ability: Some(Ability::Dex) }, ModifierChange::Advantage));
    for state in [&sunlit, &hasted] {
        assert_eq!(save_disposition(state, &state.combatants[0], Ability::Dex), RollDisposition::Normal);
        let mut probe = Stream::from_seed(4);
        let a = probe.roll_die(20);
        let (event, _, after) = save_by(&mut state.clone(), save_on(Ability::Dex), 4);
        assert_eq!((event.roll, after), (Some(a), probe.state()));
    }
}

#[test]
fn incapacitating_conditions_fail_strength_and_dexterity_saves_without_a_die() {
    let named = [(Condition::Paralyzed, "paralyzed"), (Condition::Petrified, "petrified"), (Condition::Stunned, "stunned"), (Condition::Unconscious, "unconscious")];
    for (condition, name) in named {
        for (ability, word) in [(Ability::Str, "Strength"), (Ability::Dex, "Dexterity")] {
            let (event, _, after) = save_by(&mut saver_with(&[condition]), save_on(ability), 5);
            assert_eq!(after, Stream::from_seed(5).state(), "{name} {word} draws no die");
            assert_eq!(event.message, format!("saver fails the save automatically ({name}, {word})"));
            assert_eq!((event.roll, event.total), (None, None));
        }
    }
}

#[test]
fn a_paralyzed_target_rolls_a_constitution_save() {
    let mut probe = Stream::from_seed(5);
    let a = probe.roll_die(20);
    let (event, _, after) = save_by(&mut saver_with(&[Condition::Paralyzed]), save_on(Ability::Con), 5);
    assert_eq!((event.roll, after), (Some(a), probe.state()));
}

#[test]
fn a_downed_or_stable_pc_fails_a_dexterity_save_automatically() {
    for down in [EndState::Unconscious, EndState::Stable] {
        let mut state = saver_with(&[]);
        state.combatants[0].hp = 0;
        state.combatants[0].end_state = down;
        let (event, _, after) = save_by(&mut state, save_on(Ability::Dex), 5);
        assert_eq!(after, Stream::from_seed(5).state(), "{down:?}");
        assert_eq!(event.message, "saver fails the save automatically (unconscious, Dexterity)");
    }
}

#[test]
fn an_automatically_failed_pc_save_prompts_nothing() {
    let mut state = lit(pc_block("saver", 20), crate::effect::Lighting::Unspecified);
    state.settings.pc_dice = PcDice::Ask;
    state.combatants[0].conditions.push(sourced(Condition::Stunned, None));
    save_by(&mut state, save_on(Ability::Dex), 1);
    assert_eq!(state.player_dice.next_prompt(), None);
}

#[test]
fn an_automatic_failure_applies_the_failed_save_effects() {
    let save = crate::effect::SavingThrow {
        dc: 100,
        damage: vec![gated("1d1", 2, DamageType::Fire, None, false)],
        on_failure: vec![fx(serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}}))],
        ..dex_save()
    };
    let mut rolled = saver_with(&[]);
    let (event, _, _) = save_by(&mut rolled, save.clone(), 5);
    assert!(event.roll.is_some());
    let mut automatic = saver_with(&[Condition::Paralyzed]);
    let (event, _, _) = save_by(&mut automatic, save, 5);
    assert!(event.roll.is_none());
    for state in [&rolled, &automatic] {
        assert_eq!(state.combatants[0].hp, 47);
        assert!(state.combatants[0].conditions.iter().any(|i| i.condition == Condition::Prone));
    }
}

#[test]
fn a_stunned_creature_fails_its_strength_repeat_save_without_a_die() {
    let mut state = saver_with(&[Condition::Stunned]);
    state.combatants[0].conditions.push(ConditionInstance {
        condition: Condition::Restrained,
        duration: Duration::UntilSave { ability: Ability::Str, dc: None, concentration: false },
        source: None,
        ends_on_damage: false,
        started_round: 0,
        source_ability: None, zone: None, escape: None,
    });
    let before = state.rng.clone();
    let mut events = vec![];
    process_repeat_saves(&mut state, "saver", &mut events).unwrap();
    assert_eq!(state.rng, before);
    assert_eq!(events[0].message, "saver fails the save automatically (stunned, Strength)");
    assert_eq!(events[0].kind, "repeat_save");
    assert_eq!(state.combatants[0].conditions.len(), 2);
}

#[test]
fn a_legacy_save_modifier_gives_no_advantage_as_on_0_1_5() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.5-state.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.5 state loads");
    assert!(state.active_modifiers.iter().any(|m| m.is_legacy() && matches!(m.change, ModifierChange::Advantage)));
    let caster = &state.combatants[index_of(&state, CASTER).unwrap()];
    assert_eq!(save_disposition(&state, caster, Ability::Dex), RollDisposition::Normal);
}

#[test]
fn a_save_note_names_every_source_behind_the_roll_and_nothing_when_they_cancel() {
    let (event, _, _) = save_by(&mut saver_with(&[Condition::Restrained]), save_on(Ability::Dex), 4);
    assert!(event.message.ends_with("the save (Disadvantage: restrained)"), "{}", event.message);

    let mut hasted = saver_with(&[]);
    hasted.active_modifiers.push(borne("saver", "fighter", Some("haste"), ModifierTarget::SavingThrows { ability: Some(Ability::Dex) }, ModifierChange::Advantage));
    let (event, _, _) = save_by(&mut hasted, save_on(Ability::Dex), 4);
    assert!(event.message.ends_with("the save (Advantage: haste)"), "{}", event.message);

    let mut sunlit = saver_with(&[Condition::Restrained]);
    sunlit.stat_blocks[0].stat_block.traits.push(save_trait("Sun Glow", "advantage"));
    sunlit.settings.lighting = crate::effect::Lighting::Sunlight;
    let (event, _, _) = save_by(&mut sunlit, save_on(Ability::Dex), 4);
    assert!(event.message.ends_with("the save"), "{}", event.message);
}

#[test]
fn an_attack_note_is_empty_when_lighting_is_cancelled() {
    let mut state = lit(fixture_block("kobold-warrior"), crate::effect::Lighting::Sunlight);
    state.combatants[1].conditions.push(sourced(Condition::Blinded, None));
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &sword()), RollDisposition::Normal);
    let effect = stat_block(&state, &state.combatants[0]).unwrap().actions[0].effects[0].clone();
    let mut events = vec![];
    resolve_effect(&mut state, &mut Stream::from_seed(3), "kobold-warrior", effect, &["fighter".into()], &mut events).unwrap();
    let attack = events.into_iter().find(|e| e.kind == "attack").unwrap().message;
    assert!(!attack.contains("Sunlight"), "{attack}");
}

#[test]
fn a_self_teleport_frees_the_actor_and_leaves_other_engagements() {
    let mut state = blinker_state(serde_json::from_str(SELF_TELEPORT).unwrap());
    let events = act(&mut state, "blinker", "blink", &["fighter"]).unwrap();
    assert!(engaged_with(&state, "blinker").is_empty());
    assert!(engaged_with(&state, "paladin").is_empty());
    assert_eq!(engaged_with(&state, "fighter"), vec!["cleric"]);
    assert!(events.iter().any(|e| e.kind == "teleport" && e.message == "blinker teleports up to 30 feet"), "{events:?}");
}

#[test]
fn a_self_teleport_with_no_target_moves_the_actor() {
    let mut state = blinker_state(serde_json::from_str(SELF_TELEPORT).unwrap());
    act(&mut state, "blinker", "blink", &[]).unwrap();
    assert!(engaged_with(&state, "blinker").is_empty());
}

#[test]
fn a_self_teleport_in_a_multiattack_moves_the_actor() {
    let mut state = blinker_state(serde_json::json!({"multiattack": {"steps": [{"action": {"action_id": "hop", "count": 1}}]}}));
    let hop = ability("hop", vec![fx(serde_json::from_str(SELF_TELEPORT).unwrap())], None);
    state.stat_blocks.iter_mut().find(|s| s.id == "blinker").unwrap().stat_block.actions.push(hop);
    act(&mut state, "blinker", "blink", &["fighter"]).unwrap();
    assert!(engaged_with(&state, "blinker").is_empty());
    assert!(engaged_with(&state, "paladin").is_empty());
}

#[test]
fn a_target_teleport_under_on_hit_frees_the_hit_target() {
    let mut state = blinker_state(serde_json::json!({"attack": {"modifier": 100, "reach": 5, "target_count": 1,
        "damage": [], "on_hit": [{"teleport": {"range": 30, "destination": "away", "subject": "target"}}]}}));
    act(&mut state, "blinker", "blink", &["fighter"]).unwrap();
    assert!(engaged_with(&state, "fighter").is_empty());
    assert_eq!(engaged_with(&state, "blinker"), vec!["paladin"]);
    assert!(engaged_with(&state, "cleric").is_empty());
}

#[test]
fn a_gated_self_teleport_leaves_the_freed_pairs_at_near_and_other_bands_alone() {
    let mut state = ranged_blinker_state(serde_json::from_str(SELF_TELEPORT).unwrap(), true);
    state.combatants.iter_mut().find(|c| c.id == "paladin").unwrap().engagement.clear();
    state.combatants.iter_mut().find(|c| c.id == "blinker").unwrap().engagement.retain(|id| id != "fighter");
    act(&mut state, "blinker", "blink", &[]).unwrap();
    for other in ["fighter", "paladin"] {
        assert_eq!(range(&state, "blinker", other), RangeBand::Near, "{other}");
        assert_eq!(range(&state, other, "blinker"), RangeBand::Near, "{other}");
    }
    assert_eq!(range(&state, "blinker", "cleric"), RangeBand::Far);
    assert_eq!(range(&state, "fighter", "cleric"), RangeBand::Engaged);
    assert_eq!(range(&state, "cleric", "paladin"), RangeBand::Far);
}

#[test]
fn a_gated_target_teleport_leaves_the_target_near_its_freed_pairs() {
    let mut state = ranged_blinker_state(serde_json::json!({"attack": {"modifier": 100, "reach": 5, "target_count": 1,
        "damage": [], "on_hit": [{"teleport": {"range": 30, "destination": "away", "subject": "target"}}]}}), true);
    act(&mut state, "blinker", "blink", &["fighter"]).unwrap();
    for (a, b) in [("fighter", "blinker"), ("blinker", "fighter"), ("fighter", "cleric"), ("cleric", "fighter")] {
        assert_eq!(range(&state, a, b), RangeBand::Near, "{a} to {b}");
    }
    assert_eq!(range(&state, "blinker", "paladin"), RangeBand::Engaged);
}

#[test]
fn an_ungated_teleport_leaves_every_band_as_it_was() {
    let mut state = ranged_blinker_state(serde_json::from_str(SELF_TELEPORT).unwrap(), false);
    let before: Vec<_> = state.combatants.iter().map(|c| c.ranges.clone()).collect();
    act(&mut state, "blinker", "blink", &[]).unwrap();
    assert!(engaged_with(&state, "blinker").is_empty());
    assert_eq!(state.combatants.iter().map(|c| c.ranges.clone()).collect::<Vec<_>>(), before);
}

#[test]
fn a_gated_teleport_adds_no_missing_range_entry() {
    let mut state = blinker_state(serde_json::from_str(SELF_TELEPORT).unwrap());
    state.settings.rules_vintage = RulesVintage::TeleportNear;
    act(&mut state, "blinker", "blink", &[]).unwrap();
    assert!(state.combatants.iter().all(|c| c.ranges.is_empty()));
}

#[test]
fn a_top_level_target_teleport_with_no_target_is_refused() {
    let mut state = blinker_state(serde_json::json!({"teleport": {"range": 30, "destination": "away", "subject": "target"}}));
    let err = act(&mut state, "blinker", "blink", &[]).unwrap_err();
    assert!(matches!(&err, EngineError::Illegal(m) if m == "a teleport of its target needs a target"), "{err:?}");
}

#[test]
fn a_snapshot_holding_a_self_teleport_verifies_and_round_trips_without_a_subject() {
    let state = blinker_state(serde_json::from_str(SELF_TELEPORT).unwrap());
    let snapshot = &state.stat_blocks[0];
    let json = serde_json::to_string(snapshot).unwrap();
    assert!(!json.contains("subject"), "{json}");
    let loaded: StatBlockSnapshot = serde_json::from_str(&json).unwrap();
    assert!(loaded.verify());
    assert_eq!(serde_json::to_string(&loaded).unwrap(), json);
}

#[test]
fn a_teleport_subject_defaults_to_self_and_serializes_without_it() {
    let old = r#"{"teleport":{"range":30,"destination":"unoccupied space you can see"}}"#;
    let effect: Effect = serde_json::from_str(old).unwrap();
    assert!(matches!(&effect, Effect::Teleport(t) if t.subject == TeleportSubject::Actor));
    assert_eq!(serde_json::to_string(&effect).unwrap(), old);
    let target: Effect = serde_json::from_str(r#"{"teleport": {"range": 30, "destination": "away", "subject": "target"}}"#).unwrap();
    assert!(serde_json::to_string(&target).unwrap().contains(r#""subject":"target""#));
}
