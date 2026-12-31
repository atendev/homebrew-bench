//! The wake cost of damaging a held opponent (ADR 0012).
use super::hold::{condition, field, repeating, woken};
use super::*;
use crate::effect::ConditionEffect;
use serde_json::{json, Value as Json};

/// Lands `effect`'s conditions on `id`, from `source`.
pub(super) fn holding(state: &mut EncounterState, id: &str, effect: Json) {
    let effect: ConditionEffect = serde_json::from_value(effect["condition"].clone()).unwrap();
    combatant(state, id).conditions.push(crate::encounter::ConditionInstance {
        condition: effect.condition,
        duration: effect.duration,
        source: Some("caster".into()),
        ends_on_damage: effect.ends_on_damage,
        started_round: 1,
        source_ability: Some("hold".into()),
        magic: Default::default(),
        escape: None,
        zone: None,
        grapple: None,
    });
}

pub(super) fn blast(half_on_success: bool) -> Json {
    json!({"saving_throw": {"ability": "dex", "dc": 15, "damage": [{"dice": "4d6", "type": "fire"}], "half_on_success": half_on_success, "no_damage_on_success": !half_on_success}})
}

/// The wake cost of `effect` from `actor` on `target`.
pub(super) fn cost(state: &EncounterState, actor: &str, target: &str, effect: Json) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let (actor, target) = (ctx.combatant(actor).unwrap(), ctx.combatant(target).unwrap());
    let block = ctx.block(actor).unwrap();
    let effect: Effect = serde_json::from_value(effect).unwrap();
    let footing = Footing::default();
    let dropped = || drops(ctx.effect_value(actor, block, &effect, target, 0, footing).0, target);
    ctx.wake_cost(actor, block, std::slice::from_ref(&effect), target, footing, dropped)
}

pub(super) fn woken_threat(state: &EncounterState, id: &str) -> f64 {
    let mut state = state.clone();
    combatant(&mut state, id).conditions.clear();
    woken_threat_keeping(&state, id)
}

fn woken_threat_keeping(state: &EncounterState, id: &str) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.threat(ctx.combatant(id).unwrap())
}

/// `field` with the ally last, so no ally acts between the caster and a foe, and each foe in `asleep` held.
fn asleep(foes: &[&str], sleepers: &[&str], hold: Json) -> EncounterState {
    let mut state = field(foes, true);
    for id in sleepers {
        holding(&mut state, id, hold.clone());
    }
    state
}

pub(super) fn plan_of(state: &EncounterState, effect: Json) -> Option<Plan> {
    effect_plan(state, "caster", "probe", vec![effect])
}

pub(super) fn burst() -> Json {
    json!({"area": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "effect": blast(true)}})
}

#[test]
fn an_area_pays_the_woken_threat_and_goes_to_one_target_when_that_nets_more() {
    let hold = |ends| condition("unconscious", json!({"rounds": 2}), ends);
    let lasting = plan_of(&asleep(&["ogre", "imp"], &["imp"], hold(false)), burst()).unwrap();
    let state = asleep(&["ogre", "imp"], &["imp"], hold(true));
    // The imp's claw is worth less than the damage it takes, so both are still caught.
    let paying = plan_of(&state, burst()).unwrap();
    let lost = woken_threat(&state, "imp");
    assert!(close(lasting.score - paying.score, lost), "{} {} {lost}", lasting.score, paying.score);

    let mut dear = state.clone();
    snapshot(&mut dear, "imp").actions = vec![melee("claw", 5, "20d8")];
    let spared = plan_of(&dear, burst()).unwrap();
    assert_eq!(spared.targets, ["ogre"], "{}", spared.reason);
}

#[test]
fn a_target_that_stays_held_drops_or_is_down_costs_nothing() {
    let mut state = asleep(&["ogre"], &["ogre"], woken("unconscious"));
    state.combatants[1].hp = 0;
    let base = cost(&state, "caster", "ogre", blast(true));
    assert!(close(base, woken_threat(&state, "ogre")), "{base}");

    let mut paralyzed = state.clone();
    afflict(&mut paralyzed, "ogre", Condition::Paralyzed);
    assert_eq!(cost(&paralyzed, "caster", "ogre", blast(true)), 0.0);

    let mut dropped = state.clone();
    combatant(&mut dropped, "ogre").hp = 5;
    assert_eq!(cost(&dropped, "caster", "ogre", blast(true)), 0.0);

    let mut downed = state.clone();
    combatant(&mut downed, "ogre").end_state = EndState::Unconscious;
    assert_eq!(cost(&downed, "caster", "ogre", blast(true)), 0.0);

    let mut poisoned = state.clone();
    afflict(&mut poisoned, "ogre", Condition::Poisoned);
    let three_quarters = cost(&poisoned, "caster", "ogre", blast(true));
    let mut awake = field(&["ogre"], true);
    afflict(&mut awake, "ogre", Condition::Poisoned);
    let turn = woken_threat_keeping(&awake, "ogre");
    assert!(close(three_quarters, 0.75 * turn), "{three_quarters} {turn}");
}

#[test]
fn a_likelier_wake_costs_more() {
    let held = |hold: Json, effect: Json| cost(&asleep(&["ogre"], &["ogre"], hold), "caster", "ogre", effect);
    // A Charmed creature still rolls its save.
    assert!(held(repeating("charmed", "normal"), blast(true)) > held(repeating("charmed", "normal"), blast(false)));
    let ends = held(woken("stunned"), blast(true));
    let normal = held(repeating("stunned", "normal"), blast(true));
    let advantage = held(repeating("stunned", "advantage"), blast(true));
    // A repeat save with Advantage is likelier to end the condition.
    assert!(normal < advantage && advantage < ends, "{normal} {advantage} {ends}");
}

#[test]
fn a_strike_takes_a_free_opponent_before_a_dominated_one_and_skips_a_sleeper_worth_nothing() {
    let bolt = || json!({"damage": {"dice": "1d6", "type": "fire"}});
    let dominated = asleep(&["ogre", "imp"], &["ogre"], repeating("charmed", "advantage"));
    let plan = plan_of(&dominated, bolt()).unwrap();
    assert_eq!(plan.targets, ["imp"], "{}", plan.reason);

    let mut sleeper = asleep(&["ogre", "imp"], &["ogre"], woken("unconscious"));
    combatant(&mut sleeper, "imp").end_state = EndState::Dead;
    combatant(&mut sleeper, "imp").hp = 0;
    let mut other = sleeper.clone();
    combatant(&mut other, "imp").end_state = EndState::Active;
    combatant(&mut other, "imp").hp = 200;
    // The imp is out of reach of a melee attack with no movement left.
    let stab = json!({"attack": {"kind": "melee", "modifier": 5, "reach": 5, "target_count": 1, "damage": [{"dice": "1d4", "type": "slashing"}], "on_hit": []}});
    engage(&mut other, "caster", "ogre");
    combatant(&mut other, "caster").action_economy.movement_used_feet = 30;
    assert!(plan_of(&other, stab.clone()).is_none());
    // With the sleeper alone it is free.
    engage(&mut sleeper, "caster", "ogre");
    assert_eq!(plan_of(&sleeper, stab).unwrap().targets, ["ogre"]);
}

#[test]
fn a_fill_leaves_out_a_sleeper_worth_nothing() {
    // Magic Missile takes one target, so a three-dart spell stands in for a fill.
    let missile = json!({"cast": {"spell_id": "darts", "slot_level": 2, "upcast": false}});
    let mut state = asleep(&["ogre", "imp", "rat"], &["ogre"], woken("unconscious"));
    spell(&mut state, "darts", json!({"effects": [{"damage": {"dice": "1d4", "type": "force"}}], "target_count": 3, "pasted_source": "x"}));
    let plan = plan_of(&state, missile.clone()).unwrap();
    assert_eq!(plan.targets, ["imp", "rat"], "{}", plan.reason);
    let mut dying = state.clone();
    combatant(&mut dying, "ogre").hp = 1;
    assert_eq!(plan_of(&dying, missile.clone()).unwrap().targets.len(), 3);
    combatant(&mut state, "ogre").conditions.clear();
    assert_eq!(plan_of(&state, missile).unwrap().targets.len(), 3);
}

#[test]
fn a_kill_band_does_not_take_a_held_target_that_nets_nothing() {
    let reaper = json!({"saving_throw": {"ability": "dex", "dc": 12, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "1d4", "type": "radiant"}],
        "on_failure": [{"hit_point_bands": {"bands": [{"max": 30, "effects": ["dies"]}]}}]}});
    let mut state = asleep(&["ogre", "imp"], &["ogre"], woken("charmed"));
    // With only its charmer standing, waking the ogre gives back its whole turn.
    let ally = combatant(&mut state, "ally");
    (ally.hp, ally.end_state) = (0, EndState::Unconscious);
    snapshot(&mut state, "ogre").actions = vec![melee("claw", 5, "60d8")];
    combatant(&mut state, "ogre").hp = 30;
    combatant(&mut state, "imp").hp = 200;
    let plan = plan_of(&state, reaper).unwrap();
    assert_eq!(plan.targets, ["imp"], "{}", plan.reason);
}

#[test]
fn with_only_sleepers_left_the_first_target_is_free_and_a_second_pays() {
    let state = asleep(&["ogre", "imp"], &["ogre", "imp"], woken("unconscious"));
    let plan = plan_of(&state, burst()).unwrap();
    // The second one pays, and is still worth catching.
    assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
    assert!(close(-plan.control, woken_threat(&state, &plan.targets[1])), "{}", plan.reason);
    let bolt = json!({"damage": {"dice": "1d6", "type": "fire"}});
    assert_eq!(plan_of(&state, bolt).unwrap().control, 0.0);
}

fn spell(state: &mut EncounterState, id: &str, body: Json) {
    state.homebrew_spells.push(crate::testing::homebrew_spell(id, 2, "action", body));
}

/// The caster's one Action casts `zone` from a homebrew spell.
pub(super) fn zoning(mut state: EncounterState, zones: &[&Json]) -> EncounterState {
    spell(&mut state, "pyre", json!({"effects": zones, "concentration": true, "pasted_source": "x"}));
    snapshot(&mut state, "caster").actions = vec![entry(json!({"id": "pyre", "name": "pyre", "kind": "modeled", "effects": [{"cast": {"spell_id": "pyre", "slot_level": 2, "upcast": false}}]}))];
    state
}

pub(super) fn pyre(turns: Json, effect: Json) -> Json {
    json!({"zone": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["appear", "source_start_turn"], "turns": turns, "movable": true, "effect": effect}})
}

#[test]
fn a_zone_that_deals_no_damage_leaves_the_wake_to_the_one_that_does() {
    let state = asleep(&["ogre", "imp"], &["imp"], woken("unconscious"));
    // The zones share one set of firing moments, so give each its own.
    let mut harmless = pyre(json!([]), woken("poisoned"));
    harmless["zone"]["on"] = json!(["appear"]);
    let mut burning = pyre(json!([]), blast(true));
    burning["zone"]["on"] = json!(["source_start_turn"]);
    let plan = choose_action(&zoning(state.clone(), &[&harmless, &burning]), "caster");
    assert!(plan.reason.contains(&format!("wake cost {:.1} once", woken_threat(&state, "imp"))), "{}", plan.reason);
}

#[test]
fn a_zone_charges_the_wake_once_and_its_repick_uses_the_same_net() {
    let zone = |turns: Json| pyre(turns, blast(true));
    let state = asleep(&["ogre", "imp"], &["imp"], woken("unconscious"));
    let mut free = state.clone();
    combatant(&mut free, "imp").conditions = vec![];
    afflict(&mut free, "imp", Condition::Paralyzed);
    let lost = woken_threat(&state, "imp");
    for turns in [json!([1]), json!([1, 2])] {
        let zone = zone(turns);
        let cast = |state: &EncounterState| choose_action(&zoning(state.clone(), &[&zone]), "caster");
        let (paying, held) = (cast(&state), cast(&free));
        assert!(close(held.control - paying.control, lost), "{} {} {lost}: {}", held.control, paying.control, paying.reason);
    }
    let zone = zone(json!([]));
    let mut dear = zoning(state, &[&zone]);
    snapshot(&mut dear, "imp").actions = vec![melee("claw", 5, "20d8")];
    dear.zones = vec![serde_json::from_value(json!({"id": "z", "spell_id": "pyre", "source": "caster", "members": ["ogre", "imp"], "zone": zone["zone"], "concentration": true, "remaining": {"rounds": 2}, "level": 1, "started_round": 1})).unwrap()];
    assert_eq!(zone_repick(&dear, "z", &PolicyConstants::default()).unwrap(), ["ogre"]);
}
