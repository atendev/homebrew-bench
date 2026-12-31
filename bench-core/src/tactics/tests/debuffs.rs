use super::*;
use crate::rules_vintage::RulesVintage;

fn caster_plan(state: &EncounterState, effects: Vec<serde_json::Value>) -> Option<Plan> {
    effect_plan(state, "caster", "fx", effects)
}

fn rider_plan(state: &EncounterState, effect: &Effect) -> Option<Plan> {
    caster_plan(state, vec![serde_json::to_value(effect).unwrap()])
}

fn rider_damage(state: &EncounterState, effect: &Effect) -> f64 {
    rider_plan(state, effect).map_or(0.0, |plan| plan.expected_damage)
}

fn rider_control(state: &EncounterState, effect: &Effect) -> f64 {
    rider_plan(state, effect).map_or(0.0, |plan| plan.control)
}

fn debuff_plan(state: &EncounterState, modifiers: &[TimedModifier]) -> Option<Plan> {
    caster_plan(state, modifiers.iter().map(|m| serde_json::json!({"timed_modifier": m})).collect())
}

fn timed(source: &str, target: serde_json::Value, change: serde_json::Value, duration: serde_json::Value) -> TimedModifier {
    serde_json::from_value(serde_json::json!({"change": change, "duration": duration, "source_ability": source, "target": target})).unwrap()
}

/// The chance the brute fails a save, read off the damage of a save that deals 7 on a failure.
fn fail_chance(state: &EncounterState, ability: &str, dc: i32) -> f64 {
    let save = serde_json::json!({"saving_throw": {"ability": ability, "dc": dc, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "2d6", "type": "force"}]}});
    caster_plan(state, vec![save]).expect("a plan").expected_damage / 7.0
}

fn in_order(state: &EncounterState, ids: &[&str]) -> EncounterState {
    let mut state = state.clone();
    state.initiative_order = ids.iter().map(|id| id.to_string()).collect();
    state
}

#[test]
fn repeat_damage_is_its_average_times_the_chance_sum_over_the_horizon_and_needs_repeat_saves() {
    let mut state = haste_fight(25, 300);
    let off = rider_damage(&state, &dread(false));
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let p = fail_chance(&state, "wis", 15);
    let on = rider_damage(&state, &dread(false));
    assert_eq!(off, 0.0);
    assert!((on - 7.0 * (p + p.powi(2)) * p).abs() < 1e-9, "{on} {p}");
    assert!(rider_damage(&state, &dread(true)) < on, "concentration keep cuts the tied value");
}

#[test]
fn slows_ac_and_dexterity_penalties_score_as_damage_on_a_failed_save() {
    let state = scorching_fight(300);
    let concentration = serde_json::json!({"concentration": null});
    let armor = timed("slow", serde_json::json!("armor_class"), serde_json::json!({"add": -2}), concentration.clone());
    let dexterity = timed("slow", serde_json::json!({"saving_throws": {"ability": "dex"}}), serde_json::json!({"add": -2}), concentration);
    let (ac, dex) = (debuff_plan(&state, &[armor.clone()]).expect("a plan"), debuff_plan(&state, &[dexterity.clone()]).expect("a plan"));
    assert!(ac.expected_damage > 0.0 && dex.expected_damage > 0.0, "{ac:?} {dex:?}");
    let both = debuff_plan(&state, &[armor, dexterity]).expect("a plan");
    assert!((both.expected_damage - ac.expected_damage - dex.expected_damage).abs() < 1e-9 && both.control == 0.0 && both.survival == 0.0, "{both:?}");
    assert!(both.reason.contains("-2 AC against ") && both.reason.contains(" attack damage"), "{}", both.reason);
    assert!(both.reason.contains("-2 on dex saves against ") && both.reason.contains(" dex save damage"), "{}", both.reason);
    let by_save = rider_plan(&state, &spell_save("slow", 15)).expect("a plan");
    let p_fail = fail_chance(&state, "wis", 15);
    assert!(p_fail > 0.0 && by_save.control == 0.0, "{by_save:?}");
    assert!((by_save.expected_damage - p_fail * both.expected_damage).abs() < 1e-9, "{by_save:?} {both:?}");
}

#[test]
fn banes_die_reads_as_its_mean_on_attacks_as_control_and_on_saves_as_damage() {
    let state = scorching_fight(300);
    let bane = spell_save("bane", 13);
    let value = debuff_plan(&state, &spell_modifiers(&bane)).expect("a plan");
    assert!(value.control > 0.0 && value.expected_damage > 0.0, "{value:?}");
    assert!(value.reason.contains("-1d4 to attack rolls against ") && value.reason.contains("-1d4 on saves against "), "{}", value.reason);
    let concentrating = |target: serde_json::Value, change: serde_json::Value| debuff_plan(&state, &[debuff("bane", target, change)]).expect("a plan");
    let attacks = serde_json::json!("attack_rolls");
    let (die, one) = (concentrating(attacks.clone(), serde_json::json!({"subtract_dice": "1d4"})), concentrating(attacks, serde_json::json!({"add": -1})));
    assert!(one.control > 0.0 && (die.control / one.control - 2.5).abs() < 1e-9, "{} {}", die.control, one.control);
    let saves = serde_json::json!({"saving_throws": {"ability": null}});
    let (die, one) = (concentrating(saves.clone(), serde_json::json!({"subtract_dice": "1d4"})), concentrating(saves, serde_json::json!({"add": -1})));
    assert!(one.expected_damage > 0.0 && (die.expected_damage / one.expected_damage - 2.5).abs() < 1e-9, "{} {}", die.expected_damage, one.expected_damage);
    let by_save = rider_plan(&state, &bane).expect("a plan");
    let p_fail = fail_chance(&state, "cha", 13);
    assert!((by_save.control - p_fail * value.control).abs() < 1e-9 && (by_save.expected_damage - p_fail * value.expected_damage).abs() < 1e-9, "{by_save:?}");
}

#[test]
fn an_on_hit_disadvantage_rider_scores_the_bearers_threat_as_control_by_the_hit_chance() {
    let state = haste_fight(25, 300);
    let hex = |modifier: i32| -> Effect {
        entry(serde_json::json!({"id": "hex-blade", "name": "hex-blade", "kind": "modeled", "effects": [{"attack": {"modifier": modifier, "reach": 5, "target_count": 1,
            "damage": [{"dice": "1d8", "type": "slashing"}],
            "on_hit": [{"timed_modifier": {"change": "disadvantage", "duration": {"rounds": 1}, "source_ability": "hex-blade", "target": "attack_rolls"}}]}}]}))
        .effects[0]
            .clone()
    };
    let curse = timed("hex-blade", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage"), serde_json::json!({"rounds": 1}));
    let bearer = debuff_plan(&state, &[curse]).expect("a plan").control;
    assert!(bearer > 0.0);
    let (hit, miss) = (rider_control(&state, &hex(5)), rider_control(&state, &hex(3)));
    assert!((hit / bearer - 0.7).abs() < 1e-9, "{hit} {bearer}");
    assert!((hit / miss - 0.7 / 0.6).abs() < 1e-9, "{hit} {miss}");
}

#[test]
fn a_concentration_debuff_is_weighted_by_keep_with_no_safe_first_round_and_cut_to_the_rounds_left() {
    let armor = |duration: serde_json::Value| timed("slow", serde_json::json!("armor_class"), serde_json::json!({"add": -2}), duration);
    let concentration = armor(serde_json::json!({"concentration": null}));
    let damage = |state: &EncounterState, modifier: &TimedModifier| debuff_plan(state, std::slice::from_ref(modifier)).map_or(0.0, |plan| plan.expected_damage);
    let long = scorching_fight(300);
    let full = damage(&long, &armor(serde_json::json!({"rounds": BUFF_HORIZON})));
    let held = damage(&long, &concentration);
    assert!(held > 0.0 && held < full, "concentration keep cuts the value: {held} {full}");
    let short = scorching_fight(60);
    assert!(damage(&short, &concentration) > 0.0 && damage(&short, &concentration) < held, "a short fight cuts the rounds left");
    let after = damage(&in_order(&short, &["brute", "caster", "striker", "decoy"]), &concentration);
    assert_eq!(damage(&in_order(&short, &["caster", "brute", "striker", "decoy"]), &concentration), after, "an opponent never gets a safe round");
}

#[test]
fn a_change_on_the_side_it_doesnt_serve_scores_zero() {
    let state = scorching_fight(300);
    let harmful = [
        debuff("curse", serde_json::json!("armor_class"), serde_json::json!({"add": -2})),
        debuff("curse", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage")),
        debuff("curse", serde_json::json!({"saving_throws": {"ability": null}}), serde_json::json!({"subtract_dice": "1d4"})),
    ];
    let own: Vec<TimedModifier> = harmful
        .into_iter()
        .map(|mut m| {
            m.bearer = ModifierBearer::Actor;
            m
        })
        .collect();
    let plan = debuff_plan(&state, &own);
    assert!(plan.is_none_or(|plan| (plan.expected_damage, plan.control, plan.survival) == (0.0, 0.0, 0.0)));
}

#[test]
fn a_second_slow_on_a_slowed_foe_scores_zero_on_both_paths() {
    let mut state = scorching_fight(300);
    let slow = spell_save("slow", 15);
    assert!(rider_damage(&state, &slow) > 0.0);
    let curse = entry(serde_json::json!({"id": "slow", "name": "slow", "kind": "modeled",
        "effects": [{"timed_modifier": {"change": {"add": -2}, "duration": {"concentration": null}, "source_ability": "slow", "target": "armor_class"}}]}));
    snapshot(&mut state, "caster").actions = vec![curse];
    assert_eq!(choose_action(&state, "caster").targets, ["brute"]);
    state.active_modifiers.push(serde_json::from_value(serde_json::json!({"target": "armor_class", "change": {"add": -2}, "remaining": {"concentration": null},
        "source": "someone", "bearer": "brute", "source_ability": "slow"})).unwrap());
    assert!(choose(&state, "caster", Section::Action, &PolicyConstants::default()).is_none());
    assert_eq!((rider_damage(&state, &slow), rider_control(&state, &slow)), (0.0, 0.0));
}

#[test]
fn riders_that_reach_each_other_through_incoming_damage_still_score_finite() {
    let rending = |id: &str| entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1,
        "damage": [{"dice": "1d8", "type": "slashing"}],
        "on_hit": [{"timed_modifier": {"change": {"add": -2}, "duration": {"rounds": 2}, "source_ability": id, "target": "armor_class"}}]}}]}));
    let mut state = haste_fight(25, 300);
    snapshot(&mut state, "striker").actions = vec![rending("rend")];
    snapshot(&mut state, "brute").actions = vec![rending("maul")];
    let plan = choose_action(&state, "striker");
    let plain = 0.7 * 4.5 + 0.05 * 4.5;
    assert_eq!(plan.targets, ["brute"], "{}", plan.reason);
    assert!(plan.expected_damage > plain && plan.expected_damage.is_finite(), "the rider scores on top of the hit: {plan:?}");
}

#[test]
fn a_no_save_harmful_modifier_is_cast_on_an_opponent_while_haste_never_picks_one() {
    let state = scorching_fight(300);
    let withering = debuff("withering-curse", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage"));
    let plan = debuff_plan(&state, &[withering]).expect("a plan");
    assert_eq!(plan.targets, ["brute"], "{}", plan.reason);
    assert!(plan.control > 0.0 && (plan.score - plan.control).abs() < 1e-9, "{plan:?}");
    assert!(plan.reason.starts_with("fx on brute (disadvantage on attack rolls against "), "{}", plan.reason);
    let plan = debuff_plan(&state, &haste_modifiers()).expect("a plan");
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
    let off = rider_control(&state, &stoned(2, 1, false));
    assert_eq!(off, rider_control(&state, &plain_stone()), "ignored without repeat_saves");
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let base = rider_control(&state, &plain_stone());
    let counted = rider_control(&state, &stoned(2, 1, false));
    assert!(counted > base, "a likely conversion to Petrified is worth more than Restrained alone: {counted} vs {base}");
    assert!(rider_control(&state, &stoned(4, 1, false)) < counted, "a longer count converts less often");
    assert!(rider_control(&state, &stoned(2, 3, false)) > counted, "more successes needed to end it, so more time to convert");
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
    let (counted, plain) = (rider_damage(&state, &counted), rider_damage(&state, &plain));
    assert!(plain > 0.0);
    assert!(counted < plain, "{counted} vs {plain}");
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
        rider_damage(&state, &counted) / rider_damage(&state, &plain)
    };
    assert!((share(true) - share(false)).abs() < 1e-9, "{} vs {}", share(true), share(false));
}

#[test]
fn a_concentration_tied_save_count_is_weighed_by_the_chance_concentration_holds() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let free = rider_control(&state, &stoned(4, 1, false));
    let tied = rider_control(&state, &stoned(4, 1, true));
    assert!(tied < free, "{tied} vs {free}");
}

#[test]
fn a_save_count_is_worth_nothing_on_a_target_immune_to_the_whole_group() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    snapshot(&mut state, "brute").condition_immunities.push(Condition::Restrained);
    assert_eq!(rider_control(&state, &stoned(2, 1, false)), 0.0);
}

#[test]
fn a_save_count_leaves_the_parts_of_a_failure_outside_the_group_undiscounted() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let push: Effect = serde_json::from_value(serde_json::json!({"forced_move": {"feet": 35, "direction": "push"}})).unwrap();
    let delta = |mut effect: Effect| {
        let without = rider_control(&state, &effect);
        if let Effect::SavingThrow(s) = &mut effect {
            s.on_failure.push(push.clone());
        }
        rider_control(&state, &effect) - without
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
    let control = |condition, actions| rider_control(&state, &takes_actions_on(condition, actions));
    let threat = control("stunned", false);
    assert!(threat > 0.0);
    let share = |condition| condition_factor(condition) / condition_factor(Condition::Stunned);
    assert!((control("poisoned", false) / threat - share(Condition::Poisoned)).abs() < 1e-9);
    assert!((control("poisoned", true) / threat - NO_ACTION_FACTOR / condition_factor(Condition::Stunned)).abs() < 1e-9);
    assert!((control("stunned", true) / threat - share(Condition::Stunned)).abs() < 1e-9);
}

#[test]
fn a_standalone_no_actions_modifier_is_worth_the_same_factor() {
    let state = haste_fight(25, 300);
    let on_failed_save = |rider: serde_json::Value| {
        let save = serde_json::json!({"saving_throw": {"ability": "con", "dc": 15, "half_on_success": false,
            "no_damage_on_success": false, "damage": [], "on_failure": [rider]}});
        rider_control(&state, &serde_json::from_value(save).unwrap())
    };
    let stunned = on_failed_save(serde_json::json!({"condition": {"condition": "stunned", "duration": "until_end_of_turn"}}));
    let taken = on_failed_save(serde_json::json!({"timed_modifier": {"target": "actions", "change": "none", "duration": "until_end_of_next_turn"}}));
    assert!(stunned > 0.0);
    assert!((taken / stunned - NO_ACTION_FACTOR).abs() < 1e-9, "{taken} vs {stunned}");
}

#[test]
fn a_repeat_save_in_the_actions_does_not_recurse_past_the_nesting_limit() {
    let mut state = scorching_fight(100);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    for effect in [stoned(2, 1, false), dread(false), stoned(2, 1, true), dread(true)] {
        for brute_holds_it_too in [false, true] {
            let mut state = state.clone();
            let ability = entry(serde_json::json!({"id": "fx", "name": "fx", "kind": "modeled", "effects": [effect]}));
            if brute_holds_it_too {
                snapshot(&mut state, "brute").actions.push(ability.clone());
            }
            snapshot(&mut state, "caster").actions = vec![ability];
            let plan = choose(&state, "caster", Section::Action, &PolicyConstants::default()).expect("a plan");
            assert_eq!(plan.action_id, "fx", "{}", plan.reason);
            assert!(plan.score > 0.0, "{plan:?}");
        }
    }
}

#[test]
fn a_turn_start_curse_counts_its_damage_and_its_forced_dodge() {
    let curse = |on_failure: serde_json::Value| {
        let save = |on_failure: serde_json::Value| {
            serde_json::json!({"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure}})
        };
        save(serde_json::json!([{"timed_modifier": {"target": "turn_start", "change": "none", "duration": {"concentration": null},
            "source_ability": "curse", "on_turn_start": [save(on_failure)]}}]))
    };
    let state = vigil(true);
    let damage = caster_plan(&state, vec![curse(serde_json::json!([{"damage": {"dice": "20d1", "type": "fire"}}]))]).expect("a plan");
    assert!(damage.expected_damage > 20.0, "it fires more than once: {}", damage.reason);
    let capped = caster_plan(&state, vec![curse(serde_json::json!([{"damage": {"dice": "900d1", "type": "fire"}}]))]).expect("a plan");
    assert!(capped.expected_damage <= 300.0, "{}", capped.reason);
    let dodge = caster_plan(&state, vec![curse(serde_json::json!(["forced_dodge"]))]).expect("a plan");
    assert!(dodge.control > 0.0, "{}", dodge.reason);
}

fn restrained() -> crate::effect::ConditionEffect {
    let Effect::Condition(c) = takes_actions_on("restrained", false) else { unreachable!() };
    c
}

fn condition_on_brute(state: &EncounterState, condition: &crate::effect::ConditionEffect, nesting: u8) -> Value {
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(state, &constants, Some(Section::Action));
    ctx.threat_nesting.set(nesting);
    let (caster, brute) = (ctx.combatant("caster").unwrap(), ctx.combatant("brute").unwrap());
    ctx.condition_value(Scored { actor: caster, magic: Default::default() }, condition, None, brute, 0)
}

#[test]
fn a_landed_restrained_is_worth_half_the_threat_plus_our_sides_advantage_against_it() {
    let state = haste_fight(25, 300);
    let plan = rider_plan(&state, &takes_actions_on("restrained", false)).expect("a plan");
    let stunned = rider_control(&state, &takes_actions_on("stunned", false));
    assert!((plan.control / stunned - AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS).abs() < 1e-9);
    // Only the striker's sword rolls to hit, and it averages `SWORD`.
    assert!((plan.expected_damage - AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * SWORD).abs() < 1e-9, "{}", plan.expected_damage);
    assert_eq!(rider_damage(&state, &takes_actions_on("poisoned", false)), 0.0);
}

/// A second monster that outranks the brute as the party's top target.
fn add_champion(state: &mut EncounterState) {
    let mut champion = block("champion", 300, 12);
    champion.actions.push(melee("maul", 9, "8d10"));
    state.stat_blocks.push(crate::encounter::StatBlockSnapshot { id: champion.id.clone(), hash: String::new(), stat_block: champion });
    let mut fighter = fighter("champion", "monsters", 300);
    for other in &mut state.combatants {
        if other.side_id == "party" {
            other.ranges.insert("champion".into(), RangeBand::Near);
            fighter.ranges.insert(other.id.clone(), RangeBand::Near);
        }
    }
    state.combatants.push(fighter);
}

#[test]
fn restrained_gives_no_advantage_inside_a_threat_read_or_off_the_top_target() {
    let mut state = haste_fight(25, 300);
    assert!(condition_on_brute(&state, &restrained(), 0).later > 0.0);
    let nested = condition_on_brute(&state, &restrained(), 1);
    assert_eq!(nested.later, 0.0);
    assert!(nested.control > 0.0);

    add_champion(&mut state);
    let off_top = condition_on_brute(&state, &restrained(), 0);
    assert_eq!(off_top.later, 0.0);
    assert!(off_top.control > 0.0);
}

fn outlined() -> Effect {
    serde_json::from_value(serde_json::json!({"timed_modifier": {"bearer": "target", "change": "advantage", "duration": {"rounds": 2},
        "source_ability": "faerie-fire", "target": {"attacks_against": null}}}))
    .unwrap()
}

fn outlined_brute(state: &EncounterState, nesting: u8) -> Value {
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(state, &constants, Some(Section::Action));
    ctx.threat_nesting.set(nesting);
    let (caster, brute) = (ctx.combatant("caster").unwrap(), ctx.combatant("brute").unwrap());
    ctx.rider_value(Scored { actor: caster, magic: Default::default() }, &[outlined()], brute, 0, Footing::default())
}

/// What Advantage adds to one sword swing at the brute: +30 hits at the 95% cap, so the hit
/// chance goes 0.95 to 0.9975 and the crit chance 0.05 to 0.0975.
const SWORD_GAIN: f64 = SWORD * 0.095;

/// What it adds to one dagger stab: +5 against AC 12 goes 0.7 to 0.91 to hit, 1d4.
const DAGGER_GAIN: f64 = 2.5 * (0.21 + 0.0475);

#[test]
fn advantage_on_attacks_against_the_top_target_is_worth_our_sides_advantage_each_round() {
    let state = haste_fight(25, 300);
    let value = outlined_brute(&state, 0);
    let expected = SWORD_GAIN * 2.0;
    assert!((value.later - expected).abs() < 1e-9, "{}", value.later);
    assert_eq!((value.control, value.damage), (0.0, 0.0));
    let plan = debuff_plan(&state, &[timed("faerie-fire", serde_json::json!({"attacks_against": null}), "advantage".into(), serde_json::json!({"rounds": 2}))]).expect("a plan");
    assert!((plan.expected_damage - expected).abs() < 1e-9, "{}", plan.expected_damage);
}

#[test]
fn advantage_on_attacks_against_stops_at_the_hit_that_drops_the_target() {
    let mut state = haste_fight(25, 300);
    state.combatants.iter_mut().find(|c| c.id == "brute").unwrap().hp = 65;
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(&state, &constants, Some(Section::Action));
    let drop = ctx.rounds_to_drop(ctx.combatant("caster").unwrap(), ctx.combatant("brute").unwrap());
    assert!(drop > 1.0 && drop < 2.0, "{drop}");
    let value = outlined_brute(&state, 0);
    let expected = SWORD_GAIN * drop;
    assert!((value.later - expected).abs() < 1e-9, "{}", value.later);
}

/// What the outline lands through `lands` is worth to a caster who also holds a dagger.
fn outline_through(state: &EncounterState, lands: serde_json::Value, action_cast: bool) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(state, &constants, Some(Section::Action));
    let (caster, brute) = (ctx.combatant("caster").unwrap(), ctx.combatant("brute").unwrap());
    let effect: Effect = serde_json::from_value(lands).unwrap();
    let footing = Footing { action_cast, magic: Magic::Spell, ..Footing::default() };
    ctx.effect_value(caster, ctx.block(caster).unwrap(), &effect, brute, 0, footing).0.later
}

#[test]
fn an_action_casts_advantage_leaves_out_the_casters_first_round() {
    let state = marking_fight(300);
    let outline = serde_json::to_value(outlined()).unwrap();
    let through_save = hold::save(vec![outline.clone()]);
    let through_hit = serde_json::json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [], "on_hit": [outline]}});
    let side = SWORD_GAIN + DAGGER_GAIN;
    for lands in [through_save, through_hit] {
        let bonus_action = outline_through(&state, lands.clone(), false);
        let action = outline_through(&state, lands, true);
        assert!(bonus_action > 0.0);
        assert!((action / bonus_action - (2.0 * side - DAGGER_GAIN) / (2.0 * side)).abs() < 1e-9, "{action} {bonus_action}");
    }
}

#[test]
fn advantage_adds_nothing_where_the_roll_already_has_it_or_cancels() {
    let mut state = haste_fight(25, 300);
    afflict(&mut state, "brute", Condition::Restrained);
    assert_eq!(outlined_brute(&state, 0).later, 0.0);
    afflict(&mut state, "striker", Condition::Poisoned);
    assert_eq!(outlined_brute(&state, 0).later, 0.0);
}

#[test]
fn advantage_cancels_a_rolls_only_disadvantage() {
    let mut state = haste_fight(25, 300);
    afflict(&mut state, "striker", Condition::Poisoned);
    // From 0.9025 to hit and 0.0025 to crit back to 0.95 and 0.05.
    let value = outlined_brute(&state, 0);
    assert!((value.later - SWORD * 0.095 * 2.0).abs() < 1e-9, "{}", value.later);
}

#[test]
fn advantage_on_attacks_against_scores_nothing_inside_a_threat_read_or_off_the_top_target() {
    let mut state = haste_fight(25, 300);
    assert_eq!(outlined_brute(&state, 1).later, 0.0);
    add_champion(&mut state);
    assert_eq!(outlined_brute(&state, 0).later, 0.0);
}

#[test]
fn an_allys_restraining_attack_reads_as_its_own_damage_in_expected_attack_damage() {
    let mut state = haste_fight(25, 300);
    let striker = state.stat_blocks.iter_mut().find(|b| b.id == "striker").expect("striker");
    let Effect::Attack(sword) = &mut striker.stat_block.actions.last_mut().expect("sword").effects[0] else { unreachable!() };
    sword.on_hit.push(takes_actions_on("restrained", false));
    let advantage = condition_on_brute(&state, &restrained(), 0).later;
    assert!((advantage - AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * SWORD).abs() < 1e-9, "{advantage}");
}

#[test]
fn restraining_a_target_that_rolls_no_attacks_still_opens_it_to_ours() {
    let mut state = haste_fight(25, 300);
    snapshot(&mut state, "brute").actions = vec![blast("gout", 12, false)];
    let value = condition_on_brute(&state, &restrained(), 0);
    assert_eq!(value.control, 0.0);
    assert!((value.later - AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * SWORD).abs() < 1e-9, "{}", value.later);
}

#[test]
fn blinded_is_priced_like_restrained() {
    let state = haste_fight(25, 300);
    let blinded = condition_on_brute(&state, &crate::effect::ConditionEffect { condition: Condition::Blinded, ..restrained() }, 0);
    let held = condition_on_brute(&state, &restrained(), 0);
    assert!(blinded.later > 0.0 && (blinded.later - held.later).abs() < 1e-9, "{} {}", blinded.later, held.later);
    assert!((blinded.control - held.control).abs() < 1e-9, "{} {}", blinded.control, held.control);
}
