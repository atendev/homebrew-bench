use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn an_old_sleep_save_refolds_to_the_recorded_hit_points_and_end_states() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.45-sleep-state.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.45 state loads");
    crate::store::check(&state, &path).unwrap();
    assert!((state.settings.rules_vintage < RulesVintage::RoundDurations));
    let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["end-turn", "action", "end-turn", "action", "end-turn", "end-turn", "end-turn", "end-turn"]);
    assert!(crate::log::render(&state.log).contains("loses incapacitated"), "recorded with Sleep's Incapacitated as `rounds: 1`");
    let mut folded = state.initial_snapshot.as_deref().expect("initial snapshot").bare();
    for record in &state.command_history {
        execute(&mut folded, serde_json::from_value(record.args.clone()).unwrap()).unwrap();
    }
    let outcome = |s: &EncounterState| s.combatants.iter().map(|c| (c.id.clone(), c.hp, c.end_state)).collect::<Vec<_>>();
    assert_eq!(outcome(&folded), outcome(&state), "Sleep's moved expiry event leaves hit points and end states as recorded");
    assert!(outcome(&state).iter().any(|(id, hp, end)| id == "goblin-warrior" && *hp < 0 && *end == EndState::Dead));
}

#[test]
fn a_state_holding_both_source_units_refolds_to_the_live_state_and_hashes() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    for (unit, bearer) in [("until_end_of_source_next_turn", "goblin-warrior"), ("until_end_of_source_turn", "standard-striker-03")] {
        state.active_modifiers.push(
            serde_json::from_value(serde_json::json!({
                "target": {"armor_class": null}, "change": {"add": -2}, "remaining": unit,
                "source": "standard-striker-03", "bearer": bearer, "started_round": 1,
            }))
            .unwrap(),
        );
        let i = state.combatants.iter().position(|c| c.id == bearer).unwrap();
        state.combatants[i].conditions.push(
            serde_json::from_value(serde_json::json!({"condition": "blinded", "duration": unit, "source": "standard-striker-03", "started_round": 1}))
                .unwrap(),
        );
    }
    state.initial_snapshot = Some(Box::new(state.bare()));
    for _ in 0..4 {
        execute(&mut state, Command::end_turn()).unwrap();
    }
    assert!(state.active_modifiers.is_empty(), "both units ended during play");
    assert!(state.combatants.iter().all(|c| c.conditions.is_empty()));
    let report = replay(&state);
    assert!(report.matches, "{report:?}");
    let initial = state.initial_snapshot.as_deref().unwrap();
    assert_eq!(initial.active_modifiers.len(), 2, "the snapshot kept both units");
}

#[test]
fn saves_from_before_delayed_effects_refold_unchanged_but_for_the_upcast_clause() {
    for (file, dropped) in [("pre-delayed-acid-arrow.json", 1), ("pre-delayed-vitriolic-sphere.json", 0)] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(file);
        let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.59 state loads");
        assert!((state.settings.rules_vintage < RulesVintage::DelayedEffects));
        assert!(replay(&state).matches, "{file}: {:?}", replay(&state));

        let mut folded = state.initial_snapshot.as_deref().expect("initial snapshot").bare();
        let mut missing = 0;
        for (record, entry) in state.command_history.iter().zip(&state.log[1..]) {
            let cmd: Command = serde_json::from_value(record.args.clone()).unwrap();
            let applied = execute(&mut folded, cmd).unwrap();
            let now: Vec<&str> = applied.events.iter().map(|e| e.line.as_str()).filter(|line| !line.contains(", agent clause: ")).collect();
            let recorded: Vec<&str> = entry.lines.iter().map(|line| line.text.as_str()).collect();
            let kept: Vec<&str> =
                recorded.iter().copied().filter(|line| !line.contains("at level 3; agent clause:")).collect();
            missing += recorded.len() - kept.len();
            assert_eq!(now, kept, "{file}");
        }
        assert_eq!(missing, dropped, "{file}");
        let outcome = |s: &EncounterState| s.combatants.iter().map(|c| (c.id.clone(), c.hp, c.end_state)).collect::<Vec<_>>();
        assert_eq!(outcome(&folded), outcome(&state), "{file}");
    }
}

#[test]
fn a_save_with_a_trigger_less_delayed_entry_loads_only_without_the_setting() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/pre-delayed-no-trigger.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.59 state loads");
    assert!(state.homebrew_spells[0].delayed[0].trigger.is_none());
    assert!(replay(&state).matches, "{:?}", replay(&state));

    let mut on = state.clone();
    on.settings.rules_vintage = RulesVintage::DelayedEffects;
    let dir = crate::testing::TempDir::new("no-trigger");
    let edited = dir.write("state.json", &serde_json::to_string(&on).unwrap());
    let refused = crate::store::load(&edited, crate::store::VersionCheck::Require);
    let err = format!("{:?}", refused.expect_err("a trigger-less entry is refused with the setting on"));
    assert!(err.contains("without a trigger"), "{err}");
}
