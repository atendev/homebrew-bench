use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn repeat_damage_is_its_average_times_the_chance_sum_over_the_horizon_and_needs_repeat_saves() {
    let mut state = haste_fight(25, 300);
    let off = rider_on(&state, &dread(false)).damage;
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let constants = PolicyConstants::default();
    let p = 1.0 - ctx(&state, &constants).save_success(ctx(&state, &constants).combatant("brute").unwrap(), crate::stat_block::Ability::Wis, 15);
    let on = rider_on(&state, &dread(false)).damage;
    assert_eq!(off, 0.0);
    assert!((on - 7.0 * (p + p.powi(2)) * p).abs() < 1e-9, "{on} {p}");
    assert!(rider_on(&state, &dread(true)).damage < on, "concentration keep cuts the tied value");
}

#[test]
fn slows_ac_and_dexterity_penalties_score_as_damage_on_a_failed_save() {
    let state = scorching_fight(300);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let brute = ctx.combatant("brute").unwrap();
    let (d, s) = (ctx.incoming_rolls(brute, Rolls::Attacks(AttackFilter::Any)).0, ctx.incoming_rolls(brute, Rolls::Saves(Some(crate::stat_block::Ability::Dex))).0);
    assert!(d > 0.0 && s > 0.0, "{d} {s}");
    let slow = spell_save("slow", 15);
    let value = value_on(&state, "brute", &spell_modifiers(&slow));
    let rounds = value.horizon.map_or(f64::from(BUFF_HORIZON), |(r, _, _)| r);
    let expected = (d * AC_POINT_VALUE * 2.0 + s * SAVE_POINT_VALUE * 2.0) * rounds;
    assert!((value.damage - expected).abs() < 1e-9 && value.control == 0.0 && value.survival == 0.0, "{value:?}");
    assert_eq!(value.notes, [format!("-2 AC against {d:.1} attack damage"), format!("-2 on dex saves against {s:.1} dex save damage")]);
    let p_fail = 1.0 - ctx.save_success(brute, crate::stat_block::Ability::Wis, 15);
    let rider = rider_on(&state, &slow);
    assert!(p_fail > 0.0 && (rider.damage - p_fail * expected).abs() < 1e-9 && rider.control == 0.0, "{rider:?}");
}

#[test]
fn banes_die_reads_as_its_mean_on_attacks_as_control_and_on_saves_as_damage() {
    let state = scorching_fight(300);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let brute = ctx.combatant("brute").unwrap();
    let (threat, s) = (ctx.threat(brute), ctx.incoming_rolls(brute, Rolls::Saves(None)).0);
    let bane = spell_save("bane", 13);
    let value = value_on(&state, "brute", &spell_modifiers(&bane));
    let rounds = value.horizon.map_or(f64::from(BUFF_HORIZON), |(r, _, _)| r);
    assert!((value.control - threat * AC_POINT_VALUE * 2.5 * rounds).abs() < 1e-9, "{value:?}");
    assert!((value.damage - s * SAVE_POINT_VALUE * 2.5 * rounds).abs() < 1e-9, "{value:?}");
    assert_eq!(value.notes, [format!("-1d4 to attack rolls against {threat:.1} threat"), format!("-1d4 on saves against {s:.1} save damage")]);
    let p_fail = 1.0 - ctx.save_success(brute, crate::stat_block::Ability::Cha, 13);
    let rider = rider_on(&state, &bane);
    assert!((rider.control - p_fail * value.control).abs() < 1e-9 && (rider.damage - p_fail * value.damage).abs() < 1e-9, "{rider:?}");
}

#[test]
fn an_on_hit_disadvantage_rider_scores_the_bearers_threat_as_control_by_the_hit_chance() {
    let state = haste_fight(25, 300);
    let hex = entry(serde_json::json!({"id": "hex-blade", "name": "hex-blade", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1,
        "damage": [{"dice": "1d8", "type": "slashing"}],
        "on_hit": [{"timed_modifier": {"change": "disadvantage", "duration": {"rounds": 1}, "source_ability": "hex-blade", "target": "attack_rolls"}}]}}]}));
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let threat = ctx.threat(ctx.combatant("brute").unwrap());
    let rider = rider_on(&state, &hex.effects[0]);
    let p_hit = (21.0 - (12.0 - 5.0)) / 20.0;
    assert!(threat > 0.0 && (rider.control - threat * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * p_hit).abs() < 1e-9, "{rider:?} {threat}");
}

#[test]
fn a_concentration_debuff_is_weighted_by_keep_with_no_safe_first_round_and_cut_to_the_rounds_left() {
    let state = scorching_fight(60);
    let (h, k) = (rounds_left(&state, "caster"), keep(&state));
    assert!(h < f64::from(BUFF_HORIZON) && k < 1.0, "{h} {k}");
    assert!(acts_before(&state, "caster", "brute"), "the brute's turn comes next, yet an opponent never gets a safe round");
    let value = value_on(&state, "brute", &[debuff("slow", serde_json::json!("armor_class"), serde_json::json!({"add": -2}))]);
    let rounds = weighted_rounds(h, k, false);
    let (r, vh, vk) = value.horizon.unwrap();
    assert!((r - rounds).abs() < 1e-9 && (vh - h).abs() < 1e-9 && (vk - k).abs() < 1e-9, "{value:?}");
    assert!((value.damage - SWORD * AC_POINT_VALUE * 2.0 * rounds).abs() < 1e-9, "{value:?}");
}

#[test]
fn a_change_on_the_side_it_doesnt_serve_scores_zero() {
    let state = scorching_fight(300);
    let harmful = [
        debuff("curse", serde_json::json!("armor_class"), serde_json::json!({"add": -2})),
        debuff("curse", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage")),
        debuff("curse", serde_json::json!({"saving_throws": {"ability": null}}), serde_json::json!({"subtract_dice": "1d4"})),
    ];
    let on_ally = value_on(&state, "striker", &harmful);
    assert_eq!((on_ally.damage, on_ally.control, on_ally.survival), (0.0, 0.0, 0.0), "{on_ally:?}");
    let mut helpful = haste_modifiers();
    helpful.push(bonus(serde_json::json!("attack_rolls"), serde_json::json!({"add_dice": "1d4"})));
    let on_foe = value_on(&state, "brute", &helpful);
    assert_eq!((on_foe.damage, on_foe.control, on_foe.survival, on_foe.extra_action, on_foe.lethargy), (0.0, 0.0, 0.0, 0.0, 0.0), "{on_foe:?}");
    assert!(on_foe.notes.is_empty() && on_foe.horizon.is_none(), "{on_foe:?}");
}

#[test]
fn a_second_slow_on_a_slowed_foe_scores_zero_on_both_paths() {
    let mut state = scorching_fight(300);
    let slow = spell_save("slow", 15);
    assert!(rider_on(&state, &slow).damage > 0.0);
    let curse = entry(serde_json::json!({"id": "slow", "name": "slow", "kind": "modeled",
        "effects": [{"timed_modifier": {"change": {"add": -2}, "duration": {"concentration": null}, "source_ability": "slow", "target": "armor_class"}}]}));
    snapshot(&mut state, "caster").actions = vec![curse];
    assert_eq!(choose_action(&state, "caster").targets, ["brute"]);
    state.active_modifiers.push(serde_json::from_value(serde_json::json!({"target": "armor_class", "change": {"add": -2}, "remaining": {"concentration": null},
        "source": "someone", "bearer": "brute", "source_ability": "slow"})).unwrap());
    let rider = rider_on(&state, &slow);
    assert_eq!((rider.damage, rider.control), (0.0, 0.0), "{rider:?}");
    assert!(choose(&state, "caster", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn riders_that_reach_each_other_through_incoming_damage_stop_at_the_nesting_limit() {
    let rending = |id: &str| entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1,
        "damage": [{"dice": "1d8", "type": "slashing"}],
        "on_hit": [{"timed_modifier": {"change": {"add": -2}, "duration": {"rounds": 2}, "source_ability": id, "target": "armor_class"}}]}}]}));
    let mut state = haste_fight(25, 300);
    snapshot(&mut state, "striker").actions = vec![rending("rend")];
    snapshot(&mut state, "brute").actions = vec![rending("maul")];
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (striker, brute) = (ctx.combatant("striker").unwrap(), ctx.combatant("brute").unwrap());
    let block = ctx.block(striker).unwrap();
    let top = ctx.effect_value(striker, block, &block.actions[0].effects[0], brute, 0, Footing::default()).0;
    let plain = 0.7 * 4.5 + 0.05 * 4.5;
    assert!(top.damage > plain, "the rider scores at the top level: {top:?}");
    ctx.threat_nesting.set(MAX_THREAT_NESTING);
    let capped = ctx.effect_value(striker, block, &block.actions[0].effects[0], brute, 0, Footing::default()).0;
    assert!((capped.damage - plain).abs() < 1e-9, "only the hit itself at the limit: {capped:?}");
}

#[test]
fn a_no_save_harmful_modifier_is_cast_on_an_opponent_while_haste_never_picks_one() {
    let mut state = scorching_fight(300);
    let withering = entry(serde_json::json!({"id": "withering-curse", "name": "withering-curse", "kind": "modeled",
        "effects": [{"timed_modifier": {"change": "disadvantage", "duration": {"concentration": null}, "source_ability": "withering-curse", "target": "attack_rolls"}}]}));
    snapshot(&mut state, "caster").actions = vec![withering];
    let value = value_on(&state, "brute", &[debuff("withering-curse", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage"))]);
    let plan = choose_action(&state, "caster");
    assert_eq!(plan.targets, ["brute"], "{}", plan.reason);
    assert!(value.control > 0.0 && (plan.control - value.control).abs() < 1e-9 && (plan.score - value.control).abs() < 1e-9, "{plan:?}");
    assert!(plan.reason.starts_with("withering-curse on brute (disadvantage on attack rolls against "), "{}", plan.reason);
    let haste = party_block("caster", 5).actions.into_iter().find(|a| a.id == "haste").unwrap();
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let caster = ctx.combatant("caster").unwrap();
    let plan = ctx.modifier_plan(caster, ctx.block(caster).unwrap(), &haste, Section::Action, None, &haste_modifiers()).unwrap();
    assert_eq!(plan.targets, ["striker"], "{}", plan.reason);
    assert_eq!(plan.control, 0.0);
}

fn stoned(failures: u32, successes: u32, concentration: bool) -> Effect {
    serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "wis", "concentration": concentration}}, "source_ability": "stone"}}],
        "save_count": {"failures": failures, "successes": successes, "conditions": [{"condition": "petrified", "duration": "permanent"}]}}}))
    .unwrap()
}

fn plain_stone() -> Effect {
    let mut effect = stoned(2, 1, false);
    if let Effect::SavingThrow(s) = &mut effect {
        s.save_count = None;
    }
    effect
}

#[test]
fn a_save_count_adds_the_converted_condition_over_the_held_one_and_needs_repeat_saves() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves.before();
    let off = rider_on(&state, &stoned(2, 1, false)).control;
    assert_eq!(off, rider_on(&state, &plain_stone()).control, "ignored without repeat_saves");
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let base = rider_on(&state, &plain_stone()).control;
    let counted = rider_on(&state, &stoned(2, 1, false)).control;
    assert!(counted > base, "a likely conversion to Petrified is worth more than Restrained alone: {counted} vs {base}");
    assert!(rider_on(&state, &stoned(4, 1, false)).control < counted, "a longer count converts less often");
    assert!(rider_on(&state, &stoned(2, 3, false)).control > counted, "more successes needed to end it, so more time to convert");
}

#[test]
fn a_save_count_discounts_the_groups_modifiers_by_the_rounds_it_has_ended() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let mut counted = stoned(2, 1, false);
    let mut plain = plain_stone();
    for effect in [&mut counted, &mut plain] {
        if let Effect::SavingThrow(s) = effect {
            s.on_failure = vec![serde_json::from_value(serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": {"until_save": {"ability": "wis"}}, "source_ability": "stone"}})).unwrap()];
        }
    }
    let (counted, plain) = (rider_on(&state, &counted), rider_on(&state, &plain));
    assert!(plain.damage > 0.0);
    assert!(counted.damage < plain.damage, "{} vs {}", counted.damage, plain.damage);
}

#[test]
fn a_concentration_tied_modifier_in_a_save_count_group_is_discounted_for_concentration_once() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let share = |concentration: bool| {
        let mut counted = stoned(4, 1, false);
        let mut plain = plain_stone();
        for effect in [&mut counted, &mut plain] {
            if let Effect::SavingThrow(s) = effect {
                s.on_failure = vec![serde_json::from_value(serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": {"until_save": {"ability": "wis", "concentration": concentration}}, "source_ability": "stone"}})).unwrap()];
            }
        }
        rider_on(&state, &counted).damage / rider_on(&state, &plain).damage
    };
    assert!((share(true) - share(false)).abs() < 1e-9, "{} vs {}", share(true), share(false));
}

#[test]
fn a_concentration_tied_save_count_is_weighed_by_the_chance_concentration_holds() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let free = rider_on(&state, &stoned(4, 1, false)).control;
    let tied = rider_on(&state, &stoned(4, 1, true)).control;
    assert!(tied < free, "{tied} vs {free}");
}

#[test]
fn a_save_count_is_worth_nothing_on_a_target_immune_to_the_whole_group() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    snapshot(&mut state, "brute").condition_immunities.push(Condition::Restrained);
    assert_eq!(rider_on(&state, &stoned(2, 1, false)).control, 0.0);
}

#[test]
fn a_save_count_leaves_the_parts_of_a_failure_outside_the_group_undiscounted() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let prone: Effect = serde_json::from_value(serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}})).unwrap();
    let delta = |mut effect: Effect| {
        let without = rider_on(&state, &effect).control;
        if let Effect::SavingThrow(s) = &mut effect {
            s.on_failure.push(prone.clone());
        }
        rider_on(&state, &effect).control - without
    };
    assert!((delta(stoned(2, 1, false)) - delta(plain_stone())).abs() < 1e-9);
}

fn takes_actions_on(condition: &str, actions: bool) -> Effect {
    let mut effect = serde_json::json!({"condition": {"condition": condition, "duration": "until_end_of_turn"}});
    if actions {
        effect["condition"]["while"] = serde_json::json!([{"target": "actions", "change": "none"}]);
    }
    serde_json::from_value(effect).unwrap()
}

#[test]
fn a_condition_that_takes_actions_is_worth_the_larger_factor_not_the_sum() {
    let state = haste_fight(25, 300);
    let control = |condition, actions| rider_on(&state, &takes_actions_on(condition, actions)).control;
    let threat = control("stunned", false);
    assert!(threat > 0.0);
    assert!((control("poisoned", false) - 0.25 * threat).abs() < 1e-9);
    assert!((control("poisoned", true) - 0.75 * threat).abs() < 1e-9);
    assert!((control("stunned", true) - threat).abs() < 1e-9);
}

#[test]
fn a_standalone_no_actions_modifier_is_worth_the_same_factor() {
    let state = haste_fight(25, 300);
    let on_failed_save = |rider: serde_json::Value| {
        let save = serde_json::json!({"saving_throw": {"ability": "con", "dc": 15, "half_on_success": false,
            "no_damage_on_success": false, "damage": [], "on_failure": [rider]}});
        rider_on(&state, &serde_json::from_value(save).unwrap()).control
    };
    let stunned = on_failed_save(serde_json::json!({"condition": {"condition": "stunned", "duration": "until_end_of_turn"}}));
    let taken = on_failed_save(serde_json::json!({"timed_modifier": {"target": "actions", "change": "none", "duration": "until_end_of_next_turn"}}));
    assert!(stunned > 0.0);
    assert!((taken - 0.75 * stunned).abs() < 1e-9, "{taken} vs {stunned}");
}
