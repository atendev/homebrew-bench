use super::*;

fn step_out(state: &EncounterState) -> Plan {
    let mut state = state.clone();
    snapshot(&mut state, "archer").bonus_actions.clear();
    choose_action(&state, "archer")
}

fn step_out_cost(state: &EncounterState) -> f64 {
    let plan = step_out(state);
    assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
    -plan.survival
}

fn opportunity(state: &EncounterState, mover: &str) -> (ReactionAnswer, f64, f64, String) {
    let (answer, reason) = decide_reaction(state, &opportunity_window("brute", mover, &["claw", "bite", "rake"]), &PolicyConstants::default());
    let number = |label: &str| {
        let at = reason.find(label).unwrap_or_else(|| panic!("{reason}")) + label.len();
        reason[at..].split(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap().parse::<f64>().unwrap()
    };
    (answer, number("expected "), number("reserve "), reason.clone())
}

fn held_reserve(state: &EncounterState) -> f64 {
    opportunity(state, "archer").2
}

#[test]
fn the_step_out_penalty_is_the_value_of_the_attacks_the_decider_takes() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
    let value = step_out_cost(&state);
    assert!(value > 0.0);
    let (answer, reason) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("claw".into()));
    assert!(reason.starts_with("brute: Opportunity Attack on archer (claw") && reason.contains(&format!("expected {value:.1}")), "{reason}");
    let plan = choose_action(&state, "archer");
    assert!(plan.reason.contains(&format!("despite {value:.1} opportunity damage")), "{}", plan.reason);
}

#[test]
fn step_outs_that_draw_no_attack_price_zero() {
    let setups: [fn(&mut EncounterState); 5] = [
        |s| s.combatants[0].action_economy.disengaged = true,
        |s| snapshot(s, "archer").traits.push(AbilityEntry { effects: vec![Effect::NoProvoke], ..melee("flyby", 0, "1d1") }),
        |s| s.combatants[1].conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition: Condition::Blinded, duration: crate::effect::Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None }),
        |s| snapshot(s, "brute").actions = vec![ranged("sling", 5, "1d4")],
        |s| {
            snapshot(s, "brute").actions = vec![melee("claw", 5, "1d4")];
            snapshot(s, "brute").reactions.push(ac_reaction("parry", 5, "any"));
            snapshot(s, "archer").actions = vec![ranged("bow", 8, "4d10")];
        },
    ];
    for (i, setup) in setups.into_iter().enumerate() {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
        setup(&mut state);
        let plan = step_out(&state);
        assert_eq!(plan.survival, 0.0, "setup {i}: {}", plan.reason);
        assert!(!plan.reason.contains("opportunity damage"), "setup {i}: {}", plan.reason);
    }
}

#[test]
fn a_free_bonus_disengage_steps_out_without_the_penalty() {
    let state = escaping_archer();
    let avoided = step_out_cost(&state);
    assert!(avoided > 0.0);
    assert!(choose(&state, "archer", Section::Bonus, &PolicyConstants::default()).is_none(), "never a standalone Disengage");
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.disengage, Some(DisengageBy::Bonus("nimble-escape".into())));
    assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
    assert!(plan.reason.contains(&format!("steps out of melee, nimble-escape avoids {avoided:.1} opportunity damage")), "{}", plan.reason);
    assert!(!plan.reason.contains("despite"), "{}", plan.reason);
    assert!(plan.survival.abs() < 1e-9, "{}", plan.survival);
}

#[test]
fn a_disengage_that_gives_up_a_better_bonus_plan_is_not_taken() {
    let mut state = escaping_archer();
    snapshot(&mut state, "archer").bonus_actions.push(melee("hidden-blade", 9, "8d6"));
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.disengage, None);
    assert!(plan.reason.contains("despite"), "{}", plan.reason);
}

#[test]
fn an_extra_action_disengage_goes_first_at_equal_cost() {
    let mut state = escaping_archer();
    extra_action_only(&mut state, vec![ExtraActionUse::Disengage]);
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.disengage, Some(DisengageBy::Extra));
    assert!(plan.reason.contains("steps out of melee, haste's extra action avoids"), "{}", plan.reason);
    extra_action_only(&mut state, vec![ExtraActionUse::OneAttack, ExtraActionUse::Disengage]);
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.disengage, Some(DisengageBy::Bonus("nimble-escape".into())), "the extra action would shoot");
    snapshot(&mut state, "archer").bonus_actions.clear();
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.disengage, None, "the extra shot is worth more than the attacks it avoids: {}", plan.reason);
}

#[test]
fn a_recharge_disengage_counts_its_resource_cost() {
    let mut state = escaping_archer();
    let hasten = &mut snapshot(&mut state, "archer").bonus_actions[0];
    hasten.id = "hasten".into();
    hasten.usage = Some(Usage::Recharge { dice: "5-6".into(), group: None });
    let avoided = step_out_cost(&state);
    let mut constants = PolicyConstants::default();
    constants.weights.resource_cost = avoided + 1.0;
    let plan = choose(&state, "archer", Section::Action, &constants).unwrap();
    assert_eq!(plan.disengage, None, "{}", plan.reason);
    constants.weights.resource_cost = avoided / 2.0;
    let plan = choose(&state, "archer", Section::Action, &constants).unwrap();
    assert_eq!(plan.disengage, Some(DisengageBy::Bonus("hasten".into())), "{}", plan.reason);
    let plain = {
        let mut s = state.clone();
        snapshot(&mut s, "archer").bonus_actions.clear();
        choose(&s, "archer", Section::Action, &constants).unwrap()
    };
    assert!((plan.score - plain.score - avoided / 2.0).abs() < 1e-9, "{} vs {}", plan.score, plain.score);
    snapshot(&mut state, "archer").bonus_actions.push(nimble_escape());
    let plan = choose(&state, "archer", Section::Action, &constants).unwrap();
    assert_eq!(plan.disengage, Some(DisengageBy::Bonus("nimble-escape".into())));
    assert!((plan.score - plain.score - avoided).abs() < 1e-9, "an at-will Disengage listed after a recharge one costs nothing: {} vs {}", plan.score, plain.score);
}

#[test]
fn after_a_spent_disengage_the_recompute_steps_out_for_free() {
    let mut state = escaping_archer();
    state.combatants[0].action_economy.disengaged = true;
    state.combatants[0].action_economy.bonus_action_used = true;
    assert!(choose(&state, "archer", Section::Bonus, &PolicyConstants::default()).is_none());
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.disengage, None);
    assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
    assert!(!plan.reason.contains("opportunity damage"), "{}", plan.reason);
    assert!(plan.survival.abs() < 1e-9);
}

#[test]
fn a_free_disengage_caps_what_a_teleport_avoids() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![misty_step()];
    assert!(teleport_value(&state) > 0.0);
    snapshot(&mut state, "archer").bonus_actions.push(nimble_escape());
    assert_eq!(teleport_value(&state), 0.0);
}

#[test]
fn an_attack_that_drops_the_mover_adds_its_threat() {
    let mut state = skirmish();
    state.combatants[0].hp = 1;
    let weak = opportunity(&state, "archer");
    assert!(weak.3.contains(", likely drops it"), "{}", weak.3);
    snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "8d10")];
    let strong = opportunity(&state, "archer");
    assert!(strong.1 > weak.1 + 1.0, "the mover's threat is part of the value: {} vs {}", strong.1, weak.1);
    state.combatants[0].hp = 20;
    let mut other = state.clone();
    snapshot(&mut other, "archer").actions = vec![ranged("bow", 5, "1d4")];
    assert_eq!(opportunity(&state, "archer").1, opportunity(&other, "archer").1, "a mover that is not dropped adds no threat");
}

#[test]
fn the_opportunity_attack_is_the_best_melee_leaf_with_ties_in_stat_block_order() {
    let mut state = skirmish();
    let brute = snapshot(&mut state, "brute");
    brute.actions.push(melee("bite", 5, "2d10"));
    brute.actions.push(melee("rake", 5, "2d10"));
    brute.actions.insert(0, entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled",
        "effects": [{"multiattack": {"steps": [{"action": {"action_id": "rake", "count": 1}}, {"action": {"action_id": "claw", "count": 1}}]}}]})));
    assert_eq!(opportunity(&state, "archer").0, ReactionAnswer::Take("bite".into()));
}

#[test]
fn the_reserve_counts_only_matching_attack_rolls() {
    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("guard", 2, "any"));
    assert!(held_reserve(&state) > 0.0);
    snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({
        "id": "breath", "name": "Breath", "kind": "modeled",
        "effects": [{"saving_throw": {"ability": "dex", "dc": 15, "half_on_success": true, "no_damage_on_success": false,
            "repeat_save": null, "two_stage": null, "hp_gate": null, "creature_type_gate": null, "damage": [{"dice": "8d6", "type": "fire"}]}}]}))];
    assert_eq!(held_reserve(&state), 0.0, "save damage adds nothing");
    let (answer, _) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("claw".into()));
    snapshot(&mut state, "archer").actions = vec![AbilityEntry {
        effects: vec![Effect::Heal(crate::effect::Heal { dice: Some("2d8".into()), modifier: 3, spellcasting_modifier: false })],
        ..melee("mend", 0, "1d1")
    }];
    assert_eq!(held_reserve(&state), 0.0, "healing adds nothing");

    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
    assert_eq!(held_reserve(&state), 0.0, "Parry ignores the bow");
    snapshot(&mut state, "archer").actions.push(melee("knife", 5, "1d4"));
    assert!(held_reserve(&state) > 0.0, "Parry counts the knife");
}

#[test]
fn a_reserve_never_exceeds_the_largest_single_hit() {
    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("ward", 5, "any"));
    snapshot(&mut state, "archer").actions = vec![
        ranged("bow", 20, "1d6"),
        entry(serde_json::json!({"id": "volley", "name": "Volley", "kind": "modeled",
            "effects": [{"multiattack": {"steps": [{"action": {"action_id": "bow", "count": 8}}]}}]})),
    ];
    assert!((held_reserve(&state) - 3.5).abs() < 1e-9, "{}", held_reserve(&state));
}

#[test]
fn a_knight_with_parry_attacks_the_level_11_party_members_worth_more_than_its_reserve() {
    let knight = crate::testing::fixture("knight");
    let mut blocks = vec![knight.clone()];
    let mut combatants = vec![fighter("knight", "monsters", knight.hit_points.average)];
    for archetype in crate::party::ARCHETYPES {
        let id = crate::party::block_id(archetype, 11);
        let pc: StatBlock = serde_json::from_str(crate::embedded::party_member_json(&id).unwrap()).unwrap();
        combatants.push(fighter(&id, "party", pc.hit_points.average));
        blocks.push(pc);
    }
    let mut state = encounter(blocks, combatants);
    let ids: Vec<String> = state.combatants[1..].iter().map(|c| c.id.clone()).collect();
    for id in &ids {
        engage(&mut state, "knight", id);
    }
    state.combatants.iter_mut().find(|c| c.id == "standard-caster-11").unwrap().hp = 1;
    let attacks: Vec<String> = snapshot(&mut state, "knight").actions.iter().map(|a| a.id.clone()).collect();
    let attacks: Vec<&str> = attacks.iter().map(String::as_str).collect();
    let number = |reason: &str, label: &str| {
        let at = reason.find(label).unwrap_or_else(|| panic!("{reason}")) + label.len();
        reason[at..].split(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap().parse::<f64>().unwrap()
    };
    let mut taken = 0;
    for id in &ids {
        let (answer, reason) = decide_reaction(&state, &opportunity_window("knight", id, &attacks), &PolicyConstants::default());
        assert!(number(&reason, "reserve ") > 0.0, "the parry must set a reserve: {reason}");
        let value = number(&reason, "expected ");
        match answer {
            ReactionAnswer::Take(_) => {
                assert!(value >= number(&reason, "reserve "), "{reason}");
                taken += 1;
            }
            ReactionAnswer::Pass => assert!(value <= number(&reason, "reserve ") + 0.05, "{reason}"),
        }
    }
    assert!(taken > 0, "the knight attacks no party member worth more than its reserve");
}

#[test]
fn the_penalty_and_reserve_stop_at_the_nesting_limit_and_teleports_return() {
    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
    snapshot(&mut state, "archer").actions.push(entry(serde_json::json!({"id": "misty-step", "name": "Misty Step", "kind": "modeled",
        "effects": [{"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]})));
    assert!(choose(&state, "archer", Section::Action, &PolicyConstants::default()).is_some());
    snapshot(&mut state, "archer").actions.push(melee("knife", 5, "1d4"));
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (archer, brute) = (ctx.combatant("archer").unwrap(), ctx.combatant("brute").unwrap());
    assert!(ctx.reaction_reserve(brute) > 0.0);
    ctx.threat_nesting.set(MAX_THREAT_NESTING);
    assert_eq!(ctx.step_out_penalty(archer, &[brute]), 0.0);
    assert_eq!(ctx.reaction_reserve(brute), 0.0);
    assert!(ctx.opportunity_value(brute, archer).is_none());
}
