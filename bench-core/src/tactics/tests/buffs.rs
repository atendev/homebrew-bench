use super::*;

/// What the counter is worth to its reactor: the highest price on a limited use at which it
/// still takes the reaction.
fn worth(state: &EncounterState, window: &ReactionWindow) -> f64 {
    let mut state = state.clone();
    snapshot(&mut state, &window.reactor_id).reactions.iter_mut().for_each(limited_pool);
    let takes = |price: f64| {
        let mut constants = PolicyConstants::default();
        constants.weights.resource_cost = price;
        decide_reaction(&state, window, &constants).0 != ReactionAnswer::Pass
    };
    if !takes(0.0) {
        return 0.0;
    }
    let (mut low, mut high) = (0.0, 1000.0);
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if takes(mid) {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

fn ogre_counters(mut state: EncounterState) -> EncounterState {
    snapshot(&mut state, "ogre").reactions.push(entry(serde_json::json!({"id": "counter", "name": "Counter", "kind": "modeled",
        "trigger": {"spell_cast": {"caster": "enemy"}},
        "effects": [{"cast": {"spell_id": "counterspell", "slot_level": null, "upcast": false}}]})));
    snapshot(&mut state, "ogre").spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 40, attack_bonus: 0 });
    state
}

fn cast_window(spell: &str, level: u8, targets: &[&str]) -> ReactionWindow {
    ReactionWindow {
        reactor_id: "ogre".into(),
        trigger: WindowTrigger::SpellCast {
            caster_id: "standard-caster-05".into(),
            spell_id: spell.into(),
            level,
            target_ids: targets.iter().map(|t| t.to_string()).collect(),
            origin: None,
        },
        options: vec![engine::ReactionOption { id: "counter".into(), name: "Counter".into() }],
    }
}

fn denied(state: &EncounterState, spell: &str, level: u8, targets: &[&str]) -> f64 {
    worth(state, &cast_window(spell, level, targets))
}

fn revive(state: &EncounterState, origin: Option<&str>) -> (f64, String) {
    let window = counter_window_from("cure-wounds", 1, "archer", origin);
    (worth(state, &window), decide_reaction(state, &window, &PolicyConstants::default()).1)
}

#[test]
fn a_limited_counter_denies_a_buff() {
    let state = countering();
    let (answer, reason) = decide_reaction(&state, &counter_window("haste", 3, "archer"), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
}

#[test]
fn a_counter_values_a_buff_as_the_casters_plan_scores_it() {
    let state = ogre_counters(haste_party());
    let plan = choose_action(&state, "standard-caster-05");
    assert_eq!(plan.targets, ["squire"]);
    let value = denied(&state, "haste", 3, &["squire"]);
    assert!(value > 0.0 && (value - plan.score).abs() < 1e-9, "{value} {}", plan.score);
}

#[test]
fn a_buff_already_on_its_target_is_nothing_to_deny() {
    let mut state = ogre_counters(haste_party());
    state.active_modifiers = hasted_by("someone", "squire");
    assert_eq!(denied(&state, "haste", 3, &["squire"]), 0.0);
}

#[test]
fn a_buff_on_several_targets_is_worth_each_of_them_once() {
    let mut state = ogre_counters(haste_party());
    homebrew(&mut state, "group-ward", serde_json::json!([ac_bonus("target", "group-ward")]));
    let (caster, squire) = (denied(&state, "group-ward", 2, &["standard-caster-05"]), denied(&state, "group-ward", 2, &["squire"]));
    let both = denied(&state, "group-ward", 2, &["standard-caster-05", "squire", "squire"]);
    assert!(caster + squire > 0.0 && (both - caster - squire).abs() < 1e-9, "{both} {caster} {squire}");
}

#[test]
fn a_self_buff_counts_once_whether_or_not_the_cast_names_a_target() {
    let mut state = ogre_counters(haste_party());
    homebrew(&mut state, "iron-skin", serde_json::json!([ac_bonus("self", "iron-skin")]));
    let bare = denied(&state, "iron-skin", 2, &[]);
    assert!(bare > 0.0);
    assert_eq!(denied(&state, "iron-skin", 2, &["standard-caster-05"]), bare);
}

#[test]
fn a_cast_that_also_attacks_counts_only_the_casters_own_modifiers() {
    let mut state = ogre_counters(haste_party());
    let bolt = serde_json::json!({"attack": {"attack_type": "ranged", "modifier": 5, "range": [60, 60], "target_count": 1,
        "damage": [{"dice": "2d6", "modifier": 0, "type": "fire"}], "on_hit": []}});
    homebrew(&mut state, "bolt", serde_json::json!([bolt]));
    homebrew(&mut state, "warded-bolt", serde_json::json!([bolt, ac_bonus("self", "warded-bolt")]));
    homebrew(&mut state, "marking-bolt", serde_json::json!([bolt, ac_bonus("target", "marking-bolt")]));
    homebrew(&mut state, "ward", serde_json::json!([ac_bonus("self", "ward")]));
    let damage = denied(&state, "bolt", 2, &["ogre"]);
    let own = denied(&state, "ward", 2, &[]);
    assert!((denied(&state, "warded-bolt", 2, &["ogre"]) - damage - own).abs() < 1e-9);
    assert_eq!(denied(&state, "marking-bolt", 2, &["ogre"]), damage);
}

#[test]
fn a_heal_counts_what_it_restores_and_a_revival_counts_the_ally_it_returns() {
    let mut state = countering();
    combatant(&mut state, "archer").hp = 18;
    let (answer, reason) = decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    assert!(reason.starts_with("brute: Counter on archer's cure-wounds ("), "{reason}");
    let price = Price::of(&reason);
    price.check(&reason);
    assert!(price.take && close(price.value, 2.0) && close(price.chance, 1.0), "a heal counts the 2 hit points it restores: {reason}");
    combatant(&mut state, "archer").hp = 20;
    assert_eq!(decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &PolicyConstants::default()).0, ReactionAnswer::Pass);
    let archer = combatant(&mut state, "archer");
    archer.hp = 0;
    archer.end_state = EndState::Unconscious;
    let (expected, reason) = revive(&state, None);
    assert!(expected > 0.0);
    snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
    assert!(revive(&state, None).0 > expected, "a revival is worth the threat of the ally it returns");
    assert!(reason.contains(&format!("expected {expected:.1} = {expected:.1} × 1.00 + effects 0.0 >")), "{reason}");
}

#[test]
fn a_revive_the_caster_can_redo_is_worth_one_round_of_the_revived_ally() {
    let (one_round, reason) = revive(&reviver(None), Some("mend"));
    assert!(one_round > 0.0);
    assert!(reason.contains("on archer's cure-wounds revive 1 round (expected"), "{reason}");
    assert!(reason.contains(&format!("expected {one_round:.1} = {one_round:.1} × 1.00")), "{reason}");
    let (limited, reason) = revive(&reviver(Some(serde_json::json!({"per_day": {"uses": 3}}))), Some("mend"));
    assert!(reason.contains("revive 1 round"), "a limited heal with a use left after this one: {reason}");
    assert!((limited - one_round).abs() < 1e-9);
}

#[test]
fn a_revive_the_caster_cannot_redo_keeps_the_planners_two_rounds() {
    let (one_round, _) = revive(&reviver(None), Some("mend"));
    let (value, reason) = revive(&reviver(None), None);
    assert!(!reason.contains("revive 1 round"), "{reason}");
    assert!((value / one_round - 2.0).abs() < 1e-9, "{value} {one_round}");
    let planners_two_rounds = |state: &EncounterState| {
        let (value, reason) = revive(state, Some("mend"));
        assert!(!reason.contains("revive 1 round"), "{reason}");
        assert!(value > 0.0 && value == revive(state, None).0, "{value}");
    };
    let mut state = reviver(Some(serde_json::json!({"per_day": {"uses": 2}})));
    combatant(&mut state, "archer").resources.insert("archer:mend".into(), 2);
    planners_two_rounds(&state);
    let mut state = reviver(None);
    combatant(&mut state, "archer").resources.insert("archer:slot:1".into(), 2);
    planners_two_rounds(&state);
}

#[test]
fn a_heal_on_a_standing_ally_is_unchanged_and_carries_no_revive_tag() {
    let mut state = reviver(None);
    let archer = combatant(&mut state, "archer");
    archer.hp = 18;
    archer.end_state = EndState::Active;
    let (answer, reason) = decide_reaction(&state, &counter_window_from("cure-wounds", 1, "archer", Some("mend")), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    assert!(reason.starts_with("brute: Counter on archer's cure-wounds ("), "{reason}");
    let price = Price::of(&reason);
    price.check(&reason);
    assert!(price.take && close(price.value, 2.0) && close(price.chance, 1.0), "a heal counts the 2 hit points it restores: {reason}");
}

fn advantage_on_attack_rolls() -> TimedModifier {
    serde_json::from_value(serde_json::json!({"bearer": "target", "change": "advantage", "duration": {"hours": 8},
        "source_ability": "true-aim", "target": "attack_rolls"}))
    .unwrap()
}

fn current_haste_fight() -> EncounterState {
    let mut state = haste_fight(25, 300);
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
    state
}

#[test]
fn attack_advantage_goes_to_the_ally_whose_attacks_gain_most_from_it() {
    let mut state = current_haste_fight();
    let rank = |state: &EncounterState| rank_buff_bearers(state, &PolicyConstants::default(), "caster", &[&advantage_on_attack_rolls()]);
    assert_eq!(rank(&state)[0], "striker");

    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::AttackAdvantageValue.before();
    assert_eq!(rank(&state)[0], "caster");
}

#[test]
fn attack_advantage_is_worth_nothing_to_a_bearer_whose_save_beats_its_attack() {
    let mut state = current_haste_fight();
    let breath: Effect = serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "dex", "dc": 25, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "20d6", "type": "fire"}]}}))
    .unwrap();
    let mut roar = flat("roar", 1);
    roar.effects = vec![breath];
    snapshot(&mut state, "striker").actions.push(roar);
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(&state, &constants, Some(Section::Action));
    let (caster, striker) = (ctx.combatant("caster").unwrap(), ctx.combatant("striker").unwrap());
    let term = ctx.modifier_term(Scored { actor: caster, magic: Default::default() }, striker, &advantage_on_attack_rolls(), false, false);
    assert!(term.is_none());
    let sword_only = current_haste_fight();
    let ctx = Ctx::new(&sword_only, &constants, Some(Section::Action));
    let (caster, striker) = (ctx.combatant("caster").unwrap(), ctx.combatant("striker").unwrap());
    let term = ctx.modifier_term(Scored { actor: caster, magic: Default::default() }, striker, &advantage_on_attack_rolls(), false, false).unwrap();
    assert!((term.value.damage - SWORD * 0.095).abs() < 1e-9, "{}", term.value.damage);
}
