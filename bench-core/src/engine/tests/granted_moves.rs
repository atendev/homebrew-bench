//! Granted zone moves (ADR 0025): the action or Bonus Action that moves a placed zone, and `moved_into`.
use super::*;

const FAIL: i32 = 30;

fn sphere(cost: &str, on: &[&str]) -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "orb", "name": "Orb", "source": "homebrew", "pasted_source": "Orb.",
        "level": 2, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"sphere": {"radius": 5}}, "origin": "target_point", "on": on, "move": cost,
            "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": true, "no_damage_on_success": false,
                "damage": [{"dice": "2d6", "type": "fire"}]}},
        }}],
    }))
    .unwrap()
}

/// Mage and an ally pc against two ogres, in that initiative order, the orb cast on `targets`.
fn cast_orb(cost: &str, on: &[&str], targets: &[&str]) -> EncounterState {
    let mut state = crate::testing::arena(slotted_caster("orb", Some(2)), 30, &[("ogre1", "Ogre"), ("ogre2", "Ogre")], vec![pc_block("pc", 500)]);
    state.homebrew_spells = vec![sphere(cost, on)];
    act(&mut state, "mage", "orb", targets).unwrap();
    state
}

fn end_turn(state: &mut EncounterState) {
    step_events(state, StepRequest::end_turn()).unwrap();
}

/// To the mage's next turn: four combatants.
fn next_round(state: &mut EncounterState) {
    (0..4).for_each(|_| end_turn(state));
}

fn zone_move(state: &mut EncounterState, creatures: &[&str]) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(state, StepRequest::ZoneMove { zone: "orb".into(), creature_ids: creatures.iter().map(|c| c.to_string()).collect() })
}

fn members(state: &EncounterState) -> Vec<&str> {
    state.zones[0].members.iter().map(String::as_str).collect()
}

fn fired<'a>(events: &'a [EngineEvent], moment: &str) -> Vec<&'a str> {
    events.iter().filter(|e| e.kind == "zone" && e.message.contains(&format!(": {moment} for"))).filter_map(|e| e.target_id.as_deref()).collect()
}

fn economy<'a>(state: &'a EncounterState, id: &str) -> &'a crate::encounter::ActionEconomy {
    &state.combatants[combatant_index(state, id)].action_economy
}

#[test]
fn a_granted_move_starts_on_a_later_turn_and_spends_its_action() {
    let mut state = cast_orb("action", &["enter", "end_turn"], &["ogre1"]);
    let err = zone_move(&mut state, &["ogre2"]).unwrap_err();
    assert!(err.to_string().contains("mage's repeat starts on a later turn"), "{err}");
    next_round(&mut state);
    let events = zone_move(&mut state, &["ogre2"]).unwrap();
    assert_eq!(members(&state), ["ogre2"]);
    assert_eq!(fired(&events, "enter"), ["ogre2"]);
    assert!(events.iter().any(|e| e.kind == "zone_leave" && e.target_id.as_deref() == Some("ogre1")));
    assert!(events.iter().any(|e| e.kind == "zone_move"));
    assert!(economy(&state, "mage").action_used && !economy(&state, "mage").bonus_action_used);
    let err = zone_move(&mut state, &["ogre1"]).unwrap_err();
    assert!(err.to_string().contains("action already used"), "{err}");
}

#[test]
fn a_bonus_action_move_leaves_the_action() {
    let mut state = cast_orb("bonus_action", &["moved_into", "end_turn"], &["ogre1"]);
    next_round(&mut state);
    zone_move(&mut state, &["ogre2"]).unwrap();
    assert!(economy(&state, "mage").bonus_action_used && !economy(&state, "mage").action_used);
    let err = zone_move(&mut state, &["ogre1"]).unwrap_err();
    assert!(err.to_string().contains("bonus action already used"), "{err}");
}

#[test]
fn the_first_named_creature_takes_moved_into_whether_added_or_kept() {
    let mut state = cast_orb("bonus_action", &["moved_into", "end_turn"], &["ogre1"]);
    next_round(&mut state);
    let events = zone_move(&mut state, &["ogre2", "ogre1"]).unwrap();
    assert_eq!(fired(&events, "moved_into"), ["ogre2"]);
    next_round(&mut state);
    let events = zone_move(&mut state, &["ogre1", "ogre2"]).unwrap();
    assert_eq!(fired(&events, "moved_into"), ["ogre1"], "an unchanged roster still rams");
}

#[test]
fn walking_in_and_the_zone_command_never_fire_moved_into() {
    let mut state = cast_orb("bonus_action", &["moved_into", "end_turn"], &["ogre1"]);
    next_round(&mut state);
    let events = step_events(&mut state, StepRequest::Zone { zone: "orb".into(), creature_id: "ogre2".into(), enter: true }).unwrap();
    assert!(fired(&events, "moved_into").is_empty());
}

#[test]
fn the_batch_move_rams_the_first_added_opponent_else_the_first_kept_one_never_an_ally() {
    let mut state = cast_orb("bonus_action", &["moved_into", "end_turn"], &["ogre1"]);
    next_round(&mut state);
    let id = state.zones[0].id.clone();
    let picked = |state: &mut EncounterState, picked: &[&str]| {
        let picked: Vec<String> = picked.iter().map(|c| c.to_string()).collect();
        crate::engine::repick_zone(state, &id, &picked, None).unwrap()
    };
    assert_eq!(fired(&picked(&mut state, &["ogre1", "pc", "ogre2"]), "moved_into"), ["ogre2"]);
    end_turn(&mut state);
    assert_eq!(fired(&picked(&mut state, &["pc", "ogre2"]), "moved_into"), ["ogre2"]);
    end_turn(&mut state);
    assert!(fired(&picked(&mut state, &["pc"]), "moved_into").is_empty());
}

#[test]
fn a_move_is_refused_with_no_grant_and_the_grant_ends_with_concentration() {
    let mut state = cast_orb("action", &["enter", "end_turn"], &["ogre1"]);
    next_round(&mut state);
    crate::engine::end_concentration(&mut state, &["mage".to_string()]).unwrap();
    let err = zone_move(&mut state, &["ogre2"]).unwrap_err();
    assert!(err.to_string().contains("no zone orb"), "{err}");
    assert!(!economy(&state, "mage").action_used);
}

#[test]
fn one_spent_action_moves_every_zone_of_the_cast() {
    let mut state = crate::testing::arena(slotted_caster("orb", Some(2)), 30, &[("ogre1", "Ogre"), ("ogre2", "Ogre")], vec![pc_block("pc", 500)]);
    let mut spell = sphere("bonus_action", &["moved_into", "end_turn"]);
    spell.effects.push(spell.effects[0].clone());
    state.homebrew_spells = vec![spell];
    act(&mut state, "mage", "orb", &["ogre1"]).unwrap();
    next_round(&mut state);
    zone_move(&mut state, &["ogre2"]).unwrap();
    assert_eq!(state.zones.iter().map(|z| z.members.clone()).collect::<Vec<_>>(), [["ogre2"], ["ogre2"]]);
}

#[test]
fn a_zone_that_moves_with_its_caster_rams_too() {
    let mut state = cast_orb("with_caster", &["moved_into", "end_turn"], &["ogre1"]);
    next_round(&mut state);
    let id = state.zones[0].id.clone();
    let events = crate::engine::repick_zone(&mut state, &id, &["ogre2".to_string()], None).unwrap();
    assert_eq!(fired(&events, "moved_into"), ["ogre2"]);
}
