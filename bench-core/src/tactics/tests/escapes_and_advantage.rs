use super::*;
use crate::engine::check_success;

#[test]
fn a_check_succeeds_on_the_d20_faces_that_reach_the_dc() {
    assert_eq!(check_success(0, 21), 0.0);
    assert!((check_success(0, 11) - 0.5).abs() < 1e-9, "11 through 20");
    assert_eq!(check_success(5, 1), 1.0);
    assert!((check_success(2, 15) - 0.4).abs() < 1e-9, "13 through 20");
}

#[test]
fn a_restrained_creature_with_nothing_in_reach_escapes_when_the_check_can_pass() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "ogre", Condition::Restrained);
    bind(&mut state, "ogre", 11);
    let constants = PolicyConstants::default();
    assert!(choose(&state, "ogre", Section::Action, &constants).is_none(), "speed 0 leaves the claw out of reach");
    let escape = choose_escape(&state, "ogre", None, &constants).expect("it escapes");
    assert_eq!(escape.target, EscapeTarget::Condition(Condition::Restrained));
    let freed = {
        let mut freed = state.clone();
        freed.combatants[0].conditions.clear();
        choose(&freed, "ogre", Section::Action, &constants).expect("free, it closes and claws").score
    };
    // Strength 10 gives +0 against DC 11: 10 of 20 faces, times the restrained factor.
    assert!((escape.value - condition_factor(Condition::Restrained) * freed * 0.5).abs() < 1e-9, "{} against {freed}", escape.value);
    assert!(escape.log_line().starts_with(&format!("DECISION ogre action: escape restrained | reason: escape wins back {}", condition_factor(Condition::Restrained))), "{}", escape.log_line());
}

#[test]
fn an_escape_that_cannot_pass_is_not_tried() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "ogre", Condition::Restrained);
    bind(&mut state, "ogre", 25);
    assert!(choose_escape(&state, "ogre", None, &PolicyConstants::default()).is_none());
}

#[test]
fn an_engaged_attacker_keeps_attacking_because_the_plan_beats_the_escape() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    engage(&mut state, "ogre", "a");
    afflict(&mut state, "ogre", Condition::Restrained);
    bind(&mut state, "ogre", 1);
    let constants = PolicyConstants::default();
    let best = choose(&state, "ogre", Section::Action, &constants).expect("it claws from where it stands");
    assert!(best.score > 0.0);
    assert!(choose_escape(&state, "ogre", Some(&best), &constants).is_none(), "0.25 of the free plan is below the attack in hand");
}

#[test]
fn a_condition_with_no_escape_never_plans_one() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "ogre", Condition::Restrained);
    assert!(choose_escape(&state, "ogre", None, &PolicyConstants::default()).is_none());
}

#[test]
fn two_advantage_sources_and_one_disadvantage_score_a_straight_roll() {
    let baseline = choose_action(&claw_duel(["1d8", "1d8"], [20, 20]), "a").expected_damage;
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "a", Condition::Invisible);
    afflict(&mut state, "a", Condition::Poisoned);
    afflict(&mut state, "ogre", Condition::Restrained);
    let plan = choose_action(&state, "a");
    assert!(baseline > 0.0, "{baseline}");
    assert!((plan.expected_damage - baseline).abs() < 1e-9, "{} vs {baseline}", plan.expected_damage);
}

#[test]
fn a_ranged_plan_against_a_prone_target_scores_disadvantage_and_a_melee_plan_advantage() {
    let mut state = skirmish();
    state.combatants.iter_mut().for_each(|c| c.engagement.clear());
    state.combatants.iter_mut().for_each(|c| c.ranges.values_mut().for_each(|b| *b = RangeBand::Near));
    afflict(&mut state, "brute", Condition::Prone);
    let plan = choose_action(&state, "archer");
    // Disadvantage at +5 against AC 12: 0.7² × 7 plus 0.0025 × 7.
    assert!((plan.expected_damage - 3.4475).abs() < 1e-9, "{}", plan.expected_damage);
    snapshot(&mut state, "archer").actions = vec![melee("knife", 5, "1d8")];
    let plan = choose_action(&state, "archer");
    assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
    // Moving in puts the knife within 5 feet: Advantage, 0.91 × 4.5 plus 0.0975 × 4.5.
    assert!((plan.expected_damage - 4.53375).abs() < 1e-9, "{}", plan.expected_damage);
}

#[test]
fn an_engaged_archer_scores_its_shot_at_disadvantage_and_stays_when_stepping_out_does_not_pay() {
    let plan = choose_action(&skirmish(), "archer");
    assert!(plan.movement.is_empty(), "{}", plan.reason);
    // Disadvantage at +5 against AC 12: 0.7² × 7 plus 0.0025 × 7. Stepping out would score
    // 5.25 less a 3.375 Opportunity Attack.
    assert!((plan.expected_damage - 3.4475).abs() < 1e-9, "{}", plan.expected_damage);
}

#[test]
fn an_archer_engaged_only_with_an_incapacitated_brute_shoots_straight_without_stepping_out() {
    let mut state = skirmish();
    afflict(&mut state, "brute", Condition::Incapacitated);
    let plan = choose_action(&state, "archer");
    assert!(plan.movement.is_empty(), "{}", plan.reason);
    // Straight at +5 against AC 12: 0.7 × 7 plus 0.05 × 7.
    assert!((plan.expected_damage - 5.25).abs() < 1e-9, "{}", plan.expected_damage);
}

#[test]
fn a_shot_reads_close_combat_from_where_the_plan_leaves_the_archer() {
    let engaged = choose_action(&skirmish(), "archer");
    assert!(engaged.movement.is_empty(), "{}", engaged.reason);
    let mut apart = skirmish();
    apart.combatants.iter_mut().for_each(|c| c.engagement.clear());
    apart.combatants.iter_mut().for_each(|c| c.ranges.values_mut().for_each(|b| *b = RangeBand::Near));
    let straight = choose_action(&apart, "archer");
    assert!(straight.movement.is_empty(), "{}", straight.reason);
    assert!(straight.expected_damage > engaged.expected_damage, "{} vs {}", straight.expected_damage, engaged.expected_damage);
    assert!((straight.expected_damage - 0.7 * 7.0 - 0.05 * 7.0).abs() < 1e-9, "{}", straight.expected_damage);

    let steps_out = choose_action(&escaping_archer(), "archer");
    assert!(!steps_out.movement.is_empty(), "{}", steps_out.reason);
    assert!((steps_out.expected_damage - (0.7 + 0.05) * 22.0).abs() < 1e-9, "{}", steps_out.expected_damage);
}

fn breath_damage(state: &EncounterState, ability: &str) -> f64 {
    let mut state = state.clone();
    snapshot(&mut state, "ogre").actions = vec![breath(ability)];
    choose_action(&state, "ogre").expected_damage
}

#[test]
fn a_dexterity_save_against_a_paralyzed_target_is_a_certain_failure() {
    let mut state = claw_duel(["1d8", "1d8"], [100, 100]);
    state.combatants.retain(|c| c.id != "b");
    let (dex, con) = (breath_damage(&state, "dex"), breath_damage(&state, "con"));
    afflict(&mut state, "a", Condition::Paralyzed);
    let (dex_paralyzed, con_paralyzed) = (breath_damage(&state, "dex"), breath_damage(&state, "con"));
    assert!((dex_paralyzed - 33.0).abs() < 1e-9, "6d10 averages 33 and a certain failure takes all of it: {dex_paralyzed}");
    assert!(dex_paralyzed > dex, "{dex_paralyzed} vs {dex}");
    assert!((con_paralyzed - con).abs() < 1e-9, "{con_paralyzed} vs {con}");
}

#[test]
fn a_restrained_target_saves_dexterity_at_disadvantage() {
    let mut state = claw_duel(["1d8", "1d8"], [100, 100]);
    state.combatants.retain(|c| c.id != "b");
    let (dex, str) = (breath_damage(&state, "dex"), breath_damage(&state, "str"));
    afflict(&mut state, "a", Condition::Restrained);
    let (dex_restrained, str_restrained) = (breath_damage(&state, "dex"), breath_damage(&state, "str"));
    assert!(dex_restrained > dex, "{dex_restrained} vs {dex}");
    assert!((str_restrained - str).abs() < 1e-9, "{str_restrained} vs {str}");
}

/// A restrained ogre that can escape, standing in a zone of `caster`'s with `effect` at `moments`.
fn zoned_fight(caster: &str, moments: &[ZoneMoment], effect: serde_json::Value) -> EncounterState {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "ogre", Condition::Restrained);
    bind(&mut state, "ogre", 11);
    let zone = crate::effect::ZoneEffect {
        area: serde_json::from_value(serde_json::json!({"cube": {"size": 20}})).unwrap(),
        origin: crate::effect::ZoneOrigin::TargetPoint,
        on: moments.to_vec(),
        effect: Box::new(serde_json::from_value(effect).unwrap()),
        spares: None,
        duration: None,
        turns: vec![],
        pick: None,
        move_: None,
        hold: None,
        while_able: false,
        needs_sight: false,
        wall: false,
    };
    state.zones.push(crate::encounter::ZoneInstance {
        id: "zone-1".into(),
        spell_id: "black-tentacles".into(),
        source: caster.into(),
        level: 4,
        zone,
        concentration: true,
        members: vec!["ogre".into()],
        fill: vec![],
        added: vec![],
        removed: vec![],
        spared: vec![],
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
        trait_aura: false,
        lapsed: false,
        armed: false,
    });
    state
}

/// A Strength save against DC 15 that restrains: the ogre passes on 6 of 20 faces.
fn gripping_save() -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "str", "dc": 15, "damage": [], "half_on_success": false, "no_damage_on_success": true,
        "on_failure": [{"condition": {"condition": "restrained", "duration": {"concentration": null}}}]}})
}

/// The escape's value as a share of the same escape with no zone up.
fn zone_share(state: &EncounterState) -> f64 {
    let constants = PolicyConstants::default();
    let value = |s: &EncounterState| choose_escape(s, "ogre", None, &constants).map_or(0.0, |e| e.value);
    let mut clear = state.clone();
    clear.zones.clear();
    value(state) / value(&clear)
}

#[test]
fn a_zone_save_at_this_turns_end_discounts_the_escape() {
    let state = zoned_fight("a", &[ZoneMoment::EndTurn], gripping_save());
    assert!((zone_share(&state) - 0.3).abs() < 1e-9, "{}", zone_share(&state));
}

#[test]
fn a_zone_that_already_acted_this_turn_saves_again_only_at_the_next_turn_start() {
    let mut state = zoned_fight("a", &[ZoneMoment::EndTurn], gripping_save());
    state.zone_fired.push(crate::encounter::ZoneFired { creature: "ogre".into(), spell_id: "black-tentacles".into(), bearer: None });
    assert!((zone_share(&state) - 1.0).abs() < 1e-9, "{}", zone_share(&state));
    state.zones[0].zone.on.push(ZoneMoment::StartTurn);
    assert!((zone_share(&state) - 0.3).abs() < 1e-9, "{}", zone_share(&state));
}

#[test]
fn every_save_due_before_the_creature_acts_again_multiplies() {
    let state = zoned_fight("a", &[ZoneMoment::StartTurn, ZoneMoment::EndTurn, ZoneMoment::SourceEndTurn], gripping_save());
    assert!((zone_share(&state) - 0.3 * 0.3 * 0.3).abs() < 1e-9, "this end, the caster's turn, the next start: {}", zone_share(&state));
}

#[test]
fn a_caster_turn_save_reads_the_zones_turn_list() {
    let mut state = zoned_fight("a", &[ZoneMoment::SourceStartTurn], gripping_save());
    state.zones[0].zone.turns = vec![3];
    assert!((zone_share(&state) - 1.0).abs() < 1e-9, "{}", zone_share(&state));
    state.zones[0].zone.turns = vec![2];
    assert!((zone_share(&state) - 0.3).abs() < 1e-9, "{}", zone_share(&state));
}

#[test]
fn a_zone_that_cannot_land_the_condition_again_leaves_the_escape_whole() {
    let damage = serde_json::json!({"damage": {"dice": "3d6", "type": "bludgeoning"}});
    let burns = zoned_fight("a", &[ZoneMoment::EndTurn], damage);
    assert!((zone_share(&burns) - 1.0).abs() < 1e-9, "{}", zone_share(&burns));
    let mut outside = zoned_fight("a", &[ZoneMoment::EndTurn], gripping_save());
    outside.zones[0].members.clear();
    assert!((zone_share(&outside) - 1.0).abs() < 1e-9, "{}", zone_share(&outside));
    let mut downed = zoned_fight("a", &[ZoneMoment::SourceStartTurn], gripping_save());
    downed.combatants[1].end_state = crate::encounter::EndState::Unconscious;
    assert!((zone_share(&downed) - 1.0).abs() < 1e-9, "{}", zone_share(&downed));
}

/// Puts a `source_turn_start` hold from `a` on the ogre: `dice` a turn, escaped against DC 11.
fn force_on_ogre(state: &mut EncounterState, dice: &str, duration: Duration) {
    let hold = serde_json::from_value(serde_json::json!({
        "target": "source_turn_start", "change": "none", "remaining": "permanent", "source": "a", "bearer": "ogre", "source_ability": "force",
        "on_turn_start": [{"damage": {"dice": dice, "type": "psychic", "magical": true}}],
        "escape": {"check": "strength_athletics", "dc": {"fixed": 11}}}))
    .unwrap();
    state.active_modifiers.push(crate::encounter::ActiveModifier { remaining: duration, ..hold });
}

fn survival(amount: f64) -> f64 {
    PolicyConstants::default().weights.value(0.0, 0.0, amount)
}

#[test]
fn a_modifier_escape_is_worth_two_firings_up_to_the_bearers_hit_points() {
    let mut state = claw_duel(["1d8", "1d8"], [200, 200]);
    force_on_ogre(&mut state, "2d1", Duration::Permanent);
    let constants = PolicyConstants::default();
    let escape = choose_escape(&state, "ogre", None, &constants).expect("it studies");
    assert_eq!(escape.target, EscapeTarget::Ability("force".into()));
    assert!((escape.value - 0.5 * survival(4.0)).abs() < 1e-9, "{}", escape.value);
    assert!(escape.log_line().starts_with("DECISION ogre action: escape force | "), "{}", escape.log_line());

    state.active_modifiers.clear();
    force_on_ogre(&mut state, "40d1", Duration::Permanent);
    let capped = choose_escape(&state, "ogre", None, &constants).expect("it studies");
    assert!((capped.value - 0.5 * survival(50.0)).abs() < 1e-9, "{}", capped.value);
}

#[test]
fn a_concentrated_hold_weighs_each_firing_by_the_sources_keep_chance() {
    let mut state = claw_duel(["1d8", "1d8"], [200, 200]);
    engage(&mut state, "ogre", "a");
    force_on_ogre(&mut state, "20d1", Duration::Concentration);
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(&state, &constants, None);
    let keep = ctx.concentration_keep(ctx.combatant("a").unwrap());
    assert!(keep > 0.0 && keep < 1.0, "{keep}");
    let value = choose_escape(&state, "ogre", None, &constants).expect("it studies").value;
    assert!((value - 0.5 * survival(20.0 * (keep + keep * keep))).abs() < 1e-9, "{value} with keep {keep}");
}

#[test]
fn a_rounds_hold_is_worth_only_the_firings_left_after_its_count_ticks() {
    let mut state = claw_duel(["1d8", "1d8"], [200, 200]);
    let constants = PolicyConstants::default();
    force_on_ogre(&mut state, "2d1", Duration::Rounds(1));
    assert!(choose_escape(&state, "ogre", None, &constants).is_none(), "it ends before it fires again");
    state.active_modifiers[0].remaining = Duration::Rounds(2);
    let value = choose_escape(&state, "ogre", None, &constants).expect("one firing is left").value;
    assert!((value - 0.5 * survival(2.0)).abs() < 1e-9, "{value}");
}

#[test]
fn a_target_with_a_good_attack_does_not_study() {
    let mut state = claw_duel(["1d8", "1d8"], [200, 200]);
    engage(&mut state, "ogre", "a");
    force_on_ogre(&mut state, "1d4", Duration::Permanent);
    let constants = PolicyConstants::default();
    let best = choose(&state, "ogre", Section::Action, &constants).expect("it claws");
    assert!(choose_escape(&state, "ogre", Some(&best), &constants).is_none());
}

#[test]
fn a_source_turn_start_modifier_is_worth_one_firing_to_its_caster() {
    let state = claw_duel(["1d8", "1d8"], [200, 200]);
    let constants = PolicyConstants::default();
    let ctx = Ctx::new(&state, &constants, None);
    let (actor, target) = (ctx.combatant("a").unwrap(), ctx.combatant("ogre").unwrap());
    let worth = |unit: &str, duration: &str| {
        let m: crate::effect::TimedModifier = serde_json::from_value(serde_json::json!({
            "target": unit, "change": "none", "duration": duration, "source_ability": "force",
            "on_turn_start": [{"damage": {"dice": "7d1", "type": "psychic", "magical": true}}]}))
        .unwrap();
        let outlook = BuffOutlook::new(Scored { actor, magic: crate::effect::Magic::None });
        ctx.bearer_value(&outlook, target, std::iter::once(&m)).damage
    };
    assert_eq!(worth("source_turn_start", "permanent"), 7.0);
    assert_eq!(worth("source_turn_start", "until_end_of_source_next_turn"), 7.0);
    let keep = ctx.concentration_keep(actor);
    assert!((worth("source_turn_start", "concentration") - 7.0 * keep).abs() < 1e-9, "keep {keep}");
}
