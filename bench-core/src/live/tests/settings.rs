use super::*;

const KEYS: [(&str, RulesVintage); 14] = [
    ("reaction_windows", RulesVintage::ReactionWindows),
    ("spell_cast_windows", RulesVintage::SpellCastWindows),
    ("teleport_near", RulesVintage::TeleportNear),
    ("long_durations", RulesVintage::LongDurations),
    ("round_durations", RulesVintage::RoundDurations),
    ("flat_save_bonuses", RulesVintage::FlatSaveBonuses),
    ("repeat_saves", RulesVintage::RepeatSaves),
    ("end_of_turn_repeat_saves", RulesVintage::EndOfTurnRepeatSaves),
    ("delayed_effects", RulesVintage::DelayedEffects),
    ("death_save_turns", RulesVintage::DeathSaveTurns),
    ("nested_binding", RulesVintage::NestedBinding),
    ("damage_repeat_saves", RulesVintage::DamageRepeatSaves),
    ("damage_events", RulesVintage::DamageEvents),
    ("departures", RulesVintage::Departures),
];

#[test]
fn an_old_state_runs_the_original_vintage_and_a_new_one_records_the_current() {
    let (_, old) = old_state();
    assert_eq!(old.settings.rules_vintage, RulesVintage::Original);
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    assert_eq!(state.settings.rules_vintage, RulesVintage::CURRENT);
    let wire = serde_json::to_value(state.settings).unwrap();
    for (key, _) in KEYS {
        assert_eq!(wire[key], true, "{key}");
    }
    let old_wire = serde_json::to_value(old.settings).unwrap();
    for (key, _) in KEYS {
        assert!(old_wire.get(key).is_none(), "{key}");
    }
}

#[test]
fn every_vintage_writes_the_keys_up_to_it_and_reads_them_back() {
    for (steps, vintage) in std::iter::once(RulesVintage::Original).chain(KEYS.iter().map(|(_, v)| *v)).enumerate() {
        let settings = EncounterSettings { rules_vintage: vintage, ..EncounterSettings::default() };
        let wire = serde_json::to_value(settings).unwrap();
        let written: Vec<&str> = KEYS.iter().map(|(k, _)| *k).filter(|k| wire.get(*k).is_some()).collect();
        assert_eq!(written, KEYS.iter().take(steps).map(|(k, _)| *k).collect::<Vec<_>>(), "{vintage:?}");
        let back: EncounterSettings = serde_json::from_value(wire).unwrap();
        assert_eq!(back.rules_vintage, vintage);
    }
}

#[test]
fn rule_keys_that_are_not_a_prefix_of_the_chain_are_refused() {
    let skipped = serde_json::json!({ "pc_dice": "engine", "reaction_windows": true, "teleport_near": true });
    assert!(serde_json::from_value::<EncounterSettings>(skipped).is_err());
    let alone = serde_json::json!({ "pc_dice": "engine", "death_save_turns": true });
    assert!(serde_json::from_value::<EncounterSettings>(alone).is_err());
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
    off.settings.rules_vintage = RulesVintage::RepeatSaves.before();
    let (mut state, _) = start(off).unwrap();
    turn_of(&mut state, "standard-striker-03");
    let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
    execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
    let mut all = lines(&execute(&mut state, Command::end_turn()).unwrap());
    all.extend(lines(&execute(&mut state, Command::end_turn()).unwrap()));
    assert!(all.iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save DC 10 [")), "{all:?}");
    assert!(replay(&state).matches);
}

#[test]
fn a_state_without_end_of_turn_repeat_saves_rolls_at_the_turn_start_and_replays() {
    let mut off = spec(PcDice::Engine);
    off.settings.rules_vintage = RulesVintage::EndOfTurnRepeatSaves.before();
    let (mut state, _) = start(off).unwrap();
    turn_of(&mut state, "standard-striker-03");
    let held = serde_json::json!([{"condition": "poisoned", "duration": {"until_save": {"ability": "con", "dc": 40}}}]);
    execute(&mut state, Command::Override { path: "goblin-warrior.conditions".into(), value: Some(held), reason: "poisoned earlier".into(), rule: None, standing: false }).unwrap();
    let out = execute(&mut state, Command::end_turn()).unwrap();
    assert!(lines(&out).iter().any(|l| l.starts_with("goblin-warrior ") && l.contains(" repeat save DC 40 [")), "{:?}", lines(&out));
    assert!(!serde_json::to_string(&state.settings).unwrap().contains("end_of_turn_repeat_saves"));
    assert_eq!(state.settings.rules_vintage, RulesVintage::RepeatSaves);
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
fn current_settings_run_the_current_vintage_and_default_is_the_original() {
    assert_eq!(EncounterSettings::current().rules_vintage, RulesVintage::CURRENT);
    assert_eq!(serde_json::to_value(EncounterSettings::default()).unwrap(), serde_json::json!({ "pc_dice": "engine" }));
}
