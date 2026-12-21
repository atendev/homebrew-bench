//! Save counts: the `save_count` key on a saving throw (ADR 0005).
use super::*;

fn stone(failures: u32, successes: u32, extra: serde_json::Value) -> Effect {
    let mut save = serde_json::json!({"saving_throw": {
        "ability": "con", "dc": 40, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [
            {"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "con"}}, "source_ability": "stone"}},
            {"timed_modifier": {"target": "speed", "change": {"add": -10}, "duration": {"until_save": {"ability": "con"}}, "source_ability": "stone"}}
        ],
        "save_count": {"successes": successes, "failures": failures, "conditions": [{"condition": "petrified", "duration": "permanent", "source_ability": "stone"}]}
    }});
    save["saving_throw"].as_object_mut().unwrap().extend(extra.as_object().cloned().unwrap_or_default());
    fx(save)
}

fn cast(state: &mut EncounterState, effect: Effect) {
    let mut stream = Stream::from_seed(1);
    resolve_effect(state, &mut stream, "fighter", effect, &["saver".to_string()], &mut vec![]).unwrap();
    state.rng = stream.state();
}

/// Lowers the stored DC of the group to 1, so the next repeat save always passes.
fn soften(state: &mut EncounterState) {
    for c in &mut state.combatants[0].conditions {
        if let Duration::UntilSave { dc, .. } = &mut c.duration { *dc = Some(1) }
    }
    for m in &mut state.active_modifiers {
        if let Duration::UntilSave { dc, .. } = &mut m.remaining { *dc = Some(1) }
    }
    for t in &mut state.save_tallies { t.dc = 1 }
}

fn hp(state: &EncounterState) -> i32 {
    state.combatants[0].hp
}

fn tally(state: &EncounterState) -> (u32, u32) {
    (state.save_tallies[0].failures, state.save_tallies[0].successes)
}

#[test]
fn the_landing_failure_is_the_first_of_the_count_and_a_failure_below_it_only_counts() {
    let mut state = repeater(true);
    cast(&mut state, stone(3, 3, serde_json::Value::Null));
    assert_eq!(tally(&state), (1, 0));
    let events = repeat(&mut state);
    assert_eq!(tally(&state), (2, 0));
    assert!(events[0].message.ends_with("[save count: failures 2 of 3, successes 0 of 3]"), "{}", events[0].message);
    assert_eq!(held_conditions(&state), [Condition::Restrained]);
    assert!(!events.iter().any(|e| e.kind == "save_count"));
}

#[test]
fn the_failure_that_reaches_the_count_ends_the_group_and_lands_the_conditions() {
    let mut state = repeater(true);
    cast(&mut state, stone(2, 1, serde_json::Value::Null));
    let events = repeat(&mut state);
    assert_eq!(held_conditions(&state), [Condition::Petrified]);
    assert!(state.active_modifiers.is_empty() && state.save_tallies.is_empty());
    let conversion = events.iter().find(|e| e.kind == "save_count").expect("a save_count event");
    assert!(conversion.message.contains("reaches 2 failures of stone"), "{}", conversion.message);
    let c = &state.combatants[0].conditions[0];
    assert_eq!((c.source.as_deref(), c.source_ability.as_deref()), (Some("fighter"), Some("stone")));
}

#[test]
fn the_successes_in_the_count_end_the_group_and_nothing_lands() {
    let mut state = repeater(true);
    cast(&mut state, stone(3, 3, serde_json::Value::Null));
    soften(&mut state);
    for expected in [1, 2] {
        repeat(&mut state);
        assert_eq!(tally(&state), (1, expected));
        assert_eq!(held_conditions(&state), [Condition::Restrained]);
        assert_eq!(state.active_modifiers.len(), 1);
    }
    let events = repeat(&mut state);
    assert!(held_conditions(&state).is_empty() && state.active_modifiers.is_empty() && state.save_tallies.is_empty());
    assert!(!events.iter().any(|e| e.kind == "save_count"));
}

#[test]
fn a_failure_after_a_success_keeps_counting_both() {
    let mut state = repeater(true);
    cast(&mut state, stone(3, 2, serde_json::Value::Null));
    soften(&mut state);
    repeat(&mut state);
    for c in &mut state.combatants[0].conditions {
        if let Duration::UntilSave { dc, .. } = &mut c.duration { *dc = Some(40) }
    }
    for m in &mut state.active_modifiers {
        if let Duration::UntilSave { dc, .. } = &mut m.remaining { *dc = Some(40) }
    }
    state.save_tallies[0].dc = 40;
    repeat(&mut state);
    assert_eq!(tally(&state), (2, 1));
}

#[test]
fn the_conversion_lands_even_when_the_repeat_damage_downs_the_bearer() {
    let mut state = repeater(true);
    state.combatants[0].hp = 3;
    cast(&mut state, stone(2, 1, serde_json::json!({"repeat_damage": [{"dice": "9d1", "type": "force"}]})));
    repeat(&mut state);
    assert!(hp(&state) <= 0 && state.combatants[0].end_state != EndState::Active);
    assert!(held_conditions(&state).contains(&Condition::Petrified));
    assert!(state.save_tallies.is_empty());
}

#[test]
fn a_recast_starts_the_count_again() {
    let mut state = repeater(true);
    cast(&mut state, stone(3, 3, serde_json::Value::Null));
    repeat(&mut state);
    assert_eq!(tally(&state), (2, 0));
    cast(&mut state, stone(3, 3, serde_json::Value::Null));
    assert_eq!((state.save_tallies.len(), tally(&state)), (1, (1, 0)));
}

#[test]
fn a_tally_whose_group_ended_another_way_is_dropped_at_the_next_repeat_save() {
    let mut state = repeater(true);
    cast(&mut state, stone(3, 3, serde_json::Value::Null));
    state.combatants[0].conditions.clear();
    state.active_modifiers.clear();
    repeat(&mut state);
    assert!(state.save_tallies.is_empty());
}

#[test]
fn without_repeat_saves_the_key_is_ignored() {
    let mut state = repeater(false);
    cast(&mut state, stone(2, 1, serde_json::Value::Null));
    assert!(state.save_tallies.is_empty());
    repeat(&mut state);
    assert!(!held_conditions(&state).contains(&Condition::Petrified));
}

#[test]
fn a_save_whose_condition_never_landed_leaves_no_tally() {
    let mut state = repeater(true);
    let id = state.combatants[0].stat_block_id.clone();
    state.stat_blocks.iter_mut().find(|s| s.id == id).unwrap().stat_block.condition_immunities.push(Condition::Restrained);
    let mut effect = stone(2, 1, serde_json::Value::Null);
    if let Effect::SavingThrow(s) = &mut effect {
        s.on_failure.truncate(1);
    }
    cast(&mut state, effect);
    assert!(state.save_tallies.is_empty());
}

fn try_spell(count: serde_json::Value, on_failure: serde_json::Value, extra: serde_json::Value) -> Result<crate::spell::SpellEffect, String> {
    let mut save = serde_json::json!({"saving_throw": {"ability": "con", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure, "save_count": count}});
    save["saving_throw"].as_object_mut().unwrap().extend(extra.as_object().cloned().unwrap_or_default());
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "stoneish", "name": "Stoneish", "source": "homebrew", "pasted_source": "Stoneish.", "level": 6, "casting_time": "action", "concentration": false, "target_count": 1, "effects": [save]
    }))
}

#[test]
fn the_loader_refuses_a_save_count_that_says_nothing_or_has_no_repeat_save_to_ride_on() {
    let until = |ability: &str, source_ability: serde_json::Value| serde_json::json!({"condition": {"condition": "restrained", "duration": {"until_save": {"ability": ability}}, "source_ability": source_ability}});
    let petrified = serde_json::json!({"condition": "petrified", "duration": "permanent"});
    let count = |failures: u32, successes: u32| serde_json::json!({"failures": failures, "successes": successes, "conditions": [petrified.clone()]});
    let ok = || serde_json::json!([until("con", "stone".into())]);
    try_spell(count(3, 3), ok(), serde_json::Value::Null).unwrap();
    try_spell(serde_json::json!({"failures": 2, "conditions": [petrified.clone()]}), ok(), serde_json::Value::Null).unwrap();
    let refused = |count: serde_json::Value, on_failure: serde_json::Value| try_spell(count, on_failure, serde_json::Value::Null).unwrap_err();
    assert!(refused(count(1, 1), ok()).contains("2 or more"));
    assert!(refused(count(0, 1), ok()).contains("2 or more"));
    assert!(refused(count(3, 0), ok()).contains("successes"));
    assert!(refused(serde_json::json!({"failures": 3, "conditions": []}), ok()).contains("at least one condition"));
    assert!(refused(serde_json::json!({"failures": 3, "conditions": [{"condition": "petrified", "duration": {"until_save": {"ability": "con", "dc": 12}}}]}), ok()).contains("until_save"));
    assert!(refused(count(3, 3), serde_json::json!([])).contains("save_count"));
    assert!(refused(count(3, 3), serde_json::json!([until("con", serde_json::Value::Null)])).contains("source_ability"));
    assert!(refused(count(3, 3), serde_json::json!([until("con", "".into())])).contains("source_ability"));
    assert!(refused(count(3, 3), serde_json::json!([until("con", "stone".into()), until("wis", "stone".into())])).contains("one save ability"));
    assert!(refused(count(3, 3), serde_json::json!([until("con", "stone".into()), until("con", "other".into())])).contains("one save ability"));
    assert!(refused(count(3, 3), serde_json::json!([{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "con", "dc": 12}}, "source_ability": "stone"}}])).contains("drop the dc"));
    assert!(refused(serde_json::json!({"failures": 3, "conditions": [{"condition": "petrified", "duration": "permanent", "escape": {"check": "best", "dc": "spell"}}]}), ok()).contains("escape"));
}

#[test]
fn the_loader_refuses_a_written_two_stage() {
    let two_stage = serde_json::json!({"two_stage": {"first_ability": "con", "second_ability": "con"}});
    let petrified = serde_json::json!({"condition": "petrified", "duration": "permanent"});
    let on_failure = serde_json::json!([{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "con"}}, "source_ability": "stone"}}]);
    let error = try_spell(serde_json::json!({"failures": 3, "conditions": [petrified]}), on_failure, two_stage);
    assert!(error.is_err(), "{error:?}");
}

#[test]
fn a_listed_condition_that_lasts_for_the_triggering_attack_is_seen_by_the_load_walk() {
    let mut effect = stone(2, 1, serde_json::Value::Null);
    assert!(!effect.holds_triggering_attack());
    if let Effect::SavingThrow(s) = &mut effect {
        s.save_count.as_mut().unwrap().conditions[0].duration = Duration::TriggeringAttack;
    }
    assert!(effect.holds_triggering_attack());
}

#[test]
fn a_passed_save_below_the_success_count_keeps_the_repeat_damage_for_later_failures() {
    let mut state = repeater(true);
    cast(&mut state, stone(3, 2, serde_json::json!({"repeat_damage": [{"dice": "1d1", "type": "force"}]})));
    soften(&mut state);
    for r in &mut state.repeat_damage { r.dc = 1 }
    repeat(&mut state);
    assert_eq!(state.repeat_damage.len(), 1);
}

#[test]
fn a_listed_condition_with_no_source_ability_takes_the_groups() {
    let mut state = repeater(true);
    let mut effect = stone(2, 1, serde_json::Value::Null);
    if let Effect::SavingThrow(s) = &mut effect {
        s.save_count.as_mut().unwrap().conditions[0].source_ability = None;
    }
    cast(&mut state, effect);
    repeat(&mut state);
    assert_eq!(state.combatants[0].conditions[0].source_ability.as_deref(), Some("stone"));
}
