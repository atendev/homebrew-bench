use super::*;
use crate::summon::{Inputs, Summon, SummonCommand};
use serde_json::json;

fn summon_effect(count: serde_json::Value, command: SummonCommand) -> Summon {
    let block = test_stat_block("wolf", "Wolf", 11, 13);
    Summon { count, command, stat_block: serde_json::to_value(block).unwrap(), spell_id: "conjure".into() }
}

fn party() -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("druid", "Druid", 30, 12), test_stat_block("ogre", "Ogre", 59, 11)],
        vec![
            test_combatant("ogre", "ogre", 59, "enemy"),
            test_combatant("druid", "druid", 30, "ally"),
            test_combatant("cleric", "druid", 30, "ally"),
        ],
    );
    state.initiative_order = vec!["ogre".into(), "druid".into(), "cleric".into()];
    state.initiative_rolls = HashMap::from([("ogre".into(), 15), ("druid".into(), 12), ("cleric".into(), 8)]);
    state
}

fn cast(state: &mut EncounterState, summon: Summon) -> Result<Vec<EngineEvent>, EngineError> {
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    resolve_effect(state, &mut stream, "druid", Effect::Summon(summon), &[], &mut events)?;
    state.rng = stream.state();
    Ok(events)
}

#[test]
fn a_summon_joins_the_summoners_side_right_after_it_without_an_rng_draw() {
    let mut state = party();
    let rng = state.rng.clone();
    let events = cast(&mut state, summon_effect(json!(2), SummonCommand::Free)).unwrap();
    assert_eq!(state.initiative_order, ["ogre", "druid", "wolf", "wolf-2", "cleric"]);
    assert_eq!(state.rng, rng);
    assert_eq!(state.initiative_rolls["wolf"], 12);
    assert_eq!(state.initiative_rolls["wolf-2"], 12);
    let wolf = state.combatants.iter().find(|c| c.id == "wolf-2").unwrap();
    assert_eq!(wolf.side_id, "ally");
    assert_eq!(wolf.name, "Wolf 2");
    assert_eq!(wolf.summon.as_ref().unwrap().summoner, "druid");
    assert_eq!(wolf.summon.as_ref().unwrap().spell_id, "conjure");
    assert_eq!(wolf.ranges["ogre"], RangeBand::Near);
    assert!(wolf.engagement.is_empty());
    let ogre = state.combatants.iter().find(|c| c.id == "ogre").unwrap();
    assert_eq!(ogre.ranges["wolf"], RangeBand::Near);
    assert!(events.iter().any(|e| e.kind == "summon"));
}

#[test]
fn a_second_cast_goes_after_the_summoners_existing_summons() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    assert_eq!(state.initiative_order, ["ogre", "druid", "wolf", "wolf-2", "cleric"]);
}

#[test]
fn a_cast_makes_at_most_ten_and_a_count_below_one_makes_none() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(0), SummonCommand::Free)).unwrap();
    assert_eq!(state.combatants.len(), 3);
    cast(&mut state, summon_effect(json!(12), SummonCommand::Free)).unwrap();
    assert_eq!(state.combatants.len(), 13);
}

#[test]
fn an_unresolved_formula_is_refused() {
    let mut state = party();
    let err = cast(&mut state, summon_effect(json!({"calc": "cast_level"}), SummonCommand::Free)).unwrap_err();
    assert!(err.to_string().contains("spellcasting"), "{err}");
}

#[test]
fn binding_a_cast_resolves_the_formulas_at_the_cast_level() {
    let mut druid = test_stat_block("druid", "Druid", 30, 12);
    druid.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Wis, save_dc: 14, attack_bonus: 6 });
    let _ = Inputs::LOW;
    let effect = Effect::Summon(summon_effect(json!({"calc": "cast_level - 1"}), SummonCommand::Free));
    let ctx = CastContext { save_dc: 14, attack_bonus: 6, heal_bonus: 3, dice_multiplier: 1, level: 5, proficiency_bonus: 3 };
    let Effect::Summon(bound) = bind_effect(effect, &ctx, false) else { panic!("not a summon") };
    assert_eq!(bound.count, json!(4));
}

fn hit(state: &mut EncounterState, id: &str, amount: i32) -> Vec<EngineEvent> {
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    apply_damage(state, &mut stream, id, amount, Some("ogre"), false, false, &mut events).unwrap();
    state.rng = stream.state();
    events
}

fn end_of(state: &EncounterState, id: &str) -> EndState {
    state.combatants.iter().find(|c| c.id == id).unwrap().end_state
}

#[test]
fn a_summon_at_zero_hit_points_vanishes_and_never_dies_or_falls_unconscious() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    let events = hit(&mut state, "wolf", 40);
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
    assert_eq!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().hp, 0);
    assert!(events.iter().any(|e| e.kind == "vanish"));
    assert!(!events.iter().any(|e| e.kind == "dies" || e.kind == "unconscious"));
    assert_eq!(end_of(&state, "druid"), EndState::Active);
}

#[test]
fn losing_concentration_vanishes_only_the_summons_of_that_spell() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    let mut other = summon_effect(json!(1), SummonCommand::Free);
    other.spell_id = "other".into();
    other.stat_block["id"] = json!("bat");
    cast(&mut state, other).unwrap();
    state.combatants[1].concentration = Some("conjure".into());
    let mut stream = Stream::from_state(state.rng.clone());
    break_concentration(&mut state, &mut stream, "druid", &mut vec![]).unwrap();
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
    assert_eq!(end_of(&state, "bat"), EndState::Active);
}

#[test]
fn a_dead_summoner_takes_its_summons_with_it() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(2), SummonCommand::Free)).unwrap();
    hit(&mut state, "druid", 500);
    assert_eq!(end_of(&state, "druid"), EndState::Dead);
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
    assert_eq!(end_of(&state, "wolf-2"), EndState::Vanished);
}
