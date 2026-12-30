use super::*;
use crate::effect::OnDamage;
use crate::stat_block::Ability;

fn until(dc: i32, trigger: Option<OnDamage>, turn_end: bool) -> Duration {
    Duration::UntilSave { ability: Ability::Wis, dc: Some(dc), concentration: false, on_damage: trigger, turn_end }
}

fn laughing(condition: Condition, source_ability: &str, duration: Duration) -> ConditionInstance {
    ConditionInstance { magic: Default::default(), condition, duration, source: Some("fighter".into()), ends_on_damage: false, started_round: 1, source_ability: Some(source_ability.into()), zone: None, escape: None, grapple: None }
}

fn current() -> EncounterState {
    let mut state = saver_with(&[]);
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state
}

fn laughter(dc: i32, trigger: OnDamage) -> EncounterState {
    let mut state = current();
    state.combatants[0].conditions = [Condition::Prone, Condition::Incapacitated]
        .map(|c| laughing(c, "laughter", until(dc, Some(trigger), true)))
        .into();
    state
}

fn hurt(state: &mut EncounterState, amount: i32) -> Vec<EngineEvent> {
    let mut stream = Stream::from_seed(1);
    let mut events = vec![];
    apply_damage(state, &mut stream, "saver", amount, Some("fighter"), false, false, &mut events).unwrap();
    events
}

fn saves(events: &[EngineEvent]) -> Vec<&str> {
    events.iter().filter(|e| e.kind == "repeat_save").map(|e| e.message.as_str()).collect()
}

#[test]
fn a_success_on_damage_ends_both_conditions_and_a_second_hit_rolls_nothing() {
    let mut state = laughter(1, OnDamage::Normal);
    let first = hurt(&mut state, 3);
    assert_eq!(saves(&first).len(), 1, "{first:?}");
    assert!(saves(&first)[0].contains("after taking damage"), "{first:?}");
    assert!(held_conditions(&state).is_empty());
    assert!(saves(&hurt(&mut state, 3)).is_empty());
}

#[test]
fn advantage_is_one_source_that_disadvantage_cancels() {
    let message = |disadvantaged: bool| {
        let mut state = laughter(40, OnDamage::Advantage);
        if disadvantaged {
            state.active_modifiers = vec![dice("saver", "curse", ModifierTarget::SavingThrows { ability: None }, ModifierChange::Disadvantage)];
        }
        saves(&hurt(&mut state, 3))[0].to_string()
    };
    assert!(message(false).contains("(Advantage: damage)"), "{}", message(false));
    assert!(!message(true).contains("(Advantage: damage)"), "{}", message(true));
}

#[test]
fn damage_soaked_by_temporary_hit_points_triggers_it() {
    let mut state = laughter(1, OnDamage::Normal);
    state.combatants[0].temp_hp = 10;
    assert_eq!(saves(&hurt(&mut state, 3)).len(), 1);
}

#[test]
fn a_bearer_that_drops_or_is_down_rolls_nothing() {
    let mut state = laughter(1, OnDamage::Normal);
    state.stat_blocks[0].stat_block.dying = true;
    assert!(saves(&hurt(&mut state, 50)).is_empty(), "dropping");
    assert!(saves(&hurt(&mut state, 3)).is_empty(), "down");
}

#[test]
fn only_the_group_with_on_damage_rolls() {
    let mut state = laughter(40, OnDamage::Normal);
    state.combatants[0].conditions.push(laughing(Condition::Poisoned, "venom", until(1, None, true)));
    assert_eq!(saves(&hurt(&mut state, 3)).len(), 1);
    assert_eq!(held_conditions(&state), [Condition::Prone, Condition::Incapacitated, Condition::Poisoned]);
}

#[test]
fn a_damage_only_instance_skips_the_turn_end_save() {
    let mut state = current();
    state.combatants[0].conditions = vec![laughing(Condition::Charmed, "dominate", until(1, Some(OnDamage::Normal), false))];
    assert!(saves(&repeat(&mut state)).is_empty());
    assert_eq!(held_conditions(&state), [Condition::Charmed]);
    assert_eq!(saves(&hurt(&mut state, 3)).len(), 1);
    assert!(held_conditions(&state).is_empty());
}

fn save_with(dc: i32, damage: bool, repeat_damage: bool, turn_end: bool) -> crate::effect::SavingThrow {
    let mut save = serde_json::json!({"ability": "wis", "dc": dc, "half_on_success": false, "no_damage_on_success": false, "damage": [],
        "on_failure": [{"condition": {"condition": "charmed", "source_ability": "other",
            "duration": {"until_save": {"ability": "wis", "turn_end": turn_end}}}}]});
    if !turn_end {
        save["on_failure"][0]["condition"]["duration"]["until_save"]["on_damage"] = "normal".into();
    }
    let dealt = serde_json::json!([{"dice": "1d4", "modifier": 0, "type": "psychic"}]);
    if damage {
        save["damage"] = dealt.clone();
    }
    if repeat_damage {
        save["repeat_damage"] = dealt;
    }
    serde_json::from_value(save).unwrap()
}

#[test]
fn a_saves_own_damage_does_not_trigger_the_save_it_lands() {
    let mut state = current();
    let (_, events, _) = save_by(&mut state, save_with(40, true, false, false), 1);
    assert!(saves(&events).is_empty(), "{events:?}");
    let damage = kinds(&events).iter().position(|k| *k == "damage").unwrap();
    assert!(damage < kinds(&events).iter().position(|k| *k == "condition").unwrap(), "{events:?}");
    assert_eq!(held_conditions(&state), [Condition::Charmed]);
}

#[test]
fn another_abilitys_repeat_damage_triggers_it() {
    let mut state = laughter(40, OnDamage::Normal);
    cast_effect(&mut state, "fighter", Effect::SavingThrow(save_with(40, false, true, true)), &["saver"]).unwrap();
    let events = repeat(&mut state);
    assert!(kinds(&events).contains(&"repeat_damage"), "{events:?}");
    assert_eq!(saves(&events).iter().filter(|m| m.contains("after taking damage")).count(), 1, "{events:?}");
}

#[test]
fn an_older_vintage_ignores_on_damage_and_keeps_todays_order() {
    let mut state = laughter(1, OnDamage::Normal);
    state.settings.rules_vintage = RulesVintage::DamageRepeatSaves.before();
    assert!(saves(&hurt(&mut state, 3)).is_empty());
    state.combatants[0].conditions = vec![laughing(Condition::Charmed, "dominate", until(1, Some(OnDamage::Normal), false))];
    assert!(saves(&repeat(&mut state)).is_empty(), "a damage-only instance never rolls");
    let (_, events, _) = save_by(&mut state, save_with(40, true, false, false), 1);
    let condition = kinds(&events).iter().position(|k| *k == "condition").unwrap();
    assert!(condition < kinds(&events).iter().position(|k| *k == "damage").unwrap(), "{events:?}");
}

#[test]
fn a_success_on_damage_ends_modifiers_and_fires_their_on_end() {
    let mut state = current();
    state.active_modifiers = vec![ActiveModifier {
        remaining: until(1, Some(OnDamage::Normal), true),
        ..dragging(Ability::Wis, Some(1), Some("slow"), vec![fx(serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}}))])
    }];
    hurt(&mut state, 3);
    assert!(state.active_modifiers.is_empty());
    assert_eq!(held_conditions(&state), [Condition::Prone]);
}

#[test]
fn the_loader_refuses_what_could_not_roll_as_written() {
    let condition = |duration: serde_json::Value, extra: serde_json::Value| {
        let mut body = serde_json::json!({"condition": "charmed", "source_ability": "dominate", "duration": {"until_save": duration}});
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        serde_json::json!({"condition": body})
    };
    let save = |on_failure: Vec<serde_json::Value>, extra: serde_json::Value| {
        let mut body = serde_json::json!({"ability": "wis", "dc": 13, "damage": [], "half_on_success": false, "no_damage_on_success": false, "on_failure": on_failure});
        body.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        fx(serde_json::json!({"saving_throw": body})).check_repeat_dc()
    };
    let none = serde_json::json!({});
    let plain = condition(serde_json::json!({"ability": "wis"}), none.clone());
    let trigger = condition(serde_json::json!({"ability": "wis", "on_damage": "normal"}), none.clone());
    let psychic = serde_json::json!([{"dice": "1d4", "modifier": 0, "type": "psychic"}]);
    let cases = [
        (save(vec![condition(serde_json::json!({"ability": "wis", "turn_end": false}), none.clone())], none.clone()), "needs on_damage"),
        (save(vec![condition(serde_json::json!({"ability": "wis", "on_damage": "normal"}), serde_json::json!({"ends_on_damage": true}))], none.clone()), "ends_on_damage"),
        (save(vec![trigger.clone(), plain], none.clone()), "share one repeat save"),
        (save(vec![trigger.clone(), condition(serde_json::json!({"ability": "wis", "on_damage": "normal", "turn_end": false}), none.clone())], none.clone()), "share one repeat save"),
        (save(vec![trigger.clone()], serde_json::json!({"repeat_damage": psychic})), "repeat_damage or save_count"),
        (save(vec![trigger.clone()], serde_json::json!({"save_count": {"successes": 3, "failures": 3, "conditions": [{"condition": "petrified", "duration": "permanent"}]}})), "repeat_damage or save_count"),
    ];
    for (result, why) in cases {
        let error = result.unwrap_err();
        assert!(error.contains(why), "{why}: {error}");
    }
    save(vec![trigger.clone(), trigger], none).unwrap();
}

#[test]
fn the_keys_are_written_only_off_their_defaults() {
    let plain = serde_json::json!({"until_save": {"ability": "wis"}});
    let damage_only = serde_json::json!({"until_save": {"ability": "wis", "on_damage": "normal", "turn_end": false}});
    for written in [plain, damage_only] {
        let parsed: Duration = serde_json::from_value(written.clone()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), written);
    }
}
