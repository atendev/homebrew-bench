use super::*;

#[test]
fn an_old_state_leaves_teleport_near_off_and_a_new_one_records_it() {
    let (_, state) = old_state();
    assert!(!state.settings.teleport_near);
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    assert!(state.settings.teleport_near);
    assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""teleport_near":true"#));
}

#[test]
fn an_old_state_leaves_long_durations_off_and_a_new_one_records_it() {
    let (_, state) = old_state();
    assert!(!state.settings.long_durations);
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    assert!(state.settings.long_durations);
    assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""long_durations":true"#));
    assert!(state.settings.round_durations);
    assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""round_durations":true"#));
    assert!(state.settings.flat_save_bonuses);
    assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""flat_save_bonuses":true"#));
    assert!(state.settings.repeat_saves);
    assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""repeat_saves":true"#));
    let (_, old) = old_state();
    assert!(!old.settings.flat_save_bonuses);
    assert!(!serde_json::to_string(&old.settings).unwrap().contains("flat_save_bonuses"));
    assert!(!old.settings.repeat_saves);
    assert!(!serde_json::to_string(&old.settings).unwrap().contains("repeat_saves"));
    assert!(state.settings.end_of_turn_repeat_saves);
    assert!(serde_json::to_string(&state.settings).unwrap().contains(r#""end_of_turn_repeat_saves":true"#));
    assert!(!old.settings.end_of_turn_repeat_saves);
}

#[test]
fn a_bare_until_save_set_by_override_rolls_at_dc_10_and_says_so() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    turn_of(&mut state, "standard-striker-03");
    let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con"}}}]);
    execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
    execute(&mut state, Command::end_turn()).unwrap();
    let out = execute(&mut state, Command::end_turn()).unwrap();
    assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save (no DC recorded, DC 10) [")), "{:?}", lines(&out));
    assert!(replay(&state).matches);
}

#[test]
fn a_state_without_repeat_saves_replays_and_still_rolls_against_dc_10() {
    let mut off = spec(PcDice::Engine);
    off.settings.repeat_saves = false;
    let (mut state, _) = start(off).unwrap();
    turn_of(&mut state, "standard-striker-03");
    let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
    execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
    execute(&mut state, Command::end_turn()).unwrap();
    let out = execute(&mut state, Command::end_turn()).unwrap();
    assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save DC 10 [")), "{:?}", lines(&out));
    assert!(replay(&state).matches);
}

#[test]
fn a_state_without_end_of_turn_repeat_saves_rolls_at_the_turn_start_and_replays() {
    let mut off = spec(PcDice::Engine);
    off.settings.end_of_turn_repeat_saves = false;
    let (mut state, _) = start(off).unwrap();
    turn_of(&mut state, "standard-striker-03");
    let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
    execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
    let out = execute(&mut state, Command::end_turn()).unwrap();
    assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save DC 40 [")), "{:?}", lines(&out));
    assert!(!serde_json::to_string(&state.settings).unwrap().contains("end_of_turn_repeat_saves"));
    assert!(replay(&state).matches);
}

#[test]
fn a_pc_enters_its_repeat_save_die_in_its_own_end_turn() {
    const STRIKER: &str = "standard-striker-03";
    let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![17], decline: false, take: None }).unwrap();
    turn_of(&mut state, "goblin-warrior");
    let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
    execute(&mut state, Command::Override { path: format!("{STRIKER}.conditions"), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
    execute(&mut state, Command::end_turn()).unwrap();
    assert_eq!((state.active_turn.as_deref(), state.pending.is_none()), (Some(STRIKER), true));
    execute(&mut state, Command::end_turn()).unwrap();
    let prompt = state.pending.as_ref().expect("repeat save prompt");
    assert_eq!((prompt.actor_id.as_str(), state.active_turn.as_deref()), (STRIKER, Some(STRIKER)));
    let values = vec![11; prompt.remaining as usize];
    let out = execute(&mut state, Command::Respond { values, decline: false, take: None }).unwrap();
    assert!(lines(&out).iter().any(|l| l.starts_with(STRIKER) && l.contains(" repeat save DC 40")), "{:?}", lines(&out));
    assert_eq!(state.active_turn.as_deref(), Some("goblin-warrior"));
    assert!(replay(&state).matches);
}

#[test]
fn an_aura_die_added_by_override_rolls_and_replays_and_a_misplaced_one_is_refused() {
    const STRIKER: &str = "standard-striker-03";
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let aura = |target: Value| {
        serde_json::json!([{"target": target, "change": {"add_dice": "1d4"}, "remaining": "permanent",
            "source": "goblin-warrior", "bearer": STRIKER, "source_ability": "aura-of-luck"}])
    };
    let set = |state: &mut EncounterState, value: Value| {
        execute(state, Command::Override { path: "active_modifiers".into(), value: Some(value), reason: "inside the aura".into(), rule: None, standing: false })
    };
    let refused = set(&mut state, aura(Value::from("armor_class"))).unwrap_err();
    assert!(refused.to_string().contains("add_dice 1d4 can only change attack_rolls or saving_throws, not armor_class"), "{refused}");
    assert!(state.active_modifiers.is_empty());
    set(&mut state, aura(Value::from("attack_rolls"))).unwrap();
    turn_of(&mut state, STRIKER);
    let out = execute(&mut state, swing(STRIKER, "longbow", "goblin-warrior")).unwrap();
    let attack = lines(&out).into_iter().find(|l| l.contains(" vs AC ")).unwrap();
    assert!(attack.contains(" (+1d4 aura-of-luck: "), "{attack}");
    assert!(crate::log::render_public(&state.log).contains(" (+1d4 aura-of-luck: "), "the die shows where the attack total does");
    let clear = Command::Override { path: "active_modifiers.0".into(), value: None, reason: "left the aura".into(), rule: None, standing: false };
    execute(&mut state, clear).unwrap();
    assert!(state.active_modifiers.is_empty());
    assert!(replay(&state).matches);
}

#[test]
fn current_settings_turn_every_rule_flag_on_and_default_is_the_legacy_set() {
    let current = serde_json::to_value(EncounterSettings::current()).unwrap();
    let legacy = serde_json::to_value(EncounterSettings::default()).unwrap();
    let flags: Vec<&String> = current.as_object().unwrap().keys().filter(|k| *k != "pc_dice").collect();
    assert_eq!(flags.len(), 9, "{flags:?}");
    assert!(flags.iter().all(|k| current[k.as_str()] == true), "{current}");
    assert_eq!(legacy, serde_json::json!({ "pc_dice": "engine" }));
}
