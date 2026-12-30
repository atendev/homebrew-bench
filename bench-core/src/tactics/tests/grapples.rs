use super::*;
use crate::encounter::GrappleMark;
use serde_json::json;

fn pincer_plan(state: &EncounterState, grapple: serde_json::Value, uses: u32) -> Plan {
    let mut state = state.clone();
    snapshot(&mut state, "ogre").actions = vec![
        entry(json!({"id": "pincer", "name": "pincer", "kind": "modeled", "effects": [{"attack": {"modifier": 6, "reach": 5, "target_count": 1,
            "damage": [{"dice": "1d8", "type": "piercing"}], "on_hit": [{"grapple": grapple}]}}]})),
        entry(json!({"id": "multi", "name": "multi", "kind": "modeled", "effects": [{"multiattack": {"steps": [{"action": {"action_id": "pincer", "count": uses}}]}}]})),
    ];
    if uses == 1 {
        snapshot(&mut state, "ogre").actions.pop();
    }
    choose(&state, "ogre", Section::Action, &PolicyConstants::default()).expect("the pincer is worth something")
}

#[test]
fn a_grapple_adds_control_only_where_it_would_land() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    let held = pincer_plan(&state, json!({"escape_dc": 14}), 1).control;
    assert!(held > 0.0);
    assert!(pincer_plan(&state, json!({"escape_dc": 14, "also": ["restrained"]}), 1).control > held);
    assert_eq!(pincer_plan(&state, json!({"escape_dc": 14, "max_size": "small"}), 1).control, 0.0);
}

#[test]
fn a_multiattack_counts_a_grapple_once_against_one_target() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    let one = pincer_plan(&state, json!({"escape_dc": 14}), 1).control;
    let two = pincer_plan(&state, json!({"escape_dc": 14}), 2).control;
    assert!((one - two).abs() < 1e-9, "{one} against {two}");
}

#[test]
fn an_escape_weighs_the_whole_grapple_and_its_disadvantage() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let mark = GrappleMark { source: "a".into(), ability: "pincer".into(), hold: RangeBand::Engaged };
    for condition in [Condition::Grappled, Condition::Restrained] {
        afflict(&mut state, "ogre", condition);
        state.combatants[0].conditions.last_mut().unwrap().grapple = Some(mark.clone());
    }
    bind(&mut state, "ogre", 11);
    // `bind` gives every condition the check; only the Grappled one of a grapple has it.
    state.combatants[0].conditions[1].escape = None;
    let constants = PolicyConstants::default();
    let free = {
        let mut free = state.clone();
        free.combatants[0].conditions.clear();
        choose(&free, "ogre", Section::Action, &constants).expect("free, it claws").score
    };
    let whole = condition_factor(Condition::Restrained) * free;
    let plain = choose_escape(&state, "ogre", None, &constants).expect("it escapes");
    assert_eq!(plain.target, EscapeTarget::Condition(Condition::Grappled));
    assert!((plain.value - whole * 0.5).abs() < 1e-9, "{} against {whole}", plain.value);
    state.combatants[0].conditions[0].escape.as_mut().unwrap().disadvantage = true;
    let hampered = choose_escape(&state, "ogre", None, &constants).expect("it still tries");
    assert!((hampered.value - whole * 0.25).abs() < 1e-9, "{} against {whole}", hampered.value);
}
