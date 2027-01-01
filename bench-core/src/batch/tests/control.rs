//! The `controlled` modifier: whose side its bearer acts for, and what batch does with it (ADR 0038).

use super::*;
use crate::batch::fight::{decided, end_turn, take_turn};
use crate::batch::log::Log;
use crate::encounter::{EncounterState, RangeBand};
use crate::engine::{ReactionAnswer, ReactionOption, ReactionWindow, StepRequest, WindowTrigger};
use crate::rules_vintage::RulesVintage;
use crate::stat_block::{AbilityEntry, Condition};
use crate::tactics::{self, PolicyConstants, Section};
use crate::testing::{test_combatant, test_encounter, test_stat_block};
use serde_json::json;

fn entry(value: serde_json::Value) -> AbilityEntry {
    serde_json::from_value(value).unwrap()
}

fn bite() -> AbilityEntry {
    entry(json!({"id": "bite", "name": "Bite", "effects": [
        {"attack": {"modifier": 20, "reach": 5, "target_count": 1, "damage": [{"dice": "1d4", "modifier": 8, "type": "piercing"}]}}
    ]}))
}

fn multiattack() -> AbilityEntry {
    entry(json!({"id": "multiattack", "name": "Multiattack", "effects": [
        {"multiattack": {"steps": [{"action": {"action_id": "bite", "count": 2}}]}}
    ]}))
}

/// Fighters on the party side and ogres on the other, each with a bite, in the order listed.
fn arena(ids: &[&str]) -> EncounterState {
    let blocks = ids
        .iter()
        .map(|id| {
            let mut block = test_stat_block(id, id, 60, 10);
            block.actions = vec![bite()];
            block
        })
        .collect();
    let combatants = ids.iter().map(|id| test_combatant(id, id, 60, if id.starts_with("fighter") { PARTY_SIDE } else { "monsters" })).collect();
    let mut state = test_encounter(blocks, combatants);
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state
}

fn at(state: &EncounterState, id: &str) -> usize {
    state.combatants.iter().position(|c| c.id == id).unwrap()
}

fn engage(state: &mut EncounterState, a: &str, b: &str) {
    let (i, j) = (at(state, a), at(state, b));
    state.combatants[i].engagement.push(b.into());
    state.combatants[j].engagement.push(a.into());
}

fn dominate(state: &mut EncounterState, bearer: &str, by: &str) {
    let i = at(state, bearer);
    state.combatants[i].conditions.push(
        serde_json::from_value(json!({"condition": Condition::Charmed, "source": by, "source_ability": "dominate-monster", "started_round": 1,
            "duration": {"until_save": {"ability": "wis", "dc": 30, "on_damage": "normal", "turn_end": false}}}))
        .unwrap(),
    );
    state.active_modifiers.push(
        serde_json::from_value(json!({"target": "controlled", "change": "none", "remaining": "permanent", "source": by, "bearer": bearer, "while_condition": "charmed"})).unwrap(),
    );
}

fn release(state: &mut EncounterState, bearer: &str, by: &str) {
    let i = at(state, bearer);
    state.combatants[i].conditions.retain(|c| c.source.as_deref() != Some(by));
}

fn turn_of(state: &mut EncounterState, id: &str) {
    state.active_turn = Some(id.into());
}

fn plan(state: &EncounterState, id: &str) -> Option<tactics::Plan> {
    tactics::choose(state, id, Section::Action, &PolicyConstants::default())
}

fn play_turn(state: &mut EncounterState, id: &str) {
    turn_of(state, id);
    take_turn(state, id, &PolicyConstants::default(), &mut Log::new(false), &mut 0);
}

fn hp(state: &EncounterState, id: &str) -> i32 {
    state.combatants[at(state, id)].hp
}

#[test]
fn a_controlled_monster_and_a_controlled_pc_each_attack_their_own_side_on_their_turn() {
    for (bearer, by, friend) in [("ogre-a", "fighter-a", "ogre-b"), ("fighter-a", "ogre-a", "fighter-b")] {
        let mut state = arena(&["fighter-a", "fighter-b", "ogre-a", "ogre-b"]);
        engage(&mut state, bearer, friend);
        engage(&mut state, bearer, by);
        dominate(&mut state, bearer, by);
        turn_of(&mut state, bearer);
        assert_eq!(plan(&state, bearer).unwrap().targets, [friend]);
        play_turn(&mut state, bearer);
        assert!(hp(&state, friend) < 60, "{bearer} should hit {friend}");
        assert_eq!(hp(&state, by), 60);
    }
}

#[test]
fn off_its_turn_a_controlled_creature_takes_no_reaction_or_legendary_action_and_draws_no_opportunity_attack() {
    let mut state = arena(&["fighter-a", "ogre-a", "ogre-b"]);
    let block = state.stat_blocks.iter_mut().find(|s| s.id == "ogre-a").unwrap();
    block.stat_block.legendary_actions = vec![bite()];
    for other in ["fighter-a", "ogre-b"] {
        engage(&mut state, "ogre-a", other);
    }
    dominate(&mut state, "ogre-a", "fighter-a");
    turn_of(&mut state, "fighter-a");
    assert!(tactics::choose(&state, "ogre-a", Section::Legendary, &PolicyConstants::default()).is_none());
    let window = |reactor: &str, mover: &str| ReactionWindow {
        reactor_id: reactor.into(),
        trigger: WindowTrigger::Opportunity { mover_id: mover.into() },
        options: vec![ReactionOption { id: "bite".into(), name: "Bite".into() }],
    };
    for (reactor, mover) in [("ogre-a", "fighter-a"), ("fighter-a", "ogre-a"), ("ogre-b", "ogre-a")] {
        let (answer, why) = tactics::decide_reaction(&state, &window(reactor, mover), &PolicyConstants::default());
        assert!(matches!(answer, ReactionAnswer::Pass), "{reactor} on {mover}: {why}");
    }
}

#[test]
fn a_multiattack_that_drops_its_target_goes_on_to_another_former_ally() {
    let mut state = arena(&["fighter-a", "ogre-a", "ogre-b", "ogre-c"]);
    let block = state.stat_blocks.iter_mut().find(|s| s.id == "ogre-a").unwrap();
    block.stat_block.actions.push(multiattack());
    for other in ["fighter-a", "ogre-b", "ogre-c"] {
        engage(&mut state, "ogre-a", other);
    }
    let b = at(&state, "ogre-b");
    state.combatants[b].hp = 1;
    state.player_dice.retarget_downed = true;
    dominate(&mut state, "ogre-a", "fighter-a");
    turn_of(&mut state, "ogre-a");
    let request = StepRequest::Action { actor_id: "ogre-a".into(), action_id: "multiattack".into(), target_ids: vec!["ogre-b".into()], slot_level: None, extra: false, choice: None };
    let events = crate::engine::step_events(&mut state, request).unwrap();
    assert!(events.iter().any(|e| e.message.starts_with("ogre-a attacks ogre-c")));
    assert_eq!(hp(&state, "fighter-a"), 60);
}

#[test]
fn a_fight_against_one_controlled_creature_ends_before_the_round_cap() {
    let mut state = arena(&["fighter-a", "ogre-a"]);
    engage(&mut state, "fighter-a", "ogre-a");
    dominate(&mut state, "ogre-a", "fighter-a");
    let constants = PolicyConstants::default();
    let (mut log, mut damage) = (Log::new(false), 0);
    while decided(&state).is_none() {
        assert!(state.round <= crate::batch::DEFAULT_MAX_ROUNDS, "the fight reached the round cap");
        let actor = state.active_turn.clone().unwrap();
        take_turn(&mut state, &actor, &constants, &mut log, &mut damage);
        end_turn(&mut state, &constants, &mut log, &mut damage).unwrap();
    }
    assert_eq!(hp(&state, "fighter-a"), 60, "a controlled creature with no former ally does nothing");
}

#[test]
fn with_no_former_ally_in_reach_it_closes_on_the_nearest() {
    let mut state = arena(&["fighter-a", "ogre-a", "ogre-b"]);
    let (a, b) = (at(&state, "ogre-a"), at(&state, "ogre-b"));
    state.combatants[a].ranges.insert("ogre-b".into(), RangeBand::Far);
    state.combatants[b].ranges.insert("ogre-a".into(), RangeBand::Far);
    dominate(&mut state, "ogre-a", "fighter-a");
    play_turn(&mut state, "ogre-a");
    assert_eq!(crate::engine::band_between(&state.combatants[a], &state.combatants[b]), RangeBand::Near);
    assert_eq!(hp(&state, "fighter-a"), 60);
}

#[test]
fn control_that_ends_mid_round_turns_the_creature_back_and_frees_its_own_side() {
    let mut state = arena(&["fighter-a", "ogre-a", "ogre-b"]);
    engage(&mut state, "ogre-a", "ogre-b");
    engage(&mut state, "ogre-a", "fighter-a");
    dominate(&mut state, "ogre-a", "fighter-a");
    turn_of(&mut state, "ogre-a");
    release(&mut state, "ogre-a", "fighter-a");
    assert_eq!(plan(&state, "ogre-a").unwrap().targets, ["fighter-a"]);
    crate::engine::release_control(&mut state);
    assert!(state.active_modifiers.is_empty());
    assert_eq!(state.combatants[at(&state, "ogre-a")].engagement, ["fighter-a"]);
    assert!(state.combatants[at(&state, "ogre-b")].engagement.is_empty());
}

#[test]
fn damage_that_breaks_the_control_frees_the_creature_in_the_same_step() {
    let mut state = arena(&["fighter-a", "ogre-a", "ogre-b"]);
    engage(&mut state, "ogre-a", "ogre-b");
    engage(&mut state, "ogre-a", "fighter-a");
    dominate(&mut state, "ogre-a", "fighter-a");
    let a = at(&state, "ogre-a");
    state.combatants[a].conditions[0] = serde_json::from_value(json!({"condition": "charmed", "source": "fighter-a", "source_ability": "dominate-monster", "started_round": 1,
        "duration": {"until_save": {"ability": "wis", "dc": -10, "on_damage": "normal", "turn_end": false}}}))
    .unwrap();
    turn_of(&mut state, "fighter-a");
    let request = StepRequest::Action { actor_id: "fighter-a".into(), action_id: "bite".into(), target_ids: vec!["ogre-a".into()], slot_level: None, extra: false, choice: None };
    crate::engine::step_events(&mut state, request).unwrap();
    assert!(state.active_modifiers.is_empty());
    assert!(state.combatants[at(&state, "ogre-b")].engagement.is_empty());
}

#[test]
fn with_no_former_ally_standing_it_does_not_spend_its_action_on_an_escape() {
    let mut state = arena(&["fighter-a", "ogre-a"]);
    let hold = serde_json::from_value(json!({
        "target": "source_turn_start", "change": "none", "remaining": "permanent", "source": "fighter-a", "bearer": "ogre-a", "source_ability": "force",
        "on_turn_start": [{"damage": {"dice": "2d1", "type": "psychic", "magical": true}}],
        "escape": {"check": "strength_athletics", "dc": {"fixed": 2}}}))
    .unwrap();
    state.active_modifiers.push(hold);
    let escape = |state: &EncounterState| tactics::choose_escape(state, "ogre-a", None, &PolicyConstants::default());
    turn_of(&mut state, "ogre-a");
    assert!(escape(&state).is_some());
    dominate(&mut state, "ogre-a", "fighter-a");
    assert!(escape(&state).is_none());
}

#[test]
fn the_newest_of_two_controllers_wins_and_the_older_one_resumes() {
    let mut state = arena(&["fighter-a", "fighter-b", "ogre-a", "ogre-b", "ogre-c"]);
    for other in ["fighter-b", "ogre-b"] {
        engage(&mut state, "ogre-a", other);
    }
    dominate(&mut state, "ogre-a", "fighter-a");
    dominate(&mut state, "ogre-a", "ogre-c");
    turn_of(&mut state, "ogre-a");
    assert_eq!(plan(&state, "ogre-a").unwrap().targets, ["fighter-b"]);
    release(&mut state, "ogre-a", "ogre-c");
    crate::engine::release_control(&mut state);
    assert_eq!(plan(&state, "ogre-a").unwrap().targets, ["ogre-b"]);
    assert_eq!(state.combatants[at(&state, "ogre-a")].engagement, ["fighter-b", "ogre-b"]);
}

#[test]
fn the_digest_names_the_controller_and_the_spell() {
    let mut state = arena(&["fighter-a", "ogre-a"]);
    dominate(&mut state, "ogre-a", "fighter-a");
    let digest = crate::digest::digest(&state, false);
    assert_eq!(digest["combatants"][1]["controlled_by"], json!({"controller": "fighter-a", "spell": "dominate-monster"}));
}

#[test]
fn dominating_a_creature_with_a_former_ally_to_hit_is_worth_more_than_its_threat_alone() {
    let control = |ids: &[&str]| {
        let mut state = arena(ids);
        let block = state.stat_blocks.iter_mut().find(|s| s.id == "fighter-a").unwrap();
        block.stat_block.actions = vec![entry(json!({"id": "dominate", "name": "Dominate", "effects": [{"saving_throw": {
            "ability": "wis", "dc": 30, "damage": [], "half_on_success": false, "no_damage_on_success": false,
            "on_failure": [{"condition": {"condition": "charmed", "duration": {"minutes": 1}, "while": [{"target": "controlled", "change": "none"}]}}]
        }}]}))];
        plan(&state, "fighter-a").unwrap().control
    };
    assert!(control(&["fighter-a", "ogre-a", "ogre-b"]) > control(&["fighter-a", "ogre-a"]) * 1.5);
}

#[test]
fn a_controlled_modifier_outside_while_is_refused() {
    let effect: crate::effect::Effect =
        serde_json::from_value(json!({"timed_modifier": {"target": "controlled", "change": "none", "duration": {"minutes": 1}, "bearer": "target"}})).unwrap();
    assert_eq!(effect.check_die_targets().unwrap_err(), "controlled belongs in a condition's while");
}
