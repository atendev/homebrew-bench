use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn the_horizon_names_every_duration_with_no_catch_all() {
    assert_eq!(horizon(&Duration::UntilEndOfSourceNextTurn), 1.min(BUFF_HORIZON));
    assert_eq!(horizon(&Duration::UntilEndOfSourceTurn), 0);
    assert_eq!(horizon(&Duration::UntilEndOfNextTurn), 1.min(BUFF_HORIZON));
    assert_eq!(horizon(&Duration::UntilEndOfTurn), 0);
    assert_eq!(horizon(&Duration::Concentration), BUFF_HORIZON);
    assert_eq!(horizon(&Duration::Rounds(9)), BUFF_HORIZON);
}

/// The ogre's only action is a bare shove; its plan's `control` is what the policy credits the shove.
fn shove_control(state: &EncounterState, feet: u32, direction: &str) -> f64 {
    let mut state = state.clone();
    let slam = entry(serde_json::json!({"id": "shove", "name": "shove", "kind": "modeled",
        "effects": [{"forced_move": {"feet": feet, "direction": direction}}]}));
    snapshot(&mut state, "ogre").actions = vec![slam];
    choose(&state, "ogre", Section::Action, &PolicyConstants::default()).map_or(0.0, |plan| plan.control)
}

#[test]
fn a_push_is_worth_more_to_a_melee_only_target_the_further_it_sends_it() {
    let state = claw_duel(["1d8", "1d8"], [20, 20]);
    let short = shove_control(&state, 10, "push");
    assert!(short > 0.0);
    assert_eq!(shove_control(&state, 0, "push"), 0.0);
    assert!(shove_control(&state, 35, "push") > short);
}

#[test]
fn a_push_out_of_a_slow_targets_reach_is_worth_more_than_one_it_can_close() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let far = shove_control(&state, 35, "push");
    snapshot(&mut state, "a").speeds.get_mut("walk").unwrap().feet = 35;
    assert!(shove_control(&state, 35, "push") < far);
}

#[test]
fn a_pull_or_a_target_with_a_ranged_attack_scores_no_forced_movement() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    assert_eq!(shove_control(&state, 40, "pull"), 0.0);
    snapshot(&mut state, "a").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
    snapshot(&mut state, "b").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
    assert_eq!(shove_control(&state, 10, "push"), 0.0);
    snapshot(&mut state, "a").actions = vec![ranged("bow", 5, "1d8")];
    snapshot(&mut state, "b").actions = vec![ranged("bow", 5, "1d8")];
    assert_eq!(shove_control(&state, 40, "push"), 0.0);
}

#[test]
fn a_shove_on_hit_scales_by_the_hit_chance() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let shoving = entry(serde_json::json!({"id": "slam", "name": "slam", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5,
        "target_count": 1, "damage": [], "on_hit": [{"forced_move": {"feet": 10, "direction": "push"}}]}}]}));
    snapshot(&mut state, "ogre").actions = vec![shoving];
    let plan = choose_action(&state, "ogre");
    assert_eq!(plan.action_id, "slam");
    assert!(plan.control > 0.0 && plan.reason.contains("control"), "{}", plan.reason);
}

#[test]
fn both_cast_valuations_count_delayed_effects_only_with_the_setting_on() {
    let mut state = caster_with(vec![]);
    let caster = state.combatants[1].id.clone();
    let arrow = entry(serde_json::json!({"id": "arrow", "name": "arrow", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "acid-arrow", "slot_level": 2, "upcast": false}}]}));
    snapshot(&mut state, &caster).actions = vec![arrow];
    let damage: Vec<f64> = [false, true]
        .into_iter()
        .map(|on| {
            state.settings.rules_vintage = RulesVintage::DelayedEffects.gate(on);
            let plan = choose_action(&state, &caster);
            assert_eq!(plan.action_id, "arrow");
            plan.expected_damage
        })
        .collect();
    assert!(damage[1] > damage[0], "{damage:?}");
}

#[test]
fn an_area_cast_plan_counts_delayed_damage_only_with_the_setting_on() {
    let caster = party_block("caster", 7);
    let mut state = encounter(
        vec![caster.clone(), block("ogre", 80, 12)],
        vec![fighter(&caster.id, "party", 40), fighter("ogre", "monsters", 80)],
    );
    let sphere = caster.actions.iter().find(|a| a.id == "vitriolic-sphere").unwrap().clone();
    snapshot(&mut state, &caster.id).actions = vec![sphere];
    let damage: Vec<f64> = [false, true]
        .into_iter()
        .map(|on| {
            state.settings.rules_vintage = RulesVintage::DelayedEffects.gate(on);
            let plan = choose_action(&state, &caster.id);
            assert_eq!(plan.action_id, "vitriolic-sphere");
            plan.expected_damage
        })
        .collect();
    assert!(damage[1] > damage[0], "{damage:?}");
}
