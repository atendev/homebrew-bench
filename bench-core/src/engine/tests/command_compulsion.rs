//! Command and Compulsion as SRD entries.
use super::*;

/// The mage casts `spell` from a level 40 save DC at two foes and an ally of theirs, in the order listed.
fn arena(spell: &str, level: u8) -> EncounterState {
    let mut mage = slotted_caster(spell, Some(level));
    mage.spellcasting.as_mut().unwrap().save_dc = 40;
    let mut state = test_encounter(
        vec![mage, test_stat_block("other", "Other", 400, 12)],
        vec![
            test_combatant("mage", "mage", 30, "enemy"),
            test_combatant("other", "other", 400, "ally"),
            test_combatant("third", "other", 400, "ally"),
        ],
    );
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state.initiative_order = vec!["mage".into(), "other".into(), "third".into()];
    state.active_turn = Some("mage".into());
    state
}

fn casts(state: &mut EncounterState, spell: &str, targets: &[&str], choice: Option<&str>) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(
        state,
        StepRequest::Action {
            actor_id: "mage".into(),
            action_id: spell.into(),
            target_ids: targets.iter().map(|t| t.to_string()).collect(),
            slot_level: None,
            extra: false,
            choice: choice.map(str::to_string),
        },
    )
}

fn commanded(option: &str) -> EncounterState {
    let mut state = arena("command", 1);
    casts(&mut state, "command", &["other"], Some(option)).unwrap();
    state
}

/// What `other` carries: lost actions, Speed 0, a turn-start hook and Prone.
fn carried(state: &EncounterState) -> (bool, bool, bool, bool) {
    let held = |target: fn(&ModifierTarget) -> bool| state.active_modifiers.iter().any(|m| m.bearer.as_deref() == Some("other") && target(&m.target));
    (
        held(|t| matches!(t, ModifierTarget::Actions)),
        held(|t| matches!(t, ModifierTarget::Speed)),
        held(|t| matches!(t, ModifierTarget::TurnStart)),
        state.combatants[1].conditions.iter().any(|c| c.condition == Condition::Prone),
    )
}

#[test]
fn each_command_option_lands_what_it_says() {
    for (option, lands) in [
        ("halt", (true, true, false, false)),
        ("grovel", (true, true, true, false)),
        ("drop", (true, true, false, false)),
        ("approach", (true, false, false, false)),
        ("flee", (true, false, false, false)),
    ] {
        assert_eq!(carried(&commanded(option)), lands, "{option}");
    }
}

#[test]
fn a_command_lasts_the_targets_next_turn_only() {
    for option in ["halt", "approach"] {
        let mut state = commanded(option);
        end_turn(&mut state);
        assert!(carried(&state).0, "{option}: held during the turn");
        end_turn(&mut state);
        assert_eq!(carried(&state), (false, false, false, false), "{option}");
    }
}

#[test]
fn grovel_is_prone_from_the_targets_turn_until_its_following_turn_starts() {
    let mut state = commanded("grovel");
    assert!(!carried(&state).3, "not before the target's turn");
    end_turn(&mut state);
    assert_eq!(carried(&state), (true, true, true, true));
    end_turn(&mut state);
    assert_eq!(carried(&state), (false, false, false, true), "still Prone after the commanded turn");
    end_turn(&mut state);
    assert!(carried(&state).3, "Prone through the others' turns");
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("other"));
    assert!(!carried(&state).3, "up again as the following turn starts");
}

#[test]
fn command_takes_one_more_target_per_slot_level() {
    let targets = ["other", "third"];
    let refusal = casts(&mut arena("command", 1), "command", &targets, Some("halt")).unwrap_err().to_string();
    assert!(refusal.contains("target"), "{refusal}");
    let mut state = arena("command", 2);
    casts(&mut state, "command", &targets, Some("halt")).unwrap();
    for id in targets {
        assert!(state.active_modifiers.iter().any(|m| m.bearer.as_deref() == Some(id)), "{id}");
    }
}

#[test]
fn a_compelled_creature_is_charmed_and_saves_at_the_end_of_its_turn() {
    let mut state = arena("compulsion", 4);
    casts(&mut state, "compulsion", &["other", "third"], None).unwrap();
    assert!(other_holds(&state, Condition::Charmed));
    assert!(state.combatants[2].conditions.iter().any(|c| c.condition == Condition::Charmed));
    end_turn(&mut state);
    assert!(other_holds(&state, Condition::Charmed), "no save as its turn starts");
    end_turn(&mut state);
    assert!(other_holds(&state, Condition::Charmed), "a failed save keeps it");
    make_saves_pass(&mut state);
    end_turn(&mut state);
    end_turn(&mut state);
    assert!(other_holds(&state, Condition::Charmed));
    end_turn(&mut state);
    assert!(!other_holds(&state, Condition::Charmed), "its own turn end frees it");
}
