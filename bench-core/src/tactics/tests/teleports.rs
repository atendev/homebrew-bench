use super::*;

#[test]
fn a_teleport_scores_the_opportunity_attacks_it_avoids() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![misty_step()];
    let plan = choose_action(&state, "archer");
    assert!(plan.survival > 0.0, "{}", plan.reason);
    let (_, hit) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
    let avoided = hit.split("expected ").nth(1).and_then(|rest| rest.split(' ').next()).expect("an expected value");
    assert!(plan.reason.contains(&format!("teleports clear of {avoided} opportunity damage")), "{} vs {hit}", plan.reason);
    assert_eq!(teleport_value(&state), plan.survival);
    assert!(plan.reason.contains(&format!("teleports clear of {:.1} opportunity damage", plan.survival)), "{}", plan.reason);
}

#[test]
fn a_teleport_plan_targets_nobody_and_credits_exactly_what_the_engine_frees() {
    let mut state = blinker();
    let mut lone = skirmish();
    snapshot(&mut lone, "archer").actions = vec![misty_step()];
    let one = choose_action(&lone, "archer").survival;
    let plan = choose_action(&state, "archer");
    assert!(plan.targets.is_empty(), "{}", plan.reason);
    assert!(one > 0.0 && (plan.survival - 2.0 * one).abs() < 1e-9, "{} vs two reactors worth {one} each", plan.survival);
    assert!(plan.reason.contains(&format!("teleports clear of {:.1} opportunity damage", plan.survival)), "{}", plan.reason);
    engine::step_events(
        &mut state,
        crate::engine::StepRequest::Action { actor_id: plan.actor_id.clone(), action_id: plan.action_id.clone(), target_ids: plan.targets.clone(), slot_level: None, extra: false, choice: None },
    )
    .unwrap();
    for id in ["archer", "brute", "other"] {
        assert!(state.combatants.iter().find(|c| c.id == id).unwrap().engagement.is_empty(), "{id} still engaged");
    }
}

#[test]
fn a_cast_of_a_teleport_spell_targets_nobody() {
    let mut state = blinker();
    snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({"id": "step", "name": "Step", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "misty-step", "slot_level": 2, "upcast": false}}]}))];
    let plan = choose_action(&state, "archer");
    assert!(plan.targets.is_empty(), "{}", plan.reason);
    assert!(plan.reason.starts_with("teleports clear of "), "{}", plan.reason);
}

#[test]
fn a_teleport_of_an_engaged_melee_only_target_scores_control_the_same_at_any_range() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    let near = control_of(&state, send_away(0));
    assert!(near > 0.0);
    for range in [30, 120] {
        assert_eq!(control_of(&state, send_away(range)), near, "range {range}");
    }
    assert_eq!(lone_effect_plan(&state, send_away(30)).unwrap().survival, 0.0);
}

#[test]
fn a_teleport_of_a_target_engaged_on_either_list_alone_still_scores() {
    let mut both = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut both, "ogre", "a");
    let expected = control_of(&both, send_away(30));
    assert!(expected > 0.0);
    for holder in ["a", "ogre"] {
        let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
        let other = if holder == "a" { "ogre" } else { "a" };
        combatant(&mut state, holder).engagement.push(other.into());
        assert_eq!(control_of(&state, send_away(30)), expected, "listed by {holder}");
    }
}

#[test]
fn a_teleport_of_an_unengaged_or_ranged_target_scores_nothing() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    assert_eq!(control_of(&state, send_away(30)), 0.0);
    engage(&mut state, "ogre", "a");
    snapshot(&mut state, "a").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
    assert_eq!(control_of(&state, send_away(30)), 0.0);
}

#[test]
fn a_teleport_of_the_target_on_hit_scales_by_the_hit_chance() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    let direct = control_of(&state, send_away(30));
    let slam = serde_json::json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [],
        "on_hit": [{"teleport": {"range": 30, "destination": "away", "subject": "target"}}]}});
    let p_hit = (21.0 - (12.0 - 5.0)) / 20.0;
    let control = control_of(&state, slam);
    assert!(direct > 0.0 && (control - p_hit * direct).abs() < 1e-9, "{control} {direct}");
}

#[test]
fn a_self_teleport_scores_no_control() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![misty_step()];
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.control, 0.0);
    assert!(plan.survival > 0.0);
}

#[test]
fn a_shot_that_teleports_stays_put_rather_than_pay_the_attacks_its_teleport_avoids() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({"id": "blink-shot", "name": "Blink Shot", "kind": "modeled", "effects": [
        {"attack": {"modifier": 5, "range": [80, 320], "target_count": 1, "damage": [{"dice": "4d10", "type": "piercing"}]}},
        {"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]}))];
    let plan = choose_action(&state, "archer");
    assert!(plan.movement.is_empty(), "{}", plan.reason);
    assert!(plan.reason.contains("teleports clear of "), "{}", plan.reason);
    assert_eq!(plan.action_id, "blink-shot");
    assert!(plan.expected_damage > 0.0 && plan.survival > 0.0, "the shot's damage and the teleport's credit both count: {}", plan.reason);
}

#[test]
fn a_teleport_avoids_nothing_the_reactors_would_not_take() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![melee("knife", 5, "6d10")];
    snapshot(&mut state, "archer").bonus_actions = vec![misty_step()];
    let credit = |state: &EncounterState| choose(state, "archer", Section::Bonus, &PolicyConstants::default()).map_or(0.0, |plan| plan.survival);
    assert!(credit(&state) > 0.0, "with no Parry to hold for, the brute takes the attack");
    snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
    let (answer, _) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Pass, "the brute holds its reaction for Parry");
    assert_eq!(credit(&state), 0.0);
    let mut state = skirmish();
    state.combatants.iter_mut().for_each(|c| c.engagement.clear());
    assert_eq!(teleport_value(&state), 0.0, "nothing to avoid unengaged");
}

#[test]
fn a_teleporting_multiattack_against_a_parrying_reactor_does_not_overflow() {
    let blinker = |id: &str| {
        let mut b = block(id, 40, 14);
        b.actions = vec![
            melee("claw", 5, "2d6"),
            misty_step(),
            entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled", "effects": [{"multiattack": {"steps": [
                {"action": {"action_id": "claw", "count": 2}}, {"action": {"action_id": "misty-step", "count": 1}}]}}]})),
        ];
        b.reactions.push(ac_reaction("parry", 2, "melee"));
        b
    };
    let mut state = encounter(vec![blinker("x"), blinker("y")], vec![fighter("x", "party", 40), fighter("y", "monsters", 40)]);
    engage(&mut state, "x", "y");
    for id in ["x", "y"] {
        assert!(choose(&state, id, Section::Action, &PolicyConstants::default()).is_some(), "{id} found no plan");
    }
    let (answer, _) = decide_reaction(&state, &opportunity_window("y", "x", &["claw"]), &PolicyConstants::default());
    assert!(matches!(answer, ReactionAnswer::Take(_) | ReactionAnswer::Pass));
}
