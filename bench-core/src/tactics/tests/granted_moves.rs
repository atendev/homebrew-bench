//! The batch plan of a granted zone move (ADR 0025).
use super::*;
use crate::engine::{step_events, StepRequest};

fn orb(cost: &str, on: &[&str]) -> EncounterState {
    let spell = crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "orb", "name": "Orb", "source": "homebrew", "pasted_source": "Orb.",
        "level": 2, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"sphere": {"radius": 5}}, "origin": "target_point", "on": on, "move": cost,
            "effect": {"saving_throw": {"ability": "dex", "dc": 25, "half_on_success": true, "no_damage_on_success": false,
                "damage": [{"dice": "2d6", "type": "fire"}]}},
        }}],
    }))
    .unwrap();
    let mut state = filler("orb", Some(2), &[], 3);
    state.homebrew_spells = vec![spell];
    state
}

/// Cast the orb on `targets` and pass turns until the cleric is up again.
fn cast_and_wait(state: &mut EncounterState, targets: &[&str]) {
    let cast = StepRequest::Action { actor_id: "cleric".into(), action_id: "cast".into(), target_ids: targets.iter().map(|t| t.to_string()).collect(), slot_level: None, extra: false, choice: None };
    step_events(state, cast).unwrap();
    loop {
        step_events(state, StepRequest::end_turn()).unwrap();
        if state.active_turn.as_deref() == Some("cleric") {
            return;
        }
    }
}

fn move_plan(state: &EncounterState, section: Section) -> Option<Plan> {
    choose(state, "cleric", section, &PolicyConstants::default()).filter(|p| p.kind == PlanKind::ZoneMove)
}

#[test]
fn a_move_that_changes_no_roster_is_taken_only_for_its_ram() {
    let mut state = orb("bonus_action", &["end_turn"]);
    cast_and_wait(&mut state, &["ogre-0", "ogre-1"]);
    assert!(move_plan(&state, Section::Bonus).is_none());

    let mut state = orb("bonus_action", &["moved_into", "end_turn"]);
    cast_and_wait(&mut state, &["ogre-0", "ogre-1"]);
    let plan = move_plan(&state, Section::Bonus).expect("the ram is worth taking");
    assert!(plan.expected_damage > 0.0);
    assert!(move_plan(&state, Section::Action).is_none(), "a Bonus Action move is no action plan");
}

#[test]
fn a_move_that_refills_the_roster_is_an_action_plan() {
    let mut state = orb("action", &["enter", "end_turn"]);
    assert!(move_plan(&state, Section::Action).is_none(), "nothing is held before the cast");
    cast_and_wait(&mut state, &["ogre-0"]);
    let plan = move_plan(&state, Section::Action).expect("adding a second ogre beats doing nothing");
    assert_eq!(plan.zone_moves[0].1.len(), 2);
}
