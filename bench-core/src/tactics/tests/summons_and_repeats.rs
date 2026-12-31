use super::*;

#[test]
fn a_summon_cast_is_valued_as_the_damage_its_summons_deal_and_is_cast_over_nothing() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut state, "pack", 1, "free", true);
    let one = cast_plan(&state);
    assert_eq!(one.action_id, "cast");
    assert!(one.targets.is_empty());
    assert!(one.expected_damage > 0.0 && one.score > 0.0, "{}", one.reason);
    assert!(one.reason.starts_with("summons 1,"), "{}", one.reason);
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut state, "pack", 3, "free", true);
    let three = cast_plan(&state);
    assert!((three.expected_damage - 3.0 * one.expected_damage).abs() < 1e-9, "{} vs {}", three.expected_damage, one.expected_damage);
}

#[test]
fn a_summon_with_no_attack_is_worth_nothing_because_soak_is_unvalued() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    let effect = serde_json::json!({"summon": {"count": 4, "command": "free", "stat_block": block("sponge", 90, 20)}});
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "pack", "name": "pack", "level": 2, "casting_time": "action",
        "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [effect]})).unwrap());
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.is_none_or(|p| p.expected_damage == 0.0));
}

#[test]
fn the_command_bonus_action_is_worth_what_its_summons_deal_commanded() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    hold_wolf(&mut state, "pack", crate::summon::SummonCommand::BonusAction, false);
    let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).expect("command is planned");
    assert_eq!(plan.action_id, "command");
    assert_eq!(plan.section, Section::Bonus);
    assert!(plan.expected_damage > 0.0, "{}", plan.reason);
    assert!(plan.reason.starts_with("commands 1 summons"), "{}", plan.reason);
    let mut commanded = state.clone();
    hold_wolf_commanded(&mut commanded);
    let direct = choose(&commanded, "wolf", Section::Action, &PolicyConstants::default()).expect("the commanded wolf attacks");
    assert_eq!(plan.expected_damage, direct.expected_damage);
}

#[test]
fn the_command_is_not_planned_with_no_summons_or_with_every_summon_commanded_or_free() {
    let state = filler("pack", Some(2), &[("a", 30)], 2);
    assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none());
    for (command, commanded) in [(crate::summon::SummonCommand::BonusAction, true), (crate::summon::SummonCommand::Free, false)] {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        hold_wolf(&mut state, "pack", command, commanded);
        assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none(), "{command:?} {commanded}");
    }
}

#[test]
fn a_better_bonus_plan_beats_the_command() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    hold_wolf(&mut state, "pack", crate::summon::SummonCommand::BonusAction, false);
    let command = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
    snapshot(&mut state, "cleric").bonus_actions.push(melee("slam", 30, "10d10"));
    let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
    assert_eq!(plan.action_id, "slam", "{}", plan.reason);
    assert!(plan.score > command.score);
}

#[test]
fn a_new_concentration_cast_counts_the_summons_it_would_dismiss_as_lost() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut state, "pack", 3, "free", true);
    let clean = cast_plan(&state);
    assert!(!clean.reason.contains("dismisses"));
    hold_wolf(&mut state, "pack", crate::summon::SummonCommand::Free, true);
    state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("pack".into());
    let again = cast_plan(&state);
    assert!(again.reason.contains("dismisses 1 summons"), "{}", again.reason);
    assert!(again.survival < 0.0);
    assert!(again.score < clean.score, "{} vs {}", again.score, clean.score);
    let lost = -again.survival;
    assert!((clean.score - again.score - PolicyConstants::default().weights.survival * lost).abs() < 1e-9);
}

#[test]
fn recasting_the_same_concentration_summon_over_its_own_is_not_worth_it() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut state, "pack", 1, "free", true);
    hold_wolf(&mut state, "pack", crate::summon::SummonCommand::Free, true);
    state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("pack".into());
    assert!(choose(&state, "cleric", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn a_summon_cast_does_not_drop_a_held_condition_on_a_standing_opponent() {
    let holding = |hp: i32| {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 3, "free", true);
        state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("web".into());
        let ogre = state.combatants.iter_mut().find(|c| c.id == "ogre-0").unwrap();
        ogre.hp = hp;
        ogre.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition: Condition::Restrained, duration: Duration::Concentration, source: Some("cleric".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
        choose(&state, "cleric", Section::Action, &PolicyConstants::default()).is_some_and(|p| p.action_id == "cast")
    };
    assert!(!holding(60), "the hold on a standing ogre is kept");
    assert!(holding(0), "a hold on a downed ogre is no reason to hold back");
}

#[test]
fn a_cast_that_keeps_the_summons_pays_no_dismissal() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut state, "pack", 1, "free", false);
    hold_wolf(&mut state, "pack", crate::summon::SummonCommand::Free, true);
    state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("pack".into());
    assert!(!cast_plan(&state).reason.contains("dismisses"));
}

#[test]
fn a_repeat_cast_is_valued_as_its_cast_turn_effects_plus_the_repeat_over_the_buff_horizon() {
    let mut plain = filler("blade", Some(2), &[("a", 30)], 2);
    blade_spell(&mut plain, false);
    let mut repeating = filler("blade", Some(2), &[("a", 30)], 2);
    blade_spell(&mut repeating, true);
    let (plain, repeating) = (cast_plan(&plain), cast_plan(&repeating));
    assert!(!plain.reason.contains("repeats"), "{}", plain.reason);
    assert!(repeating.reason.contains("blade repeats on later turns"), "{}", repeating.reason);
    assert!(repeating.score > plain.score, "{} vs {}", repeating.score, plain.score);
}

#[test]
fn the_repeat_bonus_action_is_planned_only_on_a_later_turn_with_no_move() {
    let mut state = filler("blade", Some(2), &[("a", 30)], 2);
    blade_spell(&mut state, true);
    hold_grant(&mut state, false);
    assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none(), "never on the cast turn");
    hold_grant(&mut state, true);
    let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).expect("the repeat is planned");
    assert_eq!(plan.action_id, "repeat");
    assert_eq!(plan.section, Section::Bonus);
    assert!(plan.movement.is_empty(), "no engagement check, no move");
    assert!(plan.expected_damage > 0.0 && plan.reason.starts_with("repeats blade"), "{}", plan.reason);
}

#[test]
fn a_better_bonus_plan_beats_the_repeat() {
    let mut state = filler("blade", Some(2), &[("a", 30)], 2);
    blade_spell(&mut state, true);
    hold_grant(&mut state, true);
    let repeat = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
    snapshot(&mut state, "cleric").bonus_actions.push(melee("slam", 30, "10d10"));
    let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
    assert_eq!(plan.action_id, "slam", "{}", plan.reason);
    assert!(plan.score > repeat.score);
}

#[test]
fn a_new_concentration_cast_counts_the_repeat_it_would_end_as_lost() {
    let mut state = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut state, "pack", 4, "free", true);
    blade_spell(&mut state, true);
    let clean = cast_plan(&state);
    hold_grant(&mut state, true);
    let again = cast_plan(&state);
    assert!(again.reason.contains("dismisses its repeat"), "{}", again.reason);
    assert!(again.score < clean.score, "{} vs {}", again.score, clean.score);
}

pub(super) fn action_repeat_state(cantrip_dice: Option<&str>) -> EncounterState {
    let mut state = filler("blade", Some(2), &[("a", 30)], 2);
    blade_spell(&mut state, true);
    state.homebrew_spells[0].repeat = Some(crate::spell::RepeatCost::Action);
    if let Some(dice) = cantrip_dice {
        snapshot(&mut state, "cleric").actions.push(melee("cantrip", 30, dice));
    }
    state
}

#[test]
fn an_action_repeat_is_planned_as_an_action_and_beaten_by_a_better_one() {
    let mut state = action_repeat_state(None);
    hold_grant(&mut state, true);
    assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none());
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default()).expect("the repeat is planned");
    assert_eq!((plan.action_id.as_str(), plan.section), ("repeat", Section::Action));
    snapshot(&mut state, "cleric").actions.push(melee("cantrip", 30, "10d10"));
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default()).unwrap();
    assert_eq!(plan.action_id, "cantrip", "{}", plan.reason);
}

#[test]
fn an_action_repeats_gain_nets_out_the_slot_free_action_it_replaces() {
    let gain = |dice| {
        let mut state = action_repeat_state(dice);
        let repeating = cast_plan(&state).score;
        state.homebrew_spells[0].repeat = None;
        repeating - cast_plan(&state).score
    };
    let alone = gain(None);
    let netted = gain(Some("1d8"));
    assert!(alone > netted && netted > 0.0, "{alone} vs {netted}");
}
