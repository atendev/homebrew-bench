use super::*;

/// The mage gasses the prisoner: Poisoned with `while: actions none`.
fn gassed(duration: serde_json::Value, ends_on_damage: bool, immune: bool) -> EncounterState {
    let mut prisoner = test_stat_block("prisoner", "Prisoner", 40, 12);
    prisoner.actions.push(blast("jab", 1, None));
    prisoner.bonus_actions.push(blast("flick", 1, None));
    prisoner.reactions.push(blast("riposte", 1, None));
    if immune {
        prisoner.condition_immunities.push(Condition::Poisoned);
    }
    let mut mage = test_stat_block("mage", "Mage", 40, 12);
    let gas = serde_json::json!({"condition": {
        "condition": "poisoned",
        "duration": duration,
        "ends_on_damage": ends_on_damage,
        "while": [{"target": "actions", "change": "none"}],
    }});
    mage.actions.push(ability("gas", vec![fx(gas)], None));
    mage.actions.push(blast("zap", 1, None));
    let mut state = test_encounter(
        vec![prisoner, mage],
        vec![test_combatant("mage", "mage", 40, "ally"), test_combatant("prisoner", "prisoner", 40, "enemy")],
    );
    state.initiative_order = vec!["mage".into(), "prisoner".into()];
    state.active_turn = Some("mage".into());
    act(&mut state, "mage", "gas", &["prisoner"]).unwrap();
    state
}

fn end_turn(state: &mut EncounterState) {
    step_events(state, StepRequest::end_turn()).unwrap();
}

fn refused(result: Result<Vec<EngineEvent>, EngineError>) {
    let err = result.unwrap_err().to_string();
    assert!(err.contains("can't take actions"), "{err}");
}

#[test]
fn a_gassed_creature_takes_no_action_disengage_or_extra_action() {
    let mut state = gassed("permanent".into(), false, false);
    end_turn(&mut state);
    state.active_modifiers.push(ActiveModifier { magic: Default::default(),
        target: ModifierTarget::ExtraAction { only: vec![] },
        change: ModifierChange::None,
        remaining: Duration::Permanent,
        source: Some("prisoner".into()),
        bearer: None,
        source_ability: None,
        ends_on_damage: false,
        on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 0,
        while_condition: None,
    });
    refused(act(&mut state, "prisoner", "jab", &["mage"]));
    refused(step_events(&mut state, StepRequest::Disengage { actor_id: "prisoner".into(), extra: false }));
    refused(step_events(&mut state, StepRequest::Escape { actor_id: "prisoner".into(), condition: None, ability: None }));
    assert_eq!(extra_action_uses(&state, "prisoner"), None);
    assert!(!state.combatants[1].action_economy.action_used);
}

#[test]
fn the_while_modifier_leaves_with_its_condition() {
    let mut state = gassed("permanent".into(), false, false);
    assert!(no_actions(&state, "prisoner"));
    state.combatants[1].conditions.clear();
    assert!(!no_actions(&state, "prisoner"));
    end_turn(&mut state);
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn a_condition_that_expires_at_the_bearers_turn_end_takes_the_modifier_with_it() {
    let mut state = gassed("until_end_of_turn".into(), false, false);
    end_turn(&mut state);
    assert!(no_actions(&state, "prisoner"));
    end_turn(&mut state);
    assert!(!no_actions(&state, "prisoner"));
    assert!(state.active_modifiers.is_empty());
}

#[test]
fn damage_that_ends_the_condition_frees_the_creature() {
    let mut state = gassed("permanent".into(), true, false);
    assert!(no_actions(&state, "prisoner"));
    state.combatants[0].action_economy.action_used = false;
    act(&mut state, "mage", "zap", &["prisoner"]).unwrap();
    assert!(!no_actions(&state, "prisoner"));
}

#[test]
fn a_creature_immune_to_the_condition_loses_no_actions() {
    let mut state = gassed("permanent".into(), false, true);
    assert!(state.combatants[1].conditions.is_empty());
    assert!(state.active_modifiers.is_empty());
    end_turn(&mut state);
    act(&mut state, "prisoner", "jab", &["mage"]).unwrap();
}

#[test]
fn a_gassed_creature_loses_bonus_actions_but_keeps_reactions_movement_and_concentration() {
    let mut state = gassed("permanent".into(), false, false);
    state.combatants[1].concentration = Some("bless".into());
    act(&mut state, "prisoner", "riposte", &["mage"]).unwrap();
    end_turn(&mut state);
    refused(act(&mut state, "prisoner", "flick", &["mage"]));
    let walk = StepRequest::Move { actor_id: "prisoner".into(), target_id: Some("mage".into()), band: RangeBand::Engaged, feet: 30, opportunity: vec![], declined: vec![] };
    step_events(&mut state, walk).unwrap();
    assert_eq!(state.combatants[1].concentration.as_deref(), Some("bless"));
}

/// The mage casts the SRD `fear` on the prisoner, whose first save always fails.
fn feared(immune: bool) -> EncounterState {
    let mut prisoner = test_stat_block("prisoner", "Prisoner", 40, 12);
    prisoner.actions.push(blast("jab", 1, None));
    if immune {
        prisoner.condition_immunities.push(Condition::Frightened);
    }
    let mut mage = caster_block(5);
    mage.spellcasting.as_mut().unwrap().save_dc = 40;
    mage.actions.push(ability("fear", vec![Effect::Cast(cast("fear", Some(3)))], None));
    let mut state = test_encounter(
        vec![prisoner, mage],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("prisoner", "prisoner", 40, "enemy")],
    );
    state.settings = crate::encounter::EncounterSettings::current();
    state.initiative_order = vec!["mage".into(), "prisoner".into()];
    state.active_turn = Some("mage".into());
    act(&mut state, "mage", "fear", &["prisoner"]).unwrap();
    end_turn(&mut state);
    state
}

fn frightened(state: &EncounterState) -> bool {
    state.combatants[1].conditions.iter().any(|c| c.condition == Condition::Frightened)
}

#[test]
fn a_feared_creature_takes_no_action_and_stays_feared_after_a_failed_turn_end_save() {
    let mut state = feared(false);
    refused(act(&mut state, "prisoner", "jab", &["mage"]));
    let events = step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(events.iter().any(|e| e.kind == "repeat_save"), "{events:?}");
    assert!(frightened(&state));
    assert!(no_actions(&state, "prisoner"));
}

#[test]
fn a_successful_turn_end_save_frees_a_feared_creatures_action() {
    let mut state = feared(false);
    state.stat_blocks[0].stat_block.ability_scores.wisdom = 100;
    end_turn(&mut state);
    assert!(!frightened(&state));
    assert!(!no_actions(&state, "prisoner"));
    end_turn(&mut state);
    act(&mut state, "prisoner", "jab", &["mage"]).unwrap();
}

#[test]
fn losing_concentration_ends_fear_and_frees_the_action() {
    let mut state = feared(false);
    assert!(frightened(&state));
    drop_concentration(&mut state, "mage");
    assert!(!frightened(&state));
    act(&mut state, "prisoner", "jab", &["mage"]).unwrap();
}

#[test]
fn a_creature_immune_to_frightened_keeps_its_action() {
    let mut state = feared(true);
    assert!(!frightened(&state));
    act(&mut state, "prisoner", "jab", &["mage"]).unwrap();
}
