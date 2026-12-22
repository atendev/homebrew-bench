use super::*;

#[test]
fn a_teleport_scores_the_opportunity_attacks_it_avoids() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![misty_step()];
    let avoided = pick(&state, "brute", "archer").value;
    assert!(avoided > 0.0);
    assert_eq!(teleport_value(&state), avoided);
    let plan = choose_action(&state, "archer");
    assert!((plan.survival - avoided).abs() < 1e-9, "{}", plan.reason);
    assert!(plan.reason.contains(&format!("teleports clear of {avoided:.1} opportunity damage")), "{}", plan.reason);
}

#[test]
fn a_teleport_plan_targets_nobody_and_credits_exactly_what_the_engine_frees() {
    let mut state = blinker();
    let both = pick(&state, "brute", "archer").value + pick(&state, "other", "archer").value;
    let plan = choose_action(&state, "archer");
    assert!(plan.targets.is_empty(), "{}", plan.reason);
    assert!(plan.reason.contains(&format!("teleports clear of {both:.1} opportunity damage")), "{}", plan.reason);
    assert!((plan.survival - both).abs() < 1e-9, "{} vs {both}", plan.survival);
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
fn a_teleport_of_an_engaged_melee_only_target_scores_a_quarter_of_its_threat_at_any_range() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    for range in [0, 30, 120] {
        let (control, threat) = forced_move_control(&state, &send_away(range));
        assert!(threat > 0.0);
        assert_eq!(control, SHORT_DISPLACEMENT_SHARE * threat, "range {range}");
    }
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (ogre, a) = (ctx.combatant("ogre").unwrap(), ctx.combatant("a").unwrap());
    assert_eq!(ctx.effect_value(ogre, ctx.block(ogre).unwrap(), &send_away(30), a, 0, Footing::default()).0.survival, 0.0);
}

#[test]
fn a_teleport_of_a_target_engaged_on_either_list_alone_still_scores() {
    for holder in ["a", "ogre"] {
        let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
        let other = if holder == "a" { "ogre" } else { "a" };
        combatant(&mut state, holder).engagement.push(other.into());
        let (control, threat) = forced_move_control(&state, &send_away(30));
        assert_eq!(control, SHORT_DISPLACEMENT_SHARE * threat, "listed by {holder}");
    }
}

#[test]
fn a_teleport_of_an_unengaged_or_ranged_target_scores_nothing() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let (control, threat) = forced_move_control(&state, &send_away(30));
    assert!(threat > 0.0 && control == 0.0, "{control} {threat}");
    engage(&mut state, "ogre", "a");
    snapshot(&mut state, "a").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
    let (control, threat) = forced_move_control(&state, &send_away(30));
    assert!(threat > 0.0 && control == 0.0, "{control} {threat}");
}

#[test]
fn a_teleport_of_the_target_on_hit_scales_by_the_hit_chance() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    let slam: Effect = serde_json::from_value(serde_json::json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [],
        "on_hit": [{"teleport": {"range": 30, "destination": "away", "subject": "target"}}]}}))
    .unwrap();
    let (control, threat) = forced_move_control(&state, &slam);
    let p_hit = (21.0 - (12.0 - 5.0)) / 20.0;
    assert!(threat > 0.0 && (control - p_hit * SHORT_DISPLACEMENT_SHARE * threat).abs() < 1e-9, "{control} {threat}");
}

#[test]
fn a_self_teleport_scores_no_control() {
    let state = skirmish();
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let archer = ctx.combatant("archer").unwrap();
    let value = ctx.effect_value(archer, ctx.block(archer).unwrap(), &misty_step().effects.remove(0), ctx.combatant("brute").unwrap(), 0, Footing::default()).0;
    assert_eq!(value.control, 0.0);
    assert!(value.survival > 0.0);
}

#[test]
fn a_shot_that_teleports_stays_put_rather_than_pay_the_attacks_its_teleport_avoids() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({"id": "blink-shot", "name": "Blink Shot", "kind": "modeled", "effects": [
        {"attack": {"modifier": 5, "range": [80, 320], "target_count": 1, "damage": [{"dice": "4d10", "type": "piercing"}]}},
        {"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]}))];
    let avoided = pick(&state, "brute", "archer").value;
    // Stepping out gains 16.5 - 10.835 = 5.665 of bow damage, more than one Opportunity Attack
    // (3.375) but less than paying it and losing the teleport's credit for avoiding it.
    assert!(5.665 > avoided && 5.665 < 2.0 * avoided, "{avoided}");
    let plan = choose_action(&state, "archer");
    assert!(plan.movement.is_empty(), "{}", plan.reason);
    assert!(plan.reason.contains(&format!("teleports clear of {avoided:.1} opportunity damage")), "{}", plan.reason);
}

#[test]
fn a_teleport_avoids_nothing_the_reactors_would_not_take() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![misty_step(), melee("knife", 5, "6d10")];
    snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
    assert!(reserve(&state, "brute") > pick(&state, "brute", "archer").value, "the brute holds its reaction for Parry");
    assert_eq!(teleport_value(&state), 0.0);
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
