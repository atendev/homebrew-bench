//! A save's `advantage: "fighting"` (ticket 260).
use super::*;

const NOTE: &str = "(Advantage: fighting)";

fn beguile(on_failure: serde_json::Value) -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "beguile", "name": "Beguile", "source": "homebrew", "pasted_source": "Beguile",
        "level": 1, "casting_time": "action", "concentration": false,
        "effects": [{"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true,
            "advantage": "fighting", "damage": [], "on_failure": on_failure}}],
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn facing(on_failure: serde_json::Value) -> EncounterState {
    let spell = beguile(on_failure);
    let mut state = crate::testing::arena(slotted_caster(&spell.id, Some(spell.level)), 30, &[("ogre", "Ogre")], vec![]);
    state.homebrew_spells = vec![spell];
    state
}

fn cast_save(state: &mut EncounterState) -> String {
    let events = act(state, "mage", "beguile", &["ogre"]).unwrap();
    events.into_iter().find(|e| e.kind == "save").unwrap().message
}

#[test]
fn a_creature_on_another_side_saves_with_advantage() {
    let mut state = facing(serde_json::json!([]));
    assert_eq!(cast_save(&mut state), format!("ogre fails the save {NOTE}"));
}

#[test]
fn a_creature_on_the_casters_side_saves_without_it() {
    let mut state = facing(serde_json::json!([]));
    state.combatants[1].side_id = state.combatants[0].side_id.clone();
    assert_eq!(cast_save(&mut state), "ogre fails the save");
}

#[test]
fn a_disadvantage_cancels_it() {
    let mut state = facing(serde_json::json!([]));
    state.combatants[1].conditions.push(condition_from(Condition::Restrained, "mage"));
    assert_eq!(cast_save(&mut state), "ogre fails the save");
}

#[test]
fn the_repeat_save_gets_no_advantage() {
    let held = serde_json::json!([{"condition": {"condition": "charmed", "duration": {"until_save": {"ability": "wis"}}}}]);
    let mut state = facing(held);
    cast_save(&mut state);
    let turn = step_events(&mut state, StepRequest::end_turn()).unwrap();
    let repeat = turn.iter().find(|e| e.kind == "repeat_save").unwrap();
    assert!(!repeat.message.contains("Advantage"), "{repeat:?}");
}

#[test]
fn a_zone_whose_caster_left_the_fight_still_rolls_its_save() {
    let mut state = facing(serde_json::json!([]));
    let slick = crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "beguile", "name": "Slick", "source": "homebrew", "pasted_source": "Slick",
        "level": 1, "casting_time": "action", "concentration": false,
        "effects": [{"zone": {"area": {"cube": {"size": 10}}, "duration": {"minutes": 1}, "origin": "target_point", "on": ["end_turn"],
            "effect": {"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true, "damage": []}}}}],
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    state.homebrew_spells = vec![slick];
    act(&mut state, "mage", "beguile", &["ogre"]).unwrap();
    state.combatants.retain(|c| c.id != "mage");
    state.initiative_order.retain(|id| id != "mage");
    state.active_turn = Some("ogre".into());
    let turn = step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(turn.iter().any(|e| e.kind == "save"), "{turn:?}");
}
