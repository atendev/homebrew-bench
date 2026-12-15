//! Sealed-off enclosures (ADR 0029).
use super::*;
use crate::effect::{Seal, SealOrigin};
use crate::engine::seal as sealing;
use crate::stat_block::Size;

fn party() -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("wizard", "Wizard", 30, 12), test_stat_block("ogre", "Ogre", 59, 11)],
        vec![
            test_combatant("ogre", "ogre", 59, "enemy"),
            test_combatant("brute", "ogre", 59, "enemy"),
            test_combatant("wizard", "wizard", 30, "ally"),
            test_combatant("cleric", "wizard", 30, "ally"),
        ],
    );
    state.initiative_order = vec!["ogre".into(), "brute".into(), "wizard".into(), "cleric".into()];
    state.initiative_rolls = HashMap::from([("ogre".into(), 15), ("brute".into(), 14), ("wizard".into(), 12), ("cleric".into(), 8)]);
    for (a, b) in [("ogre", "wizard"), ("ogre", "cleric"), ("brute", "cleric"), ("ogre", "brute")] {
        engage(&mut state, a, b);
    }
    state
}

fn engage(state: &mut EncounterState, a: &str, b: &str) {
    state.combatants.iter_mut().find(|c| c.id == a).unwrap().engagement.push(b.into());
    state.combatants.iter_mut().find(|c| c.id == b).unwrap().engagement.push(a.into());
}

fn cast_seal(duration: Option<crate::effect::Duration>, size_max: Option<Size>, cast: u32) -> Seal {
    Seal { size_max, duration, origin: SealOrigin { spell_id: "sphere".into(), level: 4, concentration: true, cast } }
}

fn put(state: &mut EncounterState, seal: &Seal, targets: &[&str]) -> Vec<EngineEvent> {
    let ids: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    resolve_effect(state, &mut stream, "wizard", Effect::Seal(seal.clone()), &ids, &mut events).unwrap();
    state.rng = stream.state();
    events
}

fn combatant<'a>(state: &'a EncounterState, id: &str) -> &'a Combatant {
    state.combatants.iter().find(|c| c.id == id).unwrap()
}

#[test]
fn a_sealed_creature_is_across_from_everyone_outside_and_not_from_itself() {
    let mut state = party();
    assert!(!sealing::across(&state, "ogre", "wizard"));
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    assert!(sealing::across(&state, "ogre", "wizard"));
    assert!(sealing::across(&state, "wizard", "ogre"));
    assert!(sealing::across(&state, "ogre", "brute"));
    assert!(!sealing::across(&state, "ogre", "ogre"));
    assert!(!sealing::across(&state, "wizard", "cleric"));
}

#[test]
fn members_of_one_cast_share_an_enclosure_and_a_second_cast_makes_another() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre", "brute"]);
    assert!(!sealing::across(&state, "ogre", "brute"));
    assert_eq!(state.seals.len(), 1);
    put(&mut state, &cast_seal(None, None, 2), &["cleric"]);
    assert_eq!(state.seals.len(), 2);
    assert!(sealing::across(&state, "cleric", "ogre"));
}

#[test]
fn sealing_clears_engagement_with_outsiders_but_keeps_it_inside() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre", "brute"]);
    assert!(combatant(&state, "ogre").engagement.iter().all(|e| e == "brute"));
    assert!(combatant(&state, "ogre").engagement.contains(&"brute".to_string()));
    assert!(combatant(&state, "wizard").engagement.is_empty());
    assert!(combatant(&state, "cleric").engagement.is_empty());
}

#[test]
fn the_refusal_names_the_seal_and_the_casters_spell() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    let said = sealing::refusal(&state, "cleric", "ogre").unwrap();
    assert_eq!(said, "ogre is sealed off by wizard's sphere; nothing crosses the seal");
    assert!(sealing::refusal(&state, "cleric", "wizard").is_none());
    assert_eq!(sealing::refuse_any(&state, "cleric", &["wizard".into(), "ogre".into()]).unwrap(), said);
}

#[test]
fn the_size_limit_skips_a_larger_creature_and_logs_it() {
    let mut state = party();
    state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap().stat_block.size = Size::Large;
    let events = put(&mut state, &cast_seal(None, Some(Size::Medium), 1), &["ogre", "cleric"]);
    assert!(!sealing::is_sealed(&state, "ogre"));
    assert!(sealing::is_sealed(&state, "cleric"));
    assert!(events.iter().any(|e| e.kind == "seal_skip"));
    assert!(sealing::across(&state, "cleric", "wizard"));
}

#[test]
fn a_creature_already_sealed_by_another_cast_stays_where_it_is() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    let events = put(&mut state, &cast_seal(None, None, 2), &["ogre"]);
    assert_eq!(state.seals.len(), 1);
    assert!(events.iter().any(|e| e.kind == "seal_skip"));
}

#[test]
fn losing_concentration_ends_the_seal_and_puts_members_near_and_unengaged() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    end_held(&mut state, &mut stream, "wizard", &mut events).unwrap();
    assert!(state.seals.is_empty());
    assert!(events.iter().any(|e| e.kind == "seal_end"));
    assert!(!sealing::across(&state, "ogre", "wizard"));
    let ogre = combatant(&state, "ogre");
    assert!(ogre.engagement.is_empty());
    assert_eq!(ogre.ranges["wizard"], RangeBand::Near);
    assert_eq!(ogre.ranges["cleric"], RangeBand::Near);
    assert_eq!(combatant(&state, "wizard").ranges["ogre"], RangeBand::Near);
    assert_eq!(ogre.ranges["brute"], RangeBand::Near, "near to every other combatant, allies too");
}

#[test]
fn losing_concentration_ends_a_timed_seal_of_a_concentration_spell_too() {
    let mut state = party();
    put(&mut state, &cast_seal(Some(crate::effect::Duration::Rounds(5)), None, 1), &["ogre"]);
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    end_held(&mut state, &mut stream, "wizard", &mut events).unwrap();
    assert!(state.seals.is_empty(), "the spell is gone, so its seal is");
    assert!(events.iter().any(|e| e.kind == "seal_end"));
}

#[test]
fn a_timed_seal_ends_when_its_rounds_run_out_and_a_held_one_does_not() {
    let mut state = party();
    put(&mut state, &cast_seal(Some(crate::effect::Duration::Rounds(2)), None, 1), &["ogre"]);
    put(&mut state, &cast_seal(None, None, 2), &["brute"]);
    let mut events = vec![];
    sealing::tick_round(&mut state, &mut events);
    assert_eq!(state.seals.len(), 2);
    sealing::tick_round(&mut state, &mut events);
    assert_eq!(state.seals.len(), 1);
    assert_eq!(state.seals[0].members, ["brute"]);
}

#[test]
fn a_seal_drops_the_creature_from_outside_zone_rosters() {
    let mut state = party();
    state.zones.push(crate::encounter::ZoneInstance {
        id: "zone-1".into(),
        spell_id: "storm".into(),
        source: "wizard".into(),
        level: 3,
        zone: serde_json::from_value(serde_json::json!({"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["appear"],
            "effect": {"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": false, "damage": [{"dice": "1d6", "type": "cold"}]}}})).unwrap(),
        concentration: true,
        members: vec!["ogre".into(), "brute".into()],
        fill: vec![],
        added: vec![],
        removed: vec![],
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
    });
    put(&mut state, &cast_seal(None, None, 2), &["ogre"]);
    assert_eq!(state.zones[0].members, ["brute"]);
}

#[test]
fn a_dead_member_leaves_and_an_empty_enclosure_ends() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre", "brute"]);
    state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap().end_state = EndState::Dead;
    let mut events = vec![];
    sealing::prune(&mut state, &mut events);
    assert_eq!(state.seals[0].members, ["brute"]);
    state.combatants.iter_mut().find(|c| c.id == "brute").unwrap().end_state = EndState::Dead;
    sealing::prune(&mut state, &mut events);
    assert!(state.seals.is_empty());
    assert!(events.iter().any(|e| e.kind == "seal_end"));
}

fn refused(state: &EncounterState, actor: &str, targets: &[&str]) -> Option<String> {
    let ids: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    let i = index_of(state, actor).unwrap();
    match action_refusal(state, i, &[], &ids) {
        Err(EngineError::Illegal(m)) => Some(m),
        _ => None,
    }
}

#[test]
fn an_action_across_a_seal_is_refused_in_both_directions() {
    let mut state = party();
    assert_eq!(refused(&state, "wizard", &["ogre"]), None);
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    assert!(refused(&state, "wizard", &["ogre"]).unwrap().contains("sealed off"));
    assert!(refused(&state, "ogre", &["cleric"]).unwrap().contains("sealed off"));
    assert_eq!(refused(&state, "wizard", &["cleric", "brute"]), None);
    assert_eq!(refused(&state, "ogre", &["ogre"]), None);
}

#[test]
fn a_reaction_against_a_caster_across_a_seal_is_refused() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    let reaction: crate::stat_block::AbilityEntry = serde_json::from_value(serde_json::json!({"id": "counter", "name": "Counter", "effects": []})).unwrap();
    let refusal = reaction_refusal(&state, "wizard", &reaction, &["ogre".to_string()]);
    assert!(matches!(refusal, Err(EngineError::Illegal(m)) if m.contains("sealed off")));
}

#[test]
fn a_counterspell_window_is_not_offered_across_a_seal() {
    let mut state = counter_encounter(40, true);
    assert_eq!(spell_cast_windows(&state, 0, "fireball", 3, &["other".to_string()], None).len(), 1);
    let seal = cast_seal(None, None, 1);
    let mut events = vec![];
    let mut stream = Stream::from_state(state.rng.clone());
    resolve_effect(&mut state, &mut stream, "mage", Effect::Seal(seal), &["warlock".to_string()], &mut events).unwrap();
    assert!(spell_cast_windows(&state, 0, "fireball", 3, &["other".to_string()], None).is_empty());
}

#[test]
fn an_opportunity_attack_is_not_eligible_across_a_seal() {
    let mut state = party();
    assert!(opportunity_eligibility(&state, 0, 2).is_ok());
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    assert!(opportunity_eligibility(&state, 0, 2).is_err());
    assert!(opportunity_eligibility(&state, 2, 0).is_err());
}

#[test]
fn a_move_toward_a_creature_across_a_seal_is_refused_and_an_open_move_skips_it() {
    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    let err = move_combatant(&mut state, "wizard", Some("ogre"), RangeBand::Near, 30, &[], &[]).unwrap_err();
    assert!(matches!(err, EngineError::Illegal(m) if m.contains("sealed off")));
    move_combatant(&mut state, "wizard", None, RangeBand::Far, 60, &[], &[]).unwrap();
    assert_ne!(combatant(&state, "wizard").ranges.get("ogre"), Some(&RangeBand::Far));
    assert_eq!(combatant(&state, "wizard").ranges.get("brute"), Some(&RangeBand::Far));
}

#[test]
fn an_aura_reads_nobody_across_a_seal() {
    let mut state = party();
    state.zones.push(crate::encounter::ZoneInstance {
        id: "zone-1".into(),
        spell_id: "aura".into(),
        source: "wizard".into(),
        level: 3,
        zone: serde_json::from_value(serde_json::json!({"area": {"sphere": {"radius": 10}}, "origin": "self_", "on": ["enter"],
            "effect": {"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": false, "damage": [{"dice": "1d6", "type": "cold"}]}}})).unwrap(),
        concentration: true,
        members: vec![],
        fill: vec![],
        added: vec![],
        removed: vec![],
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
    });
    state.combatants.iter_mut().find(|c| c.id == "wizard").unwrap().ranges.insert("ogre".into(), RangeBand::Engaged);
    let (before, _) = zone::read_aura(&state, &state.zones[0]);
    assert!(before.contains(&"ogre".to_string()));
    put(&mut state, &cast_seal(None, None, 2), &["ogre"]);
    state.combatants.iter_mut().find(|c| c.id == "wizard").unwrap().ranges.insert("ogre".into(), RangeBand::Engaged);
    let (after, fill) = zone::read_aura(&state, &state.zones[0]);
    assert!(!after.contains(&"ogre".to_string()) && !fill.contains(&"ogre".to_string()));
}

fn placed_zone(state: &mut EncounterState) {
    state.zones.push(crate::encounter::ZoneInstance {
        id: "zone-1".into(),
        spell_id: "storm".into(),
        source: "wizard".into(),
        level: 3,
        zone: serde_json::from_value(serde_json::json!({"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["enter"],
            "effect": {"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": false, "damage": [{"dice": "1d6", "type": "cold"}]}}})).unwrap(),
        concentration: true,
        members: vec![],
        fill: vec![],
        added: vec![],
        removed: vec![],
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
    });
}

#[test]
fn a_zone_does_not_fire_on_a_creature_across_a_seal_and_it_cannot_join() {
    let mut state = party();
    placed_zone(&mut state);
    put(&mut state, &cast_seal(None, None, 2), &["ogre"]);
    let err = zone::command(&mut state, "zone-1", "ogre", true).unwrap_err();
    assert!(matches!(err, EngineError::Illegal(m) if m.contains("sealed off")));
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    zone::fire(&mut state, &mut stream, "zone-1", "ogre", crate::effect::ZoneMoment::Enter, &mut events).unwrap();
    assert!(events.is_empty());
}

fn pending_on(state: &mut EncounterState, bearer: &str) {
    state.pending_delayed.push(crate::encounter::PendingDelayed {
        spell_id: "bomb".into(),
        source: "wizard".into(),
        bearer: bearer.into(),
        level: 3,
        clock: crate::effect::Duration::UntilEndOfTurn,
        effect: serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": false, "damage": [{"dice": "1d6", "type": "cold"}]}})).unwrap(),
        concentration: false,
        fallback_round: 1,
    });
}

#[test]
fn a_delayed_effect_across_a_seal_does_not_land_and_reach_skips_sealed_creatures() {
    let mut open = party();
    pending_on(&mut open, "ogre");
    let mut events = vec![];
    delayed::end_of_turn(&mut open, "ogre", &mut events).unwrap();
    assert!(events.iter().any(|e| e.kind == "delayed_effect"));

    let mut state = party();
    put(&mut state, &cast_seal(None, None, 1), &["ogre"]);
    pending_on(&mut state, "ogre");
    let mut events = vec![];
    delayed::end_of_turn(&mut state, "ogre", &mut events).unwrap();
    assert!(!events.iter().any(|e| e.kind == "delayed_effect"));
    assert!(events.iter().any(|e| e.kind == "seal_skip"));
    assert!(!delayed::reach(&state, "brute").contains(&"ogre".to_string()));
}
