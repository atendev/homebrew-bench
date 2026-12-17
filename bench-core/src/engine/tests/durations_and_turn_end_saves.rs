use super::*;

#[test]
fn a_stat_block_fly_takes_one_id_at_level_3_and_two_at_level_4() {
    let mut state = fly_state(3);
    let before = serde_json::to_value(&state).unwrap();
    for ids in [&["a", "b"][..], &[][..]] {
        let err = act(&mut state, "mage", "fly", ids).unwrap_err();
        assert!(err.to_string().contains("casts fly at level 3, which takes 1 target id"), "{err}");
    }
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
    act(&mut state, "mage", "fly", &["a"]).unwrap();

    let mut state = fly_state(4);
    let err = act(&mut state, "mage", "fly", &["a", "b", "c"]).unwrap_err();
    assert!(err.to_string().contains("casts fly at level 4, which takes 1 to 2 target ids; 3 given"), "{err}");
    act(&mut state, "mage", "fly", &["a", "b"]).unwrap();
}

#[test]
fn a_cast_outside_its_target_cap_is_refused_and_spends_nothing() {
    let mut state = bless_state(1, Some(crate::effect::Usage::PerDay { uses: 1, group: None }));
    let before = serde_json::to_value(&state).unwrap();
    let over = act(&mut state, "mage", "bless", &["a", "b", "c", "d"]).unwrap_err();
    assert!(over.to_string().contains("casts bless at level 1, which takes 1 to 3 target ids; 4 given"), "{over}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
    let none = act(&mut state, "mage", "bless", &[]).unwrap_err();
    assert!(none.to_string().contains("takes 1 to 3 target ids; 0 given"), "{none}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
    act(&mut state, "mage", "bless", &["a", "b", "c"]).unwrap();
}

#[test]
fn an_upcast_cap_is_refused_one_past_it() {
    let mut state = bless_state(2, None);
    let over = act(&mut state, "mage", "bless", &["a", "b", "c", "d", "e"]).unwrap_err();
    assert!(over.to_string().contains("at level 2, which takes 1 to 4 target ids; 5 given"), "{over}");
}

#[test]
fn a_multiattack_that_casts_is_held_to_the_cap() {
    let mut state = bless_state(1, None);
    let step = |id: &str| crate::effect::MultiattackStep::Action { action_id: id.into(), count: 1, cast: None };
    let multi = Effect::Multiattack(crate::effect::Multiattack { steps: vec![step("jab"), step("bless")] });
    let jab = fx(serde_json::json!({"damage": {"dice": "1d4", "type": "force"}}));
    state.stat_blocks[0].stat_block.actions.push(ability("jab", vec![jab], None));
    state.stat_blocks[0].stat_block.actions.push(ability("rite", vec![multi], None));
    let before = serde_json::to_value(&state).unwrap();
    let over = act(&mut state, "mage", "rite", &["a", "b", "c", "d"]).unwrap_err();
    assert!(over.to_string().contains("takes 1 to 3 target ids; 4 given"), "{over}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before, "the earlier jab must not resolve");
}

#[test]
fn a_die_on_anything_but_attacks_or_saves_is_refused_at_load() {
    let entry = |target: serde_json::Value, change: serde_json::Value| {
        serde_json::json!({"id": "ward", "name": "Ward", "kind": "modeled", "effects": [{"timed_modifier": {"target": target, "change": change, "duration": "permanent"}}]})
    };
    let mut block = serde_json::to_value(test_stat_block("x", "X", 10, 10)).unwrap();
    block["actions"] = serde_json::json!([entry(serde_json::json!({"armor_class": null}), serde_json::json!({"add_dice": "1d4"}))]);
    let err = serde_json::from_value::<StatBlock>(block.clone()).unwrap_err().to_string();
    assert!(err.contains("ward: add_dice 1d4 can only change attack_rolls or saving_throws, not armor_class"), "{err}");
    block["actions"] = serde_json::json!([entry(serde_json::json!({"attack_rolls": null}), serde_json::json!({"subtract_dice": "d4"}))]);
    let err = serde_json::from_value::<StatBlock>(block.clone()).unwrap_err().to_string();
    assert!(err.contains("d4 is not an NdM dice expression"), "{err}");
    block["actions"] = serde_json::json!([entry(serde_json::json!({"saving_throws": {"ability": "dex"}}), serde_json::json!({"subtract_dice": "1d4"}))]);
    assert!(serde_json::from_value::<StatBlock>(block).is_ok());

    let mut state = serde_json::to_value(duel(|_, _| {})).unwrap();
    state["active_modifiers"] = serde_json::to_value([dice("fighter", "aura", ModifierTarget::Speed, ModifierChange::AddDice("1d4".into()))]).unwrap();
    let err = serde_json::from_value::<EncounterState>(state).unwrap_err().to_string();
    assert!(err.contains("not speed"), "{err}");
}

#[test]
fn with_long_durations_an_hours_modifier_and_condition_survive_many_turns() {
    let mut state = long_state(true);
    long_condition(&mut state, Duration::Hours(1));
    long_modifier(&mut state, Duration::Hours(1));
    for _ in 0..20 {
        end_turn(&mut state);
    }
    assert_eq!(state.combatants[1].conditions.len(), 1);
    assert_eq!(state.active_modifiers.len(), 1);
    assert!(matches!(state.active_modifiers[0].remaining, Duration::Hours(1)));
}

#[test]
fn with_long_durations_a_minute_clears_after_ten_rounds_and_not_before() {
    let mut state = long_state(true);
    long_condition(&mut state, Duration::Minutes(1));
    long_modifier(&mut state, Duration::Minutes(1));
    for _ in 0..19 {
        end_turn(&mut state);
    }
    assert_eq!(state.round, 10);
    assert_eq!(state.combatants[1].conditions.len(), 1);
    assert_eq!(state.active_modifiers.len(), 1);
    end_turn(&mut state);
    assert_eq!(state.round, 11);
    assert!(state.combatants[1].conditions.is_empty());
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn a_long_duration_counts_from_the_round_it_was_applied() {
    let mut state = long_state(true);
    for _ in 0..6 {
        end_turn(&mut state);
    }
    assert_eq!(state.round, 4);
    long_condition(&mut state, Duration::Minutes(1));
    for _ in 0..19 {
        end_turn(&mut state);
    }
    assert_eq!(state.round, 13);
    assert_eq!(state.combatants[1].conditions.len(), 1);
    end_turn(&mut state);
    assert!(state.combatants[1].conditions.is_empty());
}

#[test]
fn a_reaction_shield_lasts_through_later_enemy_turns_until_the_caster_turn_starts() {
    let mut state = round_state(true);
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("goblin"));
    rounds_modifier(&mut state, 1, Some("fighter"));
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("ogre"));
    assert_eq!(state.active_modifiers.len(), 1, "the ogre's turn still sees the +5");
    end_turn(&mut state);
    assert_eq!((state.round, state.active_turn.as_deref()), (2, Some("fighter")));
    assert!(state.active_modifiers.is_empty(), "it ends as the fighter's turn starts");
}

#[test]
fn a_self_applied_rounds_one_survives_the_casters_own_turn_end() {
    let mut state = round_state(true);
    rounds_modifier(&mut state, 1, Some("fighter"));
    rounds_condition(&mut state, 1, Some("fighter"));
    end_turn(&mut state);
    end_turn(&mut state);
    assert_eq!(state.round, 1);
    assert_eq!(state.active_modifiers.len(), 1);
    assert_eq!(state.combatants[1].conditions.len(), 1);
    end_turn(&mut state);
    assert_eq!((state.round, state.active_turn.as_deref()), (2, Some("fighter")));
    assert!(state.active_modifiers.is_empty());
    assert!(state.combatants[1].conditions.is_empty());
}

#[test]
fn rounds_two_ticks_on_each_source_turn_start() {
    let mut state = round_state(true);
    rounds_modifier(&mut state, 2, Some("goblin"));
    for _ in 0..3 {
        end_turn(&mut state);
    }
    assert_eq!((state.round, state.active_turn.as_deref()), (2, Some("fighter")));
    assert!(matches!(state.active_modifiers[0].remaining, Duration::Rounds(1)), "one tick at the goblin's first turn start");
    end_turn(&mut state);
    assert!(state.active_modifiers.is_empty(), "the goblin's second turn start ends it");
}

#[test]
fn a_downed_sources_slot_still_ticks() {
    let mut state = round_state(true);
    rounds_modifier(&mut state, 1, Some("goblin"));
    rounds_condition(&mut state, 1, Some("goblin"));
    state.combatants[1].end_state = EndState::Unconscious;
    let events = step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(events.iter().any(|e| e.kind == "forfeit"));
    assert_eq!(state.active_turn.as_deref(), Some("ogre"));
    assert!(state.active_modifiers.is_empty());
    assert!(state.combatants[1].conditions.is_empty());
}

#[test]
fn a_source_that_is_none_or_outside_the_order_uses_the_round_clock() {
    let mut state = round_state(true);
    rounds_modifier(&mut state, 2, None);
    rounds_modifier(&mut state, 2, Some("ghost"));
    rounds_condition(&mut state, 2, None);
    for _ in 0..3 {
        end_turn(&mut state);
    }
    assert_eq!(state.round, 2);
    assert_eq!((state.active_modifiers.len(), state.combatants[1].conditions.len()), (2, 1));
    for _ in 0..3 {
        end_turn(&mut state);
    }
    assert_eq!(state.round, 3);
    assert!(state.active_modifiers.is_empty());
    assert!(state.combatants[1].conditions.is_empty());
}

#[test]
fn without_round_durations_rounds_lose_one_at_every_turn_end() {
    let mut state = round_state(false);
    rounds_modifier(&mut state, 1, Some("ogre"));
    rounds_condition(&mut state, 2, Some("ogre"));
    end_turn(&mut state);
    assert!(state.active_modifiers.is_empty());
    assert_eq!(state.combatants[1].conditions.len(), 1);
    end_turn(&mut state);
    assert!(state.combatants[1].conditions.is_empty());
    let settings = serde_json::to_string(&state.settings).unwrap();
    assert!(!settings.contains("round_durations"));
}

#[test]
fn without_long_durations_minutes_hours_and_days_decrement_each_turn_as_before() {
    let mut state = long_state(false);
    long_condition(&mut state, Duration::Minutes(1));
    long_condition(&mut state, Duration::Hours(2));
    long_modifier(&mut state, Duration::Days(2));
    end_turn(&mut state);
    assert_eq!(state.combatants[1].conditions.len(), 1);
    assert!(matches!(state.combatants[1].conditions[0].duration, Duration::Hours(1)));
    assert!(matches!(state.active_modifiers[0].remaining, Duration::Days(1)));
    end_turn(&mut state);
    assert!(state.combatants[1].conditions.is_empty());
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn applying_a_condition_or_modifier_records_the_round_and_a_zero_stays_out_of_the_save() {
    let mut state = long_state(true);
    let mut block = test_stat_block("fighter", "Fighter", 20, 16);
    block.actions.push(ability("blind", vec![fx(serde_json::json!({"condition": {"condition": "blinded", "duration": {"minutes": 1}}}))], None));
    block.actions.push(ability("ward", vec![fx(serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"hours": 1}, "bearer": "self"}}))], None));
    state.stat_blocks[0] = StatBlockSnapshot::from_stat_block("fighter".into(), block);
    for _ in 0..4 {
        end_turn(&mut state);
    }
    assert_eq!(state.round, 3);
    act(&mut state, "fighter", "blind", &["goblin"]).unwrap();
    state.combatants[0].action_economy = ActionEconomy::default();
    act(&mut state, "fighter", "ward", &[]).unwrap();
    assert_eq!(state.combatants[1].conditions[0].started_round, 3);
    assert_eq!(state.active_modifiers[0].started_round, 3);
    let zero = ConditionInstance { condition: Condition::Blinded, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None };
    assert!(!serde_json::to_string(&zero).unwrap().contains("started_round"));
    let old: ConditionInstance = serde_json::from_str(r#"{"condition":"blinded","duration":{"minutes":1}}"#).unwrap();
    assert_eq!(old.started_round, 0);
    let settings = serde_json::to_string(&long_state(false).settings).unwrap();
    assert!(!settings.contains("long_durations"));
}

#[test]
fn with_end_of_turn_repeat_saves_the_save_rolls_at_the_bearers_turn_end_and_not_at_its_start() {
    let mut state = turn_ender();
    state.combatants[0].conditions = vec![held(Condition::Poisoned, Ability::Wis, Some(40), None)];
    assert_eq!(kinds(&finish_turn(&mut state).unwrap()), ["end_turn", "repeat_save"]);
    assert_eq!(kinds(&start_next_turn(&mut state).unwrap()), ["start_turn"]);
    assert_eq!(kinds(&finish_turn(&mut state).unwrap()), ["end_turn"]);
    assert_eq!(kinds(&start_next_turn(&mut state).unwrap()), ["start_turn"]);
    assert_eq!(state.active_turn.as_deref(), Some("saver"));
}

#[test]
fn without_end_of_turn_repeat_saves_the_save_rolls_at_the_bearers_turn_start() {
    for grouped in [false, true] {
        let mut state = repeater(grouped);
        state.rng = Stream::from_seed(5).state();
        state.combatants[0].conditions = vec![held(Condition::Poisoned, Ability::Wis, Some(40), None)];
        assert_eq!(kinds(&finish_turn(&mut state).unwrap()), ["end_turn"]);
        start_next_turn(&mut state).unwrap();
        finish_turn(&mut state).unwrap();
        assert_eq!(state.rng, Stream::from_seed(5).state());
        let events = start_next_turn(&mut state).unwrap();
        assert_eq!(kinds(&events), ["repeat_save", "start_turn"]);
        assert_eq!(events[0].roll, Some(Stream::from_seed(5).roll_die(20)));
        assert_eq!(state.rng, after_d20s(5, 1));
    }
}

#[test]
fn end_of_turn_repeat_saves_without_repeat_saves_roll_at_dc_10() {
    let mut state = repeater(false);
    state.settings.end_of_turn_repeat_saves = true;
    state.combatants[0].conditions = vec![held(Condition::Poisoned, Ability::Wis, Some(40), None)];
    let events = finish_turn(&mut state).unwrap();
    assert_eq!(kinds(&events), ["end_turn", "repeat_save"]);
    assert!(events[1].message.ends_with(" repeat save DC 10"), "{}", events[1].message);
}

#[test]
fn a_turn_end_save_fires_its_on_end_in_one_batch_after_the_expired_modifiers() {
    let mut state = turn_ender();
    state.active_modifiers.push(dragging(Ability::Wis, Some(1), Some("slow"), lands("blinded")));
    state.active_modifiers.push(ActiveModifier { remaining: Duration::UntilEndOfTurn, ..dragging(Ability::Wis, None, Some("haste"), lands("prone")) });
    let events = finish_turn(&mut state).unwrap();
    assert_eq!(kinds(&events), ["end_turn", "modifier_expire", "repeat_save", "modifier_end", "condition", "modifier_end", "condition"]);
    assert_eq!(held_conditions(&state), [Condition::Prone, Condition::Blinded]);
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn a_save_ended_instance_that_lands_from_an_expiry_waits_for_the_next_turn_end() {
    let mut state = turn_ender();
    let held_again = vec![fx(serde_json::json!({"condition": {"condition": "prone", "duration": {"until_save": {"ability": "wis", "dc": 1}}}}))];
    state.active_modifiers.push(ActiveModifier { remaining: Duration::UntilEndOfTurn, ..dragging(Ability::Wis, None, Some("haste"), held_again) });
    let events = finish_turn(&mut state).unwrap();
    assert!(!kinds(&events).contains(&"repeat_save"), "{events:?}");
    assert_eq!(held_conditions(&state), [Condition::Prone]);
}

#[test]
fn a_bearer_that_is_down_when_its_turn_ends_makes_no_repeat_save() {
    for down in [EndState::Unconscious, EndState::Stable, EndState::Dead] {
        let mut state = turn_ender();
        state.combatants[0].conditions = vec![held(Condition::Poisoned, Ability::Wis, Some(1), None)];
        state.combatants[0].end_state = down;
        assert_eq!(kinds(&finish_turn(&mut state).unwrap()), ["end_turn"]);
        assert_eq!(held_conditions(&state), [Condition::Poisoned]);
    }
}

#[test]
fn a_bearer_dropped_and_healed_back_during_its_turn_saves_at_its_end() {
    let mut state = legendary_encounter();
    state.settings.end_of_turn_repeat_saves = true;
    state.combatants[0].conditions = vec![held(Condition::Poisoned, Ability::Wis, Some(1), None)];
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    let hit = fx(serde_json::json!({"damage": {"dice": "1d1", "modifier": 199, "type": "fire"}}));
    resolve_effect(&mut state, &mut stream, "dragon", hit, &["pc".to_string()], &mut events).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Unconscious, "{events:?}");
    let heal = fx(serde_json::json!({"heal": {"modifier": 10, "spellcasting_modifier": false}}));
    resolve_effect(&mut state, &mut stream, "knight", heal, &["pc".to_string()], &mut events).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Active, "{events:?}");
    state.rng = stream.state();
    assert!(kinds(&finish_turn(&mut state).unwrap()).contains(&"repeat_save"));
}

#[test]
fn expiring_and_counted_instances_draw_no_repeat_save_die() {
    let mut state = turn_ender();
    state.combatants[0].conditions = vec![timed(Condition::Poisoned, Duration::UntilEndOfTurn), timed(Condition::Prone, Duration::Rounds(2))];
    let before = state.rng.clone();
    let events = finish_turn(&mut state).unwrap();
    assert!(!kinds(&events).contains(&"repeat_save"), "{events:?}");
    assert_eq!(state.rng, before);
}

#[test]
fn a_turn_end_save_reads_the_bearer_after_its_end_of_turn_conditions_are_gone() {
    for (duration, dice) in [(Duration::UntilEndOfTurn, 1), (Duration::Permanent, 2)] {
        let mut state = turn_ender();
        state.rng = Stream::from_seed(7).state();
        state.combatants[0].conditions = vec![timed(Condition::Restrained, duration), held(Condition::Poisoned, Ability::Dex, Some(40), None)];
        finish_turn(&mut state).unwrap();
        assert_eq!(state.rng, after_d20s(7, dice));
    }
}

#[test]
fn turn_end_saves_and_their_on_end_come_before_the_legendary_window_and_the_next_recharge() {
    let events = (0..60)
        .map(|seed| {
            let mut state = legendary_encounter();
            state.settings.repeat_saves = true;
            state.settings.end_of_turn_repeat_saves = true;
            state.rng = Stream::from_seed(seed).state();
            state.active_modifiers.push(ActiveModifier { bearer: Some("pc".into()), source: Some("dragon".into()), ..dragging(Ability::Wis, Some(1), Some("slow"), lands("blinded")) });
            end_turn_with(&mut state, vec![lu("dragon", "wing", &["pc"])]).unwrap()
        })
        .find(|events| events.iter().any(|e| e.kind == "recharge") && events.iter().any(|e| e.kind == "modifier_end"))
        .expect("a seed where the save passes and the wing recharges");
    let at = |kind: &str| events.iter().position(|e| e.kind == kind).unwrap_or_else(|| panic!("no {kind}: {events:?}"));
    let order = [at("end_turn"), at("repeat_save"), at("modifier_end"), at("legendary"), at("recharge"), at("start_turn")];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?} {events:?}");
}
