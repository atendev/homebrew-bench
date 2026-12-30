//! What a `death_ward` is worth, and what it takes from an attacker (ticket 208).
use super::*;
use crate::effect::TimedModifier;

fn ward(bearer: &str) -> crate::encounter::ActiveModifier {
    serde_json::from_value(serde_json::json!({"target": "death_ward", "change": "none", "remaining": {"hours": 8},
        "source": "a", "bearer": bearer, "source_ability": "death-ward", "started_round": 1}))
    .unwrap()
}

fn modifier() -> TimedModifier {
    serde_json::from_value(serde_json::json!({"target": "death_ward", "change": "none", "duration": {"hours": 8}})).unwrap()
}

/// The ogre's claw averages 9; `a` has the hit points given, `b` 40.
fn duel(a_hp: i32) -> EncounterState {
    claw_duel(["1d8", "2d12"], [a_hp, 40])
}

fn price(state: &EncounterState, bearer: &str) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let actor = ctx.combatant("a").unwrap();
    let bearer = ctx.combatant(bearer).unwrap();
    ctx.modifier_term(Scored { actor, magic: Default::default() }, bearer, &modifier(), false, false).map_or(0.0, |t| t.once.survival)
}

#[test]
fn a_ward_is_worth_the_largest_hit_once_on_a_bearer_likely_to_drop() {
    let state = duel(12);
    assert_eq!(price(&state, "a"), 9.0);
    assert_eq!(price(&state, "b"), 0.0);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let actor = ctx.combatant("a").unwrap();
    let term = ctx.modifier_term(Scored { actor, magic: Default::default() }, actor, &modifier(), false, false).unwrap();
    assert_eq!((term.value.survival, term.value.damage), (0.0, 0.0));
}

#[test]
fn a_ward_is_worth_nothing_beside_another_ward() {
    let mut state = duel(12);
    state.active_modifiers.push(crate::encounter::ActiveModifier { source_ability: Some("trait".into()), ..ward("a") });
    assert_eq!(price(&state, "a"), 0.0);
}

#[test]
fn a_ward_is_worth_the_expected_save_damage_when_no_opponent_attacks() {
    let mut state = duel(12);
    snapshot(&mut state, "ogre").actions = vec![breath("dex")];
    let constants = PolicyConstants::default();
    let expected = ctx(&state, &constants).incoming_rolls(ctx(&state, &constants).combatant("a").unwrap(), Rolls::Saves(None)).0;
    assert!(expected > 12.0, "{expected}");
    assert_eq!(price(&state, "a"), expected);
}

#[test]
fn a_tied_ward_goes_to_the_higher_threat_then_the_caster() {
    let mut state = duel(12);
    for c in state.combatants.iter_mut().filter(|c| c.side_id == "party") {
        c.hp = 8;
    }
    let ranked = rank_buff_bearers(&state, &PolicyConstants::default(), "a", &[&modifier()]);
    assert_eq!(ranked, ["b", "a"]);
    let plan = effect_plan(&state, "a", "ward", vec![serde_json::json!({"timed_modifier": {"target": "death_ward", "change": "none", "duration": {"hours": 8}}})]).unwrap();
    assert_eq!(plan.targets, ["b"]);
}

#[test]
fn dies_and_drop_to_zero_are_priced_against_a_ward() {
    let mut state = duel(12);
    state.active_modifiers.push(ward("a"));
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (ogre, a, b) = (ctx.combatant("ogre").unwrap(), ctx.combatant("a").unwrap(), ctx.combatant("b").unwrap());
    let block = ctx.block(ogre).unwrap();
    let worth = |effect: Effect, target| ctx.effect_value(ogre, block, &effect, target, 0, Footing::default()).0.damage;
    assert_eq!((worth(Effect::Dies, a), worth(Effect::Dies, b)), (0.0, 40.0));
    assert_eq!((worth(Effect::DropToZero, a), worth(Effect::DropToZero, b)), (11.0, 40.0));
    assert!(!ctx.removes(&[Effect::Dies], a));
    assert!(ctx.removes(&[Effect::Dies], b));
}

#[test]
fn one_damage_event_earns_no_kill_bonus_against_a_ward() {
    let mut state = duel(5);
    state.combatants.iter_mut().find(|c| c.id == "b").unwrap().end_state = EndState::Dead;
    let open = choose_action(&state, "ogre");
    state.active_modifiers.push(ward("a"));
    let warded = choose_action(&state, "ogre");
    assert!(open.survival > 0.0 && open.reason.contains("likely drops it"), "{}", open.reason);
    assert_eq!(warded.survival, 0.0);
    assert!(!warded.reason.contains("likely drops it"), "{}", warded.reason);
}

#[test]
fn a_filled_area_of_targets_earns_no_kill_bonus_on_a_warded_extra_target() {
    let mut state = duel(5);
    state.combatants.iter_mut().find(|c| c.id == "b").unwrap().hp = 5;
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "burst", "name": "burst", "level": 0, "casting_time": "action",
        "concentration": false, "target_count": 2, "source": "homebrew", "pasted_source": "x", "effects": [{"saving_throw": {"ability": "dex", "dc": 100,
        "half_on_success": false, "no_damage_on_success": true, "damage": [{"dice": "4d8", "type": "fire"}]}}]})).unwrap());
    snapshot(&mut state, "ogre").actions = vec![entry(serde_json::json!({"id": "cast", "name": "cast", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "burst", "upcast": false}}]}))];
    let open = choose_action(&state, "ogre");
    state.active_modifiers.extend([ward("a"), ward("b")]);
    let warded = choose_action(&state, "ogre");
    assert_eq!(open.targets.len(), 2);
    assert!(open.survival > 0.0);
    assert_eq!(warded.survival, 0.0);
}

#[test]
fn a_multiattack_keeps_the_kill_bonus_against_a_ward() {
    let mut state = duel(5);
    state.combatants.iter_mut().find(|c| c.id == "b").unwrap().end_state = EndState::Dead;
    snapshot(&mut state, "ogre").actions.push(entry(serde_json::json!({"id": "flurry", "name": "flurry", "kind": "modeled",
        "effects": [{"multiattack": {"steps": [{"action": {"action_id": "claw", "count": 2}}]}}]})));
    state.active_modifiers.push(ward("a"));
    let plan = choose_action(&state, "ogre");
    assert_eq!(plan.action_id, "flurry");
    assert!(plan.survival > 0.0, "{}", plan.reason);
}

#[test]
fn an_opportunity_attack_earns_no_kill_bonus_against_a_ward() {
    let mut state = duel(5);
    let constants = PolicyConstants::default();
    let pick = |state: &EncounterState| {
        let ctx = ctx(state, &constants);
        let pick = ctx.opportunity_value(ctx.combatant("ogre").unwrap(), ctx.combatant("a").unwrap()).unwrap();
        (pick.drops, pick.value)
    };
    assert!(pick(&state).0);
    state.active_modifiers.push(ward("a"));
    assert_eq!(pick(&state), (false, 5.0));
}

#[test]
fn a_use_that_vanishes_a_warded_target_keeps_the_kill_bonus() {
    let mut state = duel(5);
    let banish = serde_json::json!({"hit_point_bands": {"bands": [{"max": 1000, "effects": [{"vanishes": {}}]}]}});
    let open = effect_plan(&state, "ogre", "banish", vec![banish.clone()]).unwrap();
    state.active_modifiers.push(ward("a"));
    let warded = effect_plan(&state, "ogre", "banish", vec![banish]).unwrap();
    assert!(open.survival > 0.0, "{}", open.reason);
    assert_eq!(warded.survival, open.survival, "{}", warded.reason);
}
