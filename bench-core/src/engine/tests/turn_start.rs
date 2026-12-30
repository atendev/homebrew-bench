//! Turn-start modifiers and the forced Dodge.
use super::*;
use crate::effect::{AttackFilter, RiderFrom};

fn hurts(dice: &str) -> serde_json::Value {
    serde_json::json!({"damage": {"dice": dice, "type": "fire"}})
}

fn save(dc: i32, on_failure: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "wis", "dc": dc, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure}})
}

fn turn_start(on_turn_start: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"timed_modifier": {"target": "turn_start", "change": "none", "duration": {"rounds": 10}, "source_ability": "test-curse", "on_turn_start": on_turn_start}})
}

/// The fighter curses a tough goblin with `on_turn_start`, by a spell or not.
fn cursed(on_turn_start: serde_json::Value, by_spell: bool, setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> EncounterState {
    let mut state = duel(|b, c| {
        c[1].hp = 500;
        c[1].max_hp = 500;
        setup(b, c);
    });
    if by_spell {
        state.homebrew_spells.push(crate::testing::homebrew_spell("test-curse", 1, "action", serde_json::json!({"effects": [turn_start(on_turn_start)]})));
        cast_effect(&mut state, "fighter", Effect::Cast(crate::effect::Cast { spell_id: "test-curse".into(), slot_level: None, upcast: false }), &["goblin"]).unwrap();
    } else {
        cast_effect(&mut state, "fighter", serde_json::from_value(turn_start(on_turn_start)).unwrap(), &["goblin"]).unwrap();
    }
    state
}

fn next_turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    let mut events = finish_turn(state).unwrap();
    events.extend(start_next_turn(state).unwrap());
    events
}

fn goblin(state: &EncounterState) -> &Combatant {
    &state.combatants[1]
}

#[test]
fn a_turn_start_modifier_acts_on_each_of_the_bearers_turns_and_a_passed_save_leaves_it() {
    let mut state = cursed(serde_json::json!([save(40, serde_json::json!([hurts("7d1")]))]), false, |_, _| {});
    next_turn(&mut state);
    assert_eq!(goblin(&state).hp, 493);
    next_turn(&mut state);
    assert_eq!(goblin(&state).hp, 493, "nothing on the source's turn");
    next_turn(&mut state);
    assert_eq!(goblin(&state).hp, 486);

    let mut passed = cursed(serde_json::json!([save(-20, serde_json::json!([hurts("7d1")]))]), false, |_, _| {});
    next_turn(&mut passed);
    assert_eq!(goblin(&passed).hp, 500);
    assert_eq!(passed.active_modifiers.len(), 1);
}

#[test]
fn a_spells_turn_start_damage_names_the_spell_for_the_tally() {
    let list = serde_json::json!([save(40, serde_json::json!([hurts("7d1")])), hurts("3d1")]);
    let credited = |by_spell: bool| -> Vec<(Option<String>, Option<i32>)> {
        let mut state = cursed(list.clone(), by_spell, |_, _| {});
        next_turn(&mut state).into_iter().filter(|e| e.kind == "damage").map(|e| (e.source_spell, e.damage)).collect()
    };
    let spell = Some("test-curse".to_string());
    assert_eq!(credited(true), [(spell.clone(), Some(7)), (spell, Some(3))]);
    assert_eq!(credited(false), [(None, Some(7)), (None, Some(3))]);
}

#[test]
fn a_turn_start_modifier_still_acts_with_its_source_down_and_never_on_a_downed_bearer() {
    let mut state = cursed(serde_json::json!([hurts("7d1")]), false, |_, _| {});
    state.combatants[0].end_state = EndState::Unconscious;
    state.active_turn = Some("fighter".into());
    next_turn(&mut state);
    assert_eq!(goblin(&state).hp, 493);

    let mut frail = cursed(serde_json::json!([hurts("7d1")]), false, |_, c| c[1].hp = 5);
    frail.combatants[1].hp = 5;
    let mut second = frail.active_modifiers[0].clone();
    second.source_ability = Some("other-curse".into());
    frail.active_modifiers.push(second);
    let events = next_turn(&mut frail);
    assert_eq!(events.iter().filter(|e| e.kind == "turn_start_effect").count(), 1, "{events:?}");
}

#[test]
fn a_spells_turn_start_damage_carries_a_spell_damage_mark_once_a_firing() {
    let mark = || {
        let target = ModifierTarget::ExtraDamage { dice: "4d1".into(), damage_type: DamageType::Necrotic, from: RiderFrom::Source, attack: AttackFilter::Any, spell_damage: true };
        borne("goblin", "fighter", Some("bestow-curse"), target, ModifierChange::None)
    };
    for (by_spell, lost) in [(true, 18), (false, 14)] {
        let mut state = cursed(serde_json::json!([hurts("7d1"), hurts("7d1")]), by_spell, |_, _| {});
        state.active_modifiers.push(mark());
        next_turn(&mut state);
        assert_eq!(500 - goblin(&state).hp, lost, "by_spell {by_spell}");
    }
}

fn dodge_cursed(setup: impl FnOnce(&mut Vec<StatBlock>, &mut Vec<Combatant>)) -> (EncounterState, Vec<EngineEvent>) {
    let mut state = cursed(serde_json::json!([save(40, serde_json::json!(["forced_dodge"]))]), false, setup);
    let events = next_turn(&mut state);
    (state, events)
}

fn attack_on_goblin(state: &EncounterState) -> RollDisposition {
    let attack = Attack { modifier: 0, reach: Some(5), range: None, target_count: 1, damage: vec![], on_hit: vec![] };
    disposition(state, &state.combatants[0], goblin(state), &attack)
}

#[test]
fn a_forced_dodge_spends_the_action_and_gives_the_dodges_benefit_until_the_next_turn() {
    let (mut state, events) = dodge_cursed(|_, _| {});
    assert!(events.iter().any(|e| e.kind == "dodge"), "{events:?}");
    let economy = &goblin(&state).action_economy;
    assert!(economy.action_used && !economy.bonus_action_used && !economy.reaction_used);
    assert_eq!(attack_on_goblin(&state), RollDisposition::Disadvantage);
    assert_eq!(save_disposition(&state, goblin(&state), Ability::Dex, false), RollDisposition::Advantage);
    assert_eq!(save_disposition(&state, goblin(&state), Ability::Wis, false), RollDisposition::Normal);
    let refused = step(&mut state, StepRequest::Escape { actor_id: "goblin".into(), condition: None, ability: None }).unwrap_err();
    assert!(refused.to_string().contains("goblin is Dodging"), "{refused}");

    next_turn(&mut state);
    assert_eq!(attack_on_goblin(&state), RollDisposition::Disadvantage, "the source's turn");
    state.active_modifiers.clear();
    next_turn(&mut state);
    assert_eq!(attack_on_goblin(&state), RollDisposition::Normal);
}

#[test]
fn a_forced_dodge_gives_no_benefit_unseen_held_or_incapacitated() {
    let condition = |condition| ConditionInstance { magic: Default::default(), condition, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 1, source_ability: None, zone: None, escape: None, grapple: None };
    let (state, _) = dodge_cursed(|_, _| {});

    let mut unseen = state.clone();
    unseen.combatants[0].conditions.push(condition(Condition::Invisible));
    assert_eq!(attack_on_goblin(&unseen), RollDisposition::Advantage);

    let mut held = state.clone();
    held.combatants[1].conditions.push(condition(Condition::Grappled));
    assert_eq!(attack_on_goblin(&held), RollDisposition::Normal);

    let mut stunned = state;
    stunned.combatants[1].conditions.push(condition(Condition::Incapacitated));
    assert_eq!(attack_on_goblin(&stunned), RollDisposition::Normal);

    let (nothing, events) = dodge_cursed(|_, c| c[1].conditions.push(condition(Condition::Incapacitated)));
    assert!(!goblin(&nothing).action_economy.dodging && !events.iter().any(|e| e.kind == "dodge"));
}

#[test]
fn misplaced_turn_start_modifiers_and_forced_dodges_are_refused() {
    let check = |value: serde_json::Value| serde_json::from_value::<Effect>(value).unwrap().check_dice();
    let modifier = |target: &str, on_turn_start: serde_json::Value| {
        serde_json::json!({"timed_modifier": {"target": target, "change": "none", "duration": {"rounds": 1}, "on_turn_start": on_turn_start}})
    };
    assert!(check(turn_start(serde_json::json!([save(10, serde_json::json!(["forced_dodge", hurts("1d4")]))]))).is_ok());
    assert!(check(serde_json::json!("forced_dodge")).is_err());
    assert!(check(save(10, serde_json::json!(["forced_dodge"]))).is_err());
    assert!(check(modifier("turn_start", serde_json::json!([]))).is_err());
    assert!(check(modifier("reactions", serde_json::json!([hurts("1d4")]))).is_err());
    assert!(check(turn_start(serde_json::json!([turn_start(serde_json::json!([hurts("1d4")]))]))).is_err());
    assert!(check(turn_start(serde_json::json!([save(10, serde_json::json!(["disengage"]))]))).is_err());
    let held = serde_json::json!({"condition": {"condition": "poisoned", "duration": {"rounds": 1}, "while": [{"target": "turn_start", "change": "none"}]}});
    assert!(check(held.clone()).is_err());
    assert!(check(turn_start(serde_json::json!([held]))).is_err());
}

#[test]
fn a_forced_dodge_is_lost_at_speed_0_and_a_flyer_keeps_it_until_held() {
    let (state, _) = dodge_cursed(|_, _| {});
    let mut stilled = state;
    stilled.active_modifiers.push(borne("goblin", "fighter", None, ModifierTarget::Speed, ModifierChange::Set(0)));
    assert_eq!(attack_on_goblin(&stilled), RollDisposition::Normal);

    let flyer = |b: &mut Vec<StatBlock>, _: &mut Vec<Combatant>| b[1].speeds = [("fly".to_string(), crate::stat_block::SpeedValue { feet: 30, hover: false })].into_iter().collect();
    let (mut flying, _) = dodge_cursed(flyer);
    assert_eq!(attack_on_goblin(&flying), RollDisposition::Disadvantage);
    flying.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Restrained, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 1, source_ability: None, zone: None, escape: None, grapple: None });
    assert_eq!(save_disposition(&flying, goblin(&flying), Ability::Dex, false), RollDisposition::Disadvantage, "restrained with no forced Dodge to cancel it");
}

#[test]
fn a_skipped_turn_still_ends_a_forced_dodge() {
    let (mut state, _) = dodge_cursed(|_, _| {});
    next_turn(&mut state);
    state.combatants[1].end_state = EndState::Unconscious;
    state.combatants[1].hp = 0;
    next_turn(&mut state);
    assert!(!goblin(&state).action_economy.dodging);
}

#[test]
fn a_player_characters_turn_start_save_takes_the_entered_die_or_asks_for_it() {
    for (faces, rolled) in [(vec![20], true), (vec![], false)] {
        let mut state = cursed(serde_json::json!([save(40, serde_json::json!(["forced_dodge"]))]), false, |b, _| b[1].class = Some("fighter".into()));
        state.settings.pc_dice = PcDice::Ask;
        state.player_dice.faces = faces.into();
        let events = next_turn(&mut state);
        let die = events.iter().find_map(|e| e.roll.filter(|_| e.kind == "save"));
        assert_eq!((die == Some(20), state.player_dice.next_prompt().is_none()), (rolled, rolled), "{events:?}");
    }
}
