use super::*;
use crate::rules_vintage::RulesVintage;
use crate::tactics::{choose, fallback, PolicyConstants, Section};
use RangeBand::{Engaged, Far, Near};

fn band(state: &mut EncounterState, x: usize, y: usize, band: RangeBand) {
    let (a, b) = (state.combatants[x].id.clone(), state.combatants[y].id.clone());
    set_band(state, x, &a, &b, band).unwrap();
}

/// `a` (ally) faces `b` and `c`, all near, and is Frightened of each of `sources`.
fn scared(sources: &[Option<&str>]) -> EncounterState {
    let blocks = ["a", "b", "c"].map(|id| test_stat_block(id, id, 20, 10)).to_vec();
    let mut state = test_encounter(blocks, vec![test_combatant("a", "a", 20, "ally"), test_combatant("b", "b", 20, "enemy"), test_combatant("c", "c", 20, "enemy")]);
    for (x, y) in [(0, 1), (0, 2), (1, 2)] {
        band(&mut state, x, y, Near);
    }
    state.settings.rules_vintage = RulesVintage::FearApproach;
    state.combatants[0].conditions = sources.iter().map(|s| sourced(Condition::Frightened, *s)).collect();
    state
}

fn walk(state: &mut EncounterState, actor: &str, target: Option<&str>, band: RangeBand) -> Result<Vec<EngineEvent>, EngineError> {
    let request = StepRequest::Move { actor_id: actor.into(), target_id: target.map(Into::into), band, feet: 60, opportunity: vec![], declined: vec![] };
    step_events(state, request)
}

fn refusal(state: &mut EncounterState, target: Option<&str>, to: RangeBand) -> String {
    let before = serde_json::to_value(&*state).unwrap();
    let error = walk(state, "a", target, to).unwrap_err().to_string();
    assert_eq!(serde_json::to_value(&*state).unwrap(), before, "a refused move changes nothing");
    error
}

#[test]
fn each_nearer_band_to_the_source_is_refused() {
    for (from, to) in [(Near, Engaged), (Far, Near), (Far, Engaged)] {
        let mut state = scared(&[Some("b")]);
        band(&mut state, 0, 1, from);
        let error = refusal(&mut state, Some("b"), to);
        assert!(error.contains("Frightened of b") && error.contains("--target") && error.contains("override"), "{error}");
    }
}

#[test]
fn moves_that_bring_it_no_nearer_are_legal() {
    for (from, to) in [(Engaged, Engaged), (Engaged, Near), (Engaged, Far), (Near, Near), (Near, Far), (Far, Far)] {
        let mut state = scared(&[Some("b")]);
        band(&mut state, 0, 1, from);
        walk(&mut state, "a", Some("b"), to).unwrap();
    }
    // Engaging a creature that is itself engaged with the source.
    let mut state = scared(&[Some("b")]);
    band(&mut state, 1, 2, Engaged);
    walk(&mut state, "a", Some("c"), Engaged).unwrap();
    // The source coming to the creature.
    let mut state = scared(&[Some("b")]);
    walk(&mut state, "b", Some("a"), Engaged).unwrap();
}

#[test]
fn an_engagement_held_on_one_side_reads_as_engaged_and_a_missing_band_as_near() {
    let mut state = scared(&[Some("b")]);
    state.combatants[1].engagement.push("a".into());
    walk(&mut state, "a", Some("b"), Engaged).unwrap();
    let mut state = scared(&[Some("b")]);
    state.combatants[0].ranges.clear();
    state.combatants[1].ranges.clear();
    refusal(&mut state, Some("b"), Engaged);
}

#[test]
fn an_untargeted_move_is_refused_whole_when_one_source_is_far() {
    let mut state = scared(&[Some("b")]);
    band(&mut state, 0, 1, Far);
    refusal(&mut state, None, Near);
    let mut state = scared(&[Some("b")]);
    walk(&mut state, "a", None, Near).unwrap();
    let mut state = scared(&[Some("b"), Some("c")]);
    band(&mut state, 0, 2, Far);
    assert!(refusal(&mut state, None, Near).contains("Frightened of c"));
}

#[test]
fn each_instance_bars_its_own_source_dead_or_unseen() {
    let mut state = scared(&[Some("b"), Some("c")]);
    refusal(&mut state, Some("b"), Engaged);
    refusal(&mut state, Some("c"), Engaged);
    for hide in [
        |c: &mut Combatant| c.end_state = EndState::Dead,
        |c: &mut Combatant| c.conditions.push(sourced(Condition::Invisible, None)),
    ] {
        let mut state = scared(&[Some("b")]);
        hide(&mut state.combatants[1]);
        refusal(&mut state, Some("b"), Engaged);
    }
    let mut state = scared(&[Some("gone")]);
    walk(&mut state, "a", Some("b"), Engaged).unwrap();
}

#[test]
fn a_fear_with_no_source_bars_nothing_and_logs_an_assumption_when_the_move_closes() {
    let mut state = scared(&[None]);
    let events = walk(&mut state, "a", Some("b"), Engaged).unwrap();
    assert!(events.iter().any(|e| e.kind == "assumption" && e.message.starts_with("ASSUMPTION a is Frightened")), "{events:?}");
    let events = walk(&mut state, "a", Some("b"), Near).unwrap();
    assert!(events.iter().all(|e| e.kind != "assumption"), "{events:?}");
}

#[test]
fn a_refused_move_opens_no_reaction_window_and_makes_no_opportunity_attack() {
    let mut state = scared(&[Some("b")]);
    state.stat_blocks[2].stat_block.actions.push(weapon("claw", 100, 3, None, None));
    band(&mut state, 0, 2, Engaged);
    band(&mut state, 0, 1, Far);
    refusal(&mut state, None, Near);
    assert!(state.pending.is_none());
}

#[test]
fn a_forced_pull_still_brings_the_creature_to_its_source() {
    let mut state = scared(&[Some("b")]);
    band(&mut state, 0, 1, Far);
    apply_forced_move(&mut state, "b", "a", 40, "pull", &mut vec![]).unwrap();
    assert_eq!(state.combatants[0].ranges["b"], Engaged);
}

#[test]
fn a_move_then_attack_at_an_unengaged_source_is_refused_before_anything_is_spent() {
    let charge = || ability("charge", vec![fx(serde_json::json!({"move_then_attack": {"attack_id": "claw", "move_feet": 15}}))], Some(Usage::PerDay { uses: 1, group: None }));
    let mut state = scared(&[Some("b")]);
    state.stat_blocks[0].stat_block.actions = vec![weapon("claw", 100, 3, None, None), charge()];
    let before = serde_json::to_value(&state).unwrap();
    let error = act(&mut state, "a", "charge", &["b"]).unwrap_err().to_string();
    assert!(error.contains("Frightened of b"), "{error}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
    band(&mut state, 0, 1, Engaged);
    act(&mut state, "a", "charge", &["b"]).unwrap();
}

#[test]
fn below_the_fear_approach_vintage_the_move_goes_as_it_did_before_the_rule() {
    for source in [Some("b"), None] {
        let run = |sources: &[Option<&str>]| {
            let mut state = scared(sources);
            state.settings.rules_vintage = RulesVintage::FearApproach.before();
            let events = walk(&mut state, "a", Some("b"), Engaged).unwrap();
            state.combatants[0].conditions.clear();
            (serde_json::to_value(events).unwrap(), state.game_hash())
        };
        assert_eq!(run(&[source]), run(&[]), "{source:?}");
    }
}

fn melee_only(sources: &[Option<&str>]) -> EncounterState {
    let mut state = scared(sources);
    state.stat_blocks[0].stat_block.actions.push(weapon("claw", 100, 3, None, None));
    state.active_turn = Some("a".into());
    state
}

#[test]
fn batch_takes_a_melee_creature_to_the_next_opponent() {
    let state = melee_only(&[Some("b")]);
    let plan = choose(&state, "a", Section::Action, &PolicyConstants::default()).expect("a plan against c");
    assert_eq!(plan.targets, ["c"]);
    assert_eq!(plan.movement[0].target_id, "c");
}

#[test]
fn batch_keeps_a_melee_creature_put_against_a_lone_source() {
    let mut state = melee_only(&[Some("b")]);
    state.combatants.truncate(2);
    assert!(choose(&state, "a", Section::Action, &PolicyConstants::default()).is_none());
    assert!(fallback(&state, "a", &PolicyConstants::default()).movement.is_empty());
}

#[test]
fn batch_closes_on_the_next_opponent_when_no_plan_reaches() {
    let mut state = scared(&[Some("b")]);
    band(&mut state, 0, 1, Far);
    band(&mut state, 0, 2, Far);
    let moves = fallback(&state, "a", &PolicyConstants::default()).movement;
    assert_eq!((moves[0].target_id.as_str(), moves[0].band), ("c", Near));
}

#[test]
fn batch_still_shoots_the_source() {
    let mut state = scared(&[Some("b"), Some("c")]);
    state.stat_blocks[0].stat_block.actions.push(weapon("bow", 100, 3, Some((80, 320)), None));
    let plan = choose(&state, "a", Section::Action, &PolicyConstants::default()).expect("a ranged plan");
    assert!(plan.movement.is_empty());
}

fn charge_in_multiattack(steps: serde_json::Value, ranged: (u32, u32)) -> EncounterState {
    let charge = ability("charge", vec![fx(serde_json::json!({"move_then_attack": {"attack_id": "claw", "move_feet": 15}}))], None);
    let multi = ability("multi", vec![fx(serde_json::json!({"multiattack": {"steps": steps}}))], None);
    let mut state = scared(&[Some("b")]);
    state.stat_blocks[0].stat_block.actions = vec![weapon("claw", 100, 3, None, None), weapon("bow", 100, 3, Some(ranged), None), charge, multi];
    state.active_turn = Some("a".into());
    state
}

#[test]
fn a_move_then_attack_inside_a_multiattack_is_refused_before_anything_rolls() {
    let steps = serde_json::json!([{"action": {"action_id": "bow", "count": 1}}, {"action": {"action_id": "charge", "count": 1}}]);
    let mut state = charge_in_multiattack(steps, (80, 320));
    let before = serde_json::to_value(&state).unwrap();
    let error = act(&mut state, "a", "multi", &["b"]).unwrap_err().to_string();
    assert!(error.contains("Frightened of b"), "{error}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);

    let plan = choose(&state, "a", Section::Action, &PolicyConstants::default()).expect("a plan against c");
    assert_eq!(plan.targets, ["c"]);
}

#[test]
fn the_planner_does_not_step_out_and_charge_back_at_a_source_of_fear() {
    let steps = serde_json::json!([{"action": {"action_id": "bow", "count": 1}}, {"action": {"action_id": "charge", "count": 1}}]);
    let mut state = charge_in_multiattack(steps, (80, 320));
    state.combatants.truncate(2);
    band(&mut state, 0, 1, Engaged);
    let plan = choose(&state, "a", Section::Action, &PolicyConstants::default()).expect("a plan against b");
    assert!(plan.movement.is_empty(), "{:?}", plan.movement);
}
