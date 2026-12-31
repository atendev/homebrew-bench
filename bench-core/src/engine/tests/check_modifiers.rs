use super::*;
use crate::effect::Escape;
use crate::rules_vintage::RulesVintage;

fn held(check: EscapeCheck, disadvantage: bool) -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("prisoner", "Prisoner", 40, 12), test_stat_block("mage", "Mage", 40, 12)],
        vec![test_combatant("prisoner", "prisoner", 40, "enemy"), test_combatant("mage", "mage", 40, "ally")],
    );
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state.combatants[0].conditions.push(ConditionInstance { magic: Default::default(),
        condition: Condition::Restrained,
        duration: Duration::Permanent,
        source: Some("mage".into()),
        ends_on_damage: false,
        started_round: 0,
        source_ability: None,
        zone: None, escape: Some(Escape { check, dc: EscapeDc::Fixed(11), disadvantage }),
        grapple: None,
    });
    state
}

fn poison(state: &mut EncounterState) {
    let mut poisoned = state.combatants[0].conditions[0].clone();
    (poisoned.condition, poisoned.escape) = (Condition::Poisoned, None);
    state.combatants[0].conditions.push(poisoned);
}

fn checks(state: &mut EncounterState, ability: Option<&str>, change: &str) {
    let value = serde_json::json!({
        "target": {"ability_checks": {"ability": ability}}, "change": change, "remaining": "permanent",
        "bearer": "prisoner", "source_ability": "hex", "started_round": 1,
    });
    state.active_modifiers.push(serde_json::from_value(value).unwrap());
}

fn chance(state: &EncounterState) -> (i32, RollDisposition) {
    let escape = state.combatants[0].conditions[0].escape.unwrap();
    let block = &state.stat_blocks[0].stat_block;
    let roll = escape_roll(state, &state.combatants[0], block, &escape);
    (roll.modifier, roll.disposition)
}

#[test]
fn poisoned_and_ability_check_modifiers_reach_an_escape() {
    let mut state = held(EscapeCheck::StrengthAthletics, false);
    assert_eq!(chance(&state).1, RollDisposition::Normal);
    poison(&mut state);
    assert_eq!(chance(&state).1, RollDisposition::Disadvantage);
    checks(&mut state, None, "advantage");
    assert_eq!(chance(&state).1, RollDisposition::Normal, "one of each cancels");
    state.settings.rules_vintage = RulesVintage::CheckModifiers.before();
    assert_eq!(chance(&state).1, RollDisposition::Normal);
}

#[test]
fn a_modifier_on_another_ability_is_not_read_and_best_takes_the_other_check() {
    let mut state = held(EscapeCheck::Best, false);
    state.stat_blocks[0].stat_block.skills.insert("athletics".into(), 1);
    checks(&mut state, Some("str"), "disadvantage");
    assert_eq!(chance(&state), (0, RollDisposition::Normal), "Acrobatics is not hexed");
    state.settings.rules_vintage = RulesVintage::CheckModifiers.before();
    assert_eq!(chance(&state), (1, RollDisposition::Normal));
}

#[test]
fn advantage_cancels_an_escape_printed_with_disadvantage() {
    let mut state = held(EscapeCheck::StrengthAthletics, true);
    assert_eq!(chance(&state).1, RollDisposition::Disadvantage);
    checks(&mut state, None, "advantage");
    assert_eq!(chance(&state).1, RollDisposition::Normal);
    state.settings.rules_vintage = RulesVintage::CheckModifiers.before();
    assert_eq!(chance(&state).1, RollDisposition::Disadvantage);
}

#[test]
fn an_escape_keeps_the_die_its_disposition_picks_and_says_why() {
    for seed in 0..20 {
        let roll = |change: Option<&str>| {
            let mut state = held(EscapeCheck::StrengthAthletics, false);
            state.rng = RngState::new(seed);
            if let Some(change) = change {
                checks(&mut state, None, change);
            }
            let events = step_events(&mut state, StepRequest::Escape { actor_id: "prisoner".into(), target: None }).unwrap();
            (events[0].roll.unwrap(), events[0].message.clone())
        };
        let (straight, plain) = roll(None);
        let (high, advantaged) = roll(Some("advantage"));
        let (low, disadvantaged) = roll(Some("disadvantage"));
        assert!(low <= straight && straight <= high, "{low} {straight} {high}");
        assert!(plain.ends_with("against DC 11)"), "{plain}");
        assert!(advantaged.ends_with("(Advantage: hex)"), "{advantaged}");
        assert!(disadvantaged.ends_with("(Disadvantage: hex)"), "{disadvantaged}");
    }
}

#[test]
fn advantage_on_checks_raises_initiative_and_moves_a_pre_cast_bearer_up_the_order() {
    let mut raised = 0;
    for seed in 0..40 {
        let mut state = held(EscapeCheck::Best, false);
        state.combatants[0].conditions.clear();
        state.rng = RngState::new(seed);
        roll_initiative(&mut state, InitiativeOptions { individual: true, surprised: vec![], pre_casts: vec![] }).unwrap();
        let first = state.initiative_rolls["prisoner"];
        let before = initiative_dispositions(&state, &[]);
        checks(&mut state, None, "advantage");
        let events = reroll_initiative(&mut state, &before, &[]).unwrap();
        let second = state.initiative_rolls["prisoner"];
        assert!(second >= first, "{first} then {second}");
        assert_eq!(events.len(), 1);
        let order = &state.initiative_order;
        assert!(state.initiative_rolls[&order[0]] >= state.initiative_rolls[&order[1]], "{order:?}");
        assert_eq!(state.active_turn.as_ref(), order.first());
        raised += u32::from(second > first);
    }
    assert!(raised > 0);
}

#[test]
fn surprise_poison_and_advantage_combine_on_initiative_and_on_a_late_joiner() {
    for seed in 0..20 {
        let note = |setup: &dyn Fn(&mut EncounterState), surprised: bool| {
            let mut state = held(EscapeCheck::Best, false);
            state.rng = RngState::new(seed);
            setup(&mut state);
            let surprised = if surprised { vec!["prisoner".to_string()] } else { vec![] };
            let events = roll_initiative(&mut state, InitiativeOptions { individual: true, surprised, pre_casts: vec![] }).unwrap();
            let message = events.iter().find(|e| e.actor_id.as_deref() == Some("prisoner")).unwrap().message.clone();
            (state.initiative_rolls["prisoner"], message)
        };
        let advantaged = note(&|s| checks(s, None, "advantage"), false);
        assert!(advantaged.1.ends_with("(Advantage: hex)"), "{}", advantaged.1);
        assert!(note(&poison, false).1.ends_with("(Disadvantage: poisoned)"));
        let cancelled = note(&|s| checks(s, None, "advantage"), true);
        assert!(!cancelled.1.contains('('), "{}", cancelled.1);
        assert!(note(&poison, false).0 <= cancelled.0 && cancelled.0 <= advantaged.0);
        let old = |s: &mut EncounterState| {
            poison(s);
            s.settings.rules_vintage = RulesVintage::CheckModifiers.before();
        };
        assert_eq!(note(&old, false).0, cancelled.0);

        let mut state = held(EscapeCheck::Best, false);
        poison(&mut state);
        let joiner = state.combatants[0].clone();
        let (mut one, mut two) = (Stream::from_state(RngState::new(seed)), Stream::from_state(RngState::new(seed)));
        let kept = joining_initiative(&state, &mut one, &joiner, None);
        assert_eq!(kept.0, two.roll_die(20).min(two.roll_die(20)));
        assert_eq!(kept.1, " (Disadvantage: poisoned)");
    }
}
