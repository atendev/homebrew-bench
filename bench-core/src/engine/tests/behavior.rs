use super::*;

/// The mage fails the ogre on a table of one row, or of Confusion's four for `None`, then ends
/// its turn, so the ogre rolls.
fn confused(behavior: Option<&str>, engaged: bool) -> (EncounterState, Vec<EngineEvent>) {
    let rows = match behavior {
        Some(b) => serde_json::json!([{"from": 1, "to": 10, "behavior": b}]),
        None => serde_json::json!([{"from": 1, "to": 1, "behavior": "move_away"}, {"from": 2, "to": 6, "behavior": "nothing"}, {"from": 7, "to": 8, "behavior": "attack_random"}, {"from": 9, "to": 10, "behavior": "normal"}]),
    };
    let modifier = |target: serde_json::Value| serde_json::json!({"timed_modifier": {"target": target, "change": "none", "source_ability": "daze", "duration": {"until_save": {"ability": "wis", "dc": 99, "concentration": true}}}});
    let daze = serde_json::json!({"saving_throw": {"ability": "wis", "dc": 99, "damage": [], "half_on_success": false, "no_damage_on_success": false,
        "on_failure": [modifier(serde_json::json!({"behavior_table": {"die": 10, "rows": rows}})), modifier("bonus_actions".into()), modifier("reactions".into())]}});
    let mut mage = test_stat_block("mage", "Mage", 40, 12);
    mage.actions.push(ability("daze", vec![fx(daze)], None));
    let mut ogre = test_stat_block("ogre", "Ogre", 40, 12);
    ogre.actions.push(smash(5, "1d4", 0));
    ogre.actions.push(blast("zap", 1, None));
    ogre.bonus_actions.push(blast("flick", 1, None));
    let mut state = test_encounter(vec![mage, ogre], vec![test_combatant("mage", "mage", 40, "ally"), test_combatant("ogre", "ogre", 40, "enemy")]);
    state.initiative_order = vec!["mage".into(), "ogre".into()];
    state.active_turn = Some("mage".into());
    if engaged {
        state.combatants[0].engagement.push("ogre".into());
        state.combatants[1].engagement.push("mage".into());
    }
    act(&mut state, "mage", "daze", &["ogre"]).unwrap();
    let events = step_events(&mut state, StepRequest::end_turn()).unwrap();
    (state, events)
}

fn walk(target: Option<&str>, band: RangeBand) -> StepRequest {
    StepRequest::Move { actor_id: "ogre".into(), target_id: target.map(Into::into), band, feet: 60, opportunity: vec![], declined: vec![] }
}

fn says(result: Result<Vec<EngineEvent>, EngineError>, reason: &str) {
    let err = result.unwrap_err().to_string();
    assert!(err.contains(reason), "{err}");
}

#[test]
fn nothing_refuses_actions_bonus_actions_moves_and_disengage() {
    let (mut state, _) = confused(Some("nothing"), true);
    says(act(&mut state, "ogre", "smash", &["mage"]), "rolled nothing");
    says(act(&mut state, "ogre", "flick", &["mage"]), "rolled nothing");
    says(step_events(&mut state, StepRequest::Disengage { actor_id: "ogre".into(), extra: false }), "rolled nothing");
    says(step_events(&mut state, walk(None, RangeBand::Near)), "it can't move");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
}

#[test]
fn normal_still_blocks_bonus_actions_and_reactions() {
    let (mut state, _) = confused(Some("normal"), true);
    says(act(&mut state, "ogre", "flick", &["mage"]), "can't take bonus actions");
    assert!(state.modifiers_on("ogre").any(|m| m.target == ModifierTarget::Reactions));
    act(&mut state, "ogre", "zap", &["mage"]).unwrap();
}

#[test]
fn move_away_takes_one_untargeted_move_before_the_turn_can_end() {
    let (mut state, _) = confused(Some("move_away"), true);
    says(step_events(&mut state, StepRequest::end_turn()), "must move to near");
    says(step_events(&mut state, walk(None, RangeBand::Far)), "only move is to near");
    says(step_events(&mut state, walk(Some("mage"), RangeBand::Near)), "only move is to near");
    says(act(&mut state, "ogre", "smash", &["mage"]), "rolled move_away");
    step_events(&mut state, walk(None, RangeBand::Near)).unwrap();
    says(step_events(&mut state, walk(None, RangeBand::Near)), "only move is to near");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
}

#[test]
fn move_away_does_nothing_for_an_unengaged_bearer() {
    let (mut state, _) = confused(Some("move_away"), false);
    says(step_events(&mut state, walk(None, RangeBand::Near)), "only move is to near");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
}

#[test]
fn attack_random_allows_one_melee_attack_on_the_drawn_creature() {
    let (mut state, events) = confused(Some("attack_random"), true);
    assert_eq!(state.turn_behavior.as_ref().unwrap().target.as_deref(), Some("mage"));
    assert!(events.iter().any(|e| e.kind == "behavior"));
    says(act(&mut state, "ogre", "zap", &["mage"]), "one melee attack against mage");
    says(step_events(&mut state, walk(None, RangeBand::Near)), "it can't move");
    says(step_events(&mut state, StepRequest::end_turn()), "must attack mage");
    act(&mut state, "ogre", "smash", &["mage"]).unwrap();
    says(act(&mut state, "ogre", "smash", &["mage"]), "already made its one attack");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
}

#[test]
fn attack_random_with_nothing_in_reach_draws_no_target() {
    let (mut state, _) = confused(Some("attack_random"), false);
    assert_eq!(state.turn_behavior.as_ref().unwrap().target, None);
    says(act(&mut state, "ogre", "smash", &["mage"]), "no creature is in reach");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
}

#[test]
fn losing_the_effect_mid_turn_lifts_the_behavior() {
    let (mut state, _) = confused(Some("nothing"), true);
    state.active_modifiers.clear();
    assert!(turn_behavior(&state, "ogre").is_none());
    assert_eq!(crate::digest::digest(&state, false)["turn_behavior"]["note"], "the effect ended");
    act(&mut state, "ogre", "flick", &["mage"]).unwrap();
}

#[test]
fn a_creature_that_cannot_act_rolls_no_die() {
    let (mut state, _) = confused(Some("nothing"), false);
    step_events(&mut state, StepRequest::end_turn()).unwrap();
    state.combatants[1].conditions.push(condition_from(Condition::Stunned, "mage"));
    let events = step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(!events.iter().any(|e| e.kind == "behavior"));
    assert_eq!(state.turn_behavior.as_ref().unwrap().die, None);
}

#[test]
fn each_face_of_the_confusion_table_sets_its_row() {
    let (mut state, _) = confused(None, true);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..80 {
        let set = state.turn_behavior.clone().unwrap();
        let row = set.row.unwrap();
        assert!((row.from..=row.to).contains(&set.die.unwrap()));
        seen.insert(row.from);
        if row.from == 1 && !state.combatants[1].engagement.is_empty() {
            step_events(&mut state, walk(None, RangeBand::Near)).unwrap();
        } else if set.target.is_some() {
            act(&mut state, "ogre", "smash", &["mage"]).unwrap();
        }
        step_events(&mut state, StepRequest::end_turn()).unwrap();
        state.combatants[0].hp = 40;
        step_events(&mut state, StepRequest::end_turn()).unwrap();
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [1, 2, 7, 9]);
}

#[test]
fn a_table_whose_rows_miss_a_face_is_refused() {
    let target: ModifierTarget = serde_json::from_value(serde_json::json!({"behavior_table": {"die": 10, "rows": [{"from": 1, "to": 9, "behavior": "nothing"}]}})).unwrap();
    assert!(crate::effect::check_die_target(&target, &ModifierChange::None).is_err());
}
