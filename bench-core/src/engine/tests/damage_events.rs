use super::*;
use crate::stat_block::Ability;

fn current() -> EncounterState {
    let mut state = saver_with(&[]);
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state
}

fn older() -> EncounterState {
    let mut state = current();
    state.settings.rules_vintage = RulesVintage::DamageEvents.before();
    state
}

fn concentrating(mut state: EncounterState) -> EncounterState {
    state.combatants[0].concentration = Some("hold-person".into());
    state.combatants[0].hp = 500;
    state
}

fn flat(amount: i32, damage_type: &str) -> serde_json::Value {
    serde_json::json!({"dice": "1d1", "modifier": amount - 1, "type": damage_type})
}

/// A save against the saver that nothing passes, dealing `damage`.
fn blast(damage: Vec<serde_json::Value>) -> crate::effect::SavingThrow {
    serde_json::from_value(serde_json::json!({"ability": "dex", "dc": 40, "half_on_success": false, "no_damage_on_success": false, "damage": damage, "on_failure": []})).unwrap()
}

fn hit(state: &mut EncounterState, damage: Vec<serde_json::Value>) -> Vec<EngineEvent> {
    save_by(state, blast(damage), 1).1
}

fn of_kind<'a>(events: &'a [EngineEvent], kind: &str) -> Vec<&'a str> {
    events.iter().filter(|e| e.kind == kind).map(|e| e.message.as_str()).collect()
}

fn two_types(each: i32) -> Vec<serde_json::Value> {
    vec![flat(each, "fire"), flat(each, "cold")]
}

fn dying_saver(mut state: EncounterState, hp: i32) -> EncounterState {
    state.stat_blocks[0].stat_block.dying = true;
    state.combatants[0].hp = hp;
    state
}

#[test]
fn a_two_type_save_is_one_concentration_save_at_the_summed_dc() {
    let events = hit(&mut concentrating(current()), two_types(14));
    assert_eq!(of_kind(&events, "damage"), ["saver takes 28 damage"]);
    let saves = of_kind(&events, "concentration_save");
    assert_eq!(saves.len(), 1, "{events:?}");
    assert!(saves[0].contains("DC 14"), "{saves:?}");
}

#[test]
fn the_event_that_drops_a_character_causes_no_death_save_failure() {
    let mut state = dying_saver(current(), 5);
    hit(&mut state, two_types(10));
    assert_eq!(state.combatants[0].end_state, EndState::Unconscious);
    assert_eq!(state.combatants[0].death_saves.failures, 0);
}

#[test]
fn the_total_kills_by_massive_damage_where_neither_type_does() {
    let mut state = dying_saver(current(), 1);
    hit(&mut state, two_types(30));
    assert_eq!(state.combatants[0].end_state, EndState::Dead);
}

#[test]
fn a_target_that_is_down_takes_one_failure() {
    let mut state = dying_saver(current(), 0);
    state.combatants[0].end_state = EndState::Unconscious;
    hit(&mut state, two_types(3));
    assert_eq!(state.combatants[0].death_saves.failures, 1);
}

#[test]
fn an_on_damage_group_rolls_once() {
    let mut state = current();
    state.combatants[0].conditions = vec![ConditionInstance {
        duration: Duration::UntilSave { ability: Ability::Wis, dc: Some(40), concentration: false, on_damage: Some(crate::effect::OnDamage::Normal), turn_end: true },
        ..sourced(Condition::Charmed, Some("fighter"))
    }];
    let events = hit(&mut state, two_types(3));
    assert_eq!(of_kind(&events, "repeat_save").len(), 1, "{events:?}");
}

#[test]
fn an_entry_filtered_out_leaves_one_event_of_the_rest() {
    let mut gated = flat(9, "cold");
    gated["if_target"] = "prone".into();
    let events = hit(&mut current(), vec![flat(4, "fire"), gated, flat(2, "acid")]);
    assert_eq!(of_kind(&events, "damage"), ["saver takes 6 damage"]);
}

#[test]
fn a_total_of_zero_does_nothing() {
    let events = hit(&mut concentrating(current()), two_types(0));
    assert!(of_kind(&events, "damage").is_empty(), "{events:?}");
    assert!(of_kind(&events, "concentration_save").is_empty(), "{events:?}");
}

#[test]
fn an_area_save_is_one_event_per_target() {
    let mut state = current();
    let events = cast_effect(&mut state, "fighter", Effect::SavingThrow(blast(two_types(3))), &["saver", "fighter"]).unwrap();
    assert_eq!(of_kind(&events, "damage"), ["saver takes 6 damage", "fighter takes 6 damage"]);
}

#[test]
fn two_type_repeat_damage_is_one_event() {
    let mut save = blast(vec![]);
    save.on_failure = vec![fx(serde_json::json!({"condition": {"condition": "charmed", "source_ability": "rot", "duration": {"until_save": {"ability": "wis"}}}}))];
    save.repeat_damage = serde_json::from_value(serde_json::json!(two_types(3))).unwrap();
    let mut state = current();
    save_by(&mut state, save, 1);
    let events = repeat(&mut state);
    assert_eq!(of_kind(&events, "repeat_damage").len(), 1, "{events:?}");
    assert_eq!(of_kind(&events, "damage"), ["saver takes 6 damage"]);
}

#[test]
fn sibling_darts_stay_separate_events() {
    let mut state = concentrating(current());
    let darts = bound("magic-missile", None);
    assert_eq!(darts.len(), 3);
    let events: Vec<EngineEvent> = darts.into_iter().flat_map(|dart| cast_effect(&mut state, "fighter", dart, &["saver"]).unwrap()).collect();
    assert_eq!(of_kind(&events, "damage").len(), 3, "{events:?}");
}

#[test]
fn the_concentration_dc_stops_at_30() {
    let events = hit(&mut concentrating(current()), two_types(40));
    assert!(of_kind(&events, "concentration_save")[0].contains("DC 30"), "{events:?}");
    assert_eq!(concentration_dc(9), 10);
    assert_eq!(concentration_dc(61), 30);
}

#[test]
fn an_older_vintage_keeps_one_event_per_type_and_no_cap() {
    let events = hit(&mut concentrating(older()), two_types(14));
    assert_eq!(of_kind(&events, "damage"), ["saver takes 14 damage", "saver takes 14 damage"]);
    let uncapped = hit(&mut concentrating(older()), vec![flat(70, "fire")]);
    assert!(of_kind(&uncapped, "concentration_save")[0].contains("DC 35"), "{uncapped:?}");
}

fn with_plus() -> Effect {
    let mut fire = flat(14, "fire");
    fire["plus"] = serde_json::json!([flat(14, "cold")]);
    fx(serde_json::json!({ "damage": fire }))
}

#[test]
fn a_damage_effect_with_plus_is_one_event_per_target_with_each_type_adjusted_apart() {
    let mut state = concentrating(current());
    state.stat_blocks[0].stat_block.damage_resistances = vec![crate::stat_block::DamageType::Fire];
    let events = cast_effect(&mut state, "fighter", with_plus(), &["saver", "fighter"]).unwrap();
    assert_eq!(of_kind(&events, "damage"), ["saver takes 21 damage", "fighter takes 28 damage"]);
    assert_eq!(of_kind(&events, "concentration_save").len(), 1, "{events:?}");
}

#[test]
fn a_damage_effect_without_plus_serializes_unchanged() {
    let written = r#"{"damage":{"dice":"1d6","type":"fire","modifier":2,"magical":false}}"#;
    let effect: Effect = serde_json::from_str(written).unwrap();
    assert_eq!(serde_json::to_string(&effect).unwrap(), written);
}

#[test]
fn the_slaying_bow_is_one_concentration_save() {
    let bow = crate::testing::fixture("solar").actions.into_iter().find(|a| a.id == "slaying-bow").unwrap();
    let mut effect = bow.effects[0].clone();
    let Effect::SavingThrow(save) = &mut effect else { panic!("the Slaying Bow is a saving throw") };
    save.dc = 40;
    let mut state = concentrating(current());
    let events = cast_effect(&mut state, "fighter", effect, &["saver"]).unwrap();
    assert_eq!(of_kind(&events, "damage").len(), 1, "{events:?}");
    assert_eq!(of_kind(&events, "concentration_save").len(), 1, "{events:?}");
}
