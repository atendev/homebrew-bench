use super::*;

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
    assert_eq!(escape.condition, Condition::Restrained);
    let freed = {
        let mut freed = state.clone();
        freed.combatants[0].conditions.clear();
        choose(&freed, "ogre", Section::Action, &constants).expect("free, it closes and claws").score
    };
    // Strength 10 gives +0 against DC 11: 10 of 20 faces, times the 0.25 restrained factor.
    assert!((escape.value - 0.25 * freed * 0.5).abs() < 1e-9, "{} against {freed}", escape.value);
    assert!(escape.log_line().starts_with("DECISION ogre action: escape restrained | reason: escape wins back 0.25"), "{}", escape.log_line());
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
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "a", Condition::Invisible);
    afflict(&mut state, "a", Condition::Poisoned);
    afflict(&mut state, "ogre", Condition::Restrained);
    let sword = melee("sword", 5, "1d8").effects.remove(0);
    // +5 against AC 12 hits on 7 or more: 0.7 × 4.5 plus a 0.05 critical's extra 4.5.
    assert!((expected_damage(&state, "a", &sword, "ogre") - 3.375).abs() < 1e-9);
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
    let shot = |state: &EncounterState, moves: Moves| {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let archer = ctx.combatant("archer").unwrap();
        let bow = ranged("bow", 5, "2d6").effects.remove(0);
        ctx.effect_value(archer, ctx.block(archer).unwrap(), &bow, ctx.combatant("brute").unwrap(), 0, Footing { moves }).0.damage
    };
    // Straight: 0.7 × 7 plus 0.05 × 7. Disadvantage: 0.7² × 7 plus 0.0025 × 7.
    let (straight, disadvantage) = (5.25, 3.4475);
    let engaged = skirmish();
    assert!((shot(&engaged, Moves::Stays) - disadvantage).abs() < 1e-9);
    assert!((shot(&engaged, Moves::Out) - straight).abs() < 1e-9);
    let mut apart = skirmish();
    apart.combatants.iter_mut().for_each(|c| c.engagement.clear());
    apart.combatants.iter_mut().for_each(|c| c.ranges.values_mut().for_each(|b| *b = RangeBand::Near));
    assert!((shot(&apart, Moves::Stays) - straight).abs() < 1e-9);
    assert!((shot(&apart, Moves::In) - disadvantage).abs() < 1e-9);
}

#[test]
fn a_dexterity_save_against_a_paralyzed_target_is_a_certain_failure() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let fire = breath("dex").effects.remove(0);
    afflict(&mut state, "a", Condition::Paralyzed);
    assert!((expected_damage(&state, "ogre", &fire, "a") - 33.0).abs() < 1e-9);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let a = ctx.combatant("a").unwrap();
    assert_eq!(ctx.save_success(a, crate::stat_block::Ability::Dex, 15), 0.0);
    assert_eq!(ctx.save_success(a, crate::stat_block::Ability::Con, 15), 0.3);
}

#[test]
fn a_restrained_target_saves_dexterity_at_disadvantage() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    afflict(&mut state, "a", Condition::Restrained);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let a = ctx.combatant("a").unwrap();
    assert!((ctx.save_success(a, crate::stat_block::Ability::Dex, 15) - 0.09).abs() < 1e-9);
    assert!((ctx.save_success(a, crate::stat_block::Ability::Str, 15) - 0.3).abs() < 1e-9);
}
