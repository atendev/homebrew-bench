use super::*;

#[test]
fn recharge_dice_ranges_set_the_minimum_roll() {
    for dice in ["2-6", "3-6", "4-6", "5-6", "6", "4"] {
        let minimum = recharge_minimum(dice).unwrap();
        for seed in 1..40 {
            let roll = Stream::from_state(RngState::new(seed)).roll_die(6);
            let mut state = recharge_state(dice, seed);
            let events = end_turn_step(&mut state).unwrap();
            assert_eq!(state.combatants[0].resources["drake:breath"] == 1, roll >= minimum, "{dice} seed {seed}");
            assert_eq!(events.iter().any(|e| e.kind == "recharge"), roll >= minimum);
        }
    }
}

#[test]
fn ending_a_turn_errors_on_unparseable_recharge_dice() {
    let mut state = recharge_state("1d6", 1);
    assert!(end_turn_step(&mut state).is_err());
}

#[test]
fn dice_parser_rejects_malformed_input() {
    assert!(roll_dice(&mut test_encounter(vec![], vec![]), &mut Stream::from_seed(1), "x", "d6").is_err());
    assert!(roll_dice(&mut test_encounter(vec![], vec![]), &mut Stream::from_seed(1), "x", "1d0").is_err());
}

#[test]
fn all_conditions_are_closed_vocabulary() {
    let json = serde_json::to_string(&Condition::Unconscious).unwrap();
    assert_eq!(json, "\"unconscious\"");
}

#[test]
fn attack_hits_and_deals_damage() {
    let goblin_block = test_stat_block("goblin", "Goblin", 7, 15);
    let mut goblin_block_with_action = goblin_block.clone();
    goblin_block_with_action.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "scimitar".into(),
        name: "Scimitar".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 4,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: "1d6".into(), damage_type: DamageType::Slashing, modifier: 2, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let fighter_block = test_stat_block("fighter", "Fighter", 20, 5);
    let mut state = test_encounter(
        vec![fighter_block, goblin_block_with_action],
        vec![fighter, goblin],
    );
    state.combatants[0].engagement.push("goblin".into());
    state.combatants[1].engagement.push("fighter".into());
    state.active_turn = Some("goblin".into());
    let req = StepRequest::Action {
        actor_id: "goblin".into(),
        action_id: "scimitar".into(),
        target_ids: vec!["fighter".into()],
        slot_level: None,
        extra: false,
        choice: None,
    };
    let resp = step(&mut state, req).unwrap();
    assert!(!resp.events.is_empty());
    let attack_event = resp.events.iter().find(|e| e.kind == "attack").expect("attack event");
    assert!(attack_event.total.is_some());
    let damage_event = resp.events.iter().find(|e| e.kind == "damage");
    assert!(damage_event.is_some());
}

#[test]
fn pc_drops_to_zero_becomes_unconscious() {
    let goblin_block = test_stat_block("goblin", "Goblin", 7, 15);
    let mut goblin_block_with_action = goblin_block.clone();
    goblin_block_with_action.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "smash".into(),
        name: "Smash".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 10,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: "10d6".into(), damage_type: DamageType::Bludgeoning, modifier: 10, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let mut fighter_block = test_stat_block("fighter", "Fighter", 20, 16);
    fighter_block.class = Some("fighter".into());
    fighter_block.dying = true;
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![fighter_block, goblin_block_with_action],
        vec![fighter, goblin],
    );
    state.combatants[0].engagement.push("goblin".into());
    state.combatants[1].engagement.push("fighter".into());
    state.active_turn = Some("goblin".into());
    let req = StepRequest::Action {
        actor_id: "goblin".into(),
        action_id: "smash".into(),
        target_ids: vec!["fighter".into()],
        slot_level: None,
        extra: false,
        choice: None,
    };
    step(&mut state, req).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Unconscious);
}

#[test]
fn monster_dies_at_zero() {
    let mut fighter_block = test_stat_block("fighter", "Fighter", 20, 16);
    fighter_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "smash".into(),
        name: "Smash".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 10,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: "10d6".into(), damage_type: DamageType::Bludgeoning, modifier: 10, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let goblin_block = test_stat_block("goblin", "Goblin", 7, 15);
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![fighter_block, goblin_block],
        vec![fighter, goblin],
    );
    state.combatants[0].engagement.push("goblin".into());
    state.combatants[1].engagement.push("fighter".into());
    let req = StepRequest::Action {
        actor_id: "fighter".into(),
        action_id: "smash".into(),
        target_ids: vec!["goblin".into()],
        slot_level: None,
        extra: false,
        choice: None,
    };
    step(&mut state, req).unwrap();
    assert_eq!(state.combatants[1].end_state, EndState::Dead);
}

#[test]
fn end_turn_skips_dead() {
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    state.combatants[1].end_state = EndState::Dead;
    let req = StepRequest::end_turn();
    let resp = step(&mut state, req).unwrap();
    assert!(resp.events.iter().any(|e| e.kind == "forfeit"));
}

#[test]
fn movement_leaves_engagement() {
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    state.combatants[0].ranges.insert("goblin".into(), RangeBand::Engaged);
    state.combatants[0].engagement.push("goblin".into());
    state.combatants[1].engagement.push("fighter".into());
    let req = StepRequest::Move { actor_id: "fighter".into(), target_id: Some("goblin".into()), band: RangeBand::Near, feet: 5, opportunity: vec![], declined: vec![] };
    let resp = step(&mut state, req).unwrap();
    assert!(resp.events.iter().any(|e| e.kind == "movement"));
    assert!(resp.events.iter().any(|e| e.kind == "opportunity_attack"));
    assert!(!state.combatants[0].engagement.contains(&"goblin".to_string()));
}

#[test]
fn timed_modifier_applies_to_attack() {
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    state.active_modifiers.push(ActiveModifier { magic: Default::default(),
        target: ModifierTarget::AttackRolls,
        change: ModifierChange::Add(5),
        remaining: Duration::Rounds(1),
        source: Some("fighter".into()),
        bearer: None,
        source_ability: None,
        ends_on_damage: false,
        on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 0, while_condition: None,
    });
    let modifier = attack_modifier(&state, &state.combatants[0]).unwrap();
    assert_eq!(modifier, 5);
}

#[test]
fn disposition_blinded_gives_disadvantage() {
    let mut fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    fighter.conditions.push(ConditionInstance { magic: Default::default(),
        source_ability: None,
        condition: Condition::Blinded,
        duration: Duration::Rounds(1),
        source: None,
        ends_on_damage: false,
        started_round: 0, zone: None, escape: None,
        grapple: None,
    });
    let state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    let d = disposition(&state, &state.combatants[0], &state.combatants[1], &sword());
    assert_eq!(d, RollDisposition::Disadvantage);
}

#[test]
fn mixed_sources_cancel_to_a_straight_roll() {
    use RollDisposition::{Advantage as A, Disadvantage as D};
    assert_eq!(combined_disposition([A, A, D]), RollDisposition::Normal);
    assert_eq!(combined_disposition([A, D, D]), RollDisposition::Normal);
    assert_eq!(combined_disposition([A, A, D, D]), RollDisposition::Normal);
}

#[test]
fn repeated_sources_of_one_kind_do_not_stack() {
    use RollDisposition::{Advantage as A, Disadvantage as D, Normal as N};
    assert_eq!(combined_disposition([A, A]), RollDisposition::Advantage);
    assert_eq!(combined_disposition([D, N, D]), RollDisposition::Disadvantage);
    assert_eq!(combined_disposition([]), RollDisposition::Normal);
}

#[test]
fn combined_disposition_ignores_source_order() {
    use RollDisposition::{Advantage as A, Disadvantage as D, Normal as N};
    fn permutations(items: &[RollDisposition]) -> Vec<Vec<RollDisposition>> {
        if items.len() <= 1 {
            return vec![items.to_vec()];
        }
        let mut out = Vec::new();
        for i in 0..items.len() {
            let mut rest = items.to_vec();
            let head = rest.remove(i);
            for mut tail in permutations(&rest) {
                tail.insert(0, head);
                out.push(tail);
            }
        }
        out
    }
    for (sources, expected) in [
        (vec![D, N, A], N),
        (vec![A, A, D, N], N),
        (vec![D, D, A, A], N),
        (vec![A, N, A], A),
        (vec![D, N, D], D),
    ] {
        for order in permutations(&sources) {
            assert_eq!(combined_disposition(order.clone()), expected, "order {order:?}");
        }
    }
}

#[test]
fn invisible_poisoned_attacker_against_paralyzed_target_rolls_straight() {
    let fighter = with_condition(with_condition(test_combatant("fighter", "fighter", 20, "ally"), Condition::Invisible), Condition::Poisoned);
    let goblin = with_condition(test_combatant("goblin", "goblin", 7, "enemy"), Condition::Paralyzed);
    let state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &sword()), RollDisposition::Normal);
}

#[test]
fn invisible_attacker_against_paralyzed_target_keeps_advantage() {
    let fighter = with_condition(test_combatant("fighter", "fighter", 20, "ally"), Condition::Invisible);
    let goblin = with_condition(test_combatant("goblin", "goblin", 7, "enemy"), Condition::Paralyzed);
    let state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &sword()), RollDisposition::Advantage);
}

#[test]
fn timed_advantage_and_a_disadvantage_condition_roll_straight() {
    let fighter = with_condition(test_combatant("fighter", "fighter", 20, "ally"), Condition::Blinded);
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin],
    );
    state.active_modifiers.push(ActiveModifier { magic: Default::default(),
        target: ModifierTarget::AttackRolls,
        change: ModifierChange::Advantage,
        remaining: Duration::Rounds(1),
        source: Some("fighter".into()),
        bearer: None,
        source_ability: None,
        ends_on_damage: false,
        on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 0, while_condition: None,
    });
    state.active_modifiers.push(ActiveModifier { magic: Default::default(),
        target: ModifierTarget::AttackRolls,
        change: ModifierChange::Advantage,
        remaining: Duration::Rounds(1),
        source: Some("fighter".into()),
        bearer: None,
        source_ability: None,
        ends_on_damage: false,
        on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 0, while_condition: None,
    });
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &sword()), RollDisposition::Normal);
}

#[test]
fn initiative_rolls_with_grouping() {
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin_a = test_combatant("goblin_a", "goblin", 7, "enemy");
    let goblin_b = test_combatant("goblin_b", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 20, 16), test_stat_block("goblin", "Goblin", 7, 15)],
        vec![fighter, goblin_a, goblin_b],
    );
    let opts = InitiativeOptions { individual: false, surprised: vec![], pre_casts: vec![] };
    let events = roll_initiative(&mut state, opts).unwrap();
    assert_eq!(events.len(), 3);
    // Grouped initiative means goblin_a and goblin_b share a roll value
    let goblin_a_total = events.iter().find(|e| e.actor_id.as_deref() == Some("goblin_a")).unwrap().total.unwrap();
    let goblin_b_total = events.iter().find(|e| e.actor_id.as_deref() == Some("goblin_b")).unwrap().total.unwrap();
    assert_eq!(goblin_a_total, goblin_b_total);
}

#[test]
fn multiattack_choice_resolves_k_distinct_picks() {
    let mut attacker_block = test_stat_block("attacker", "Attacker", 30, 15);
    attacker_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "multiattack".into(),
        name: "Multiattack".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Multiattack(crate::effect::Multiattack {
            steps: vec![
                crate::effect::MultiattackStep::Action { action_id: "claw".into(), count: 1, cast: None },
                crate::effect::MultiattackStep::Choice {
                    options: vec![
                        crate::effect::ChoiceOption { action_id: "claw".into(), count: 1, cast: None },
                        crate::effect::ChoiceOption { action_id: "bite".into(), count: 1, cast: None },
                    ],
                    pick: 1,
                },
            ],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    attacker_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "claw".into(),
        name: "Claw".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 5,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: "1d6".into(), damage_type: DamageType::Slashing, modifier: 3, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    attacker_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "bite".into(),
        name: "Bite".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 5,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: "1d8".into(), damage_type: DamageType::Piercing, modifier: 3, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let target_block = test_stat_block("target", "Target", 50, 10);
    let attacker = test_combatant("attacker", "attacker", 30, "enemy");
    let target = test_combatant("target", "target", 50, "ally");
    let mut state = test_encounter(
        vec![target_block, attacker_block],
        vec![target, attacker],
    );
    state.combatants[0].engagement.push("attacker".into());
    state.combatants[1].engagement.push("target".into());
    state.active_turn = Some("attacker".into());
    let req = StepRequest::Action {
        actor_id: "attacker".into(),
        action_id: "multiattack".into(),
        target_ids: vec!["target".into()],
        slot_level: None,
        extra: false,
        choice: None,
    };
    let resp = step(&mut state, req).unwrap();
    let attack_events: Vec<_> = resp.events.iter().filter(|e| e.kind == "attack").collect();
    assert_eq!(attack_events.len(), 2, "fixed 1 attack plus choice 1 attack");
}

#[test]
fn multiattack_alternatives_and_spell_slots() {
    use crate::effect::{Cast, ChoiceOption, Multiattack, MultiattackStep};
    let melee = |id: &str, dice: &str| crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: id.into(),
        name: id.into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 5,
            reach: Some(5),
            range: None,
            target_count: 1,
            damage: vec![Damage { dice: dice.into(), damage_type: DamageType::Slashing, modifier: 3, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    };
    let fog = Cast { spell_id: "fog-cloud".into(), slot_level: None, upcast: false };
    let mut attacker_block = test_stat_block("attacker", "Attacker", 30, 15);
    attacker_block.actions.push(crate::stat_block::AbilityEntry {
        effects: vec![Effect::Multiattack(Multiattack {
            steps: vec![
                MultiattackStep::Alternatives {
                    sets: vec![
                        vec![MultiattackStep::Action { action_id: "claw".into(), count: 2, cast: None }],
                        vec![MultiattackStep::Action { action_id: "bite".into(), count: 3, cast: None }],
                    ],
                },
                MultiattackStep::Choice {
                    options: vec![ChoiceOption { action_id: "spellcasting".into(), count: 1, cast: Some(fog.clone()) }],
                    pick: 1,
                },
                MultiattackStep::Alternatives {
                    sets: vec![vec![MultiattackStep::Action { action_id: "spellcasting".into(), count: 1, cast: Some(fog) }], vec![]],
                },
                MultiattackStep::Alternatives { sets: vec![] },
            ],
        })],
        ..melee("multiattack", "1d4")
    });
    attacker_block.actions.push(melee("claw", "1d6"));
    attacker_block.actions.push(melee("bite", "1d8"));
    attacker_block.actions.push(crate::stat_block::AbilityEntry { effects: vec![], ..melee("spellcasting", "1d4") });
    let target_block = test_stat_block("target", "Target", 50, 10);
    let attacker = test_combatant("attacker", "attacker", 30, "enemy");
    let target = test_combatant("target", "target", 50, "ally");
    let mut state = test_encounter(vec![target_block, attacker_block], vec![target, attacker]);
    state.combatants[0].engagement.push("attacker".into());
    state.combatants[1].engagement.push("target".into());
    state.active_turn = Some("attacker".into());
    let req = StepRequest::Action {
        actor_id: "attacker".into(),
        action_id: "multiattack".into(),
        target_ids: vec!["target".into()],
        slot_level: None,
        extra: false,
        choice: None,
    };
    let resp = step(&mut state, req).unwrap();
    let count = |kind: &str| resp.events.iter().filter(|e| e.kind == kind).count();
    assert_eq!(count("attack"), 2, "first alternative: two claws");
    assert_eq!(count("cast"), 2, "spell choice option plus the optional cast");
    assert!(resp.events.iter().any(|e| e.kind == "multiattack_choice" && e.message.contains("fog-cloud")));
}

#[test]
fn multiattack_cast_requires_the_named_action() {
    use crate::effect::{Cast, Multiattack, MultiattackStep};
    let mut attacker_block = test_stat_block("attacker", "Attacker", 30, 15);
    attacker_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "multiattack".into(),
        name: "Multiattack".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Multiattack(Multiattack {
            steps: vec![MultiattackStep::Action {
                action_id: "spellcasting".into(),
                count: 1,
                cast: Some(Cast { spell_id: "fog-cloud".into(), slot_level: None, upcast: false }),
            }],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let attacker = test_combatant("attacker", "attacker", 30, "enemy");
    let target = test_combatant("target", "target", 50, "ally");
    let mut state = test_encounter(vec![test_stat_block("target", "Target", 50, 10), attacker_block], vec![target, attacker]);
    state.active_turn = Some("attacker".into());
    let req = StepRequest::Action { actor_id: "attacker".into(), action_id: "multiattack".into(), target_ids: vec!["target".into()], slot_level: None, extra: false, choice: None };
    assert!(matches!(step(&mut state, req), Err(EngineError::NotFound(_))));
}

#[test]
fn concentration_breaks_on_damage() {
    let mut fighter_block = test_stat_block("fighter", "Fighter", 20, 16);
    fighter_block.class = Some("fighter".into());
    let mut goblin_block = test_stat_block("goblin", "Goblin", 7, 15);
    goblin_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "arrow".into(),
        name: "Arrow".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Attack(Attack {
            modifier: 10,
            reach: None,
            range: Some((30, 120)),
            target_count: 1,
            damage: vec![Damage { dice: "2d6".into(), damage_type: DamageType::Piercing, modifier: 2, magical: false, if_target: None, if_target_from_actor: false }],
            on_hit: vec![],
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let fighter = test_combatant("fighter", "fighter", 20, "ally");
    let goblin = test_combatant("goblin", "goblin", 7, "enemy");
    let mut state = test_encounter(
        vec![fighter_block, goblin_block],
        vec![fighter, goblin],
    );
    state.combatants[0].concentration = Some("shield-of-faith".into());
    state.combatants[0].ranges.insert("goblin".into(), RangeBand::Near);
    state.combatants[1].ranges.insert("fighter".into(), RangeBand::Near);
    state.active_turn = Some("goblin".into());
    let req = StepRequest::Action {
        actor_id: "goblin".into(),
        action_id: "arrow".into(),
        target_ids: vec!["fighter".into()],
        slot_level: None,
        extra: false,
        choice: None,
    };
    let resp = step(&mut state, req).unwrap();
    assert!(resp.events.iter().any(|e| e.kind == "concentration_save" || e.kind == "concentration"));
}

#[test]
fn entered_damage_dice_mark_every_target_of_one_damage_roll() {
    let mut caster = test_stat_block("caster", "Caster", 20, 12);
    caster.class = Some("wizard".into());
    caster.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "burst".into(),
        name: "Burst".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![Effect::Damage(DamageEffect { first: gated("1d6", 0, DamageType::Fire, None, false), plus: vec![] })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let combatants = vec![
        test_combatant("caster", "caster", 20, "ally"),
        test_combatant("goblin_a", "goblin", 7, "enemy"),
        test_combatant("goblin_b", "goblin", 7, "enemy"),
    ];
    let mut state = test_encounter(vec![caster, test_stat_block("goblin", "Goblin", 7, 15)], combatants);
    state.settings.pc_dice = PcDice::Ask;
    state.player_dice.faces = vec![4].into();
    let targets = vec!["goblin_a".to_string(), "goblin_b".to_string()];
    let resp = step(
        &mut state,
        StepRequest::Action {
            actor_id: "caster".into(),
            action_id: "burst".into(),
            target_ids: targets,
            slot_level: None,
            extra: false,
            choice: None,
        },
    )
    .unwrap();
    let damage: Vec<_> = resp.events.iter().filter(|e| e.kind == "damage").collect();
    assert_eq!(damage.len(), 2);
    assert!(damage.iter().all(|e| e.player_dice && e.damage == Some(4)), "{damage:?}");
}

#[test]
fn concentration_save_draws_after_the_action_on_the_same_stream() {
    let damage = vec![gated("1d6", 0, DamageType::Piercing, None, false)];
    let mut state = attack_state(damage, vec![], |_, fighter| fighter.concentration = Some("bless".into()));
    let mut expected = Stream::from_state(state.rng.clone());
    let first = expected.roll_die(20);
    expected.roll_die(20);
    expected.roll_die(6);
    if first == 20 {
        expected.roll_die(6);
    }
    let save_roll = expected.roll_die(20);
    let resp = step(&mut state, StepRequest::Action { actor_id: "goblin".into(), action_id: "bite".into(), target_ids: vec!["fighter".into()], slot_level: None, extra: false, choice: None }).unwrap();
    let save = resp.events.iter().find(|e| e.kind == "concentration_save").expect("concentration save");
    assert_eq!(save.roll, Some(save_roll));
    assert_eq!(state.rng, expected.state());
}
