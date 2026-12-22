use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn rounds_left_is_the_opponents_hit_points_over_the_sides_damage() {
    let mut state = short_fight();
    assert!((rounds_left(&state, "a") - (30.0 + 20.0) / (10.0 + 15.0)).abs() < 1e-9);
    snapshot(&mut state, "a").actions.push(mender("mend", 40));
    assert!((rounds_left(&state, "a") - 2.0).abs() < 1e-9, "healing doesn't shorten the fight");
    for id in ["a", "b"] {
        snapshot(&mut state, id).actions = vec![mender("mend", 40)];
    }
    assert_eq!(rounds_left(&state, "a"), f64::from(BUFF_HORIZON));
}

#[test]
fn a_bearer_acts_first_when_its_turn_comes_before_any_able_opponents() {
    let mut state = short_fight();
    let order = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    state.initiative_order = order(&["a", "b", "x", "y"]);
    assert!(acts_before(&state, "a", "b"));
    assert!(!acts_before(&state, "a", "a"), "the actor's own buff");
    state.initiative_order = order(&["b", "y", "a", "x"]);
    assert!(!acts_before(&state, "a", "b"), "x comes up first, wrapping");
    afflict(&mut state, "x", Condition::Stunned);
    assert!(acts_before(&state, "a", "b"), "a stunned foe is skipped");
    state.initiative_order = order(&["b", "x", "y"]);
    assert!(!acts_before(&state, "a", "b"), "an actor out of the order");
}

#[test]
fn an_opponent_aiming_elsewhere_without_saves_leaves_concentration_safe() {
    assert_eq!(keep(&vigil(false)), 1.0);
}

#[test]
fn each_expected_hit_on_the_caster_is_a_dc_10_constitution_save() {
    let k = keep(&vigil(true));
    assert!((k - KEEP_DC_10.powf(CLAW_HITS)).abs() < 1e-9, "{k}");
}

#[test]
fn save_damage_sets_the_dc_at_half_and_can_make_the_save_hopeless() {
    let mut state = vigil(true);
    snapshot(&mut state, "brute").actions = vec![blast("blast", 53, false)];
    assert_eq!(keep(&state), 0.0, "DC 26 against Con +2");
    snapshot(&mut state, "brute").actions = vec![blast("blast", 30, false)];
    let k = keep(&state);
    assert!((k - 8.0 / 20.0).abs() < 1e-9, "DC 15 against Con +2: {k}");
}

#[test]
fn counted_damage_that_would_drop_the_caster_breaks_concentration() {
    let mut state = vigil(true);
    snapshot(&mut state, "brute").actions = vec![blast("blast", 20, false)];
    assert!(keep(&state) > 0.0);
    state.combatants.iter_mut().find(|c| c.id == "caster").unwrap().hp = 20;
    assert_eq!(keep(&state), 0.0);
}

#[test]
fn an_opponent_picks_its_action_by_the_damage_counted_on_the_caster() {
    let mut state = vigil(false);
    let multiattack = entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled",
        "effects": [{"multiattack": {"steps": [{"action": {"action_id": "claw", "count": 20}}]}}]}));
    snapshot(&mut state, "brute").actions = vec![multiattack, melee("claw", 5, "2d6"), blast("breath", 53, true)];
    assert_eq!(keep(&state), 0.0, "the breath catches the caster at DC 26 though the brute ranks the ally first");
}

#[test]
fn a_single_target_save_counts_only_from_an_opponent_aiming_at_the_caster() {
    let mut state = vigil(false);
    snapshot(&mut state, "brute").actions = vec![blast("bolt", 30, false)];
    assert_eq!(keep(&state), 1.0);
    snapshot(&mut state, "caster").actions = vec![flat("zap", 20)];
    assert!((keep(&state) - 8.0 / 20.0).abs() < 1e-9, "DC 15 against Con +2");
}

#[test]
fn advantage_on_constitution_saves_squares_the_failure_chance() {
    let mut state = vigil(true);
    state.active_modifiers.push(crate::encounter::ActiveModifier {
        target: ModifierTarget::SavingThrows { ability: Some(crate::stat_block::Ability::Con) },
        change: ModifierChange::Advantage,
        remaining: Duration::Rounds(10),
        source: Some("caster".into()),
        bearer: Some("caster".into()),
        source_ability: Some("ward".into()),
        ends_on_damage: false,
        on_end: vec![],
        started_round: 0, while_condition: None,
    });
    let k = keep(&state);
    let fail = 1.0 - KEEP_DC_10;
    assert!((k - (1.0 - fail * fail).powf(CLAW_HITS)).abs() < 1e-9, "{k}");
}

#[test]
fn an_attack_die_scores_as_its_mean_like_a_flat_bonus() {
    let state = haste_fight(25, 300);
    let die = value_on(&state, "striker", &[bonus(serde_json::json!("attack_rolls"), serde_json::json!({"add_dice": "1d4"}))]);
    let two = value_on(&state, "striker", &[bonus(serde_json::json!("attack_rolls"), serde_json::json!({"add": 2}))]);
    assert!(two.damage > 0.0 && (die.damage / two.damage - 1.25).abs() < 1e-9, "{die:?} {two:?}");
    assert_eq!(die.notes, ["+1d4 to attack rolls"]);
}

#[test]
fn a_positive_save_bonus_scores_save_point_value_per_point_of_incoming_save_damage() {
    let state = spitting_fight();
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let saves = ctx.incoming_rolls(ctx.combatant("striker").unwrap(), Rolls::Saves(None)).0;
    assert!(saves > 0.0);
    let saving = |change: serde_json::Value| value_on(&state, "striker", &[bonus(serde_json::json!({"saving_throws": {"ability": null}}), change)]);
    let die = saving(serde_json::json!({"add_dice": "1d4"}));
    let two = saving(serde_json::json!({"add": 2}));
    let rounds = die.horizon.map_or(f64::from(BUFF_HORIZON), |(r, _, _)| r);
    assert!((die.survival - saves * SAVE_POINT_VALUE * 2.5 * rounds).abs() < 1e-9, "{die:?}");
    assert!((two.survival - saves * SAVE_POINT_VALUE * 2.0 * rounds).abs() < 1e-9, "{two:?}");
    assert_eq!(die.notes, [format!("+1d4 on saves against {saves:.1} save damage")]);
    for debuff in [serde_json::json!({"subtract_dice": "1d4"}), serde_json::json!({"add": -2})] {
        let value = saving(debuff);
        assert_eq!((value.damage, value.survival), (0.0, 0.0), "{value:?}");
    }
    let wis = value_on(&state, "striker", &[bonus(serde_json::json!({"saving_throws": {"ability": "wis"}}), serde_json::json!({"add_dice": "1d4"}))]);
    assert_eq!(wis.survival, 0.0, "a Wisdom bonus doesn't help against a Dexterity save");
}

#[test]
fn the_policy_concentration_save_chance_matches_the_engine_with_a_flat_bonus_on() {
    let constants = PolicyConstants::default();
    let mut state = spitting_fight();
    state.active_modifiers.push(active("striker", serde_json::json!({"saving_throws": {"ability": null}}), serde_json::json!({"add": 3})));
    combatant(&mut state, "striker").concentration = Some("web".into());
    let policy = {
        let ctx = ctx(&state, &constants);
        ctx.save_success(ctx.combatant("striker").unwrap(), crate::stat_block::Ability::Con, 10)
    };
    let mut seeds = std::collections::BTreeMap::new();
    for seed in 0..1000 {
        seeds.entry(crate::rng::Stream::from_seed(seed).roll_die(20)).or_insert(seed);
    }
    assert_eq!(seeds.len(), 20);
    let engine_chance = |flat: bool| {
        let passed = seeds.values().filter(|seed| {
            let mut fight = state.clone();
            fight.settings.rules_vintage = RulesVintage::FlatSaveBonuses.gate(flat);
            let mut events = vec![];
            engine::apply_damage(&mut fight, &mut crate::rng::Stream::from_seed(**seed), "striker", 5, Some("brute"), false, false, &mut events).unwrap();
            events.iter().any(|e| e.kind == "concentration_save" && e.message.contains("passes"))
        });
        passed.count() as f64 / 20.0
    };
    assert!((engine_chance(true) - policy).abs() < 1e-9, "{} against {policy}", engine_chance(true));
    assert!((engine_chance(false) - (policy - 0.15)).abs() < 1e-9, "{} against {policy}", engine_chance(false));
}

#[test]
fn save_and_hit_chances_read_a_die_as_its_mean() {
    let constants = PolicyConstants::default();
    let chances = |change: Option<serde_json::Value>| {
        let mut state = spitting_fight();
        let striker = state.stat_blocks.iter_mut().find(|s| s.id == "striker").unwrap();
        striker.stat_block.actions = vec![melee("sword", 3, "2d6")];
        if let Some(change) = change {
            state.active_modifiers.push(active("striker", serde_json::json!({"saving_throws": {"ability": null}}), change.clone()));
            state.active_modifiers.push(active("striker", serde_json::json!("attack_rolls"), change));
        }
        let ctx = ctx(&state, &constants);
        let (striker, brute) = (ctx.combatant("striker").unwrap(), ctx.combatant("brute").unwrap());
        let block = ctx.block(striker).unwrap();
        let damage = ctx.ability_value(striker, block, &block.actions[0], brute, 0, Footing::default()).0.damage;
        (ctx.save_success(striker, crate::stat_block::Ability::Dex, 13), damage)
    };
    let (save_die, hit_die) = chances(Some(serde_json::json!({"add_dice": "1d4"})));
    let (save_two, hit_two) = chances(Some(serde_json::json!({"add": 2})));
    let (save_three, hit_three) = chances(Some(serde_json::json!({"add": 3})));
    let (save_none, hit_none) = chances(None);
    assert!((save_die - (save_two + save_three) / 2.0).abs() < 1e-9, "{save_die} {save_two} {save_three}");
    assert!((hit_die - (hit_two + hit_three) / 2.0).abs() < 1e-9, "{hit_die} {hit_two} {hit_three}");
    assert!(save_two > save_none && hit_two > hit_none);
    let (save_bane, _) = chances(Some(serde_json::json!({"subtract_dice": "1d4"})));
    assert!((save_bane - (save_none - 0.125)).abs() < 1e-9, "{save_bane} {save_none}");
}
