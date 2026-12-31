//! The hold chance and the one-roll overlap rule (ADR 0012).
use super::*;
use crate::rules_vintage::RulesVintage;
use serde_json::{json, Value as Json};

/// `ally`'s sword against AC 12: hits 0.7 of the time, a crit adding its dice on 0.05.
pub(super) const SWORD_HITS: f64 = 0.75;

/// A caster and an ally of the party against `foes`, in that initiative order but for `ally_last`.
pub(super) fn field(foes: &[&str], ally_last: bool) -> EncounterState {
    let mut caster = block("caster", 30, 12);
    caster.actions.push(melee("dagger", 5, "1d4"));
    let mut ally = block("ally", 30, 12);
    ally.actions.push(melee("sword", 5, "1d8"));
    let mut blocks = vec![caster, ally];
    let mut combatants = vec![fighter("caster", "party", 30), fighter("ally", "party", 30)];
    for (i, id) in foes.iter().enumerate() {
        let mut foe = block(id, 200, 12);
        foe.actions.push(melee("claw", 5, if i == 0 { "4d8" } else { "1d4" }));
        blocks.push(foe);
        combatants.push(fighter(id, "monsters", 200));
    }
    let mut state = encounter(blocks, combatants);
    state.settings.rules_vintage = RulesVintage::CURRENT;
    if ally_last {
        state.initiative_order.retain(|id| id != "ally");
        state.initiative_order.push("ally".into());
    }
    state
}

pub(super) fn save(on_failure: Vec<Json>) -> Json {
    json!({"saving_throw": {"ability": "wis", "dc": 30, "damage": [], "half_on_success": false, "no_damage_on_success": false, "on_failure": on_failure}})
}

pub(super) fn condition(name: &str, duration: Json, ends_on_damage: bool) -> Json {
    json!({"condition": {"condition": name, "duration": duration, "ends_on_damage": ends_on_damage}})
}

pub(super) fn lasting(name: &str) -> Json {
    condition(name, json!({"rounds": 2}), false)
}

pub(super) fn woken(name: &str) -> Json {
    condition(name, json!({"rounds": 2}), true)
}

pub(super) fn repeating(name: &str, on_damage: &str) -> Json {
    condition(name, json!({"until_save": {"ability": "wis", "dc": 12, "on_damage": on_damage}}), false)
}

/// The turns of `target`'s the caster's effect is worth over one round: its control over the
/// target's threat. `horizon.rs` covers the second round.
pub(super) fn first_turn(state: &EncounterState, target: &str, effect: Json) -> f64 {
    measured(state, target, effect, true)
}

/// [`first_turn`] over every round the condition counts.
pub(super) fn turns(state: &EncounterState, target: &str, effect: Json) -> f64 {
    measured(state, target, effect, false)
}

fn measured(state: &EncounterState, target: &str, effect: Json, single: bool) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let caster = ctx.combatant("caster").unwrap();
    let target = ctx.combatant(target).unwrap();
    let effect: Effect = serde_json::from_value(effect).unwrap();
    let value = || ctx.effect_value(caster, ctx.block(caster).unwrap(), &effect, target, 0, Footing::default()).0;
    let value = if single { ctx.one_turn(value) } else { value() };
    value.control / ctx.threat(target)
}

fn sleep() -> Json {
    save(vec![woken("incapacitated"), woken("unconscious")])
}

#[test]
fn a_lone_sleeper_with_an_ally_next_is_worth_little_and_one_turn_with_no_ally_between() {
    let next = first_turn(&field(&["ogre"], false), "ogre", sleep());
    assert!(close(next, (-SWORD_HITS).exp()), "{next}");
    let after = first_turn(&field(&["ogre"], true), "ogre", sleep());
    assert!(close(after, 1.0), "{after}");
}

#[test]
fn with_another_able_opponent_only_an_allys_area_discounts_a_sleeper() {
    let mut state = field(&["ogre", "imp"], false);
    assert!(close(first_turn(&state, "ogre", sleep()), 1.0));
    let burst = json!({"area": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "effect": save_damage()}});
    snapshot(&mut state, "ally").actions = vec![entry(json!({"id": "burst", "name": "burst", "kind": "modeled", "effects": [burst]}))];
    let discounted = first_turn(&state, "ogre", sleep());
    assert!(close(discounted, (-1.0f64).exp()), "{discounted}");
}

#[test]
fn an_allys_breath_that_names_its_area_only_in_prose_discounts_a_sleeper_too() {
    let mut state = field(&["ogre", "imp"], false);
    snapshot(&mut state, "ally").actions = vec![entry(json!({"id": "breath", "name": "Breath", "kind": "modeled",
        "desc": "Dexterity Saving Throw: DC 15, each creature in a 20-foot Cone.", "effects": [save_damage()]}))];
    let discounted = first_turn(&state, "ogre", sleep());
    assert!(close(discounted, (-1.0f64).exp()), "{discounted}");
}

fn save_damage() -> Json {
    json!({"saving_throw": {"ability": "dex", "dc": 15, "damage": [{"dice": "6d6", "type": "fire"}], "half_on_success": true, "no_damage_on_success": false}})
}

#[test]
fn a_damaging_save_adds_one_event_to_a_focused_target() {
    let mut state = field(&["ogre"], false);
    snapshot(&mut state, "ally").actions = vec![entry(json!({"id": "zap", "name": "zap", "kind": "modeled", "effects": [save_damage()]}))];
    assert!(close(first_turn(&state, "ogre", sleep()), (-1.0f64).exp()));
}

#[test]
fn conditions_of_one_roll_count_once_at_the_highest() {
    let state = field(&["ogre"], true);
    let hypnotic = save(vec![woken("charmed"), woken("incapacitated")]);
    let laughter = save(vec![repeating("prone", "advantage"), repeating("incapacitated", "advantage")]);
    for spell in [sleep(), hypnotic, laughter] {
        assert!(close(first_turn(&state, "ogre", spell), 1.0));
    }
    assert!(close(first_turn(&state, "ogre", save(vec![lasting("poisoned"), lasting("frightened")])), 0.25));
}

#[test]
fn a_condition_is_worth_only_what_it_adds_to_what_the_target_carries() {
    let mut state = field(&["ogre"], true);
    afflict(&mut state, "ogre", Condition::Poisoned);
    assert_eq!(first_turn(&state, "ogre", save(vec![lasting("frightened")])), 0.0);
    assert!(close(first_turn(&state, "ogre", save(vec![lasting("stunned")])), 0.75));
}

#[test]
fn a_repeat_save_on_damage_holds_more_than_ending_on_damage_and_less_with_advantage() {
    let state = field(&["ogre"], false);
    let held = |on_failure: Json| first_turn(&state, "ogre", save(vec![on_failure]));
    let (ends, advantage, normal) = (held(woken("stunned")), held(repeating("stunned", "advantage")), held(repeating("stunned", "normal")));
    // The repeat save at DC 12 fails 11 times in 20.
    let fails: f64 = 0.55;
    assert!(close(ends, (-SWORD_HITS).exp()), "{ends}");
    assert!(close(normal, (-SWORD_HITS * (1.0 - fails)).exp()), "{normal}");
    assert!(close(advantage, (-SWORD_HITS * (1.0 - fails * fails)).exp()), "{advantage}");
}

#[test]
fn a_charmed_target_is_focused_only_when_no_other_opponent_is_able() {
    let charm = || save(vec![repeating("charmed", "normal")]);
    // Wisdom 10 against DC 12 fails the repeat save on 11 of 20 faces.
    let fails = 0.55;
    let lone = first_turn(&field(&["ogre"], false), "ogre", charm());
    assert!(close(lone, 0.5 * fails * (-SWORD_HITS * (1.0 - fails)).exp()), "{lone}");
    let two = field(&["ogre", "imp"], false);
    assert!(close(first_turn(&two, "ogre", charm()), 0.5 * fails));
    assert!(close(first_turn(&two, "imp", charm()), 0.5 * fails));
}

#[test]
fn a_choice_variant_and_a_plain_plan_value_a_condition_the_same() {
    let state = field(&["ogre"], false);
    let control = |effect: Json| {
        let mut state = state.clone();
        snapshot(&mut state, "caster").actions = vec![entry(json!({"id": "hex", "name": "hex", "kind": "modeled", "effects": [effect]}))];
        choose_action(&state, "caster").control
    };
    let options = json!({"choose_one": {"options": [{"id": "nap", "effects": [woken("unconscious")]}]}});
    let (plain, chosen) = (control(save(vec![woken("unconscious")])), control(save(vec![options])));
    assert!(plain > 0.0 && close(plain, chosen), "{plain} {chosen}");
}

#[test]
fn an_option_list_in_a_save_is_part_of_its_roll_and_takes_its_dc() {
    let state = field(&["ogre"], false);
    let choice = |effect: Json| json!({"choose_one": {"options": [{"id": "only", "effects": [effect]}]}});
    let both = first_turn(&state, "ogre", save(vec![lasting("poisoned"), choice(lasting("stunned"))]));
    assert!(close(both, 1.0), "{both}");
    let held = || condition("stunned", json!({"until_save": {"ability": "wis", "on_damage": "normal"}}), false);
    // The save's DC 30 is never made, so the repeat save never ends the condition.
    let nested = first_turn(&state, "ogre", save(vec![choice(held())]));
    assert!(close(nested, 1.0), "{nested}");
}

#[test]
fn a_save_count_values_the_whole_list_in_each_state() {
    let state = field(&["ogre"], true);
    let counted = |on_failure: Vec<Json>| {
        let mut effect = save(on_failure);
        effect["saving_throw"]["save_count"] = json!({"failures": 3, "successes": 3, "conditions": [{"condition": "petrified", "duration": "permanent"}]});
        turns(&state, "ogre", effect)
    };
    let held = |name: &str| {
        let mut held = condition(name, json!({"until_save": {"ability": "wis"}}), false);
        held["condition"]["source_ability"] = json!("stone");
        held
    };
    let one = counted(vec![held("restrained")]);
    assert!(one > 0.25, "{one}");
    let two = counted(vec![held("restrained"), held("poisoned")]);
    assert!(close(one, two), "{one} {two}");
    let capped = counted(vec![held("restrained"), lasting("stunned")]);
    // Stunned holds both rounds, over whatever the count does.
    assert!(close(capped, 2.0), "{capped}");
}

#[test]
fn a_damage_effect_with_plus_is_worth_every_entry() {
    let state = field(&["ogre"], false);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let caster = ctx.combatant("caster").unwrap();
    let target = ctx.combatant("ogre").unwrap();
    let effect: Effect = serde_json::from_value(json!({"damage": {"dice": "2d6", "type": "fire", "plus": [{"dice": "1d8", "type": "cold"}]}})).unwrap();
    let value = ctx.effect_value(caster, ctx.block(caster).unwrap(), &effect, target, 0, Footing::default()).0;
    assert!(close(value.damage, 11.5), "{}", value.damage);
}

/// Gives `id` one action that claws for `claws` d8 and forces a save against `burns` d8.
pub(super) fn mixed_action(state: &mut EncounterState, id: &str, claws: u32, burns: u32) {
    let mut effects = vec![];
    if claws > 0 {
        effects.push(serde_json::to_value(&melee("claw", 5, &format!("{claws}d8")).effects[0]).unwrap());
    }
    if burns > 0 {
        effects.push(json!({"saving_throw": {"ability": "dex", "dc": 15, "damage": [{"dice": format!("{burns}d8"), "type": "fire"}], "half_on_success": false, "no_damage_on_success": true}}));
    }
    snapshot(state, id).actions = vec![entry(json!({"id": "maw", "name": "maw", "kind": "modeled", "effects": effects}))];
}

#[test]
fn a_condition_on_attack_rolls_takes_only_the_attack_share_of_a_targets_threat() {
    let share = |claws, burns| {
        let mut state = field(&["ogre"], true);
        mixed_action(&mut state, "ogre", claws, burns);
        first_turn(&state, "ogre", save(vec![lasting("poisoned")])) / 0.25
    };
    assert!(close(share(4, 0), 1.0));
    assert!(close(share(0, 4), 0.0));
    let mixed = share(4, 4);
    assert!(mixed > 0.3 && mixed < 0.7, "{mixed}");
}

#[test]
fn a_target_whose_likely_action_deals_no_damage_keeps_the_whole_threat() {
    let mut state = field(&["ogre"], true);
    snapshot(&mut state, "ogre").actions = vec![entry(json!({"id": "mend", "name": "mend", "kind": "modeled", "effects": [{"heal": {"dice": "4d8", "modifier": 0}}]}))];
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (caster, ogre) = (ctx.combatant("caster").unwrap(), ctx.combatant("ogre").unwrap());
    let effect: Effect = serde_json::from_value(lasting("poisoned")).unwrap();
    let value = ctx.one_turn(|| ctx.effect_value(caster, ctx.block(caster).unwrap(), &effect, ogre, 0, Footing::default()).0);
    assert!(close(value.control, 0.25 * ctx.threat(ogre)), "{}", value.control);
}

#[test]
fn a_carried_condition_takes_the_same_share_off() {
    let mut state = field(&["ogre"], true);
    mixed_action(&mut state, "ogre", 4, 4);
    afflict(&mut state, "ogre", Condition::Poisoned);
    assert_eq!(first_turn(&state, "ogre", save(vec![lasting("frightened")])), 0.0);
    let stunned = first_turn(&state, "ogre", save(vec![lasting("stunned")]));
    assert!(stunned > 0.75 && stunned < 1.0, "{stunned}");
}
