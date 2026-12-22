use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn the_horizon_names_every_duration_with_no_catch_all() {
    assert_eq!(horizon(&Duration::UntilEndOfSourceNextTurn), 1.min(BUFF_HORIZON));
    assert_eq!(horizon(&Duration::UntilEndOfSourceTurn), 0);
    assert_eq!(horizon(&Duration::UntilEndOfNextTurn), 1.min(BUFF_HORIZON));
    assert_eq!(horizon(&Duration::UntilEndOfTurn), 0);
    assert_eq!(horizon(&Duration::Concentration), BUFF_HORIZON);
    assert_eq!(horizon(&Duration::Rounds(9)), BUFF_HORIZON);
}

#[test]
fn the_fingerprint_carries_policy_version_17() {
    assert_eq!(POLICY_VERSION, 18);
    let constants = PolicyConstants::default();
    let v3 = crate::encounter::tamper_hash(&serde_json::json!({ "id": POLICY_ID, "version": 3, "constants": constants }));
    assert_ne!(fingerprint(&constants), v3);
}

#[test]
fn a_push_scores_a_quarter_of_a_melee_only_targets_threat() {
    let state = claw_duel(["1d8", "1d8"], [20, 20]);
    let (control, threat) = forced_move_control(&state, &shove(10, "push"));
    assert!(threat > 0.0);
    assert_eq!(control, 0.25 * threat);
    assert_eq!(forced_move_control(&state, &shove(0, "push")).0, 0.0);
}

#[test]
fn a_push_to_far_scores_the_whole_threat_of_a_slow_melee_only_target() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let (control, threat) = forced_move_control(&state, &shove(35, "push"));
    assert_eq!(control, threat);
    snapshot(&mut state, "a").speeds.get_mut("walk").unwrap().feet = 35;
    assert_eq!(forced_move_control(&state, &shove(35, "push")).0, 0.25 * threat);
}

#[test]
fn a_pull_or_a_target_with_a_ranged_attack_scores_no_forced_movement() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    assert_eq!(forced_move_control(&state, &shove(40, "pull")).0, 0.0);
    snapshot(&mut state, "a").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
    assert_eq!(forced_move_control(&state, &shove(10, "push")).0, 0.0);
    snapshot(&mut state, "a").actions = vec![ranged("bow", 5, "1d8")];
    assert_eq!(forced_move_control(&state, &shove(40, "push")).0, 0.0);
}

#[test]
fn a_shove_on_hit_scales_by_the_hit_chance() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let shoving = entry(serde_json::json!({"id": "slam", "name": "slam", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5,
        "target_count": 1, "damage": [], "on_hit": [{"forced_move": {"feet": 10, "direction": "push"}}]}}]}));
    snapshot(&mut state, "ogre").actions = vec![shoving];
    let plan = choose_action(&state, "ogre");
    assert_eq!(plan.action_id, "slam");
    assert!(plan.control > 0.0 && plan.reason.contains("control"), "{}", plan.reason);
}

#[test]
fn both_cast_valuations_count_delayed_effects_only_with_the_setting_on() {
    let mut state = caster_with(vec![]);
    let constants = PolicyConstants::default();
    let cast = crate::effect::Cast { spell_id: "acid-arrow".into(), slot_level: Some(2), upcast: false };
    let ids = vec!["ogre".to_string()];
    let mut values = Vec::new();
    for on in [false, true] {
        state.settings.rules_vintage = RulesVintage::DelayedEffects.gate(on);
        let ctx = Ctx::new(&state, &constants, None);
        let actor = ctx.combatant(&state.combatants[1].id).unwrap();
        let caster = ctx.block(actor).unwrap();
        let ogre = ctx.combatant("ogre").unwrap();
        let own = ctx.effect_value(actor, caster, &Effect::Cast(cast.clone()), ogre, 0, Footing::default()).0.damage;
        values.push((own, ctx.cast_value(actor, "acid-arrow", 2, &ids, None).0));
    }
    assert!(values[1].0 > values[0].0 && values[1].1 > values[0].1, "{values:?}");
}

#[test]
fn an_area_cast_plan_counts_delayed_damage_only_with_the_setting_on() {
    let caster = party_block("caster", 7);
    let mut state = encounter(
        vec![caster.clone(), block("ogre", 80, 12)],
        vec![fighter(&caster.id, "party", 40), fighter("ogre", "monsters", 80)],
    );
    let constants = PolicyConstants::default();
    let sphere = caster.actions.iter().find(|a| a.id == "vitriolic-sphere").unwrap();
    let damage: Vec<f64> = [false, true]
        .into_iter()
        .map(|on| {
            state.settings.rules_vintage = RulesVintage::DelayedEffects.gate(on);
            let ctx = Ctx::new(&state, &constants, None);
            let actor = ctx.combatant(&caster.id).unwrap();
            ctx.plan_for(actor, ctx.block(actor).unwrap(), sphere, Section::Action).unwrap().expected_damage
        })
        .collect();
    assert!(damage[1] > damage[0], "{damage:?}");
}
