use super::*;
use crate::stat_block::Ability;

const TIED: fn(Option<i32>) -> Duration = |dc| Duration::UntilSave { ability: Ability::Wis, dc, concentration: true, on_damage: None, turn_end: true };

fn tied_condition(condition: Condition, dc: Option<i32>, source_ability: Option<&str>) -> ConditionInstance {
    ConditionInstance { magic: Default::default(), condition, duration: TIED(dc), source: Some("fighter".into()), ends_on_damage: false, started_round: 1, source_ability: source_ability.map(Into::into), zone: None, escape: None, grapple: None }
}

fn tied_modifier(dc: Option<i32>, source_ability: Option<&str>, on_end: Vec<Effect>) -> ActiveModifier {
    ActiveModifier { magic: Default::default(),
        target: ModifierTarget::ArmorClass,
        change: ModifierChange::Add(-2),
        remaining: TIED(dc),
        source: Some("fighter".into()),
        bearer: Some("saver".into()),
        source_ability: source_ability.map(Into::into),
        ends_on_damage: false,
        on_end, on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 1, while_condition: None,
    }
}

fn concentrating(repeat_saves: bool) -> EncounterState {
    let mut state = repeater(repeat_saves);
    state.combatants[1].concentration = Some("hold-person".into());
    state
}

fn lethargy() -> Vec<Effect> {
    vec![fx(serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}}))]
}

#[test]
fn a_tied_condition_ends_when_the_casters_concentration_breaks() {
    let mut state = concentrating(true);
    state.combatants[0].conditions = vec![tied_condition(Condition::Paralyzed, Some(40), None)];
    state.rng = RngState::new(1);
    let events = strike(&mut state, "fighter", "fighter", 90).unwrap();
    assert!(events.iter().any(|e| e.kind == "concentration_save"), "{events:?}");
    assert!(state.combatants[1].concentration.is_none(), "a DC 45 save fails");
    assert!(held_conditions(&state).is_empty());
}

#[test]
fn losing_concentration_ends_tied_instances_and_fires_their_on_end_but_not_untied_ones() {
    let mut state = concentrating(true);
    state.combatants[0].conditions = vec![tied_condition(Condition::Paralyzed, Some(40), None), held(Condition::Restrained, Ability::Wis, Some(40), None)];
    state.active_modifiers = vec![tied_modifier(Some(40), Some("slow"), lethargy()), dragging(Ability::Wis, Some(40), Some("web"), lethargy())];
    let events = drop_concentration(&mut state, "fighter");
    assert_eq!(kinds(&events), ["concentration", "modifier_end", "condition"]);
    assert_eq!(held_conditions(&state), [Condition::Restrained, Condition::Prone]);
    assert_eq!(state.active_modifiers.len(), 1, "the untied modifier stays");
}

#[test]
fn a_successful_repeat_save_ends_a_tied_condition_and_the_caster_keeps_concentrating() {
    let mut state = concentrating(true);
    state.combatants[0].conditions = vec![tied_condition(Condition::Paralyzed, Some(1), None)];
    let events = repeat(&mut state);
    assert_eq!(kinds(&events), ["repeat_save"]);
    assert!(held_conditions(&state).is_empty());
    assert_eq!(state.combatants[1].concentration.as_deref(), Some("hold-person"));
}

#[test]
fn a_failed_repeat_save_leaves_a_tied_condition_in_place() {
    let mut state = concentrating(true);
    state.combatants[0].conditions = vec![tied_condition(Condition::Paralyzed, Some(40), None)];
    repeat(&mut state);
    assert_eq!(held_conditions(&state), [Condition::Paralyzed]);
}

#[test]
fn slow_style_tied_modifiers_share_one_save_and_end_together_with_their_on_end() {
    for (dc, left) in [(1, 0), (40, 3)] {
        let mut state = concentrating(true);
        state.rng = Stream::from_seed(3).state();
        state.active_modifiers = vec![tied_modifier(Some(dc), Some("slow"), lethargy()), tied_modifier(Some(dc), Some("slow"), vec![]), tied_modifier(Some(dc), Some("slow"), vec![])];
        let events = repeat(&mut state);
        assert_eq!(state.active_modifiers.len(), left);
        assert_eq!(events.iter().filter(|e| e.kind == "repeat_save").count(), 1, "{events:?}");
        assert_eq!(state.rng.clone(), after_d20s(3, 1));
        if left == 0 {
            assert_eq!(events.iter().filter(|e| e.kind == "modifier_end").count(), 1, "only the modifier with an on_end logs its end");
            assert_eq!(held_conditions(&state), [Condition::Prone]);
            assert_eq!(state.combatants[1].concentration.as_deref(), Some("hold-person"));
        }
    }
}

#[test]
fn a_caster_that_leaves_ends_its_tied_instances() {
    for concentrating_still in [true, false] {
        let mut state = repeater(true);
        state.combatants[1].concentration = concentrating_still.then(|| "hold-person".to_string());
        state.combatants[0].conditions = vec![tied_condition(Condition::Paralyzed, Some(40), None)];
        state.active_modifiers = vec![tied_modifier(Some(40), Some("slow"), lethargy())];
        let events = end_concentration_on_leaving(&mut state, &["fighter".to_string()]).unwrap();
        let message = &events[0].message;
        if concentrating_still {
            assert_eq!(message, "fighter loses concentration");
        } else {
            assert!(message.starts_with("fighter leaves") && message.ends_with("by concentration end"), "{message}");
        }
        assert_eq!(held_conditions(&state), [Condition::Prone]);
        assert!(state.active_modifiers.is_empty());
    }
}

#[test]
fn without_repeat_saves_a_tied_condition_rolls_dc_10_and_still_ends_on_concentration_loss() {
    let mut rolled_and_stayed = 0;
    for seed in 0..20 {
        let mut state = concentrating(false);
        state.rng = Stream::from_seed(seed).state();
        state.combatants[0].conditions = vec![tied_condition(Condition::Paralyzed, Some(40), None)];
        state.active_modifiers = vec![tied_modifier(Some(1), None, vec![])];
        let events = repeat(&mut state);
        assert!(events.iter().all(|e| e.message.ends_with(" repeat save DC 10")), "{events:?}");
        assert_eq!(state.active_modifiers.len(), 1, "modifiers never roll without repeat_saves");
        if !held_conditions(&state).is_empty() {
            rolled_and_stayed += 1;
        }
        drop_concentration(&mut state, "fighter");
        assert!(held_conditions(&state).is_empty() && state.active_modifiers.is_empty(), "seed {seed}");
    }
    assert!(rolled_and_stayed > 0);
}

#[test]
fn the_flag_is_written_only_when_true_so_old_states_keep_their_json_and_hash() {
    let plain = serde_json::json!({"until_save": {"ability": "wis", "dc": 12}});
    let duration: Duration = serde_json::from_value(plain.clone()).unwrap();
    assert!(matches!(duration, Duration::UntilSave { concentration: false, dc: Some(12), .. }));
    assert_eq!(serde_json::to_value(&duration).unwrap(), plain);

    let tied = serde_json::json!({"until_save": {"ability": "wis", "dc": 12, "concentration": true}});
    let duration: Duration = serde_json::from_value(tied.clone()).unwrap();
    assert!(duration.held_by_concentration());
    assert_eq!(serde_json::to_value(&duration).unwrap(), tied);

    let mut state = repeater(true);
    state.combatants[0].conditions = vec![held(Condition::Restrained, Ability::Wis, Some(12), None)];
    let before = serde_json::to_value(&state).unwrap();
    assert!(!before.to_string().contains("\"concentration\":false"), "no stray false flag");
    let refolded: EncounterState = serde_json::from_value(before.clone()).unwrap();
    assert_eq!(serde_json::to_value(&refolded).unwrap(), before);
    assert_eq!(crate::encounter::tamper_hash(&serde_json::to_value(&refolded).unwrap()), crate::encounter::tamper_hash(&before));
}

#[test]
fn only_concentration_and_tied_until_save_are_held_by_concentration() {
    assert!(Duration::Concentration.held_by_concentration());
    assert!(TIED(None).held_by_concentration());
    assert!(!Duration::UntilSave { ability: Ability::Wis, dc: None, concentration: false, on_damage: None, turn_end: true }.held_by_concentration());
    assert!(!Duration::Rounds(10).held_by_concentration());
    assert!(!Duration::Permanent.held_by_concentration());
}
