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
    let mark = GrappleMark { source: "a".into(), ability: "pincer".into(), hold: RangeBand::Engaged, carries: false, each_turn: None };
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

#[test]
fn a_grapples_damage_each_turn_counts_while_the_target_has_not_escaped() {
    let mut state = claw_duel(["1d8", "1d8"], [200, 200]);
    engage(&mut state, "ogre", "a");
    let plain = pincer_plan(&state, json!({"escape_dc": 14}), 1).score;
    let ticking = |at: &str, escape_dc: i32| {
        let grapple = json!({"escape_dc": escape_dc, "each_turn": {"at": at, "damage": [{"dice": "2d6", "type": "acid"}]}});
        pincer_plan(&state, grapple, 1).score
    };
    assert!(ticking("source_turn_end", 14) > ticking("source_turn_start", 14));
    assert!(ticking("source_turn_start", 14) > plain);
    assert!((ticking("source_turn_end", 14) - ticking("own_turn_start", 14)).abs() < 1e-9);
    assert!(ticking("source_turn_end", 30) > ticking("source_turn_end", 5));
}

#[test]
fn an_escape_counts_the_damage_it_stops() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let damage = serde_json::from_value(json!({"at": "source_turn_end", "damage": [{"dice": "2d6", "type": "acid"}]})).unwrap();
    let mut mark = GrappleMark { source: "a".into(), ability: "pincer".into(), hold: RangeBand::Engaged, carries: false, each_turn: None };
    afflict(&mut state, "ogre", Condition::Grappled);
    state.combatants[0].conditions[0].grapple = Some(mark.clone());
    bind(&mut state, "ogre", 11);
    let constants = PolicyConstants::default();
    let value = |state: &EncounterState| choose_escape(state, "ogre", None, &constants).map_or(0.0, |plan| plan.value);
    let plain = value(&state);
    mark.each_turn = Some(damage);
    state.combatants[0].conditions[0].grapple = Some(mark);
    assert!(value(&state) > plain, "{} against {plain}", value(&state));
}
