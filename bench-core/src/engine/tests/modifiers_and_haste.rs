use super::*;

#[test]
fn slow_lands_on_the_target_that_fails_and_not_on_the_caster() {
    let mut state = caster_and(false, "slow");
    act(&mut state, "mage", "slow", &["other"]).unwrap();
    let other = &state.combatants[1];
    assert_eq!(ac_of(&state, "other"), -2);
    assert_eq!(save_modifier(&state, other, Ability::Dex), -2);
    assert_eq!(speed_of(&state, "other"), 15);
    assert_eq!(can_react(&state, other).unwrap_err(), "other cannot take reactions");
    let mage = &state.combatants[0];
    assert_eq!((ac_of(&state, "mage"), save_modifier(&state, mage, Ability::Dex), speed_of(&state, "mage")), (0, 0, 30));
    assert!(can_react(&state, mage).is_ok());
    assert!(state.active_modifiers.iter().all(|m| m.source.as_deref() == Some("mage") && m.bearer() == Some("other")));
}

#[test]
fn haste_on_an_ally_buffs_the_ally_until_the_caster_loses_concentration() {
    let mut state = caster_and(true, "haste");
    let events = act(&mut state, "mage", "haste", &["other"]).unwrap();
    assert!(events.iter().any(|e| e.message == "other gains haste from mage"), "{events:?}");
    assert_eq!((ac_of(&state, "other"), speed_of(&state, "other")), (2, 60));
    assert_eq!((ac_of(&state, "mage"), speed_of(&state, "mage")), (0, 30));
    drop_concentration(&mut state, "mage");
    assert_eq!((ac_of(&state, "other"), speed_of(&state, "other")), (0, 0), "lethargy roots it");
    assert_eq!(state.active_modifiers.len(), 1);
    assert_eq!(state.active_modifiers[0].source_ability.as_deref(), Some("haste-lethargy"));
}

#[test]
fn shield_still_lands_on_its_caster() {
    let mut state = caster_and(false, "shield");
    act(&mut state, "mage", "shield", &["other"]).unwrap();
    assert_eq!((ac_of(&state, "mage"), ac_of(&state, "other")), (5, 0));
    assert_eq!(state.active_modifiers[0].bearer.as_deref(), Some("mage"));
}

#[test]
fn a_top_level_target_modifier_with_no_target_is_refused() {
    let mut state = caster_and(true, "haste");
    let modifier = fx(serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": {"rounds": 1}, "source_ability": "haste"}}));
    let err = cast_effect(&mut state, "mage", modifier, &[]).unwrap_err();
    assert!(matches!(&err, EngineError::Illegal(m) if m == "haste needs a target for its modifier"), "{err:?}");
}

#[test]
fn a_triggering_attack_modifier_lands_on_its_reactor_even_without_a_bearer() {
    let mut state = caster_and(false, "shield");
    let parry = fx(serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "triggering_attack"}}));
    cast_effect(&mut state, "mage", parry, &["other"]).unwrap();
    assert_eq!((ac_of(&state, "mage"), ac_of(&state, "other")), (2, 0));
}

#[test]
fn two_hastes_on_one_bearer_apply_once_and_the_other_survives_either_ending() {
    for ending in ["m1", "m2"] {
        let mut state = test_encounter(
            vec![sure_caster("m1", "haste"), sure_caster("m2", "haste"), test_stat_block("other", "Other", 40, 12)],
            vec![test_combatant("m1", "m1", 30, "ally"), test_combatant("m2", "m2", 30, "ally"), test_combatant("other", "other", 40, "ally")],
        );
        act(&mut state, "m1", "haste", &["other"]).unwrap();
        state.active_turn = Some("m2".into());
        act(&mut state, "m2", "haste", &["other"]).unwrap();
        assert_eq!(state.active_modifiers.len(), 8);
        assert_eq!((ac_of(&state, "other"), speed_of(&state, "other")), (2, 60));
        drop_concentration(&mut state, ending);
        assert_eq!(state.active_modifiers.iter().filter(|m| m.source_ability.as_deref() == Some("haste")).count(), 4);
        assert_eq!(ac_of(&state, "other"), 2, "after {ending} stops");
        assert!(extra_action_uses(&state, "other").is_none(), "lethargy incapacitates it");
    }
}

#[test]
fn only_the_most_potent_of_one_ability_on_a_bearer_applies() {
    let mut state = caster_and(true, "haste");
    let ac = |n| borne("other", "mage", Some("ward"), ModifierTarget::ArmorClass, ModifierChange::Add(n));
    state.active_modifiers = vec![ac(1), ac(3)];
    assert_eq!(ac_of(&state, "other"), 3);
    state.active_modifiers = vec![ac(3), ac(1)];
    assert_eq!(ac_of(&state, "other"), 3);
    state.active_modifiers.remove(0);
    assert_eq!(ac_of(&state, "other"), 1);
    state.active_modifiers = vec![ac(2), ac(2)];
    assert_eq!(ac_of(&state, "other"), 2);
    let mut unnamed = ac(2);
    unnamed.source_ability = None;
    state.active_modifiers = vec![unnamed.clone(), unnamed];
    assert_eq!(ac_of(&state, "other"), 4, "modifiers with no source ability always apply");
    let set = |n| borne("other", "mage", Some("root"), ModifierTarget::Speed, ModifierChange::Set(n));
    state.active_modifiers = vec![set(10), set(0), set(20)];
    assert_eq!(speed_of(&state, "other"), 0);
    state.active_modifiers = vec![set(60), set(40)];
    assert_eq!(speed_of(&state, "other"), 60, "a set above walk speed is a buff, so the higher is more potent");
    state.active_modifiers[1].source_ability = Some("stride".into());
    assert_eq!(speed_of(&state, "other"), 40, "across abilities the lowest set still wins outright");
}

#[test]
fn the_most_potent_penalty_is_the_largest() {
    let mut state = caster_and(false, "slow");
    let ac = |n| borne("other", "mage", Some("curse"), ModifierTarget::ArmorClass, ModifierChange::Add(n));
    state.active_modifiers = vec![ac(-3), ac(-1)];
    assert_eq!(ac_of(&state, "other"), -3);
    state.active_modifiers = vec![ac(-1), ac(-3)];
    assert_eq!(ac_of(&state, "other"), -3);
    state.active_modifiers.pop();
    assert_eq!(ac_of(&state, "other"), -1);
}

#[test]
fn a_legacy_speed_modifier_stays_inert() {
    let mut state = caster_and(false, "slow");
    let mut legacy = borne("mage", "mage", Some("slow"), ModifierTarget::Speed, ModifierChange::Halve);
    legacy.bearer = None;
    let mut ac = borne("mage", "mage", Some("slow"), ModifierTarget::ArmorClass, ModifierChange::Add(-2));
    ac.bearer = None;
    state.active_modifiers = vec![legacy, ac];
    assert_eq!((speed_of(&state, "mage"), ac_of(&state, "mage")), (30, -2), "as engine 0.1.5 read it");
}

#[test]
fn hypnotic_patterns_speed_0_ends_with_its_conditions_on_damage() {
    let mut state = caster_and(false, "hypnotic-pattern");
    act(&mut state, "mage", "hypnotic-pattern", &["other"]).unwrap();
    assert_eq!(speed_of(&state, "other"), 0);
    assert_eq!(state.combatants[1].conditions.len(), 2);
    strike(&mut state, "mage", "other", 3).unwrap();
    assert!(state.combatants[1].conditions.is_empty());
    assert!(state.active_modifiers.is_empty());
    assert_eq!(speed_of(&state, "other"), 30);
}

#[test]
fn walk_speed_reads_set_add_double_and_halve() {
    let mut state = caster_and(true, "haste");
    let speed = |n: &str, change| borne("other", "mage", Some(n), ModifierTarget::Speed, change);
    for (changes, feet) in [
        (vec![speed("a", ModifierChange::Halve)], 15),
        (vec![speed("a", ModifierChange::Double)], 60),
        (vec![speed("a", ModifierChange::Halve), speed("b", ModifierChange::Double)], 30),
        (vec![speed("a", ModifierChange::Double), speed("b", ModifierChange::Set(0))], 0),
        (vec![speed("a", ModifierChange::Add(-40))], 0),
        (vec![speed("a", ModifierChange::Add(10)), speed("b", ModifierChange::Double)], 80),
    ] {
        state.active_modifiers = changes;
        assert_eq!(speed_of(&state, "other"), feet, "{:?}", state.active_modifiers);
    }
    state.active_modifiers = vec![speed("a", ModifierChange::Double)];
    state.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Grappled, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    assert_eq!(speed_of(&state, "other"), 0);
}

#[test]
fn a_hasted_creature_moves_60_feet_before_it_attacks() {
    let mut runner = test_stat_block("runner", "Runner", 20, 12);
    runner.actions.push(smash(4, "1d4", 0));
    runner.actions.push(ability("charge", vec![fx(serde_json::json!({"move_then_attack": {"move_feet": 60, "attack_id": "smash"}}))], None));
    let mut state = test_encounter(
        vec![runner, test_stat_block("ogre", "Ogre", 50, 10)],
        vec![test_combatant("runner", "runner", 20, "ally"), test_combatant("ogre", "ogre", 50, "enemy")],
    );
    let err = act(&mut state.clone(), "runner", "charge", &["ogre"]).unwrap_err();
    assert!(matches!(err, EngineError::Illegal(_)), "{err:?}");
    state.active_modifiers.push(borne("runner", "ogre", Some("haste"), ModifierTarget::Speed, ModifierChange::Double));
    act(&mut state, "runner", "charge", &["ogre"]).unwrap();
    assert_eq!(state.combatants[0].action_economy.movement_used_feet, 60);
}

#[test]
fn a_modifier_serializes_without_default_bearer_fields() {
    let mut legacy = borne("a", "a", None, ModifierTarget::ArmorClass, ModifierChange::Add(2));
    legacy.bearer = None;
    let keys: Vec<String> = serde_json::to_value(&legacy).unwrap().as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys, ["change", "remaining", "source", "target"]);
    let own = serde_json::to_value(borne("a", "a", None, ModifierTarget::ArmorClass, ModifierChange::Add(2))).unwrap();
    let keys: Vec<&String> = own.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["bearer", "change", "remaining", "source", "target"]);
    let mut other = borne("b", "a", Some("haste"), ModifierTarget::ArmorClass, ModifierChange::Add(2));
    other.ends_on_damage = true;
    let value = serde_json::to_value(&other).unwrap();
    assert_eq!((value["bearer"].as_str(), value["source_ability"].as_str(), value["ends_on_damage"].as_bool()), (Some("b"), Some("haste"), Some(true)));
    let effect = serde_json::to_value(fx(serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "concentration"}}))).unwrap();
    let keys: Vec<&String> = effect["timed_modifier"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["change", "duration", "target"]);
}

#[test]
fn fly_casts_with_no_modeled_effects() {
    let mut state = caster_and(true, "fly");
    let events = act(&mut state, "mage", "fly", &["other"]).unwrap();
    assert!(events.iter().any(|e| e.kind == "concentration" && e.actor_id.as_deref() == Some("mage") && e.message.contains("fly")), "{events:?}");
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn a_hasted_ally_makes_one_extra_attack_after_its_action() {
    let mut state = hasted(&["mage"]);
    state.active_turn = Some("other".into());
    assert_eq!(extra_action_uses(&state, "other"), Some(vec![ExtraActionUse::OneAttack, ExtraActionUse::Disengage]));
    act(&mut state, "other", "smash", &["foe"]).unwrap();
    let events = extra(&mut state, "other", "smash", &["foe"]).unwrap();
    assert!(events.iter().any(|e| e.message == "other uses its extra action"), "{events:?}");
    assert_eq!(events.iter().filter(|e| e.kind == "attack").count(), 1);
    let economy = &state.combatants[1].action_economy;
    assert!(economy.action_used && economy.extra_action_used);
    assert_eq!(extra_action_uses(&state, "other"), None);
    assert_eq!(refusal(extra(&mut state, "other", "smash", &["foe"])), "extra action already used");
}

#[test]
fn the_extra_action_refuses_a_multiattack_a_spell_and_a_two_target_attack() {
    let mut state = hasted(&["mage"]);
    state.active_turn = Some("other".into());
    for action in ["flurry", "bolt", "sweep"] {
        assert_eq!(refusal(extra(&mut state, "other", action, &["foe"])), "other's extra action allows only one_attack, disengage", "{action}");
    }
    assert!(!state.combatants[1].action_economy.extra_action_used);
}

#[test]
fn disengage_as_the_extra_action_leaves_the_action_unused() {
    let mut state = hasted(&["mage"]);
    state.active_turn = Some("other".into());
    step_events(&mut state, StepRequest::Disengage { actor_id: "other".into(), extra: true }).unwrap();
    let economy = &state.combatants[1].action_economy;
    assert!(economy.disengaged && economy.extra_action_used && !economy.action_used);
    act(&mut state, "other", "smash", &["foe"]).unwrap();
}

#[test]
fn without_haste_the_extra_action_is_refused() {
    let mut state = hasted(&[]);
    state.active_turn = Some("other".into());
    assert_eq!(extra_action_uses(&state, "other"), None);
    assert_eq!(refusal(extra(&mut state, "other", "smash", &["foe"])), "other has no extra action");
    let disengage = step_events(&mut state, StepRequest::Disengage { actor_id: "other".into(), extra: true });
    assert_eq!(refusal(disengage), "other has no extra action");
}

#[test]
fn lethargy_from_the_casters_turn_lasts_through_the_allys_next_turn() {
    let mut state = hasted(&["mage"]);
    let events = drop_concentration(&mut state, "mage");
    assert!(events.iter().any(|e| e.message == "haste ends on other"), "{events:?}");
    assert!(incapacitated(&state, "other"));
    assert_eq!(speed_of(&state, "other"), 0);
    assert_eq!(ac_of(&state, "other"), 0);
    assert_eq!(extra_action_uses(&state, "other"), None);
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("other"));
    assert!(incapacitated(&state, "other"));
    assert_eq!(refusal(act(&mut state, "other", "smash", &["foe"])), "other cannot act");
    end_turn(&mut state);
    assert!(!incapacitated(&state, "other"));
    assert_eq!(speed_of(&state, "other"), 30);
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn lethargy_from_the_allys_own_turn_lasts_through_its_following_turn() {
    let mut state = hasted(&["mage"]);
    state.active_turn = Some("other".into());
    drop_concentration(&mut state, "mage");
    end_turn(&mut state);
    assert!(incapacitated(&state, "other"), "the turn it began on does not count");
    end_turn(&mut state);
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("other"));
    assert!(incapacitated(&state, "other"));
    assert_eq!(speed_of(&state, "other"), 0);
    end_turn(&mut state);
    assert!(!incapacitated(&state, "other"));
    assert_eq!(speed_of(&state, "other"), 30);
}

#[test]
fn two_hastes_give_one_extra_action_and_either_ending_brings_lethargy() {
    let mut state = hasted(&["m1", "m2"]);
    state.active_turn = Some("other".into());
    extra(&mut state, "other", "smash", &["foe"]).unwrap();
    assert_eq!(refusal(extra(&mut state, "other", "smash", &["foe"])), "extra action already used");
    drop_concentration(&mut state, "m1");
    assert!(incapacitated(&state, "other"));
    assert_eq!(ac_of(&state, "other"), 2, "the other Haste still applies");
    assert_eq!(speed_of(&state, "other"), 0);
}

#[test]
fn an_empty_extra_action_list_allows_a_multiattack() {
    let mut state = hasted(&[]);
    let quicken = fx(serde_json::json!({"timed_modifier": {"target": {"extra_action": {"only": []}}, "change": "none", "duration": "until_end_of_turn", "bearer": "self"}}));
    let block = &mut state.stat_blocks[0];
    block.stat_block.bonus_actions.push(ability("quicken", vec![quicken], None));
    block.hash = StatBlockSnapshot::from_stat_block(block.id.clone(), block.stat_block.clone()).hash;
    state.active_turn = Some("other".into());
    act(&mut state, "other", "quicken", &[]).unwrap();
    assert_eq!(extra_action_uses(&state, "other"), Some(vec![]));
    let events = extra(&mut state, "other", "flurry", &["foe"]).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "attack").count(), 2);
    end_turn(&mut state);
    assert!(state.active_modifiers.is_empty(), "until_end_of_turn ends with the bearer's turn");
}

#[test]
fn haste_carries_lethargy_on_its_extra_action_modifier_only() {
    let state = hasted(&["mage"]);
    let with_end: Vec<&ActiveModifier> = state.active_modifiers.iter().filter(|m| !m.on_end.is_empty()).collect();
    assert_eq!(state.active_modifiers.len(), 4);
    assert_eq!(with_end.len(), 1);
    assert!(matches!(with_end[0].target, ModifierTarget::ExtraAction { .. }));
}

#[test]
fn paralyzed_petrified_and_unconscious_give_speed_0() {
    let mut state = caster_and(true, "haste");
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state.active_modifiers = vec![borne("other", "mage", Some("a"), ModifierTarget::Speed, ModifierChange::Set(60))];
    for condition in [Condition::Paralyzed, Condition::Petrified, Condition::Unconscious] {
        state.combatants[1].conditions = vec![ConditionInstance { magic: Default::default(), condition, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None }];
        assert_eq!(speed_of(&state, "other"), 0, "{condition:?}");
        let mut old = state.clone();
        old.settings.rules_vintage = RulesVintage::HeldSpeedZero.before();
        assert_eq!(speed_of(&old, "other"), 60, "{condition:?}");
    }
    state.combatants[1].conditions.clear();
    state.combatants[1].end_state = EndState::Stable;
    assert_eq!(speed_of(&state, "other"), 0);
}

#[test]
fn a_held_flyer_has_speed_0_and_owes_no_move() {
    let mut state = caster_and(true, "haste");
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state.stat_blocks[1].stat_block.speeds = [("fly".into(), crate::stat_block::SpeedValue { feet: 60, hover: false })].into_iter().collect();
    state.combatants[0].engagement = vec!["other".into()];
    state.combatants[1].engagement = vec!["mage".into()];
    assert!(must_leave(&state, "other"));
    state.combatants[1].conditions = vec![ConditionInstance { magic: Default::default(), condition: Condition::Paralyzed, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None }];
    assert!(!must_leave(&state, "other"));
    state.settings.rules_vintage = RulesVintage::HeldSpeedZero.before();
    assert!(must_leave(&state, "other"));
}
