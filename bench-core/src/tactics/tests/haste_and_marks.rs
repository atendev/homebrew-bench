use super::*;

fn buff_plan(state: &EncounterState, caster: &str, modifiers: &[TimedModifier]) -> Option<Plan> {
    let effects = modifiers.iter().map(|m| serde_json::json!({"timed_modifier": m})).collect();
    effect_plan(state, caster, "buff", effects)
}

fn without_on_end(mut modifiers: Vec<TimedModifier>) -> Vec<TimedModifier> {
    modifiers.iter_mut().for_each(|m| m.on_end.clear());
    modifiers
}

fn striker_haste(state: &EncounterState) -> f64 {
    let plan = buff_plan(state, "caster", &without_on_end(haste_modifiers())).expect("a plan");
    assert_eq!(plan.targets, ["striker"], "{}", plan.reason);
    plan.expected_damage
}

fn held(state: &EncounterState) -> f64 {
    let probe = |duration: serde_json::Value| {
        let modifier: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": {"add": 2}, "duration": duration,
            "source_ability": "probe", "target": "attack_rolls"}))
        .unwrap();
        buff_plan(state, "caster", &[modifier]).map_or(0.0, |plan| plan.expected_damage)
    };
    let timed = probe(serde_json::json!({"rounds": 2}));
    assert!(timed > 0.0);
    let ratio = probe(serde_json::json!({"concentration": null})) / timed;
    ((1.0 + 8.0 * ratio).sqrt() - 1.0) / 2.0
}

fn lethargy_of(plan: &Plan) -> f64 {
    plan.reason.split("lethargy -").nth(1).map_or(0.0, |rest| rest.trim_end_matches(')').parse().unwrap())
}

fn marked(state: &EncounterState, dice: &str, attack: &str) -> Option<Plan> {
    buff_plan(state, "caster", &[mark_of(dice, "necrotic", attack)])
}

fn with_second_foe(mut state: EncounterState) -> EncounterState {
    let mut second = block("second", 300, 12);
    second.actions.push(melee("claw", 5, "2d6"));
    state.stat_blocks.push(crate::encounter::StatBlockSnapshot::from_stat_block("second".into(), second));
    state.combatants.push(fighter("second", "monsters", 300));
    state
}

fn mark_damage(state: &EncounterState, dice: &str) -> f64 {
    marked(state, dice, "any").map_or(0.0, |plan| plan.expected_damage)
}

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
    assert_eq!(plan.kind, PlanKind::Modifier);
    assert!(plan.reason.contains("+3 AC against 13.2 attack damage"), "{}", plan.reason);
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
    striker.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(),
        source_ability: None,
        condition: Condition::Incapacitated,
        duration: Duration::UntilEndOfNextTurn,
        source: Some("standard-caster-05".into()),
        ends_on_damage: false,
        started_round: 0, zone: None, escape: None,
        grapple: None,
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
    let ogre = crate::testing::fixture("ogre");
    let mut combatants = vec![fighter("ogre", "monsters", ogre.hit_points.average)];
    let mut blocks = vec![ogre];
    for archetype in crate::party::ARCHETYPES {
        let pc = party_block(archetype, 11);
        combatants.push(fighter(&pc.id, "party", pc.hit_points.average));
        blocks.push(pc);
    }
    let mut state = encounter(blocks, combatants);
    let plan = choose_action(&state, "standard-caster-11");
    assert_ne!(plan.action_id, "haste", "{}", plan.reason);
    snapshot(&mut state, "standard-caster-11").actions.retain(|a| a.id == "haste");
    let constants = PolicyConstants::default();
    let short = choose(&state, "standard-caster-11", Section::Action, &constants).map_or(0.0, |plan| plan.score);
    state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap().hp = 1000;
    let long = choose(&state, "standard-caster-11", Section::Action, &constants).expect("a long fight is worth a haste").score;
    assert!(long > short, "{long} {short}");
}

#[test]
fn a_safe_caster_in_a_long_fight_values_haste_over_the_whole_horizon() {
    let plan = buff_plan(&haste_fight(5, 300), "caster", &haste_modifiers()).expect("a plan");
    assert_eq!(plan.targets, ["striker"], "{}", plan.reason);
    assert!((plan.expected_damage - SWORD * f64::from(BUFF_HORIZON)).abs() < 1e-9, "{}", plan.reason);
    assert!(plan.reason.contains("extra action 7.0"), "{}", plan.reason);
    assert!(!plan.reason.contains("rounds at keep") && !plan.reason.contains("lethargy"), "{}", plan.reason);
}

#[test]
fn a_fight_with_half_a_round_left_halves_the_extra_action() {
    let long = striker_haste(&haste_fight(5, 300));
    let short = striker_haste(&haste_fight(5, 11));
    assert!((short / long - 0.25).abs() < 1e-9, "half a round of the two the long fight counts: {short} {long}");
    let plan = buff_plan(&haste_fight(5, 11), "caster", &without_on_end(haste_modifiers())).unwrap();
    assert!(plan.reason.contains("0.5 of 0.5 rounds at keep 1.00"), "{}", plan.reason);
}

#[test]
fn the_first_round_is_safe_when_the_bearer_acts_before_the_opponents() {
    let mut state = haste_fight(25, 300);
    let k = held(&state);
    assert!(k < 1.0);
    assert!((striker_haste(&state) - SWORD * (1.0 + k)).abs() < 1e-9);
    state.initiative_order = ["caster", "brute", "striker", "decoy"].map(String::from).to_vec();
    assert!((striker_haste(&state) - SWORD * (k + k * k)).abs() < 1e-9);
}

#[test]
fn lethargy_costs_the_bearers_threat_times_the_chance_concentration_breaks() {
    let state = haste_fight(25, 300);
    let k = held(&state);
    let free = striker_haste(&state);
    let plan = buff_plan(&state, "caster", &haste_modifiers()).expect("a plan");
    assert_eq!(plan.targets, ["striker"], "{}", plan.reason);
    let cost = free - plan.expected_damage;
    assert!(cost > 0.0 && (cost - lethargy_of(&plan)).abs() < 0.05, "{cost}: {}", plan.reason);
    assert!(plan.reason.contains(&format!("rounds at keep {k:.2}")), "{}", plan.reason);
    let safe = buff_plan(&haste_fight(5, 300), "caster", &haste_modifiers()).unwrap();
    assert_eq!(lethargy_of(&safe), 0.0, "{}", safe.reason);
    let mut hard = haste_fight(25, 300);
    snapshot(&mut hard, "brute").actions = vec![blast("blast", 30, false)];
    let tougher = buff_plan(&hard, "caster", &haste_modifiers()).unwrap();
    assert!(held(&hard) < k && lethargy_of(&tougher) > cost, "{}", tougher.reason);
}

#[test]
fn a_modifier_tied_to_concentration_by_a_repeat_save_is_valued_with_keep_and_lethargy_as_a_concentration_one() {
    let state = haste_fight(25, 300);
    let tied = |concentration: bool| -> Vec<TimedModifier> {
        let mut modifiers = haste_modifiers();
        modifiers.iter_mut().for_each(|m| m.duration = Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration, on_damage: None, turn_end: true });
        modifiers
    };
    let plain = buff_plan(&state, "caster", &haste_modifiers()).unwrap();
    let with_flag = buff_plan(&state, "caster", &tied(true)).unwrap();
    assert!(lethargy_of(&plain) > 0.0 && lethargy_of(&with_flag) == lethargy_of(&plain), "{} {}", plain.reason, with_flag.reason);
    assert!((with_flag.expected_damage - plain.expected_damage).abs() < 1e-9, "{} {}", plain.reason, with_flag.reason);
    let without_flag = buff_plan(&state, "caster", &tied(false)).unwrap();
    assert_eq!(lethargy_of(&without_flag), 0.0, "{}", without_flag.reason);
}

#[test]
fn a_see_invisible_modifier_scores_nothing() {
    let state = haste_fight(25, 300);
    let mut modifier = haste_modifiers().remove(0);
    modifier.target = ModifierTarget::SeeInvisible;
    modifier.change = ModifierChange::None;
    modifier.duration = crate::effect::Duration::Permanent;
    modifier.on_end = vec![];
    assert!(buff_plan(&state, "caster", &[modifier]).is_none());
}

fn shield() -> TimedModifier {
    serde_json::from_value(serde_json::json!({"bearer": "self", "change": {"add": 5}, "duration": {"rounds": 1}, "source_ability": "shield", "target": "armor_class"})).unwrap()
}

#[test]
fn a_shield_like_self_buff_is_cut_to_the_rounds_left_without_keep_or_lethargy() {
    let long = buff_plan(&haste_fight(25, 300), "caster", &[shield()]).expect("a plan");
    let short = buff_plan(&haste_fight(25, 26), "caster", &[shield()]).expect("a plan");
    let h = 26.0 / (25.0 + SWORD + f64::from(DECOY));
    assert!((short.survival / long.survival - h).abs() < 1e-9, "{} {}", short.survival, long.survival);
    assert!(short.reason.contains("at keep 1.00") && !short.reason.contains("lethargy"), "{}", short.reason);
}

#[test]
fn disadvantage_on_attacks_against_the_caster_scores_survival_like_five_ac() {
    let state = haste_fight(25, 26);
    let blur: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": "disadvantage", "duration": {"rounds": 1},
        "source_ability": "blur", "target": {"attacks_against": null}}))
    .unwrap();
    let blurred = buff_plan(&state, "caster", &[blur]).expect("a plan");
    let mut armored = shield();
    armored.change = serde_json::from_value(serde_json::json!({"add": ATTACK_DISADVANTAGE_POINTS as i32})).unwrap();
    let armor = buff_plan(&state, "caster", &[armored]).expect("a plan");
    assert_eq!(blurred.expected_damage, 0.0);
    assert!((blurred.survival - armor.survival).abs() < 1e-9, "{} {}", blurred.survival, armor.survival);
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
                m.remaining = Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: tied, on_damage: None, turn_end: true };
            }
        })
    };
    assert!(!held_as(true), "a tied modifier is held: recasting would end it");
    assert!(held_as(false), "a bare until_save is not held by concentration");
}

#[test]
fn a_condition_the_caster_put_on_an_opponent_refuses_the_recast_only_if_concentration_holds_it() {
    let tied = |concentration: bool| Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration, on_damage: None, turn_end: true };
    for (duration, held) in [(Duration::Concentration, true), (tied(true), true), (tied(false), false), (Duration::Rounds(3), false)] {
        let recast = recast_after_holding(|state| {
            let ogre = state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap();
            ogre.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition: Condition::Blinded, duration: duration.clone(), source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
        });
        assert_eq!(recast, !held, "{duration:?}");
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
        ogre.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition: Condition::Paralyzed, duration: Duration::Concentration, source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
    });
    assert!(recast);
}

#[test]
fn an_invisibility_concentration_holds_on_a_standing_ally_refuses_the_recast() {
    let held = |bearer: &str, condition: Condition, duration: Duration, hp: i32| {
        recast_after_holding(|state| {
            let ally = state.combatants.iter_mut().find(|c| c.id == bearer).unwrap();
            ally.hp = hp;
            ally.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), condition, duration, source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None });
        })
    };
    for ally in ["standard-striker-05", "standard-caster-05"] {
        assert!(!held(ally, Condition::Invisible, Duration::Concentration, 10), "recasting would end the invisibility on {ally}");
    }
    assert!(held("standard-striker-05", Condition::Invisible, Duration::Rounds(3), 10), "concentration does not hold it");
    assert!(held("standard-striker-05", Condition::Restrained, Duration::Concentration, 10), "a harm to an ally is no reason to keep concentrating");
    assert!(held("standard-striker-05", Condition::Invisible, Duration::Concentration, 0), "a downed ally no longer holds the caster");
}

#[test]
fn a_mark_is_the_riders_crit_weighted_average_times_the_expected_hits_over_the_horizon() {
    let state = marking_fight(300);
    let plan = marked(&state, "1d6", "any").expect("a plan");
    assert_eq!(plan.targets, ["brute"], "{}", plan.reason);
    assert!(plan.expected_damage > 0.0 && plan.reason.contains("mark of 1d6 Necrotic"), "{}", plan.reason);
    assert!((mark_damage(&state, "2d6") / plan.expected_damage - 2.0).abs() < 1e-9, "a rider's worth is its average");
    assert!(mark_damage(&marking_fight(10), "1d6") < plan.expected_damage);
}

#[test]
fn a_mark_is_cut_to_the_rounds_the_target_survives_and_read_after_resistance() {
    let at = |hp: i32| mark_damage(&with_second_foe(marking_fight(hp)), "1d6");
    assert!(at(5) < at(10) && at(10) < at(300), "{} {} {}", at(5), at(10), at(300));
    assert!(at(5) > 0.0);
    let mut resistant = marking_fight(300);
    snapshot(&mut resistant, "brute").damage_resistances = vec![crate::stat_block::DamageType::Necrotic];
    let plain = at(300);
    let resisted = mark_damage(&with_second_foe(resistant), "1d6");
    assert!(resisted > 0.0 && (resisted - plain / 2.0).abs() < 1e-9, "{resisted} {plain}");
}

#[test]
fn a_mark_scores_nothing_on_a_creature_the_action_doesnt_attack_or_with_no_matching_hit() {
    let state = with_second_foe(marking_fight(30));
    let plan = marked(&state, "1d6", "any").expect("a plan");
    assert_eq!(plan.targets, ["brute"], "only the opponent the Action goes at carries the mark: {}", plan.reason);
    assert!(marked(&marking_fight(300), "1d6", "ranged").is_none(), "a dagger never matches a ranged filter");
}

#[test]
fn a_weapon_mark_ignores_the_attack_a_spell_makes_and_counts_the_one_a_dagger_makes() {
    let mut spell = marking_fight(300);
    snapshot(&mut spell, "caster").actions = vec![entry(serde_json::json!({"id": "fire-bolt", "name": "fire-bolt", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "fire-bolt", "slot_level": null, "upcast": false}}]}))];
    assert!(marked(&spell, "1d6", "weapon").is_none(), "Fire Bolt is a spell attack");
    assert!(marked(&spell, "1d6", "any").is_some(), "an any-mark fires on Fire Bolt");
    assert!(marked(&marking_fight(300), "1d6", "weapon").is_some(), "a dagger is a weapon attack");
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
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    state.active_modifiers.push(crate::encounter::ActiveModifier { magic: Default::default(),
        target: ModifierTarget::Speed,
        change: ModifierChange::Double,
        remaining: crate::effect::Duration::Concentration,
        source: Some("b".into()),
        bearer: Some("a".into()),
        source_ability: Some("haste".into()),
        ends_on_damage: false,
        on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 0, while_condition: None,
    });
    state.combatants[1].action_economy.movement_used_feet = 5;
    let feet = |id: &str| choose_action(&state, id).movement[0].feet;
    assert_eq!(feet("a"), 55);
    assert_eq!(feet("b"), 30);
    assert_eq!(feet("a"), engine::walk_speed(&state, &state.combatants[1]) - 5);
}

/// `marking_fight` where the caster's one Action casts `spell`, a homebrew spell of `effects`.
fn casting_fight(effects: Vec<serde_json::Value>) -> EncounterState {
    let mut state = marking_fight(300);
    let spell = crate::testing::homebrew_spell("test-spell", 1, "action", serde_json::json!({"concentration": true, "effects": effects}));
    state.homebrew_spells.push(spell);
    snapshot(&mut state, "caster").actions = vec![entry(serde_json::json!({"id": "test-spell", "name": "test-spell", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "test-spell", "slot_level": null, "upcast": false}}]}))];
    state
}

fn spell_damage_mark() -> TimedModifier {
    debuff("curse", serde_json::json!({"extra_damage": {"dice": "1d8", "type": "necrotic", "from": "source", "spell_damage": true}}), serde_json::json!("none"))
}

#[test]
fn a_spell_damage_mark_counts_the_casts_that_damage_without_an_attack_roll() {
    let blast = serde_json::json!({"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": true, "no_damage_on_success": false,
        "damage": [{"dice": "2d6", "magical": true, "type": "fire"}]}});
    let state = casting_fight(vec![blast]);
    assert!(marked(&state, "1d8", "any").is_none(), "a plain mark has no attack roll to ride");
    let plan = buff_plan(&state, "caster", &[spell_damage_mark()]).expect("a plan");
    assert!(plan.reason.contains("on 1.0 expected hits"), "{}", plan.reason);
}

#[test]
fn a_mark_goes_on_any_target_the_action_plan_hits_not_only_the_top_one() {
    let mut state = with_second_foe(marking_fight(5));
    let blast = serde_json::json!({"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": true, "no_damage_on_success": false,
        "damage": [{"dice": "2d6", "magical": true, "type": "fire"}]}});
    let spell = crate::testing::homebrew_spell("test-spell", 1, "action", serde_json::json!({"target_count": 2, "effects": [blast]}));
    state.homebrew_spells.push(spell);
    snapshot(&mut state, "caster").actions = vec![entry(serde_json::json!({"id": "test-spell", "name": "test-spell", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "test-spell", "slot_level": null, "upcast": false}}]}))];
    let action = choose_action(&state, "caster");
    assert_eq!(action.targets, ["brute", "second"], "{}", action.reason);
    let plan = buff_plan(&state, "caster", &[spell_damage_mark()]).expect("a plan");
    assert_eq!(plan.targets, ["second"], "the longer-lived target of the two: {}", plan.reason);
}

/// `marking_fight` with a second foe, where the caster has no movement left and is engaged with
/// `engaged` only.
fn rooted(engaged: Option<&str>) -> EncounterState {
    let mut state = with_second_foe(marking_fight(300));
    let caster = state.combatants.iter_mut().find(|c| c.id == "caster").unwrap();
    caster.engagement.extend(engaged.map(String::from));
    caster.action_economy.movement_used_feet = 30;
    state
}

#[test]
fn a_weapon_mark_follows_the_dagger_to_a_target_that_is_not_top_ranked() {
    let plan = marked(&rooted(Some("second")), "1d6", "any").expect("a plan");
    assert_eq!(plan.targets, ["second"], "the brute is out of reach: {}", plan.reason);
}

#[test]
fn a_mark_is_still_valued_on_the_top_target_when_no_action_reaches_anyone() {
    let plan = marked(&rooted(None), "1d6", "any").expect("a plan");
    assert_eq!(plan.targets, ["brute"], "{}", plan.reason);
}

#[test]
fn a_buff_action_worth_more_over_its_rounds_does_not_hide_the_attack_from_a_mark() {
    let mut state = marking_fight(300);
    let alone = mark_damage(&state, "1d6");
    let rally = entry(serde_json::json!({"id": "rally", "name": "rally", "kind": "modeled",
        "effects": [{"timed_modifier": {"bearer": "target", "change": {"add": 10}, "duration": {"rounds": 10}, "source_ability": "rally", "target": "attack_rolls"}}]}));
    snapshot(&mut state, "caster").actions.push(rally);
    let buff = choose_action(&state, "caster");
    assert_eq!(buff.action_id, "rally", "{}", buff.reason);
    assert_eq!(mark_damage(&state, "1d6"), alone);
}

#[test]
fn a_mark_a_cast_lands_with_the_action_skips_its_first_round() {
    let mark = serde_json::json!({"timed_modifier": mark_of("1d8", "necrotic", "any")});
    let mut state = casting_fight(vec![mark.clone()]);
    snapshot(&mut state, "caster").actions.push(melee("dagger", 5, "1d4"));
    let constants = PolicyConstants::default();
    let cast = snapshot(&mut state, "caster").actions[0].clone();
    let damage = |ability: &AbilityEntry, section: Section| {
        let ctx = Ctx::new(&state, &constants, Some(section));
        let actor = ctx.combatant("caster").unwrap();
        ctx.plan_for(actor, ctx.block(actor).unwrap(), ability, section).expect("a plan").expected_damage
    };
    let direct = entry(serde_json::json!({"id": "mark", "name": "mark", "kind": "modeled", "effects": [mark]}));
    assert_eq!(damage(&cast, Section::Bonus), damage(&direct, Section::Action), "a Bonus Action mark scores as before");
    assert!(damage(&cast, Section::Action) < damage(&cast, Section::Bonus));
}

#[test]
fn a_curse_on_attacks_against_the_caster_counts_only_when_the_caster_is_the_bearers_target() {
    let curse = || debuff("curse", serde_json::json!("attack_rolls_against_source"), serde_json::json!("disadvantage"));
    let plan = buff_plan(&vigil(true), "caster", &[curse()]).expect("a plan");
    assert_eq!(plan.targets, ["brute"]);
    assert!(plan.survival > 0.0, "{}", plan.reason);
    assert!(buff_plan(&vigil(false), "caster", &[curse()]).map_or(true, |plan| plan.survival == 0.0));
}

/// `casting_fight` whose caster can make the save DC and has an `8d10` dagger for the mark to ride.
fn save_fight(on_failure: Vec<serde_json::Value>) -> EncounterState {
    let save = serde_json::json!({"saving_throw": {"ability": "wis", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": on_failure}});
    let mut state = casting_fight(vec![save]);
    snapshot(&mut state, "caster").spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 30, attack_bonus: 5 });
    snapshot(&mut state, "caster").actions.push(melee("dagger", 5, "8d10"));
    state
}

fn plan_of(state: &EncounterState, ability: &AbilityEntry, section: Section) -> Plan {
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(state, &constants, Some(section));
    let actor = ctx.combatant("caster").unwrap();
    ctx.plan_for(actor, ctx.block(actor).unwrap(), ability, section).expect("a plan")
}

/// The first ability's expected damage as an Action and as a Bonus Action.
fn action_and_bonus(state: &EncounterState) -> (f64, f64) {
    let ability = state.stat_blocks.iter().find(|s| s.id == "caster").unwrap().stat_block.actions[0].clone();
    (plan_of(state, &ability, Section::Action).expected_damage, plan_of(state, &ability, Section::Bonus).expected_damage)
}

fn marked_entry(effect: serde_json::Value) -> EncounterState {
    let mut state = casting_fight(vec![]);
    snapshot(&mut state, "caster").actions = vec![
        entry(serde_json::json!({"id": "mark", "name": "mark", "kind": "modeled", "effects": [effect]})),
        melee("dagger", 5, "8d10"),
    ];
    state
}

#[test]
fn a_mark_a_failed_save_lands_skips_its_first_round_only_when_the_cast_takes_the_action() {
    let mark = serde_json::json!({"timed_modifier": mark_of("1d8", "necrotic", "any")});
    let banded = serde_json::json!({"hit_point_bands": {"bands": [{"max": 1000, "effects": [mark]}]}});
    let chosen = serde_json::json!({"choose_one": {"options": [{"id": "rot", "effects": [mark]}, {"id": "blight", "effects": [mark]}]}});
    for on_failure in [mark, banded, chosen] {
        let (action, bonus) = action_and_bonus(&save_fight(vec![on_failure.clone()]));
        assert!(action > 0.0 && action < bonus, "{on_failure}: {action} vs {bonus}");
        let no_cast = serde_json::json!({"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": true, "damage": [],
            "on_failure": [on_failure]}});
        assert_eq!(bonus, action_and_bonus(&marked_entry(no_cast)).0, "{on_failure}: no drop at Bonus Action cost");
    }
}

#[test]
fn a_damage_curse_loses_the_top_rank_only_because_of_the_drop() {
    let curse = serde_json::json!({"choose_one": {"options": [
        {"id": "damage", "effects": [{"timed_modifier": mark_of("2d8", "necrotic", "any")}]},
        {"id": "armor", "effects": [{"timed_modifier": debuff("curse", serde_json::json!("armor_class"), serde_json::json!({"add": -1}))}]},
    ]}});
    let state = save_fight(vec![curse]);
    let ability = state.stat_blocks.iter().find(|s| s.id == "caster").unwrap().stat_block.actions[0].clone();
    let choice = |section| plan_of(&state, &ability, section).choice;
    assert_eq!(choice(Section::Bonus).as_deref(), Some("damage"));
    assert_eq!(choice(Section::Action).as_deref(), Some("armor"));
}

#[test]
fn a_mark_that_no_save_of_an_action_cast_lands_keeps_its_first_round() {
    let mark = serde_json::json!({"timed_modifier": mark_of("1d8", "necrotic", "any")});
    let save = serde_json::json!({"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [mark]}});
    let attack = |on_hit: serde_json::Value| serde_json::json!({"attack": {"modifier": 5, "range": [60, 60], "target_count": 1, "damage": [], "on_hit": [on_hit]}});
    let banded = serde_json::json!({"hit_point_bands": {"bands": [{"max": 1000, "effects": [mark]}]}});
    let on_hit = [mark.clone(), banded, save.clone()].map(|on_hit| casting_fight(vec![attack(on_hit)]));
    for mut state in on_hit {
        snapshot(&mut state, "caster").actions.push(melee("dagger", 5, "8d10"));
        let (action, bonus) = action_and_bonus(&state);
        assert!(action > 0.0, "the mark is valued");
        assert_eq!(action, bonus, "an on_hit mark");
    }
    let (action, bonus) = action_and_bonus(&marked_entry(save));
    assert!(action > 0.0);
    assert_eq!(action, bonus, "a save no cast makes");
}

#[test]
fn a_save_count_subtracts_the_same_dropped_mark_that_was_added() {
    let share = |section_of: fn((f64, f64)) -> f64| {
        let mut mark = mark_of("1d8", "necrotic", "any");
        mark.duration = serde_json::from_value(serde_json::json!({"until_save": {"ability": "wis"}})).unwrap();
        let mut plain = save_fight(vec![serde_json::json!({"timed_modifier": mark})]);
        plain.settings.rules_vintage = crate::rules_vintage::RulesVintage::RepeatSaves;
        snapshot(&mut plain, "caster").spellcasting.as_mut().unwrap().save_dc = 12;
        let mut counted = plain.clone();
        let spell = counted.homebrew_spells.iter_mut().find(|s| s.id == "test-spell").unwrap();
        let Effect::SavingThrow(save) = &mut spell.effects[0] else { panic!("a save") };
        save.save_count = Some(serde_json::from_value(serde_json::json!({"failures": 3, "successes": 1,
            "conditions": [{"condition": "petrified", "duration": "permanent"}]})).unwrap());
        snapshot(&mut counted, "brute").condition_immunities.push(Condition::Petrified);
        section_of(action_and_bonus(&counted)) / section_of(action_and_bonus(&plain))
    };
    let (action, bonus) = (share(|v| v.0), share(|v| v.1));
    assert!(action > 0.0 && action < 1.0, "{action}");
    assert!((action - bonus).abs() < 1e-9, "{action} vs {bonus}");
}
