use super::*;

fn goblin_with(change: ModifierChange, source: &str) -> EncounterState {
    let mut state = duel(|_, _| {});
    state.active_modifiers.push(borne("goblin", source, Some(source), ModifierTarget::AttacksAgainst, change));
    state
}

fn fighter_rolls(state: &EncounterState) -> RollDisposition {
    disposition(state, &state.combatants[0], &state.combatants[1], &sword())
}

#[test]
fn disadvantage_against_the_bearer_reaches_every_attack_on_it() {
    let state = goblin_with(ModifierChange::Disadvantage, "blur");
    assert_eq!(fighter_rolls(&state), RollDisposition::Disadvantage);
    assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[1], &bow()), RollDisposition::Disadvantage);
}

#[test]
fn the_bearers_own_attacks_are_not_changed() {
    let state = goblin_with(ModifierChange::Disadvantage, "blur");
    assert_eq!(disposition(&state, &state.combatants[1], &state.combatants[0], &sword()), RollDisposition::Normal);
}

#[test]
fn advantage_and_disadvantage_against_the_bearer_roll_straight() {
    let mut state = goblin_with(ModifierChange::Disadvantage, "blur");
    state.active_modifiers.push(borne("goblin", "mage", Some("curse"), ModifierTarget::AttacksAgainst, ModifierChange::Advantage));
    assert_eq!(fighter_rolls(&state), RollDisposition::Normal);
}

#[test]
fn a_modifier_borne_by_someone_else_does_not_reach_the_target() {
    let mut state = duel(|_, _| {});
    state.active_modifiers.push(borne("fighter", "blur", Some("blur"), ModifierTarget::AttacksAgainst, ModifierChange::Disadvantage));
    assert_eq!(fighter_rolls(&state), RollDisposition::Normal);
}

#[test]
fn only_advantage_and_disadvantage_fit_attacks_against() {
    for change in ["{\"add\": 2}", "\"halve\"", "{\"set\": 3}", "\"none\"", "{\"add_dice\": \"1d4\"}"] {
        let json = format!(r#"{{"timed_modifier": {{"target": {{"attacks_against": null}}, "change": {change}, "duration": {{"concentration": null}}}}}}"#);
        let effect: Effect = serde_json::from_str(&json).unwrap();
        let err = effect.check_dice().expect_err(&json);
        assert!(err.contains("attacks_against"), "{err}");
    }
    for change in ["\"advantage\"", "\"disadvantage\""] {
        let json = format!(r#"{{"timed_modifier": {{"target": {{"attacks_against": null}}, "change": {change}, "duration": {{"concentration": null}}}}}}"#);
        serde_json::from_str::<Effect>(&json).unwrap().check_dice().unwrap();
    }
}
