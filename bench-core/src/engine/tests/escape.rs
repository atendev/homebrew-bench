use super::*;
use crate::effect::{ConditionEffect, Escape, SavingThrow};

fn tentacled(check: EscapeCheck, dc: EscapeDc, setup: impl FnOnce(&mut StatBlock)) -> EncounterState {
    let mut prisoner = test_stat_block("prisoner", "Prisoner", 40, 12);
    setup(&mut prisoner);
    let mut state = test_encounter(
        vec![prisoner, test_stat_block("mage", "Mage", 40, 12)],
        vec![test_combatant("prisoner", "prisoner", 40, "enemy"), test_combatant("mage", "mage", 40, "ally")],
    );
    state.combatants[0].conditions.push(ConditionInstance { magic: Default::default(),
        condition: Condition::Restrained,
        duration: Duration::Permanent,
        source: Some("mage".into()),
        ends_on_damage: false,
        started_round: 0,
        source_ability: None,
        zone: None, escape: Some(Escape { check, dc, disadvantage: false }),
        grapple: None,
    });
    state
}

fn escape_request(condition: Option<Condition>) -> StepRequest {
    StepRequest::Escape { actor_id: "prisoner".into(), target: condition.map(EscapeTarget::Condition) }
}

fn is_restrained(state: &EncounterState) -> bool {
    state.combatants[0].conditions.iter().any(|c| c.condition == Condition::Restrained)
}

#[test]
fn a_check_that_meets_the_dc_ends_the_condition_and_spends_the_action() {
    let mut state = tentacled(EscapeCheck::StrengthAthletics, EscapeDc::Fixed(1), |_| {});
    let events = step_events(&mut state, escape_request(None)).unwrap();
    assert!(!is_restrained(&state));
    assert!(state.combatants[0].action_economy.action_used);
    assert_eq!(events[0].kind, "escape");
    assert!(events[0].message.contains("succeeds to escape restrained"), "{}", events[0].message);
    assert_eq!(events[1].actor_id.as_deref(), Some("prisoner"));
    assert!(events[1].message.contains("no longer restrained"), "{}", events[1].message);
}

#[test]
fn a_check_below_the_dc_keeps_the_condition_and_still_spends_the_action() {
    let mut state = tentacled(EscapeCheck::StrengthAthletics, EscapeDc::Fixed(40), |_| {});
    let events = step_events(&mut state, escape_request(Some(Condition::Restrained))).unwrap();
    assert!(is_restrained(&state));
    assert!(state.combatants[0].action_economy.action_used);
    assert_eq!(events.len(), 1);
    assert!(events[0].message.contains("fails to escape restrained (check "), "{}", events[0].message);
    assert!(events[0].message.ends_with("against DC 40)"), "{}", events[0].message);
}

#[test]
fn an_escape_ends_only_its_own_condition() {
    let mut state = tentacled(EscapeCheck::Best, EscapeDc::Fixed(1), |_| {});
    state.combatants[0].conditions.push(ConditionInstance { magic: Default::default(),
        condition: Condition::Poisoned,
        duration: Duration::Permanent,
        source: None,
        ends_on_damage: false,
        started_round: 0,
        source_ability: None,
        zone: None, escape: None,
        grapple: None,
    });
    step_events(&mut state, escape_request(None)).unwrap();
    let left: Vec<_> = state.combatants[0].conditions.iter().map(|c| c.condition).collect();
    assert_eq!(left, vec![Condition::Poisoned]);
}

#[test]
fn escape_is_refused_without_an_escapable_condition_or_an_unused_action() {
    let mut state = tentacled(EscapeCheck::Best, EscapeDc::Fixed(1), |_| {});
    let err = step_events(&mut state, escape_request(Some(Condition::Grappled))).unwrap_err();
    assert!(err.to_string().contains("no grappled it can escape"), "{err}");
    assert!(is_restrained(&state) && !state.combatants[0].action_economy.action_used, "a refused escape spends nothing");
    state.combatants[0].action_economy.action_used = true;
    let err = step_events(&mut state, escape_request(None)).unwrap_err();
    assert!(err.to_string().contains("action already used"), "{err}");
    state.combatants[0].action_economy.action_used = false;
    state.active_turn = Some("mage".into());
    let err = step_events(&mut state, escape_request(None)).unwrap_err();
    assert!(err.to_string().contains("not the active combatant"), "{err}");
}

#[test]
fn the_check_reads_the_skills_entry_else_the_raw_ability_modifier() {
    let weak_but_trained = |block: &mut StatBlock| {
        block.ability_scores.strength = 8;
        block.ability_scores.dexterity = 14;
        block.skills.insert("Athletics".into(), 7);
    };
    let mut block = test_stat_block("x", "X", 10, 10);
    weak_but_trained(&mut block);
    assert_eq!(escape_modifier(&block, EscapeCheck::StrengthAthletics), 7, "the skills entry wins, whatever its case");
    assert_eq!(escape_modifier(&block, EscapeCheck::DexterityAcrobatics), 2, "no acrobatics entry: the raw Dexterity modifier");
    assert_eq!(escape_modifier(&block, EscapeCheck::Best), 7);
    block.skills.clear();
    assert_eq!(escape_modifier(&block, EscapeCheck::StrengthAthletics), -1);
    assert_eq!(escape_modifier(&block, EscapeCheck::Best), 2);
}

#[test]
fn a_failed_save_binds_the_spell_dc_into_the_condition_it_applies() {
    let mut state = tentacled(EscapeCheck::StrengthAthletics, EscapeDc::Fixed(1), |_| {});
    state.combatants[0].conditions.clear();
    let restrain = Effect::Condition(ConditionEffect {
        condition: Condition::Restrained,
        duration: Duration::Permanent,
        ends_on_damage: false,
        source_ability: None,
        escape: Some(Escape { check: EscapeCheck::Best, dc: EscapeDc::Spell, disadvantage: false }), while_: vec![],
    });
    let save = SavingThrow {
        ability: Ability::Str,
        dc: 99,
        half_on_success: false,
        no_damage_on_success: false,
        repeat_save: None,
        two_stage: None,
        immunity_after_success: false,
        hp_gate: None,
        creature_type_gate: None,
        creature_type_exclude: None,
        target_has: None,
        target_sees: None,
        advantage: None,
        damage: vec![],
        on_failure: vec![restrain],
        repeat_damage: vec![],
        save_count: None,
    };
    cast_effect(&mut state, "mage", Effect::SavingThrow(save), &["prisoner"]).unwrap();
    let applied = &state.combatants[0].conditions;
    assert_eq!(applied.len(), 1);
    assert_eq!(applied[0].escape, Some(Escape { check: EscapeCheck::Best, dc: EscapeDc::Fixed(99), disadvantage: false }));
}

#[test]
fn an_escape_that_takes_the_spell_dc_loads_only_under_a_saving_throw() {
    let bare = serde_json::json!({"condition": {"condition": "restrained", "duration": "permanent", "escape": {"check": "strength_athletics", "dc": "spell"}}});
    let bare: Effect = serde_json::from_value(bare).unwrap();
    assert!(bare.check_repeat_dc().unwrap_err().contains("escape"));
    let under = serde_json::json!({"saving_throw": {"ability": "str", "dc": 14, "half_on_success": false, "no_damage_on_success": false, "damage": [], "on_failure": [
        {"condition": {"condition": "restrained", "duration": "permanent", "escape": {"check": "best", "dc": "spell"}}}]}});
    let under: Effect = serde_json::from_value(under).unwrap();
    under.check_repeat_dc().unwrap();
    let fixed = serde_json::json!({"condition": {"condition": "grappled", "duration": "permanent", "escape": {"check": "best", "dc": {"fixed": 0}}}});
    let fixed: Effect = serde_json::from_value(fixed).unwrap();
    assert!(fixed.check_repeat_dc().unwrap_err().contains("1 or more"));
}
