use super::*;

const DBF: &str = "delayed-blast-fireball";

fn folded_caster() -> EncounterState {
    let mut mage = slotted_caster(DBF, Some(7));
    mage.actions.push(ability("haste", vec![Effect::Cast(cast("haste", Some(3)))], None));
    test_encounter(
        vec![mage, test_stat_block("other", "Other", 400, 12)],
        vec![test_combatant("mage", "mage", 400, "ally"), test_combatant("other", "other", 400, "enemy")],
    )
}

#[test]
fn casting_a_folded_spell_ends_the_casters_prior_concentration() {
    let mut state = folded_caster();
    act(&mut state, "mage", "haste", &["mage"]).unwrap();
    assert_eq!(speed_of(&state, "mage"), 60);
    end_turn(&mut state);
    end_turn(&mut state);
    let events = act(&mut state, "mage", DBF, &["other"]).unwrap();
    assert!(events.iter().any(|e| e.message == "mage loses concentration"), "{events:?}");
    assert_eq!(state.combatants[0].concentration.as_deref(), Some(DBF));
    assert!(state.active_modifiers.iter().all(|m| m.source_ability.as_deref() != Some("haste")));
}

#[test]
fn a_failed_concentration_save_on_the_empty_hold_ends_nothing_else() {
    let mut state = folded_caster();
    state.combatants[1].conditions.push(sourced(Condition::Blinded, Some("mage")));
    act(&mut state, "mage", DBF, &["other"]).unwrap();
    let blinds = |state: &EncounterState| state.combatants[1].conditions.iter().filter(|c| c.condition == Condition::Blinded).count();
    let modifiers = state.active_modifiers.len();
    let mut events = Vec::new();
    apply_damage(&mut state, &mut Stream::from_seed(1), "mage", 60, Some("other"), false, false, &mut events).unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).filter(|k| k.starts_with("concentration")).collect();
    assert_eq!(kinds, ["concentration_save", "concentration"], "{events:?}");
    assert_eq!(state.combatants[0].concentration, None);
    assert_eq!((blinds(&state), state.active_modifiers.len()), (1, modifiers));
    assert!(state.zones.is_empty() && state.pending_delayed.is_empty());
}
