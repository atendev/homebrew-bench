//! `source_turn_start` modifiers and the escapes a modifier carries.
use super::*;
use crate::effect::{Escape, ModifierTarget};
use serde_json::{json, Value};

fn hurts(dice: &str) -> Value {
    json!({"damage": {"dice": dice, "type": "psychic", "magical": true}})
}

fn save(on_failure: Value) -> Value {
    json!({"saving_throw": {"ability": "int", "dc": 40, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure}})
}

/// A `source_turn_start` modifier that deals 7, escaped by an Investigation check against `dc`.
fn force(dc: Value) -> Value {
    json!({"timed_modifier": {"target": "source_turn_start", "change": "none", "duration": "concentration", "source_ability": "test-force",
        "on_turn_start": [hurts("7d1")], "escape": {"check": "intelligence_investigation", "dc": dc}}})
}

fn easy() -> Value {
    json!({"fixed": 1})
}

fn hampered(source_ability: &str) -> Value {
    json!({"timed_modifier": {"target": "armor_class", "change": {"add": -1}, "duration": "concentration", "source_ability": source_ability}})
}

/// The fighter casts a concentration spell with `on_failure` on a goblin that fails the save.
fn caught(on_failure: Value) -> EncounterState {
    caught_at(crate::rules_vintage::RulesVintage::CURRENT, on_failure)
}

fn caught_at(vintage: crate::rules_vintage::RulesVintage, on_failure: Value) -> EncounterState {
    let mut state = duel(|_, c| {
        c[0].hp = 500;
        c[0].max_hp = 500;
        c[1].hp = 500;
        c[1].max_hp = 500;
    });
    state.settings.rules_vintage = vintage;
    state.homebrew_spells.push(crate::testing::homebrew_spell("test-force", 2, "action", json!({"concentration": true, "effects": [save(on_failure)]})));
    cast_effect(&mut state, "fighter", Effect::Cast(crate::effect::Cast { spell_id: "test-force".into(), slot_level: None, upcast: false }), &["goblin"]).unwrap();
    state
}

fn next_turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    let mut events = finish_turn(state).unwrap();
    events.extend(start_next_turn(state).unwrap());
    events
}

fn goblin_hp(state: &EncounterState) -> i32 {
    state.combatants[1].hp
}

fn study(state: &mut EncounterState, ability: Option<&str>) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(state, StepRequest::Escape { actor_id: "goblin".into(), target: ability.map(|a| EscapeTarget::Ability(a.into())) })
}

fn abilities_on_goblin(state: &EncounterState) -> Vec<String> {
    state.modifiers_on("goblin").filter_map(|m| m.source_ability.clone()).collect()
}

#[test]
fn it_fires_at_each_source_turn_start_and_the_target_can_study_before_the_next() {
    let mut state = caught(json!([force(easy())]));
    next_turn(&mut state);
    assert_eq!(goblin_hp(&state), 500, "nothing on the bearer's turn");
    let events = next_turn(&mut state);
    assert_eq!(goblin_hp(&state), 493);
    let fired = events.iter().find(|e| e.kind == "turn_start_effect").expect("it fires");
    assert_eq!((fired.actor_id.as_deref(), fired.target_id.as_deref()), (Some("fighter"), Some("goblin")));
    let damage = events.iter().find(|e| e.kind == "damage").unwrap();
    assert_eq!(damage.source_spell.as_deref(), Some("test-force"));

    let mut freed = caught(json!([force(easy())]));
    next_turn(&mut freed);
    study(&mut freed, None).unwrap();
    assert!(freed.combatants[1].action_economy.action_used);
    next_turn(&mut freed);
    assert_eq!(goblin_hp(&freed), 500);
}

#[test]
fn the_save_dc_is_bound_into_the_modifiers_escape() {
    let state = caught(json!([force(json!("spell"))]));
    let escape = state.active_modifiers[0].escape;
    assert_eq!(escape, Some(Escape { check: EscapeCheck::IntelligenceInvestigation, dc: EscapeDc::Fixed(40), disadvantage: false }));
}

#[test]
fn the_investigation_check_reads_the_skills_entry_else_intelligence() {
    let mut block = test_stat_block("x", "X", 10, 10);
    block.ability_scores.intelligence = 16;
    assert_eq!(escape_modifier(&block, EscapeCheck::IntelligenceInvestigation), 3);
    block.skills.insert("Investigation".into(), 7);
    assert_eq!(escape_modifier(&block, EscapeCheck::IntelligenceInvestigation), 7);
}

#[test]
fn nothing_fires_with_the_source_or_the_bearer_down_or_after_concentration_breaks() {
    for down in [0, 1] {
        let mut state = caught(json!([force(easy())]));
        next_turn(&mut state);
        state.combatants[down].end_state = EndState::Unconscious;
        let events = next_turn(&mut state);
        assert!(events.iter().all(|e| e.kind != "turn_start_effect"), "{down}: {events:?}");
    }
    let mut state = caught(json!([force(easy())]));
    next_turn(&mut state);
    end_concentration(&mut state, &["fighter".into()]).unwrap();
    next_turn(&mut state);
    assert_eq!(goblin_hp(&state), 500);
}

#[test]
fn a_source_felled_by_its_own_turn_start_damage_fires_nothing() {
    let mut state = caught(json!([force(easy())]));
    let curse = json!({"timed_modifier": {"target": "turn_start", "change": "none", "duration": {"rounds": 10}, "on_turn_start": [hurts("600d1")]}});
    cast_effect(&mut state, "goblin", serde_json::from_value(curse).unwrap(), &["fighter"]).unwrap();
    next_turn(&mut state);
    next_turn(&mut state);
    assert_ne!(state.combatants[0].end_state, EndState::Active);
    assert_eq!(goblin_hp(&state), 500);
}

#[test]
fn a_success_ends_the_siblings_and_leaves_another_ability() {
    let mut state = caught(json!([force(easy()), hampered("test-force"), {"condition": {"condition": "poisoned", "duration": "concentration", "source_ability": "test-force"}}]));
    cast_effect(&mut state, "fighter", serde_json::from_value(json!({"timed_modifier": {"target": "armor_class", "change": {"add": -1}, "duration": "permanent", "source_ability": "other"}})).unwrap(), &["goblin"]).unwrap();
    next_turn(&mut state);
    let events = study(&mut state, Some("test-force")).unwrap();
    assert_eq!(abilities_on_goblin(&state), ["other"]);
    assert!(state.combatants[1].conditions.is_empty());
    assert!(state.combatants[0].concentration.is_none(), "nothing else was held");
    assert!(events.iter().any(|e| e.kind == "condition_end"), "{events:?}");
}

#[test]
fn a_success_ends_the_conditions_an_older_vintage_recorded_no_ability_on() {
    for duration in [json!("concentration"), json!({"rounds": 10})] {
        let poisoned = json!({"condition": {"condition": "poisoned", "duration": duration.clone(), "source_ability": "test-force"}});
        let mut held = force(easy());
        held["timed_modifier"]["duration"] = duration.clone();
        let mut state = caught_at(crate::rules_vintage::RulesVintage::FlatSaveBonuses, json!([held, poisoned]));
        assert_eq!(state.combatants[1].conditions[0].source_ability, None);
        cast_effect(&mut state, "fighter", serde_json::from_value(json!({"condition": {"condition": "deafened", "duration": "permanent"}})).unwrap(), &["goblin"]).unwrap();
        next_turn(&mut state);
        study(&mut state, Some("test-force")).unwrap();
        let left: Vec<_> = state.combatants[1].conditions.iter().map(|c| c.condition).collect();
        assert_eq!(left, [Condition::Deafened], "{duration}");
        // Parts counted in rounds are not what concentration holds, so it stays.
        assert_eq!(state.combatants[0].concentration.is_none(), duration == "concentration", "{duration}");
    }
}

#[test]
fn a_success_keeps_concentration_while_something_else_is_held() {
    let mut state = caught(json!([force(easy())]));
    state.active_modifiers.push(ActiveModifier { remaining: Duration::Concentration, ..borne("fighter", "fighter", Some("other"), ModifierTarget::ArmorClass, ModifierChange::Add(1)) });
    next_turn(&mut state);
    study(&mut state, None).unwrap();
    assert!(state.combatants[0].concentration.is_some());
    assert_eq!(abilities_on_goblin(&state), Vec::<String>::new());
}

#[test]
fn an_overridden_escape_with_no_ability_is_refused() {
    let mut state = caught(json!([force(easy())]));
    state.active_modifiers[0].source_ability = None;
    next_turn(&mut state);
    let refused = study(&mut state, None).unwrap_err().to_string();
    assert!(refused.contains("nothing it can escape"), "{refused}");
}

#[test]
fn a_failed_check_spends_the_action_and_keeps_the_modifier() {
    let mut state = caught(json!([force(json!({"fixed": 40}))]));
    next_turn(&mut state);
    study(&mut state, None).unwrap();
    assert!(state.combatants[1].action_economy.action_used);
    assert_eq!(abilities_on_goblin(&state), ["test-force"]);
}

#[test]
fn an_escape_takes_conditions_first_and_an_unknown_ability_is_an_error() {
    let grab = json!({"condition": {"condition": "restrained", "duration": "permanent", "escape": {"check": "best", "dc": {"fixed": 1}}}});
    let mut state = caught(json!([force(easy())]));
    cast_effect(&mut state, "fighter", serde_json::from_value(grab).unwrap(), &["goblin"]).unwrap();
    next_turn(&mut state);
    let error = study(&mut state, Some("nothing")).unwrap_err().to_string();
    assert!(error.contains("nothing"), "{error}");
    study(&mut state, None).unwrap();
    assert!(state.combatants[1].conditions.is_empty());
    assert_eq!(abilities_on_goblin(&state), ["test-force"], "the condition's escape ends only itself");
}

#[test]
fn a_source_fires_its_own_modifiers_first_then_bearers_in_initiative_order() {
    let mut state = test_encounter(
        vec![test_stat_block("fighter", "Fighter", 500, 16), test_stat_block("goblin", "Goblin", 500, 15)],
        vec![
            test_combatant("fighter", "fighter", 500, "ally"),
            test_combatant("first", "goblin", 500, "enemy"),
            test_combatant("second", "goblin", 500, "enemy"),
        ],
    );
    let on_source = |source_ability: &str, target: &str| {
        serde_json::from_value::<Effect>(json!({"timed_modifier": {"target": target, "change": "none", "duration": {"rounds": 10}, "source_ability": source_ability, "on_turn_start": [hurts("1d1")]}})).unwrap()
    };
    cast_effect(&mut state, "fighter", on_source("late", "source_turn_start"), &["second"]).unwrap();
    cast_effect(&mut state, "fighter", on_source("early", "source_turn_start"), &["first"]).unwrap();
    cast_effect(&mut state, "first", on_source("own", "turn_start"), &["fighter"]).unwrap();
    next_turn(&mut state);
    next_turn(&mut state);
    let fired: Vec<_> = next_turn(&mut state).into_iter().filter(|e| e.kind == "turn_start_effect").filter_map(|e| e.target_id).collect();
    assert_eq!(fired, ["fighter", "first", "second"]);
}

#[test]
fn misplaced_source_turn_start_modifiers_and_modifier_escapes_are_refused() {
    let check = |value: Value| {
        let effect: Effect = serde_json::from_value(value).unwrap();
        effect.check_dice().and_then(|()| effect.check_repeat_dc())
    };
    let modifier = |target: &str, extra: Value| {
        let mut m = json!({"target": target, "change": "none", "duration": "permanent", "source_ability": "x", "on_turn_start": [hurts("1d4")]});
        m.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        json!({"timed_modifier": m})
    };
    let escape = json!({"escape": {"check": "best", "dc": {"fixed": 10}}});
    assert!(check(modifier("source_turn_start", escape.clone())).is_ok());
    assert!(check(modifier("turn_start", escape.clone())).is_ok());
    assert!(check(save(json!([force(json!("spell"))]))).is_ok());

    assert!(check(modifier("source_turn_start", json!({"on_turn_start": []}))).is_err(), "no list");
    assert!(check(modifier("source_turn_start", json!({"bearer": "self"}))).is_err());
    assert!(check(modifier("source_turn_start", json!({"on_turn_start": [modifier("source_turn_start", json!({}))]}))).is_err(), "nested");
    assert!(check(json!({"condition": {"condition": "poisoned", "duration": "permanent", "while": [{"target": "source_turn_start", "change": "none"}]}})).is_err());
    assert!(serde_json::from_value::<crate::stat_block::AbilityEntry>(json!({"id": "r", "name": "R", "effects": [{"roll_modifier": {"target": "source_turn_start", "disposition": "advantage"}}]})).is_err());

    let elsewhere = json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": "permanent", "source_ability": "x", "escape": {"check": "best", "dc": {"fixed": 10}}}});
    assert!(check(elsewhere).unwrap_err().contains("escape"));
    let unnamed = json!({"timed_modifier": {"target": "turn_start", "change": "none", "duration": "permanent", "on_turn_start": [hurts("1d4")], "escape": {"check": "best", "dc": {"fixed": 10}}}});
    assert!(check(unnamed).unwrap_err().contains("source_ability"));
    assert!(check(force(json!("spell"))).unwrap_err().contains("dc spell"));
    assert!(check(force(json!({"fixed": 0}))).unwrap_err().contains("1 or more"));
    let restrain = json!({"condition": {"condition": "restrained", "duration": "permanent", "escape": {"check": "best", "dc": "spell"}}});
    assert!(check(save(json!([force(json!("spell")), restrain]))).unwrap_err().contains("one escape"));
}
