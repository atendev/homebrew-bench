use super::*;

#[test]
fn the_caster_hastes_the_ally_with_the_highest_incoming_damage() {
    let mut squire = block("squire", 30, 5);
    squire.actions.clear();
    let mut wall = block("wall", 30, 22);
    wall.actions.clear();
    let mut state = caster_with(vec![wall, squire]);
    only_haste(&mut state);
    let plan = choose_action(&state, "standard-caster-05");
    assert_eq!(plan.action_id, "haste");
    assert_eq!(plan.targets, ["squire"]);
    assert!(plan.reason.starts_with("haste on squire (+2 AC against "), "{}", plan.reason);
    assert!(plan.survival > 0.0 && plan.expected_damage == 0.0);
}

#[test]
fn ties_between_bearers_go_to_the_actor_then_the_lower_id() {
    let mut twin = block("b-twin", 30, 12);
    twin.actions.clear();
    let mut other = block("a-twin", 30, 12);
    other.actions.clear();
    let mut state = caster_with(vec![twin, other]);
    only_haste(&mut state);
    snapshot(&mut state, "standard-caster-05").armor_class[0].value = 12;
    assert_eq!(choose_action(&state, "standard-caster-05").targets, ["standard-caster-05"]);
    state.active_modifiers = hasted_by("x", "standard-caster-05");
    assert_eq!(choose_action(&state, "standard-caster-05").targets, ["a-twin"]);
}

#[test]
fn a_second_haste_on_an_already_hasted_ally_scores_zero() {
    let mut squire = block("squire", 30, 5);
    squire.actions.clear();
    let mut state = caster_with(vec![squire]);
    only_haste(&mut state);
    state.active_modifiers = hasted_by("someone", "squire");
    let plan = choose_action(&state, "standard-caster-05");
    assert_eq!(plan.targets, ["standard-caster-05"], "{}", plan.reason);
    state.active_modifiers.extend(hasted_by("someone", "standard-caster-05"));
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn slows_riders_add_no_buff_value_to_the_caster() {
    let mut state = caster_with(vec![]);
    let slow = entry(serde_json::json!({"id": "slow", "name": "Slow", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "slow", "slot_level": 3, "upcast": false}}]}));
    snapshot(&mut state, "standard-caster-05").actions = vec![slow];
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn a_self_modifier_is_valued_on_the_actor_only() {
    let mut squire = block("squire", 30, 5);
    squire.actions.clear();
    let mut state = caster_with(vec![squire]);
    let ward = entry(serde_json::json!({"id": "ward", "name": "Ward", "kind": "modeled",
        "effects": [{"timed_modifier": {"bearer": "self", "change": {"add": 3}, "duration": {"rounds": 1}, "source_ability": "ward", "target": "armor_class"}}]}));
    snapshot(&mut state, "standard-caster-05").actions = vec![ward];
    let plan = choose_action(&state, "standard-caster-05");
    assert!(plan.targets.is_empty());
    assert_eq!(plan.reason, "ward on standard-caster-05 (+3 AC against 13.2 attack damage)");
    let claw = 0.75 * 16.5 + 0.05 * 16.5;
    assert!((plan.survival - claw * 0.3).abs() < 1e-9, "{} vs {claw}", plan.survival);
}

#[test]
fn an_ac_buff_is_worth_nothing_against_a_monster_whose_damage_is_all_saves() {
    let mut state = caster_with(vec![]);
    snapshot(&mut state, "standard-caster-05").actions = vec![self_buff(serde_json::json!({"add": 3}), serde_json::json!("armor_class"))];
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_some());
    snapshot(&mut state, "ogre").actions = vec![breath("dex")];
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn save_advantage_counts_only_damage_from_saves_of_its_ability() {
    let mut state = caster_with(vec![]);
    let nimble = self_buff(serde_json::json!("advantage"), serde_json::json!({"saving_throws": {"ability": "dex"}}));
    snapshot(&mut state, "standard-caster-05").actions = vec![nimble];
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none(), "the claw is no save");
    snapshot(&mut state, "ogre").actions = vec![breath("con")];
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none(), "a Con save");
    snapshot(&mut state, "ogre").actions = vec![breath("dex")];
    let plan = choose_action(&state, "standard-caster-05");
    assert!(plan.reason.starts_with("ward on standard-caster-05 (advantage on dex saves against "), "{}", plan.reason);
    assert!(plan.survival > 0.0);
}

#[test]
fn a_bearer_that_cant_act_gets_no_extra_action_value() {
    let mut state = caster_with(vec![party_block("defender", 5), party_block("striker", 5)]);
    let striker = state.combatants.iter_mut().find(|c| c.id == "standard-striker-05").unwrap();
    striker.conditions.push(crate::encounter::ConditionInstance {
        source_ability: None,
        condition: Condition::Incapacitated,
        duration: Duration::UntilEndOfNextTurn,
        source: Some("standard-caster-05".into()),
        ends_on_damage: false,
        started_round: 0, zone: None, escape: None,
    });
    only_haste(&mut state);
    let plan = choose_action(&state, "standard-caster-05");
    assert_eq!(plan.targets, ["standard-defender-05"], "{}", plan.reason);
    state.combatants.retain(|c| c.id != "standard-defender-05");
    let plan = choose_action(&state, "standard-caster-05");
    assert!(!plan.reason.contains("extra action"), "{}", plan.reason);
}

#[test]
fn the_caster_hastes_the_striker_over_itself_once_the_extra_attack_counts() {
    let state = long_fight(vec![party_block("defender", 5), party_block("striker", 5)]);
    let plan = choose_action(&state, "standard-caster-05");
    assert_eq!((plan.action_id.as_str(), plan.targets.as_slice()), ("haste", ["standard-striker-05".to_string()].as_slice()), "{}", plan.reason);
    assert!(plan.reason.contains("extra action "), "{}", plan.reason);
    assert!(plan.expected_damage > 0.0);
    assert!(!plan.reason.contains("rounds at keep") && !plan.reason.contains("lethargy"), "a safe caster in a long fight: {}", plan.reason);
}

#[test]
fn the_caster_doesnt_haste_against_an_ogre_the_level_11_party_kills_within_a_round() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let ogre: StatBlock = serde_json::from_str(&std::fs::read_to_string(root.join("data/fixtures/ogre.json")).unwrap()).unwrap();
    let mut combatants = vec![fighter("ogre", "monsters", ogre.hit_points.average)];
    let mut blocks = vec![ogre];
    for archetype in crate::party::ARCHETYPES {
        let pc = party_block(archetype, 11);
        combatants.push(fighter(&pc.id, "party", pc.hit_points.average));
        blocks.push(pc);
    }
    let state = encounter(blocks, combatants);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let caster = ctx.combatant("standard-caster-11").unwrap();
    assert!(ctx.rounds_left(caster) < 1.0, "{}", ctx.rounds_left(caster));
    let plan = choose_action(&state, "standard-caster-11");
    assert_ne!(plan.action_id, "haste", "{}", plan.reason);
}

#[test]
fn a_safe_caster_in_a_long_fight_values_haste_over_the_whole_horizon() {
    let value = value_on(&haste_fight(5, 300), "striker", &haste_modifiers());
    assert!((value.extra_action - SWORD).abs() < 1e-9, "{value:?}");
    assert!((value.damage - SWORD * f64::from(BUFF_HORIZON)).abs() < 1e-9, "{value:?}");
    assert!(value.horizon.is_none() && value.lethargy == 0.0, "{value:?}");
}

#[test]
fn a_fight_with_half_a_round_left_halves_the_extra_action() {
    let state = haste_fight(5, 11);
    assert!((rounds_left(&state, "caster") - 11.0 / (5.0 + SWORD + f64::from(DECOY))).abs() < 1e-9);
    let value = value_on(&state, "striker", &haste_modifiers());
    assert!((value.damage - SWORD * 0.5).abs() < 1e-9, "{value:?}");
    let (rounds, h, k) = value.horizon.unwrap();
    assert!((rounds - 0.5).abs() < 1e-9 && (h - 0.5).abs() < 1e-9 && k == 1.0, "{value:?}");
}

#[test]
fn the_first_round_is_safe_when_the_bearer_acts_before_the_opponents() {
    let mut state = haste_fight(25, 300);
    let mut modifiers = haste_modifiers();
    for m in &mut modifiers {
        m.on_end.clear();
    }
    let k = KEEP_DC_10.powf(CLAW_HITS);
    assert!((keep(&state) - k).abs() < 1e-9);
    let value = value_on(&state, "striker", &modifiers);
    assert!((value.damage - SWORD * (1.0 + k)).abs() < 1e-9, "{value:?}");
    assert_eq!(value.lethargy, 0.0, "no on_end, no lethargy");
    state.initiative_order = ["caster", "brute", "striker", "decoy"].map(String::from).to_vec();
    let value = value_on(&state, "striker", &modifiers);
    assert!((value.damage - SWORD * (k + k * k)).abs() < 1e-9, "{value:?}");
}

#[test]
fn lethargy_costs_the_bearers_threat_times_the_chance_concentration_breaks() {
    let state = haste_fight(25, 300);
    let k = KEEP_DC_10.powf(CLAW_HITS);
    let cost = SWORD * (1.0 - k * k);
    let value = value_on(&state, "striker", &haste_modifiers());
    assert!((value.lethargy - cost).abs() < 1e-9, "{value:?}");
    assert!((value.damage - (SWORD * (1.0 + k) - cost)).abs() < 1e-9, "{value:?}");
    let haste = party_block("caster", 5).actions.into_iter().find(|a| a.id == "haste").unwrap();
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let caster = ctx.combatant("caster").unwrap();
    let plan = ctx.modifier_plan(caster, ctx.block(caster).unwrap(), &haste, Section::Action, None, &haste_modifiers()).unwrap();
    assert_eq!(plan.targets, ["striker"]);
    assert!(plan.reason.ends_with(&format!(", extra action 7.0, {:.1} of 2.0 rounds at keep {k:.2}, lethargy -{cost:.1})", 1.0 + k)), "{}", plan.reason);
}

#[test]
fn a_modifier_tied_to_concentration_by_a_repeat_save_is_valued_with_keep_and_lethargy_as_a_concentration_one() {
    let state = haste_fight(25, 300);
    let tied = |concentration: bool| -> Vec<TimedModifier> {
        let mut modifiers = haste_modifiers();
        modifiers.iter_mut().for_each(|m| m.duration = Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration });
        modifiers
    };
    let plain = value_on(&state, "striker", &haste_modifiers());
    let with_flag = value_on(&state, "striker", &tied(true));
    assert!(plain.lethargy > 0.0 && (with_flag.lethargy - plain.lethargy).abs() < 1e-9, "{plain:?} {with_flag:?}");
    assert!((with_flag.damage - plain.damage).abs() < 1e-9, "{plain:?} {with_flag:?}");
    let without_flag = value_on(&state, "striker", &tied(false));
    assert_eq!(without_flag.lethargy, 0.0, "{without_flag:?}");
}

#[test]
fn a_see_invisible_modifier_scores_nothing() {
    let state = haste_fight(25, 300);
    let mut modifier = haste_modifiers().remove(0);
    modifier.target = ModifierTarget::SeeInvisible;
    modifier.change = ModifierChange::None;
    modifier.duration = crate::effect::Duration::Permanent;
    modifier.on_end = vec![];
    let value = value_on(&state, "striker", &[modifier]);
    assert_eq!((value.damage, value.survival), (0.0, 0.0), "{value:?}");
}

#[test]
fn a_shield_like_self_buff_is_cut_to_the_rounds_left_without_keep_or_lethargy() {
    let state = haste_fight(25, 26);
    let shield: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": {"add": 5}, "duration": {"rounds": 1},
        "source_ability": "shield", "target": "armor_class"}))
    .unwrap();
    let h = 26.0 / (25.0 + SWORD + f64::from(DECOY));
    let value = value_on(&state, "caster", &[shield]);
    let (rounds, cut, k) = value.horizon.unwrap();
    assert!((rounds - h).abs() < 1e-9 && (cut - h).abs() < 1e-9 && k == 1.0, "{value:?}");
    assert_eq!(value.lethargy, 0.0);
    let claw = 0.70 * 7.0 + 0.05 * 7.0;
    assert!((value.survival - claw * AC_POINT_VALUE * 5.0 * h).abs() < 1e-9, "{value:?}");
}

#[test]
fn disadvantage_on_attacks_against_the_caster_scores_survival_like_five_ac() {
    let state = haste_fight(25, 26);
    let blur: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": "disadvantage", "duration": {"rounds": 1},
        "source_ability": "blur", "target": {"attacks_against": null}}))
    .unwrap();
    let h = 26.0 / (25.0 + SWORD + f64::from(DECOY));
    let value = value_on(&state, "caster", &[blur]);
    let claw = 0.70 * 7.0 + 0.05 * 7.0;
    assert_eq!(value.damage, 0.0, "{value:?}");
    assert!((value.survival - claw * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * h).abs() < 1e-9, "{value:?}");
}

#[test]
fn the_caster_doesnt_recast_haste_while_it_holds_one() {
    let mut squire = block("squire", 30, 5);
    squire.actions.clear();
    let mut state = caster_with(vec![squire, party_block("striker", 5)]);
    only_haste(&mut state);
    state.active_modifiers = hasted_by("standard-caster-05", "standard-striker-05");
    assert_eq!(choose_action(&state, "standard-caster-05").targets, ["squire"]);
    state.combatants.iter_mut().find(|c| c.id == "standard-caster-05").unwrap().concentration = Some("haste".into());
    assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn a_modifier_tied_to_concentration_by_a_repeat_save_counts_as_held_and_an_untied_one_does_not() {
    let held_as = |tied: bool| {
        recast_after_holding(|state| {
            state.active_modifiers = hasted_by("standard-caster-05", "standard-striker-05");
            for m in &mut state.active_modifiers {
                m.remaining = Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: tied };
            }
        })
    };
    assert!(!held_as(true), "a tied modifier is held: recasting would end it");
    assert!(held_as(false), "a bare until_save is not held by concentration");
}

#[test]
fn a_condition_the_caster_put_on_an_opponent_counts_as_held_whatever_its_duration() {
    for duration in [Duration::Rounds(3), Duration::Concentration, Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: true }, Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: false }] {
        let recast = recast_after_holding(|state| {
            let ogre = state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap();
            ogre.conditions.push(crate::encounter::ConditionInstance { condition: Condition::Paralyzed, duration: duration.clone(), source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
        });
        assert!(!recast, "{duration:?}");
    }
    assert!(recast_after_holding(|_| {}), "with nothing held the caster may cast");
}

#[test]
fn a_concentration_spell_sitting_only_on_downed_or_gone_creatures_may_be_recast() {
    let held_on = |down: &str, hp: i32, gone: bool| {
        recast_after_holding(|state| {
            state.active_modifiers = hasted_by("standard-caster-05", down);
            if gone {
                state.combatants.retain(|c| c.id != down);
            } else {
                state.combatants.iter_mut().find(|c| c.id == down).unwrap().hp = hp;
            }
        })
    };
    assert!(!held_on("standard-striker-05", 10, false), "a haste on a living ally still refuses the recast");
    assert!(held_on("standard-striker-05", 0, false), "a haste on a creature at 0 HP no longer holds the caster");
    assert!(held_on("standard-striker-05", 10, true), "nor does one on a creature gone from the encounter");
}

#[test]
fn one_live_instance_among_dead_ones_still_refuses_the_recast() {
    let recast = recast_after_holding(|state| {
        state.active_modifiers = hasted_by("standard-caster-05", "standard-striker-05");
        let mut living = hasted_by("standard-caster-05", "squire");
        state.active_modifiers.append(&mut living);
        state.combatants.iter_mut().find(|c| c.id == "standard-striker-05").unwrap().hp = 0;
    });
    assert!(!recast);
}

#[test]
fn a_condition_on_an_opponent_at_zero_hit_points_no_longer_holds_the_caster() {
    let recast = recast_after_holding(|state| {
        let ogre = state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap();
        ogre.hp = 0;
        ogre.conditions.push(crate::encounter::ConditionInstance { condition: Condition::Paralyzed, duration: Duration::Concentration, source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
    });
    assert!(recast);
}

#[test]
fn a_mark_is_the_riders_crit_weighted_average_times_the_expected_hits_over_the_horizon() {
    let state = marking_fight(300);
    let value = value_on(&state, "brute", &[mark_of("1d6", "necrotic", "any")]);
    let per_round = (0.70 + 0.05) * 3.5;
    let (h, k) = (f64::from(BUFF_HORIZON).min(rounds_left(&state, "caster")), keep(&state));
    assert!((value.damage - per_round * weighted_rounds(h, k, false)).abs() < 1e-9, "{value:?}");
    assert!(value.notes.iter().any(|n| n.starts_with("mark of 1d6 Necrotic")), "{value:?}");
}

#[test]
fn a_mark_is_cut_to_the_rounds_the_target_survives_and_read_after_resistance() {
    let mut state = marking_fight(300);
    state.combatants.iter_mut().find(|c| c.id == "brute").unwrap().hp = 10;
    let constants = PolicyConstants::default();
    let drop = ctx(&state, &constants).rounds_to_drop(ctx(&state, &constants).combatant("caster").unwrap(), ctx(&state, &constants).combatant("brute").unwrap());
    assert!(drop < 1.0, "{drop}");
    let short = value_on(&state, "brute", &[mark_of("1d6", "necrotic", "any")]);
    let (_, h, k) = short.horizon.unwrap();
    assert!((h - drop).abs() < 1e-9 && k <= 1.0, "{short:?}");
    let mut resistant = marking_fight(300);
    snapshot(&mut resistant, "brute").damage_resistances = vec![crate::stat_block::DamageType::Necrotic];
    let plain = value_on(&marking_fight(300), "brute", &[mark_of("1d6", "necrotic", "any")]).damage;
    let resisted = value_on(&resistant, "brute", &[mark_of("1d6", "necrotic", "any")]).damage;
    assert!(resisted > 0.0 && (resisted - plain / 2.0).abs() < 1e-9, "{resisted} {plain}");
}

#[test]
fn a_mark_scores_nothing_on_a_creature_the_action_doesnt_attack_or_with_no_matching_hit() {
    let mut state = marking_fight(300);
    let mut second = block("second", 300, 12);
    second.actions.push(melee("claw", 5, "2d6"));
    state.stat_blocks.push(crate::encounter::StatBlockSnapshot::from_stat_block("second".into(), second));
    state.combatants.push(fighter("second", "monsters", 300));
    let marks = [mark_of("1d6", "necrotic", "any")];
    let (a, b) = (value_on(&state, "brute", &marks).damage, value_on(&state, "second", &marks).damage);
    assert!((a > 0.0) != (b > 0.0), "only the opponent the Action goes at carries the mark: {a} {b}");
    let none = value_on(&marking_fight(300), "brute", &[mark_of("1d6", "necrotic", "ranged")]);
    assert_eq!(none.damage, 0.0, "a dagger never matches a ranged filter: {none:?}");
}

#[test]
fn a_weapon_mark_ignores_the_attack_a_spell_makes_and_counts_the_one_a_dagger_makes() {
    let mut spell = marking_fight(300);
    snapshot(&mut spell, "caster").actions = vec![entry(serde_json::json!({"id": "fire-bolt", "name": "fire-bolt", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "fire-bolt", "slot_level": null, "upcast": false}}]}))];
    let weapon = [mark_of("1d6", "necrotic", "weapon")];
    let any = [mark_of("1d6", "necrotic", "any")];
    assert_eq!(value_on(&spell, "brute", &weapon).damage, 0.0, "Fire Bolt is a spell attack");
    assert!(value_on(&spell, "brute", &any).damage > 0.0, "an any-mark fires on Fire Bolt");
    assert!(value_on(&marking_fight(300), "brute", &weapon).damage > 0.0, "a dagger is a weapon attack");
}

#[test]
fn an_extra_action_plan_is_one_allowed_attack_and_needs_an_extra_action() {
    let mut state = caster_with(vec![party_block("defender", 5)]);
    let extra = |state: &EncounterState| choose(state, "standard-defender-05", Section::Extra, &PolicyConstants::default());
    assert!(extra(&state).is_none());
    state.active_modifiers = hasted_by("standard-caster-05", "standard-defender-05");
    assert!(choose_action(&state, "standard-defender-05").action_id == "multiattack");
    let plan = extra(&state).expect("an extra action plan");
    assert_eq!((plan.action_id.as_str(), plan.section), ("longsword", Section::Extra));
    assert!(plan.log_line().starts_with("DECISION standard-defender-05 extra action: longsword -> ogre"), "{}", plan.log_line());
    state.combatants.iter_mut().find(|c| c.id == "standard-defender-05").unwrap().action_economy.extra_action_used = true;
    assert!(extra(&state).is_none());
}

#[test]
fn movement_left_reads_speed_modifiers_on_the_bearer() {
    let mut state = duel(["1d8", "1d8"], [20, 20]);
    let hasted = |bearer: Option<&str>| crate::encounter::ActiveModifier {
        target: ModifierTarget::Speed,
        change: ModifierChange::Double,
        remaining: crate::effect::Duration::Concentration,
        source: Some("b".into()),
        bearer: bearer.map(Into::into),
        source_ability: Some("haste".into()),
        ends_on_damage: false,
        on_end: vec![],
        started_round: 0,
    };
    state.active_modifiers.push(hasted(Some("a")));
    state.combatants[1].action_economy.movement_used_feet = 5;
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    assert_eq!(ctx.movement_left(ctx.combatant("a").unwrap()), 55);
    assert_eq!(ctx.movement_left(ctx.combatant("b").unwrap()), 30);
    assert_eq!(ctx.movement_left(ctx.combatant("a").unwrap()), engine::walk_speed(&state, &state.combatants[1]) - 5);
}
