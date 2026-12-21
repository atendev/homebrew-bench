use crate::effect::Lighting;
use super::*;
use crate::digest;

#[test]
fn lighting_is_set_at_start_overridden_undone_and_replayed() {
    let mut lit = spec(PcDice::Engine);
    lit.settings.lighting = Lighting::Sunlight;
    let (mut state, started) = start(lit).unwrap();
    assert_eq!(state.settings.lighting, Lighting::Sunlight);
    assert_eq!(started.digest["lighting"], "sunlight");
    assert_eq!(digest::digest(&state, true)["lighting"], "sunlight");
    assert!(lines(&started)[0].contains("lighting sunlight"), "{:?}", lines(&started));
    let overridden = execute(
        &mut state,
        Command::Override { path: "settings.lighting".into(), value: Some(Value::from("dim_light")), reason: "dusk".into(), rule: None, standing: false },
    )
    .unwrap();
    assert_eq!(state.settings.lighting, Lighting::DimLight);
    assert_eq!(overridden.digest["lighting"], "dim_light");
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.settings.lighting, Lighting::Sunlight);
    assert!(replay(&state).matches);
}

#[test]
fn a_pre_lighting_state_file_passes_the_tamper_check() {
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    let value = serde_json::to_value(&state).unwrap();
    assert!(value["settings"].get("lighting").is_none());
    assert!(value["initial_snapshot"]["settings"].get("lighting").is_none());
    let path = std::env::temp_dir().join(format!("bench-pre-lighting-{}.json", std::process::id()));
    for lighting in [Lighting::Unspecified, Lighting::Sunlight] {
        let mut lit = spec(PcDice::Engine);
        lit.settings.lighting = lighting;
        let (state, _) = start(lit).unwrap();
        std::fs::write(&path, serde_json::to_string(&state).unwrap()).unwrap();
        let loaded = crate::store::load(&path, crate::store::VersionCheck::Require);
        assert_eq!(loaded.map(|s| s.settings.lighting).ok(), Some(lighting));
    }
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn old_state_files_load_with_their_lighting() {
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    let mut value = serde_json::to_value(&state).unwrap();
    value["settings"].as_object_mut().unwrap().remove("lighting");
    let old: EncounterState = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(old.settings.lighting, Lighting::Unspecified);
    value["settings"]["lighting"] = "normal".into();
    let renamed: EncounterState = serde_json::from_value(value).unwrap();
    assert_eq!(renamed.settings.lighting, Lighting::Unspecified);
}
