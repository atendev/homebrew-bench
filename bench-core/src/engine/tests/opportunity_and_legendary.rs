use super::*;

#[test]
fn a_downed_mover_stops_and_later_reactors_keep_their_reaction() {
    let mut state = provoking_encounter(50);
    let events = move_step(&mut state, "a", None, RangeBand::Far, 35, &[oa("b", None), oa("c", None)], &[]).unwrap();
    assert_ne!(state.combatants[0].end_state, EndState::Active);
    assert_eq!(events.last().unwrap().kind, "move_stopped");
    assert!(events.iter().all(|e| e.kind != "movement" && e.kind != "opportunity_attack"));
    assert_eq!(state.combatants[0].action_economy.movement_used_feet, 0);
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Engaged);
    assert!(state.combatants[0].engagement.contains(&"c".to_string()));
    assert!(!state.combatants[2].action_economy.reaction_used);
}

#[test]
fn an_ineligible_named_reactor_fails_the_whole_move() {
    let base = provoking_encounter(0);
    let refused = |state: &mut EncounterState, target: Option<&str>, band: RangeBand, named: &[OpportunityAttack], why: &str| {
        let before = serde_json::to_value(&*state).unwrap();
        let err = move_step(state, "a", target, band, 35, named, &[]).unwrap_err();
        assert!(matches!(err, EngineError::Illegal(_) | EngineError::Invalid(_)), "{err:?}");
        assert!(err.to_string().contains(why), "{err}");
        assert_eq!(serde_json::to_value(&*state).unwrap(), before);
    };
    let mut used = base.clone();
    used.combatants[1].action_economy.reaction_used = true;
    refused(&mut used, None, RangeBand::Far, &[oa("c", None), oa("b", None)], "already used its reaction");
    refused(&mut base.clone(), Some("c"), RangeBand::Near, &[oa("b", None)], "does not leave its reach");
    refused(&mut base.clone(), None, RangeBand::Far, &[oa("b", None), oa("b", None)], "named twice");
    let mut ally = base.clone();
    ally.combatants[1].side_id = "ally".into();
    refused(&mut ally, None, RangeBand::Far, &[oa("b", None)], "on a's side");
    let mut stunned = base.clone();
    stunned.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Stunned, duration: Duration::Rounds(1), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    refused(&mut stunned, None, RangeBand::Far, &[oa("b", None)], "cannot act");
    let mut slowed = base.clone();
    slowed.active_modifiers.push(ActiveModifier { magic: Default::default(), target: ModifierTarget::Reactions, change: ModifierChange::None, remaining: Duration::Rounds(1), source: Some("b".into()), bearer: None, source_ability: None, ends_on_damage: false, on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None, started_round: 0, while_condition: None });
    refused(&mut slowed, None, RangeBand::Far, &[oa("b", None)], "cannot take reactions");
    let mut unseen = base.clone();
    unseen.combatants[0].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Invisible, duration: Duration::Rounds(1), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    refused(&mut unseen, None, RangeBand::Far, &[oa("b", None)], "who is invisible (assumption)");
    refused(&mut base.clone(), None, RangeBand::Far, &[oa("b", Some("bite"))], "action bite not found");
}

#[test]
fn notices_name_only_eligible_reactors() {
    let mut state = provoking_encounter(0);
    state.combatants[1].action_economy.reaction_used = true;
    state.combatants[2].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Blinded, duration: Duration::Rounds(1), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    let events = move_step(&mut state, "a", None, RangeBand::Far, 35, &[], &[]).unwrap();
    assert!(events.iter().all(|e| e.kind != "opportunity_attack"), "{events:?}");
    let assumption = events.iter().find(|e| e.kind == "assumption").expect("sight assumption");
    assert_eq!((assumption.actor_id.as_deref(), assumption.target_id.as_deref()), (Some("c"), Some("a")));
    assert!(assumption.message.contains("is blinded and cannot see a, so it makes no Opportunity Attack"), "{}", assumption.message);
}

#[test]
fn the_default_attack_is_the_first_at_will_melee_leaf() {
    use crate::effect::{ChoiceOption, Multiattack, MultiattackStep};
    let mut block = test_stat_block("m", "M", 20, 10);
    block.actions = vec![
        crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
            id: "multiattack".into(),
            name: "Multiattack".into(),
            desc: None,
            kind: crate::stat_block::AbilityKind::Modeled,
            effects: vec![Effect::Multiattack(Multiattack {
                steps: vec![MultiattackStep::Choice {
                    options: vec![
                        ChoiceOption { action_id: "spit".into(), count: 1, cast: None },
                        ChoiceOption { action_id: "gore".into(), count: 1, cast: None },
                        ChoiceOption { action_id: "bite".into(), count: 1, cast: None },
                    ],
                    pick: 1,
                }],
            })],
            agent_clauses: vec![],
            default_resolution: None,
            usage: None,
            trigger: None,
        },
        weapon("bite", 4, 2, None, None),
        weapon("spit", 4, 2, Some((30, 60)), None),
        weapon("gore", 4, 2, None, Some(Usage::PerDay { uses: 1, group: None })),
    ];
    assert_eq!(opportunity_attack_action(&block, None).unwrap().id, "bite");
    assert_eq!(opportunity_attack_action(&block, Some("gore")).unwrap().id, "gore");
    assert!(opportunity_attack_action(&block, Some("spit")).unwrap_err().contains("not a single melee attack"));
    assert!(opportunity_attack_action(&block, Some("multiattack")).is_err());
    block.actions.remove(1);
    assert!(opportunity_attack_action(&block, None).unwrap_err().contains("no at-will melee attack"));
}

#[test]
fn a_named_limited_attack_spends_its_use() {
    let mut state = provoking_encounter(0);
    let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap();
    snapshot.stat_block.actions.push(weapon("gore", 100, 0, None, Some(Usage::PerDay { uses: 1, group: None })));
    state.combatants[1].resources.insert("b:gore".into(), 1);
    let err = move_step(&mut state.clone(), "a", Some("b"), RangeBand::Near, 5, &[oa("b", Some("gore"))], &[]).unwrap_err();
    assert!(err.to_string().contains("no uses remaining"), "{err}");
    state.combatants[1].resources.remove("b:gore");
    move_step(&mut state, "a", Some("b"), RangeBand::Near, 5, &[oa("b", Some("gore"))], &[]).unwrap();
    assert_eq!(state.combatants[1].resources["b:gore"], 1);
}

#[test]
fn a_spent_named_attack_fails_before_any_attack_resolves() {
    let mut state = provoking_encounter(0);
    let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == "c").unwrap();
    snapshot.stat_block.actions.push(weapon("gore", 100, 0, None, Some(Usage::PerDay { uses: 1, group: None })));
    state.combatants[2].resources.insert("c:gore".into(), 1);
    let before = serde_json::to_value(&state).unwrap();
    let err = move_step(&mut state, "a", None, RangeBand::Far, 35, &[oa("b", None), oa("c", Some("gore"))], &[]).unwrap_err();
    assert!(err.to_string().contains("no uses remaining"), "{err}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
}

#[test]
fn a_legendary_action_resolves_between_the_end_and_the_start_of_turns() {
    let mut state = legendary_encounter();
    let events = end_turn_with(&mut state, vec![lu("dragon", "tail", &["pc"])]).unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["end_turn", "legendary", "damage", "start_turn"], "{events:?}");
    assert_eq!(events[1].actor_id.as_deref(), Some("dragon"));
    assert!(events[1].message.starts_with("LEGENDARY ACTION") && events[1].message.contains("tail (1 of 2)"), "{}", events[1].message);
    assert_eq!(state.combatants[0].hp, 199);
    assert_eq!(state.active_turn.as_deref(), Some("dragon"));
    assert!(!state.combatants[1].resources.contains_key("dragon:legendary"), "the next creature's budget resets after it spends");
}

#[test]
fn an_ineligible_declaration_fails_the_whole_end_turn() {
    let mut state = legendary_encounter();
    let err = refused(&mut state, vec![lu("dragon", "tail", &["pc"]), lu("dragon", "tail", &["pc"]), lu("dragon", "tail", &["pc"])]);
    assert!(err.contains("no legendary actions left this round"), "{err}");
    let err = refused(&mut state, vec![lu("knight", "tail", &["dragon"])]);
    assert!(err.contains("knight has no legendary actions"), "{err}");
    let err = refused(&mut state, vec![lu("dragon", "breath", &["pc"])]);
    assert!(err.contains("legendary action breath not found"), "{err}");
    let err = refused(&mut state, vec![lu("dragon", "tail", &["nobody"])]);
    assert!(err.contains("nobody not found"), "{err}");

    state.active_turn = Some("dragon".into());
    let err = refused(&mut state, vec![lu("dragon", "tail", &["pc"])]);
    assert!(err.contains("turn is ending"), "{err}");

    state.active_turn = Some("pc".into());
    state.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Stunned, source: None, duration: Duration::Permanent, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    let err = refused(&mut state, vec![lu("dragon", "tail", &["pc"])]);
    assert!(err.contains("dragon cannot act"), "{err}");
}

#[test]
fn legendary_actions_spend_their_own_usage() {
    for (action, why) in [("wing", "is not recharged"), ("roar", "no uses remaining"), ("bite", "is on cooldown")] {
        let mut state = legendary_encounter();
        let err = refused(&mut state, vec![lu("dragon", action, &["pc"]), lu("dragon", action, &["pc"])]);
        assert!(err.contains(why), "{action}: {err}");
        end_turn_with(&mut state, vec![lu("dragon", action, &["pc"])]).unwrap();
    }
}

#[test]
fn an_imported_cooldown_legendary_action_is_refused_a_second_time_in_one_round() {
    let mut state = legendary_encounter();
    state.stat_blocks[1] = StatBlockSnapshot::from_stat_block("dragon".into(), fixture_block("lich"));
    for action in ["disrupt-life", "frightening-gaze"] {
        let mut state = state.clone();
        let err = refused(&mut state, vec![lu("dragon", action, &["pc"]), lu("dragon", action, &["pc"])]);
        assert!(err.contains(&format!("{action} is on cooldown")), "{action}: {err}");
        end_turn_with(&mut state, vec![lu("dragon", action, &["pc"])]).unwrap();
    }
}

#[test]
fn a_holder_that_drops_partway_loses_its_remaining_uses() {
    let mut state = legendary_encounter();
    let mut knight = pc_block("knight", 200);
    knight.legendary_uses_per_round = 2;
    knight.legendary_actions = vec![blast("smite", 100, None)];
    state.stat_blocks[2] = StatBlockSnapshot::from_stat_block("knight".into(), knight);
    state.stat_blocks[1].stat_block.legendary_actions.push(blast("crush", 300, None));
    let events = end_turn_with(
        &mut state,
        vec![lu("dragon", "crush", &["knight"]), lu("knight", "smite", &["dragon"]), lu("knight", "smite", &["dragon"])],
    )
    .unwrap();
    let lost: Vec<&EngineEvent> = events.iter().filter(|e| e.kind == "legendary_lost").collect();
    assert_eq!(lost.len(), 1, "{events:?}");
    assert_eq!(lost[0].actor_id.as_deref(), Some("knight"));
    assert!(lost[0].message.contains("loses its remaining legendary actions"), "{}", lost[0].message);
    assert_eq!(state.combatants[1].hp, 100, "the knight's smites never land");
}

#[test]
fn one_window_opens_before_the_round_advances_even_past_skipped_creatures() {
    let mut state = legendary_encounter();
    state.active_turn = Some("dragon".into());
    state.combatants[0].end_state = EndState::Dead;
    state.combatants[2].end_state = EndState::Dead;
    state.combatants.push(test_combatant("wyrm", "dragon", 100, "enemy"));
    state.initiative_order.push("wyrm".into());
    let events = end_turn_with(&mut state, vec![lu("wyrm", "tail", &["dragon"])]).unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["end_turn", "legendary", "damage", "forfeit", "start_turn"], "{events:?}");
    assert_eq!(state.round, 1);
    let events = end_turn_with(&mut state, vec![lu("dragon", "tail", &["wyrm"])]).unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["end_turn", "legendary", "damage", "forfeit", "start_turn"], "{events:?}");
    assert_eq!(state.round, 2);
}

#[test]
fn legendary_holders_list_uses_left_and_ready_actions() {
    let mut state = legendary_encounter();
    state.combatants[1].resources.insert("dragon:legendary".into(), 1);
    state.combatants[1].resources.insert("dragon:wing".into(), 0);
    let holders = legendary_holders(&state);
    assert_eq!(holders, vec![LegendaryHolder { id: "dragon".into(), uses_left: 1, ready_actions: vec!["tail".into(), "roar".into(), "bite".into()] }]);
    state.active_turn = Some("dragon".into());
    assert!(legendary_holders(&state).is_empty());
}

#[test]
fn a_legendary_recharge_rolls_at_the_holders_turn_start() {
    let mut state = legendary_encounter();
    end_turn_with(&mut state, vec![lu("dragon", "wing", &["pc"])]).unwrap();
    assert_eq!(state.combatants[1].resources["dragon:wing"], 0);
    let mut recharged = false;
    for _ in 0..30 {
        let events = end_turn_with(&mut state, vec![]).unwrap();
        recharged |= events.iter().any(|e| e.kind == "recharge" && e.message.contains("wing"));
    }
    assert!(recharged);
}
