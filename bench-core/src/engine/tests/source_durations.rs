//! `until_end_of_source_next_turn` and its stored form `until_end_of_source_turn` (ADR 0005).
use super::*;
use crate::rules_vintage::RulesVintage;
use crate::encounter::{ActiveModifier, ConditionInstance};

const NEXT: &str = "until_end_of_source_next_turn";
const THIS: &str = "until_end_of_source_turn";

/// Mage, ogre and imp in that initiative order, mage first to act, every setting off.
fn arena() -> EncounterState {
    crate::testing::arena(slotted_caster("linger", Some(1)), 30, &[("ogre", "Ogre"), ("imp", "Imp")], vec![])
}

fn modifier(unit: &str, source: Option<&str>, bearer: &str, on_end: serde_json::Value) -> ActiveModifier {
    let mut value = serde_json::json!({
        "target": {"armor_class": null}, "change": {"add": -2}, "remaining": unit, "bearer": bearer, "started_round": 1,
        "on_end": on_end,
    });
    if let Some(source) = source {
        value["source"] = source.into();
    }
    serde_json::from_value(value).unwrap()
}

fn condition(unit: &str, source: Option<&str>) -> ConditionInstance {
    let mut value = serde_json::json!({"condition": "blinded", "duration": unit, "started_round": 1});
    if let Some(source) = source {
        value["source"] = source.into();
    }
    serde_json::from_value(value).unwrap()
}

fn give(state: &mut EncounterState, unit: &str, source: &str, bearer: &str) {
    state.active_modifiers.push(modifier(unit, Some(source), bearer, serde_json::json!([])));
    let i = combatant_index(state, bearer);
    state.combatants[i].conditions.push(condition(unit, Some(source)));
}

fn turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    step_events(state, StepRequest::end_turn()).unwrap()
}

fn down(state: &mut EncounterState, id: &str) {
    let i = combatant_index(state, id);
    state.combatants[i].end_state = EndState::Unconscious;
    state.combatants[i].hp = 0;
}

fn holds(state: &EncounterState) -> (usize, usize) {
    (state.active_modifiers.len(), state.combatants.iter().map(|c| c.conditions.len()).sum())
}

fn unit_of(state: &EncounterState) -> String {
    serde_json::to_value(&state.active_modifiers[0].remaining).unwrap().as_str().unwrap().to_string()
}

fn lingering(effects: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": "linger", "name": "Linger", "source": "homebrew", "pasted_source": "Linger.",
        "level": 1, "casting_time": "action", "concentration": false, "effects": effects,
    })
}

#[test]
fn a_downed_sources_skipped_slot_converts_and_ends_the_unit_in_one_pass() {
    let mut state = arena();
    state.settings.rules_vintage = RulesVintage::RoundDurations;
    state.active_turn = Some("imp".into());
    down(&mut state, "mage");
    give(&mut state, NEXT, "mage", "ogre");
    state.active_modifiers.push(serde_json::from_value(serde_json::json!({
        "target": {"armor_class": null}, "change": {"add": -2}, "remaining": {"rounds": 1}, "source": "mage", "bearer": "ogre", "started_round": 1
    })).unwrap());
    assert_eq!(holds(&state), (2, 1));
    let events = turn(&mut state);
    assert_eq!(holds(&state), (0, 0), "{events:?}");
}

#[test]
fn a_downed_sources_pass_ends_the_unit_with_round_durations_off() {
    let mut state = arena();
    assert!((state.settings.rules_vintage < RulesVintage::RoundDurations) && (state.settings.rules_vintage < RulesVintage::LongDurations));
    state.active_turn = Some("imp".into());
    down(&mut state, "mage");
    give(&mut state, NEXT, "mage", "ogre");
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0));
}

#[test]
fn a_self_cast_on_the_casters_own_turn_lasts_through_the_following_turn() {
    let mut state = arena();
    state.settings.rules_vintage = RulesVintage::DelayedEffects;
    state.homebrew_spells = vec![crate::spell::SpellEffect::parse(lingering(serde_json::json!([
        {"timed_modifier": {"target": {"armor_class": null}, "change": {"add": 2}, "duration": NEXT, "bearer": "self"}}
    ])))
    .unwrap()];
    act(&mut state, "mage", "linger", &[]).unwrap();
    assert_eq!((holds(&state).0, unit_of(&state)), (1, NEXT.to_string()), "landed on the caster's own turn");
    turn(&mut state);
    turn(&mut state);
    assert_eq!(unit_of(&state), NEXT, "the turn under way when it landed does not count");
    turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("mage"));
    assert_eq!(unit_of(&state), THIS, "the caster's turn starts and converts it");
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0), "the caster's following turn ends it");
}

#[test]
fn a_reaction_cast_on_an_enemys_turn_ends_at_the_end_of_the_casters_coming_turn() {
    let mut state = arena();
    state.active_turn = Some("ogre".into());
    give(&mut state, NEXT, "mage", "ogre");
    turn(&mut state);
    assert_eq!(holds(&state), (1, 1), "the ogre's own turn end leaves it");
    turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("mage"));
    assert_eq!(unit_of(&state), THIS);
    assert_eq!(holds(&state), (1, 1));
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0));
}

#[test]
fn on_end_effects_fire_when_either_unit_ends() {
    let blind = serde_json::json!([{"condition": {"condition": "deafened", "duration": "permanent"}}]);
    let deaf = |s: &EncounterState| s.combatants[1].conditions.iter().any(|c| c.condition == Condition::Deafened);
    for (unit, downed) in [(NEXT, true), (THIS, false), (THIS, true)] {
        let mut state = arena();
        state.active_modifiers.push(modifier(unit, Some("mage"), "ogre", blind.clone()));
        if downed {
            state.active_turn = Some("imp".into());
            down(&mut state, "mage");
        }
        assert!(!deaf(&state));
        turn(&mut state);
        assert_eq!(state.active_modifiers.len(), 0, "{unit} downed {downed}");
        assert!(deaf(&state), "{unit} downed {downed}: on_end fires");
    }
}

#[test]
fn the_round_clock_fallback_covers_both_units_on_modifiers_and_conditions() {
    for unit in [NEXT, THIS] {
        for source in [None, Some("ghost")] {
            let mut state = arena();
            assert!((state.settings.rules_vintage < RulesVintage::RoundDurations) && (state.settings.rules_vintage < RulesVintage::LongDurations));
            state.active_modifiers.push(modifier(unit, source, "ogre", serde_json::json!([])));
            state.combatants[1].conditions.push(condition(unit, source));
            turn(&mut state);
            turn(&mut state);
            assert_eq!(holds(&state), (1, 1), "{unit} {source:?}: the round has not passed");
            turn(&mut state);
            assert_eq!((state.round, holds(&state)), (2, (0, 0)), "{unit} {source:?}");
        }
    }
}

#[test]
fn a_source_that_leaves_the_order_after_conversion_falls_back_to_the_round_clock() {
    let mut state = arena();
    state.active_turn = Some("ogre".into());
    give(&mut state, THIS, "mage", "ogre");
    state.initiative_order.retain(|id| id != "mage");
    turn(&mut state);
    assert_eq!(holds(&state), (1, 1));
    turn(&mut state);
    assert_eq!((state.round, holds(&state)), (2, (0, 0)));
}

#[test]
fn the_stored_form_landed_on_the_sources_own_turn_ends_at_that_turns_end() {
    let mut state = arena();
    give(&mut state, THIS, "mage", "ogre");
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0));
}

#[test]
fn a_source_downed_in_its_own_turn_still_ends_the_effect_and_a_later_pass_ends_the_stored_form() {
    let mut state = arena();
    give(&mut state, THIS, "mage", "ogre");
    down(&mut state, "mage");
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0), "the turn end of a downed source");

    let mut state = arena();
    state.active_turn = Some("imp".into());
    down(&mut state, "mage");
    give(&mut state, THIS, "mage", "ogre");
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0), "a later downed pass");
}

#[test]
fn the_active_creature_in_the_passed_list_only_converts_and_its_real_turn_end_ends_the_effect() {
    let mut state = arena();
    state.active_turn = Some("imp".into());
    give(&mut state, NEXT, "mage", "ogre");
    turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("mage"));
    assert_eq!(holds(&state), (1, 1), "the start of its turn only converts");
    assert_eq!(unit_of(&state), THIS);
    assert_eq!(state.combatants[1].conditions[0].duration.clone().into_unit(), THIS);
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0));
}

#[test]
fn a_condition_converts_and_ends_through_the_same_paths_as_a_modifier() {
    let mut state = arena();
    state.active_turn = Some("imp".into());
    state.combatants[1].conditions.push(condition(NEXT, Some("mage")));
    turn(&mut state);
    assert_eq!(state.combatants[1].conditions[0].duration.clone().into_unit(), THIS, "converts at the source's turn start");
    turn(&mut state);
    assert!(state.combatants[1].conditions.is_empty(), "ends at the source's turn end");

    let mut state = arena();
    state.active_turn = Some("imp".into());
    down(&mut state, "mage");
    state.combatants[1].conditions.push(condition(NEXT, Some("mage")));
    state.combatants[2].conditions.push(condition(THIS, Some("mage")));
    turn(&mut state);
    assert_eq!(holds(&state), (0, 0), "the downed pass ends both");
}

#[test]
fn a_state_holding_both_units_survives_a_serde_round_trip_and_plays_on_the_same() {
    let mut state = arena();
    state.active_turn = Some("ogre".into());
    give(&mut state, NEXT, "mage", "ogre");
    give(&mut state, THIS, "mage", "imp");
    let text = serde_json::to_string(&state).unwrap();
    assert!(text.contains(NEXT) && text.contains(THIS));
    let mut back: EncounterState = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_value(&back).unwrap(), serde_json::to_value(&state).unwrap());
    for _ in 0..3 {
        turn(&mut back);
        turn(&mut state);
        assert_eq!(serde_json::to_value(&back.active_modifiers).unwrap(), serde_json::to_value(&state.active_modifiers).unwrap());
    }
    assert_eq!(holds(&back), (0, 0));
}

#[test]
fn a_source_expiry_at_the_bearers_own_turn_end_runs_before_the_repeat_saves() {
    for unit in [THIS] {
        let mut state = arena();
        state.settings.rules_vintage = RulesVintage::EndOfTurnRepeatSaves;
        state.active_turn = Some("ogre".into());
        state.active_modifiers.push(modifier(unit, Some("ogre"), "ogre", serde_json::json!([])));
        let i = combatant_index(&state, "ogre");
        state.combatants[i].conditions.push(ConditionInstance { magic: Default::default(),
            condition: Condition::Restrained,
            duration: Duration::UntilSave { ability: Ability::Str, dc: None, concentration: false, on_damage: None, turn_end: true },
            source: None,
            ends_on_damage: false,
            started_round: 1,
            source_ability: None, zone: None, escape: None,
            grapple: None,
        });
        let events = turn(&mut state);
        let at = |kind: &str| events.iter().position(|e| e.kind == kind);
        let (Some(expired), Some(saved)) = (at("modifier_expire"), at("repeat_save")) else {
            panic!("{unit}: expected an expiry and a repeat save in {:?}", events.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>());
        };
        assert!(expired < saved, "{unit}: the expiry comes first");
    }
}

#[test]
fn the_spell_schema_export_lists_both_units() {
    let schema = crate::schema::schema_json::<crate::spell::SpellEffect>().unwrap();
    assert!(schema.contains(NEXT) && schema.contains(THIS), "both units are in the schema");
}

trait IntoUnit {
    fn into_unit(self) -> String;
}

impl IntoUnit for Duration {
    fn into_unit(self) -> String {
        serde_json::to_value(self).unwrap().as_str().unwrap_or_default().to_string()
    }
}

/// A `rounds: 3` effect applied in round 1 runs to round 4 on the round clock, whatever the
/// source counted before it left the order (ADR 0005).
#[test]
fn a_rounds_duration_ends_at_its_start_round_plus_n_after_the_source_leaves() {
    let mut state = arena();
    state.settings.rules_vintage = RulesVintage::RoundDurations;
    state.round = 1;
    state.active_turn = Some("imp".into());
    state.active_modifiers.push(serde_json::from_value(serde_json::json!({
        "target": {"armor_class": null}, "change": {"add": -2}, "remaining": {"rounds": 3}, "source": "mage", "bearer": "ogre", "started_round": 1
    })).unwrap());
    let ogre = combatant_index(&state, "ogre");
    state.combatants[ogre].conditions.push(serde_json::from_value(serde_json::json!({"condition": "blinded", "duration": {"rounds": 3}, "source": "mage", "started_round": 1})).unwrap());
    turn(&mut state);
    assert_eq!((state.round, state.active_turn.as_deref()), (2, Some("mage")));
    assert_eq!(holds(&state), (1, 1), "mage's slot counted one turn");
    state.initiative_order.retain(|c| c != "mage");
    state.active_turn = Some("imp".into());
    turn(&mut state);
    assert_eq!(state.round, 3);
    assert_eq!(holds(&state), (1, 1), "round 3 is before 1 + 3");
    turn(&mut state);
    turn(&mut state);
    assert_eq!(state.round, 4);
    assert_eq!(holds(&state), (0, 0), "round 4 is 1 + 3");
}
