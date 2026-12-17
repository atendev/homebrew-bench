use super::*;

#[test]
fn the_step_out_penalty_is_the_value_of_the_attacks_the_decider_takes() {
    let mut state = skirmish();
    snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
    let value = pick(&state, "brute", "archer").value;
    assert!(value > 0.0);
    assert_eq!(penalty(&state), value);
    let (answer, reason) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("claw".into()));
    assert_eq!(reason, format!("brute: Opportunity Attack on archer (claw, expected {value:.1} > reserve 0.0)"));
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
    assert!(plan.reason.contains(&format!("despite {value:.1} opportunity damage")), "{}", plan.reason);
    assert!((plan.survival + value).abs() < 1e-9, "{}", plan.survival);
}

#[test]
fn step_outs_that_draw_no_attack_price_zero() {
    let setups: [fn(&mut EncounterState); 5] = [
        |s| s.combatants[0].action_economy.disengaged = true,
        |s| snapshot(s, "archer").traits.push(AbilityEntry { effects: vec![Effect::NoProvoke], ..melee("flyby", 0, "1d1") }),
        |s| s.combatants[1].conditions.push(crate::encounter::ConditionInstance { condition: Condition::Blinded, duration: crate::effect::Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None }),
        |s| snapshot(s, "brute").actions = vec![ranged("sling", 5, "1d4")],
        |s| {
            snapshot(s, "brute").actions = vec![melee("claw", 5, "1d4")];
            snapshot(s, "brute").reactions.push(ac_reaction("parry", 5, "any"));
            snapshot(s, "archer").actions = vec![ranged("bow", 8, "4d10")];
        },
    ];
    for (i, setup) in setups.into_iter().enumerate() {
        let mut state = skirmish();
        setup(&mut state);
        assert_eq!(penalty(&state), 0.0, "setup {i}");
    }
}

#[test]
fn a_free_bonus_disengage_steps_out_without_the_penalty() {
    let state = escaping_archer();
    let avoided = penalty(&state);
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
    let avoided = penalty(&state);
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
    let constants = PolicyConstants::default();
    let threat = ctx(&state, &constants).threat(&state.combatants[0]);
    let p = pick(&state, "brute", "archer");
    assert!(p.drops && threat > 0.0);
    assert!((p.value - (1.0 + threat)).abs() < 1e-9, "{} vs 1 + {threat}", p.value);
}

#[test]
fn the_opportunity_attack_is_the_best_melee_leaf_with_ties_in_stat_block_order() {
    let mut state = skirmish();
    let brute = snapshot(&mut state, "brute");
    brute.actions.push(melee("bite", 5, "2d10"));
    brute.actions.push(melee("rake", 5, "2d10"));
    brute.actions.insert(0, entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled",
        "effects": [{"multiattack": {"steps": [{"action": {"action_id": "rake", "count": 1}}, {"action": {"action_id": "claw", "count": 1}}]}}]})));
    assert_eq!(pick(&state, "brute", "archer").attack_id, "bite");
}

#[test]
fn the_reserve_counts_only_matching_attack_rolls() {
    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("guard", 2, "any"));
    assert!(reserve(&state, "brute") > 0.0);
    snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({
        "id": "breath", "name": "Breath", "kind": "modeled",
        "effects": [{"saving_throw": {"ability": "dex", "dc": 15, "half_on_success": true, "no_damage_on_success": false,
            "repeat_save": null, "two_stage": null, "hp_gate": null, "creature_type_gate": null, "damage": [{"dice": "8d6", "type": "fire"}]}}]}))];
    assert_eq!(reserve(&state, "brute"), 0.0, "save damage adds nothing");
    let (answer, _) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("claw".into()));
    snapshot(&mut state, "archer").actions = vec![AbilityEntry {
        effects: vec![Effect::Heal(crate::effect::Heal { dice: Some("2d8".into()), modifier: 3, spellcasting_modifier: false })],
        ..melee("mend", 0, "1d1")
    }];
    assert_eq!(reserve(&state, "brute"), 0.0, "healing adds nothing");

    let mut state = skirmish();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
    assert_eq!(reserve(&state, "brute"), 0.0, "Parry ignores the bow");
    snapshot(&mut state, "archer").actions.push(melee("knife", 5, "1d4"));
    assert!(reserve(&state, "brute") > 0.0, "Parry counts the knife");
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
    assert!((reserve(&state, "brute") - 3.5).abs() < 1e-9, "{}", reserve(&state, "brute"));
}

#[test]
fn a_knight_with_parry_attacks_the_level_11_party_above_its_largest_hit() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let knight: StatBlock = serde_json::from_str(&std::fs::read_to_string(root.join("data/fixtures/knight.json")).unwrap()).unwrap();
    let mut blocks = vec![knight.clone()];
    let mut combatants = vec![fighter("knight", "monsters", knight.hit_points.average)];
    for archetype in crate::party::ARCHETYPES {
        let id = crate::party::block_id(archetype, 11);
        let pc: StatBlock = serde_json::from_str(&std::fs::read_to_string(root.join(format!("data/party/standard/{id}.json"))).unwrap()).unwrap();
        combatants.push(fighter(&id, "party", pc.hit_points.average));
        blocks.push(pc);
    }
    let mut state = encounter(blocks, combatants);
    let ids: Vec<String> = state.combatants[1..].iter().map(|c| c.id.clone()).collect();
    for id in &ids {
        engage(&mut state, "knight", id);
    }
    state.combatants.iter_mut().find(|c| c.id == "standard-caster-11").unwrap().hp = 1;
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let knight = ctx.combatant("knight").unwrap();
    let (_, largest) = ctx.incoming_rolls(knight, Rolls::Attacks(AttackFilter::Melee));
    let held = ctx.reaction_reserve(knight);
    assert!(held > 0.0 && held <= largest + 1e-9, "{held} vs {largest}");
    let mut above = 0;
    for id in &ids {
        let decision = ctx.opportunity_decision(knight, ctx.combatant(id).unwrap());
        let value = decision.pick.as_ref().unwrap().value;
        assert_eq!(decision.taken().is_some(), value > held, "{id}");
        if value > largest {
            assert!(decision.taken().is_some(), "{id}");
            above += 1;
        }
    }
    assert!(above > 0, "no party member is worth more than the largest hit {largest}");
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
