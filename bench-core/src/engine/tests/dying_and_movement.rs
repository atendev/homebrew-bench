use super::*;

#[test]
fn a_hit_on_a_downed_pc_adds_death_save_failures() {
    for seed in 1..60 {
        let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
            pc.hp = 0;
            pc.end_state = EndState::Unconscious;
        });
        state.rng = RngState::new(seed);
        let events = act(&mut state, "brute", "smash", &["pc"]).unwrap();
        let natural = events.iter().find(|e| e.kind == "attack").and_then(|e| e.roll).unwrap();
        let expected = match natural {
            1 => 0,
            20 => 2,
            _ => 1,
        };
        assert_eq!(state.combatants[0].death_saves.failures, expected, "seed {seed} rolled {natural}");
        assert_eq!(state.combatants[0].hp, 0, "damage while down never goes below 0");
    }
}

#[test]
fn three_failures_from_hits_kill_a_downed_pc() {
    let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
        pc.hp = 0;
        pc.end_state = EndState::Unconscious;
        pc.death_saves.failures = 2;
    });
    state.rng = RngState::new(2);
    let events = act(&mut state, "brute", "smash", &["pc"]).unwrap();
    if events.iter().any(|e| e.kind == "damage") {
        assert_eq!(state.combatants[0].end_state, EndState::Dead);
    }
}

#[test]
fn massive_damage_kills_a_pc_outright() {
    let mut state = brute_vs_pc(10, smash(30, "1d1", 40), |_| {});
    state.rng = RngState::new(3);
    let events = act(&mut state, "brute", "smash", &["pc"]).unwrap();
    assert!(events.iter().any(|e| e.kind == "damage"));
    assert_eq!(state.combatants[0].end_state, EndState::Dead);
}

#[test]
fn the_dying_field_not_the_class_decides_who_makes_death_saves() {
    let mut state = brute_vs_pc(10, smash(30, "1d1", 12), |_| {});
    state.stat_blocks[0].stat_block.class = None;
    state.rng = RngState::new(3);
    act(&mut state, "brute", "smash", &["pc"]).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Unconscious, "dying creature without a class");

    let mut state = brute_vs_pc(10, smash(30, "1d1", 12), |_| {});
    state.stat_blocks[0].stat_block.dying = false;
    state.rng = RngState::new(3);
    act(&mut state, "brute", "smash", &["pc"]).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Dead, "classed creature without the dying rules");
}

#[test]
fn healing_a_downed_pc_restores_consciousness_and_clears_saves() {
    let mut block = caster_block(1);
    block.actions.push(ability("mend", vec![fx(serde_json::json!({"heal": {"dice": "1d1", "modifier": 4}}))], None));
    let mut downed = test_combatant("pc", "pc", 20, "ally");
    downed.hp = 0;
    downed.end_state = EndState::Unconscious;
    downed.death_saves = DeathSaves { successes: 1, failures: 2 };
    let mut state = test_encounter(vec![block, pc_block("pc", 20)], vec![test_combatant("mage", "mage", 30, "ally"), downed]);
    let events = act(&mut state, "mage", "mend", &["pc"]).unwrap();
    assert!(events.iter().any(|e| e.kind == "revive"));
    assert_eq!((state.combatants[1].hp, state.combatants[1].end_state), (5, EndState::Active));
    assert_eq!(state.combatants[1].death_saves.failures, 0);
}

#[test]
fn heal_and_temp_hp_events_are_marked_when_every_die_was_entered() {
    let mut state = asking_caster(vec![3, 4, 5], false);
    state.combatants[0].hp = 10;
    state.combatants[1].hp = 0;
    state.combatants[1].end_state = EndState::Unconscious;
    let healed = act(&mut state, "mage", "mend", &["pc", "mage"]).unwrap();
    let marks: Vec<_> = healed.iter().filter(|e| e.kind == "heal" || e.kind == "revive").map(|e| (e.kind.as_str(), e.player_dice)).collect();
    assert_eq!(marks, [("revive", true), ("heal", true), ("heal", true)], "{healed:?}");
    assert_eq!((state.combatants[0].hp, state.combatants[1].hp), (18, 8));
    let warded = act(&mut state, "mage", "ward", &["pc"]).unwrap();
    let temp = warded.iter().find(|e| e.kind == "temp_hp").expect("temp hp event");
    assert!(temp.player_dice, "{warded:?}");
    assert_eq!(temp.message, "pc gains 7 temporary HP");
    assert_eq!(state.combatants[1].temp_hp, 7);
}

#[test]
fn heal_and_temp_hp_with_an_engine_die_are_not_marked() {
    let mut state = asking_caster(vec![3], true);
    let healed = act(&mut state, "mage", "mend", &["pc"]).unwrap();
    assert!(!healed.iter().find(|e| e.kind == "heal").unwrap().player_dice, "{healed:?}");
    let warded = act(&mut state, "mage", "ward", &["pc"]).unwrap();
    assert!(!warded.iter().find(|e| e.kind == "temp_hp").unwrap().player_dice, "{warded:?}");
    let mut state = asking_caster(vec![], false);
    state.settings.pc_dice = PcDice::Engine;
    let warded = act(&mut state, "mage", "ward", &[]).unwrap();
    let temp = warded.iter().find(|e| e.kind == "temp_hp").unwrap();
    assert!(!temp.player_dice && temp.target_id.as_deref() == Some("mage"), "{warded:?}");
}

#[test]
fn death_save_events_carry_the_d20_and_mark_an_entered_face() {
    for (face, fills, marked) in [(Some(12), false, true), (Some(1), false, true), (None, true, false)] {
        let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
            pc.hp = 0;
            pc.end_state = EndState::Unconscious;
        });
        state.settings.pc_dice = PcDice::Ask;
        state.player_dice.faces = face.into_iter().collect();
        state.player_dice.engine_fills_rest = fills;
        let events = death_save_turn(&mut state, "brute", "pc");
        let save = events.iter().find(|e| e.kind == "death_save").expect("death save");
        assert_eq!(save.player_dice, marked, "{events:?}");
        assert!(save.roll.is_some(), "{events:?}");
        if let Some(face) = face {
            assert_eq!(save.roll, Some(face));
        }
    }
}

#[test]
fn a_natural_20_death_save_wakes_the_creature_and_it_takes_its_turn() {
    let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
        pc.hp = 0;
        pc.end_state = EndState::Unconscious;
        pc.death_saves.failures = 2;
    });
    state.settings.pc_dice = PcDice::Ask;
    state.player_dice.faces = [20].into_iter().collect();
    let events = death_save_turn(&mut state, "brute", "pc");
    assert!(events.iter().any(|e| e.kind == "death_save" && e.roll == Some(20)), "{events:?}");
    assert!(!events.iter().any(|e| e.kind == "forfeit" && e.target_id.as_deref() == Some("pc")), "{events:?}");
    let pc = state.combatants.iter().find(|c| c.id == "pc").unwrap();
    assert_eq!((pc.hp, pc.end_state, pc.death_saves.failures), (1, EndState::Active, 0));
    assert_eq!(state.active_turn.as_deref(), Some("pc"));
}

#[test]
fn legendary_actions_follow_the_per_round_budget() {
    let mut dragon = test_stat_block("dragon", "Dragon", 100, 18);
    dragon.legendary_uses_per_round = 2;
    dragon.legendary_actions.push(smash(5, "1d1", 0));
    let mut state = test_encounter(
        vec![dragon, pc_block("pc", 200)],
        vec![test_combatant("pc", "pc", 200, "ally"), test_combatant("dragon", "dragon", 100, "enemy")],
    );
    let targets = ["pc".to_string()];
    use_legendary_action(&mut state, "dragon", "smash", &targets).unwrap();
    use_legendary_action(&mut state, "dragon", "smash", &targets).unwrap();
    assert!(matches!(use_legendary_action(&mut state, "dragon", "smash", &targets), Err(EngineError::Illegal(_))));
    end_turn_step(&mut state).unwrap();
    assert_eq!(state.active_turn.as_deref(), Some("dragon"));
    end_turn_step(&mut state).unwrap();
    assert_eq!(legendary_uses_left(&state, "dragon"), Ok(2), "the budget reset at the dragon's turn start");
    use_legendary_action(&mut state, "dragon", "smash", &targets).unwrap();
}

#[test]
fn cooldown_abilities_come_back_at_the_start_of_the_owners_turn() {
    let mut block = test_stat_block("brute", "Brute", 50, 10);
    let mut slam = smash(5, "1d1", 0);
    slam.usage = Some(Usage::CooldownUntilNextTurn);
    block.actions.push(slam);
    let mut state = test_encounter(vec![block, pc_block("pc", 200)], vec![
        test_combatant("brute", "brute", 50, "enemy"),
        test_combatant("pc", "pc", 200, "ally"),
    ]);
    act(&mut state, "brute", "smash", &["pc"]).unwrap();
    let entry = state.stat_blocks[0].stat_block.actions[0].clone();
    assert!(!ability_ready(&state, "brute", &entry));
    end_turn_step(&mut state).unwrap();
    end_turn_step(&mut state).unwrap();
    assert_eq!(state.active_turn.as_deref(), Some("brute"));
    assert!(ability_ready(&state, "brute", &entry));
}

#[test]
fn area_wrapper_caps_the_targets_it_resolves() {
    let mut block = test_stat_block("drake", "Drake", 50, 10);
    block.actions.push(ability(
        "spit",
        vec![fx(serde_json::json!({"area": {"area": {"cone": {"size": 15}}, "origin": "self_", "target_count": 2,
            "effect": {"damage": {"dice": "1d1", "type": "acid", "modifier": 2}}}}))],
        None,
    ));
    let mut blocks = vec![block];
    let mut combatants = vec![test_combatant("drake", "drake", 50, "enemy")];
    for id in ["a", "b", "c"] {
        blocks.push(pc_block(id, 20));
        combatants.push(test_combatant(id, id, 20, "ally"));
    }
    let mut state = test_encounter(blocks, combatants);
    act(&mut state, "drake", "spit", &["a", "b", "c"]).unwrap();
    let hp: Vec<i32> = state.combatants[1..].iter().map(|c| c.hp).collect();
    assert_eq!(hp, vec![17, 17, 20]);
}

#[test]
fn failed_saves_apply_their_on_failure_effects() {
    let mut block = test_stat_block("gorgon", "Gorgon", 50, 10);
    block.actions.push(ability(
        "gaze",
        vec![fx(serde_json::json!({"saving_throw": {"ability": "con", "dc": 40, "half_on_success": false,
            "no_damage_on_success": true, "damage": [], "on_failure":[{"condition": {"condition": "restrained", "duration": {"rounds": 1}}}]}}))],
        None,
    ));
    let mut state = test_encounter(vec![block, pc_block("pc", 20)], vec![
        test_combatant("gorgon", "gorgon", 50, "enemy"),
        test_combatant("pc", "pc", 20, "ally"),
    ]);
    act(&mut state, "gorgon", "gaze", &["pc"]).unwrap();
    assert!(state.combatants[1].conditions.iter().any(|c| c.condition == Condition::Restrained));
}

#[test]
fn damage_ends_conditions_marked_ends_on_damage() {
    let blocks = vec![test_stat_block("a", "A", 20, 10), test_stat_block("b", "B", 20, 10)];
    let mut state = test_encounter(blocks, vec![test_combatant("a", "a", 20, "ally"), test_combatant("b", "b", 20, "enemy")]);
    state.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Unconscious, duration: Duration::Concentration, source: Some("a".into()), ends_on_damage: true, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    state.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Prone, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    let events = strike(&mut state, "a", "b", 3).unwrap();
    let left: Vec<Condition> = state.combatants[1].conditions.iter().map(|c| c.condition).collect();
    assert_eq!(left, vec![Condition::Prone]);
    assert!(events.iter().any(|e| e.message.contains("roused")));
}

#[test]
fn breaking_concentration_ends_what_it_held() {
    let blocks = vec![test_stat_block("a", "A", 20, 10), test_stat_block("b", "B", 20, 10)];
    let mut state = test_encounter(blocks, vec![test_combatant("a", "a", 20, "ally"), test_combatant("b", "b", 20, "enemy")]);
    state.combatants[0].concentration = Some("hold-person".into());
    state.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Paralyzed, duration: Duration::Concentration, source: Some("a".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    state.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Prone, duration: Duration::Concentration, source: Some("b".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    state.active_modifiers.push(ActiveModifier { magic: Default::default(), target: ModifierTarget::ArmorClass, change: ModifierChange::Add(2), remaining: Duration::Concentration, source: Some("a".into()), bearer: None, source_ability: None, ends_on_damage: false, on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None, started_round: 0, while_condition: None });
    end_concentration(&mut state, &["a".to_string()]).unwrap();
    assert_eq!(state.combatants[1].conditions.len(), 1);
    assert_eq!(state.combatants[1].conditions[0].condition, Condition::Prone);
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn moving_mirrors_the_band_on_the_target() {
    let blocks = vec![test_stat_block("a", "A", 20, 10), test_stat_block("b", "B", 20, 10)];
    let mut state = test_encounter(blocks, vec![test_combatant("a", "a", 20, "ally"), test_combatant("b", "b", 20, "enemy")]);
    state.combatants[0].ranges.insert("b".into(), RangeBand::Near);
    state.combatants[1].ranges.insert("a".into(), RangeBand::Near);
    move_step(&mut state, "a", Some("b"), RangeBand::Far, 30, &[], &[]).unwrap();
    assert_eq!(state.combatants[1].ranges["a"], RangeBand::Far);
}

#[test]
fn untargeted_move_changes_the_band_to_everyone() {
    let mut state = three_way_encounter();
    let events = move_step(&mut state, "a", None, RangeBand::Far, 35, &[], &[]).unwrap();
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Far);
    assert_eq!(state.combatants[0].ranges["c"], RangeBand::Far);
    assert_eq!(state.combatants[1].ranges["a"], RangeBand::Far);
    assert_eq!(state.combatants[2].ranges["a"], RangeBand::Far);
    assert!(state.combatants[0].engagement.is_empty());
    assert!(state.combatants[1].engagement.is_empty());
    let attacks: Vec<_> = events.iter().filter(|e| e.kind == "opportunity_attack").collect();
    assert_eq!(attacks.len(), 1);
    assert!(attacks[0].message.starts_with("b may use"));
}

#[test]
fn untargeted_move_costs_the_largest_single_pair() {
    let mut state = three_way_encounter();
    let err = move_step(&mut state, "a", None, RangeBand::Far, 30, &[], &[]).unwrap_err();
    assert!(err.to_string().contains("35 feet"));
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Engaged);
    move_step(&mut state, "a", None, RangeBand::Far, 35, &[], &[]).unwrap();
    assert_eq!(state.combatants[0].action_economy.movement_used_feet, 35);
}

#[test]
fn untargeted_move_skips_combatants_that_are_down() {
    let mut state = three_way_encounter();
    state.combatants[1].end_state = EndState::Dead;
    let events = move_step(&mut state, "a", None, RangeBand::Far, 30, &[], &[]).unwrap();
    assert!(events.iter().all(|e| e.kind != "opportunity_attack"));
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Far);
    assert_eq!(state.combatants[0].ranges["c"], RangeBand::Far);
    assert!(state.combatants[0].engagement.is_empty());
    assert!(state.combatants[1].engagement.is_empty());
}

#[test]
fn untargeted_move_cannot_engage() {
    let mut state = three_way_encounter();
    assert!(move_step(&mut state, "a", None, RangeBand::Engaged, 30, &[], &[]).is_err());
}

#[test]
fn disengage_spends_the_action_and_the_next_move_provokes_nothing() {
    let mut state = provoking_encounter(0);
    let events = step_events(&mut state, StepRequest::Disengage { actor_id: "a".into(), extra: false }).unwrap();
    assert!(events.iter().any(|e| e.kind == "disengage"), "{events:?}");
    assert!(state.combatants[0].action_economy.action_used);
    assert!(state.combatants[0].action_economy.disengaged);
    let events = move_step(&mut state, "a", None, RangeBand::Far, 35, &[], &[]).unwrap();
    assert!(events.iter().all(|e| e.kind != "opportunity_attack"), "{events:?}");
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Far);
}

#[test]
fn disengage_refuses_a_named_reactor_with_the_reason() {
    let mut state = provoking_encounter(0);
    step_events(&mut state, StepRequest::Disengage { actor_id: "a".into(), extra: false }).unwrap();
    let err = move_step(&mut state, "a", None, RangeBand::Far, 35, &[oa("b", None)], &[]).unwrap_err();
    assert!(err.to_string().contains("b cannot make an Opportunity Attack: a has disengaged"), "{err}");
    assert!(!state.combatants[1].action_economy.reaction_used);
}

#[test]
fn disengage_needs_the_active_turn_and_an_unused_action() {
    let mut state = provoking_encounter(0);
    let err = step_events(&mut state, StepRequest::Disengage { actor_id: "b".into(), extra: false }).unwrap_err();
    assert!(err.to_string().contains("not the active combatant"), "{err}");
    step_events(&mut state, StepRequest::Disengage { actor_id: "a".into(), extra: false }).unwrap();
    let err = step_events(&mut state, StepRequest::Disengage { actor_id: "a".into(), extra: false }).unwrap_err();
    assert!(err.to_string().contains("action already used"), "{err}");
    state.combatants[0].action_economy = ActionEconomy::default();
    state.combatants[0].end_state = EndState::Dead;
    assert!(step_events(&mut state, StepRequest::Disengage { actor_id: "a".into(), extra: false }).is_err());
}

#[test]
fn a_bonus_disengage_needs_no_target_and_leaves_the_action_unspent() {
    let mut state = provoking_encounter(0);
    state.stat_blocks.iter_mut().find(|s| s.id == "a").unwrap().stat_block.bonus_actions.push(nimble_escape());
    let request = || StepRequest::Action { actor_id: "a".into(), action_id: "nimble-escape".into(), target_ids: vec![], slot_level: None, extra: false, choice: None };
    let events = step_events(&mut state, request()).unwrap();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].actor_id.as_deref(), Some("a"));
    assert!(events[0].message.contains("Nimble Escape"), "{}", events[0].message);
    assert_eq!(events[0].kind, "disengage");
    let economy = &state.combatants[0].action_economy;
    assert!(economy.disengaged && economy.bonus_action_used && !economy.action_used);
    let err = move_step(&mut state, "a", None, RangeBand::Far, 35, &[oa("b", None)], &[]).unwrap_err();
    assert!(err.to_string().contains("a has disengaged"), "{err}");
    assert!(step_events(&mut state, request()).unwrap_err().to_string().contains("bonus action already used"));
}

#[test]
fn disengage_ends_with_the_movers_turn() {
    let mut state = provoking_encounter(0);
    step_events(&mut state, StepRequest::Disengage { actor_id: "a".into(), extra: false }).unwrap();
    step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(!state.combatants[0].action_economy.disengaged, "the flag ends with the turn");
    for _ in 0..2 {
        step_events(&mut state, StepRequest::end_turn()).unwrap();
    }
    assert_eq!(state.active_turn.as_deref(), Some("a"));
    assert!(!state.combatants[0].action_economy.disengaged);
}

#[test]
fn a_no_provoke_trait_means_no_notice_and_no_named_reactor() {
    let mut state = provoking_encounter(0);
    let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == "a").unwrap();
    snapshot.stat_block.traits.push(no_provoke_trait());
    let err = move_step(&mut state.clone(), "a", None, RangeBand::Far, 35, &[oa("b", None)], &[]).unwrap_err();
    assert!(err.to_string().contains("b cannot make an Opportunity Attack: a does not provoke (Flyby)"), "{err}");
    let events = move_step(&mut state, "a", None, RangeBand::Far, 35, &[], &[]).unwrap();
    assert!(events.iter().all(|e| e.kind != "opportunity_attack"), "{events:?}");
    assert!(!state.combatants[1].action_economy.reaction_used);
}

#[test]
fn a_no_provoke_effect_outside_traits_still_counts() {
    let mut state = provoking_encounter(0);
    let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == "a").unwrap();
    snapshot.stat_block.bonus_actions.push(no_provoke_trait());
    let err = move_step(&mut state, "a", None, RangeBand::Far, 35, &[oa("b", None)], &[]).unwrap_err();
    assert!(err.to_string().contains("a does not provoke (Flyby)"), "{err}");
}

#[test]
fn named_reactor_attacks_before_the_move_and_spends_its_reaction() {
    let mut state = provoking_encounter(0);
    let events = move_step(&mut state, "a", None, RangeBand::Far, 35, &[oa("b", None)], &[]).unwrap();
    let kinds: Vec<_> = events.iter().map(|e| e.kind.as_str()).collect();
    let reaction = kinds.iter().position(|k| *k == "reaction").expect("reaction line");
    let movement = kinds.iter().position(|k| *k == "movement").expect("movement line");
    assert!(reaction < movement && kinds[reaction + 1] == "attack", "{kinds:?}");
    assert_eq!((events[reaction].actor_id.as_deref(), events[reaction].target_id.as_deref()), (Some("b"), Some("a")));
    assert!(state.combatants[1].action_economy.reaction_used);
    let notices: Vec<_> = events.iter().filter(|e| e.kind == "opportunity_attack").collect();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].actor_id.as_deref(), Some("c"));
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Far);
    assert_eq!(state.combatants[0].action_economy.movement_used_feet, 35);
}

#[test]
fn a_miss_spends_the_reaction_too() {
    let mut state = provoking_encounter(0);
    let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap();
    snapshot.stat_block.actions[0] = weapon("claw", -100, 0, None, None);
    for seed in 1..20 {
        let mut state = state.clone();
        state.rng = RngState::new(seed);
        let events = move_step(&mut state, "a", Some("b"), RangeBand::Near, 5, &[oa("b", None)], &[]).unwrap();
        let attack = events.iter().find(|e| e.kind == "attack").unwrap();
        if attack.message.ends_with("(miss)") {
            assert!(state.combatants[1].action_economy.reaction_used);
            return;
        }
    }
    panic!("no seed missed");
}

#[test]
fn the_reaction_comes_back_on_the_reactors_own_turn() {
    let mut state = provoking_encounter(0);
    move_step(&mut state, "a", Some("b"), RangeBand::Near, 5, &[oa("b", None)], &[]).unwrap();
    step(&mut state, StepRequest::end_turn()).unwrap();
    assert_eq!(state.active_turn.as_deref(), Some("b"));
    assert!(!state.combatants[1].action_economy.reaction_used);
}

#[test]
fn a_downed_pc_rolls_its_death_save_on_its_own_turn_from_the_death_save_vintage_on() {
    let downed = |on: bool| {
        let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
            pc.hp = 0;
            pc.end_state = EndState::Unconscious;
        });
        state.initiative_order = vec!["brute".into(), "pc".into()];
        state.settings.rules_vintage = RulesVintage::DeathSaveTurns.gate(on);
        step_events(&mut state, StepRequest::EndTurn { legendary: vec![] }).unwrap()
    };
    assert!(downed(false).iter().all(|e| e.kind != "death_save"));
    let events = downed(true);
    assert!(events.iter().any(|e| e.kind == "death_save"), "{events:?}");
}

#[test]
fn a_downed_pc_leaves_the_dying_state_within_a_few_of_its_own_turns() {
    let mut state = brute_vs_pc(20, smash(30, "1d6", 0), |pc| {
        pc.hp = 0;
        pc.end_state = EndState::Unconscious;
        pc.death_saves.failures = 2;
    });
    state.initiative_order = vec!["brute".into(), "pc".into()];
    state.settings.rules_vintage = RulesVintage::DeathSaveTurns;
    for _ in 0..40 {
        state.active_turn = Some("brute".into());
        step_events(&mut state, StepRequest::EndTurn { legendary: vec![] }).unwrap();
        if state.combatants.iter().find(|c| c.id == "pc").unwrap().end_state != EndState::Unconscious {
            break;
        }
    }
    assert_ne!(state.combatants.iter().find(|c| c.id == "pc").unwrap().end_state, EndState::Unconscious);
}
