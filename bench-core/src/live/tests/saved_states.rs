use super::*;

#[test]
fn an_engine_0_1_4_state_passes_the_tamper_check_and_refolds_without_windows() {
    let (path, state) = old_state();
    crate::store::check(&state, &path).unwrap();
    assert_eq!(state.engine_version, "0.1.4");
    assert!(!state.settings.reaction_windows);
    let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "re-serializes unchanged");
    let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["move", "action", "end-turn", "move"]);
    assert!(crate::log::render(&state.log).contains("ogre may use an Opportunity Attack on standard-caster-05"));
    let report = replay(&state);
    assert!(report.matches, "{report:?}");
    let mut state = state;
    for _ in 0..2 {
        execute(&mut state, Command::Undo).unwrap();
        assert!(state.pending.is_none());
        assert!(replay(&state).matches);
    }
    let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
    assert!(caster.hp < caster.max_hp, "the ogre's hit stands without a Shield window");
}

#[test]
fn an_engine_0_1_5_state_reads_each_modifier_bearer_as_its_source() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.5-state.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.5 state loads");
    crate::store::check(&state, &path).unwrap();
    assert_eq!(state.engine_version, "0.1.5");
    let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "re-serializes unchanged");
    assert_eq!(state.active_modifiers.len(), 3);
    assert!(state.active_modifiers.iter().all(|m| m.is_legacy() && m.bearer() == Some(CASTER)));
    assert_eq!(remaining_speed(&state, CASTER).unwrap(), 30, "a legacy Speed modifier stays inert, as on 0.1.5");
    assert_eq!(remaining_speed(&state, "standard-striker-03").unwrap(), 30);
}

#[test]
fn an_engine_0_1_6_state_loads_and_replays_until_its_haste_cast() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.6-state.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.6 state loads");
    crate::store::check(&state, &path).unwrap();
    assert_eq!(state.engine_version, "0.1.6");
    let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "re-serializes unchanged");
    let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["end-turn", "disengage", "end-turn", "end-turn", "action"]);
    assert!(state.command_history.iter().all(|r| r.args.get("extra").is_none()));
    assert_eq!(state.active_modifiers.len(), 3, "0.1.6 Haste has no extra action modifier");
    assert_eq!(crate::engine::extra_action_uses(&state, "standard-striker-03"), None);
    let report = replay(&state);
    assert_eq!(report.first_divergence, Some(4), "the history replays until Haste, which now grants an extra action: {report:?}");
}

#[test]
fn an_engine_0_1_24_goblin_refolds_with_its_unmodeled_nimble_escape() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.24-state.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.24 state loads");
    crate::store::check(&state, &path).unwrap();
    assert_eq!(state.engine_version, "0.1.24");
    let names: Vec<&str> = state.command_history.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["action", "move", "action", "end-turn"]);
    let goblin = state.stat_blocks.iter().find(|s| s.id == "goblin-warrior").unwrap();
    assert!(goblin.stat_block.bonus_actions[0].effects.is_empty(), "the save holds the old unmodeled Nimble Escape");
    assert!(!crate::log::render(&state.log).contains("Disengage"));
    let report = replay(&state);
    assert!(report.matches, "{report:?}");
}
