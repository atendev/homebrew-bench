use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn an_engine_0_1_4_state_passes_the_tamper_check_and_refolds_without_windows() {
    let (path, state) = old_state();
    crate::store::check(&state, &path).unwrap();
    assert_eq!(state.engine_version, "0.1.4");
    assert!((state.settings.rules_vintage < RulesVintage::ReactionWindows));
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

/// Each committed save and the command a replay first diverges at. Every divergence is a rule change that has no vintage step, and none
/// gets one (ADR 0035, "Accepted divergences"): a step would keep the old rule for every save written at the current vintage, which
/// changes what current saves compute.
/// - 0.1.5 at 2 and 0.1.6 at 4: the Haste cast grants an extra action now.
/// - 0.1.45 at 1: the Sleep expiry event is logged now.
/// - pre-srd-clauses at 5: the SRD clause text on cast changed.
const COMMITTED_SAVES: [(&str, Option<usize>); 8] = [
    ("engine-0.1.4-state.json", None),
    ("engine-0.1.5-state.json", Some(2)),
    ("engine-0.1.6-state.json", Some(4)),
    ("engine-0.1.24-state.json", None),
    ("engine-0.1.45-sleep-state.json", Some(1)),
    ("pre-delayed-acid-arrow.json", None),
    ("pre-delayed-vitriolic-sphere.json", None),
    ("pre-srd-clauses.json", Some(5)),
];

fn committed(file: &str) -> (std::path::PathBuf, EncounterState) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(file);
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).unwrap_or_else(|e| panic!("{file}: {}", e.message));
    (path, state)
}

#[test]
fn every_committed_save_loads_rehashes_and_replays_to_its_recorded_hashes() {
    let (mut recorded, mut now) = (Vec::new(), Vec::new());
    for (file, diverges_at) in COMMITTED_SAVES {
        let (path, state) = committed(file);
        crate::store::check(&state, &path).unwrap_or_else(|e| panic!("{file}: {}", e.message));
        let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&state).unwrap(), on_disk, "{file} re-serializes byte for byte");
        recorded.push((file, diverges_at));
        now.push((file, replay(&state).first_divergence));
    }
    crate::testing::assert_unmoved("first divergence of each committed save", &recorded, &now);
}

#[test]
fn every_committed_save_stays_loadable_when_the_engine_reaches_0_2_0() {
    for (file, _) in COMMITTED_SAVES {
        let (_, state) = committed(file);
        assert!(crate::store::loadable(&state.engine_version, "0.2.0"), "{file} ({})", state.engine_version);
    }
}

#[test]
fn an_old_save_and_a_current_one_both_take_a_step_and_still_replay() {
    let (_, mut old) = committed("engine-0.1.4-state.json");
    let (mut current, _) = start(spec(PcDice::Engine)).unwrap();
    assert_eq!(old.settings.rules_vintage, RulesVintage::Original);
    assert_eq!(current.settings.rules_vintage, RulesVintage::CURRENT);
    for state in [&mut old, &mut current] {
        execute(state, Command::end_turn()).unwrap();
        assert!(replay(state).matches);
    }
}

#[test]
fn a_save_from_a_newer_engine_is_refused_naming_both_versions() {
    let (path, mut state) = committed("engine-0.1.4-state.json");
    state.engine_version = "99.0.0".into();
    let dir = std::env::temp_dir().join(format!("vintage-newer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join(path.file_name().unwrap());
    std::fs::write(&copy, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    let err = crate::store::load(&copy, crate::store::VersionCheck::Require).unwrap_err();
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(err.code, crate::error::ErrorCode::EngineVersionMismatch, "{}", err.message);
    let message = err.message;
    assert!(message.contains("99.0.0") && message.contains(crate::ENGINE_VERSION), "{message}");
}

#[test]
fn a_save_whose_rule_keys_skip_a_step_is_refused_as_tampered() {
    let (path, _) = committed("engine-0.1.4-state.json");
    let mut json: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    json["settings"] = serde_json::json!({ "pc_dice": "engine", "reaction_windows": true, "teleport_near": true });
    let dir = std::env::temp_dir().join(format!("vintage-skipped-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join(path.file_name().unwrap());
    std::fs::write(&copy, serde_json::to_string_pretty(&json).unwrap()).unwrap();
    let err = crate::store::load(&copy, crate::store::VersionCheck::Require).unwrap_err();
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(err.code, crate::error::ErrorCode::StateTampered, "{}", err.message);
}
