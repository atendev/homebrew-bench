use super::*;

#[test]
fn a_limited_counter_denies_a_buff() {
    let state = countering();
    let (answer, reason) = decide_reaction(&state, &counter_window("haste", 3, "archer"), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
}

#[test]
fn a_counter_values_a_buff_as_the_casters_plan_scores_it() {
    let state = haste_party();
    let plan = choose_action(&state, "standard-caster-05");
    assert_eq!(plan.targets, ["squire"]);
    let value = denied(&state, "haste", 3, &["squire"]);
    assert!(value > 0.0 && (value - plan.score).abs() < 1e-9, "{value} {}", plan.score);
}

#[test]
fn a_buff_already_on_its_target_is_nothing_to_deny() {
    let mut state = haste_party();
    state.active_modifiers = hasted_by("someone", "squire");
    assert_eq!(denied(&state, "haste", 3, &["squire"]), 0.0);
}

#[test]
fn a_buff_on_several_targets_is_worth_each_of_them_once() {
    let mut state = haste_party();
    homebrew(&mut state, "group-ward", serde_json::json!([ac_bonus("target", "group-ward")]));
    let (caster, squire) = (denied(&state, "group-ward", 2, &["standard-caster-05"]), denied(&state, "group-ward", 2, &["squire"]));
    let both = denied(&state, "group-ward", 2, &["standard-caster-05", "squire", "squire"]);
    assert!(caster + squire > 0.0 && (both - caster - squire).abs() < 1e-9, "{both} {caster} {squire}");
}

#[test]
fn a_self_buff_counts_once_whether_or_not_the_cast_names_a_target() {
    let mut state = haste_party();
    homebrew(&mut state, "iron-skin", serde_json::json!([ac_bonus("self", "iron-skin")]));
    let bare = denied(&state, "iron-skin", 2, &[]);
    assert!(bare > 0.0);
    assert_eq!(denied(&state, "iron-skin", 2, &["standard-caster-05"]), bare);
}

#[test]
fn a_cast_that_also_attacks_counts_only_the_casters_own_modifiers() {
    let mut state = haste_party();
    let bolt = serde_json::json!({"attack": {"attack_type": "ranged", "modifier": 5, "range": [60, 60], "target_count": 1,
        "damage": [{"dice": "2d6", "modifier": 0, "type": "fire"}], "on_hit": []}});
    homebrew(&mut state, "bolt", serde_json::json!([bolt]));
    homebrew(&mut state, "warded-bolt", serde_json::json!([bolt, ac_bonus("self", "warded-bolt")]));
    homebrew(&mut state, "marking-bolt", serde_json::json!([bolt, ac_bonus("target", "marking-bolt")]));
    homebrew(&mut state, "ward", serde_json::json!([ac_bonus("self", "ward")]));
    let damage = denied(&state, "bolt", 2, &["ogre"]);
    let own = denied(&state, "ward", 2, &[]);
    assert!((denied(&state, "warded-bolt", 2, &["ogre"]) - damage - own).abs() < 1e-9);
    assert_eq!(denied(&state, "marking-bolt", 2, &["ogre"]), damage);
}

#[test]
fn a_heal_counts_what_it_restores_and_a_revival_counts_the_ally_it_returns() {
    let mut state = countering();
    combatant(&mut state, "archer").hp = 18;
    let reason = decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &PolicyConstants::default()).1;
    assert_eq!(reason, "brute: Counter on archer's cure-wounds (expected 2.0 = 2.0 × 1.00 + effects 0.0 > reserve 0.0 + use 0.0 + cost 0.0)");
    combatant(&mut state, "archer").hp = 20;
    assert_eq!(decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &PolicyConstants::default()).0, ReactionAnswer::Pass);
    let archer = combatant(&mut state, "archer");
    archer.hp = 0;
    archer.end_state = EndState::Unconscious;
    let constants = PolicyConstants::default();
    let expected = {
        let ctx = ctx(&state, &constants);
        2.0 * ctx.revived_threat(ctx.combatant("archer").unwrap())
    };
    assert!(expected > 0.0);
    let reason = decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &constants).1;
    assert!(reason.contains(&format!("expected {expected:.1} = {expected:.1} × 1.00 + effects 0.0 >")), "{reason}");
}

#[test]
fn a_revive_the_caster_can_redo_is_worth_one_round_of_the_revived_ally() {
    let state = reviver(None);
    let (one_round, reason) = revive_reason(&state, Some("mend"));
    assert!(reason.contains("on archer's cure-wounds revive 1 round (expected"), "{reason}");
    assert!(reason.contains(&format!("expected {one_round:.1} = {one_round:.1} × 1.00")), "{reason}");
    let (_, reason) = revive_reason(&reviver(Some(serde_json::json!({"per_day": {"uses": 3}}))), Some("mend"));
    assert!(reason.contains("revive 1 round"), "a limited heal with a use left after this one: {reason}");
}

#[test]
fn a_revive_the_caster_cannot_redo_keeps_the_planners_two_rounds() {
    let (one_round, reason) = revive_reason(&reviver(None), None);
    assert!(!reason.contains("revive 1 round"), "{reason}");
    assert!(reason.contains(&format!("expected {:.1} = {:.1} ×", 2.0 * one_round, 2.0 * one_round)), "{reason}");
    let mut state = reviver(Some(serde_json::json!({"per_day": {"uses": 2}})));
    combatant(&mut state, "archer").resources.insert("archer:mend".into(), 2);
    let (one_round, reason) = revive_reason(&state, Some("mend"));
    assert!(!reason.contains("revive 1 round"), "the second cast of a 2/day heal is the last: {reason}");
    assert!(reason.contains(&format!("expected {:.1} = {:.1} ×", 2.0 * one_round, 2.0 * one_round)), "{reason}");
    let mut state = reviver(None);
    combatant(&mut state, "archer").resources.insert("archer:slot:1".into(), 2);
    let (_, reason) = revive_reason(&state, Some("mend"));
    assert!(!reason.contains("revive 1 round"), "a cast with no slot left to redo it: {reason}");
}

#[test]
fn a_heal_on_a_standing_ally_is_unchanged_and_carries_no_revive_tag() {
    let mut state = reviver(None);
    let archer = combatant(&mut state, "archer");
    archer.hp = 18;
    archer.end_state = EndState::Active;
    let reason = decide_reaction(&state, &counter_window_from("cure-wounds", 1, "archer", Some("mend")), &PolicyConstants::default()).1;
    assert_eq!(reason, "brute: Counter on archer's cure-wounds (expected 2.0 = 2.0 × 1.00 + effects 0.0 > reserve 0.0 + use 0.0 + cost 0.0)");
}
