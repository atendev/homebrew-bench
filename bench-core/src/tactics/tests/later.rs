//! Only damage dealt now can earn the kill bonus (ADR 0012).
use super::*;
use crate::rules_vintage::RulesVintage;
use serde_json::{json, Value as Json};

/// The damage the caster's action deals at once: its save is never made.
const NOW: i32 = 20;

/// A caster, a striker whose sword hits often, and brutes of `hp` Hit Points with a claw.
fn field(hp: i32, brutes: &[&str]) -> EncounterState {
    let mut caster = block("caster", 80, 12);
    caster.actions.push(flat("zap", 1));
    let mut striker = block("striker", 80, 12);
    striker.actions.push(melee("sword", 5, "4d8"));
    let mut blocks = vec![caster, striker];
    let mut combatants = vec![fighter("caster", "party", 80), fighter("striker", "party", 80)];
    for id in brutes {
        let mut brute = block(id, hp, 12);
        brute.actions.push(melee("claw", 5, "2d6"));
        blocks.push(brute);
        combatants.push(fighter(id, "monsters", hp));
    }
    let mut state = encounter(blocks, combatants);
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state
}

fn save(on_failure: Vec<Json>, repeat_damage: Vec<Json>) -> Json {
    let mut save = json!({"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "0d1", "type": "fire", "modifier": NOW}], "on_failure": on_failure}});
    if !repeat_damage.is_empty() {
        save["saving_throw"]["repeat_damage"] = repeat_damage.into();
    }
    save
}

fn restrained_until_saved() -> Json {
    json!({"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "dex"}}, "source_ability": "fx"}})
}

fn exposed() -> Json {
    json!({"timed_modifier": {"change": {"add": -5}, "duration": {"rounds": 2}, "source_ability": "fx", "target": "armor_class"}})
}

fn plan_of(state: &EncounterState, effect: Json) -> Plan {
    effect_plan(state, "caster", "fx", vec![effect]).expect("a plan")
}

/// The plan's total reaches the brute's Hit Points only through what lands later.
fn assert_no_bonus(state: &EncounterState, plan: &Plan) {
    let hp = f64::from(state.combatants.iter().find(|c| c.id == "brute").unwrap().max_hp);
    assert!(close(plan.expected_damage, hp), "the later part counts, under the cap: {}", plan.reason);
    assert_eq!(plan.survival, 0.0, "{}", plan.reason);
    assert!(!plan.reason.contains("likely drops it"), "{}", plan.reason);
}

fn assert_bonus(plan: &Plan) {
    assert!(plan.survival > 0.0 && plan.reason.contains("likely drops it"), "{}", plan.reason);
}

#[test]
fn a_restraining_strike_drops_its_target_only_with_its_own_damage() {
    let effect = || save(vec![restrained_until_saved()], vec![]);
    let state = field(NOW + 1, &["brute"]);
    assert_no_bonus(&state, &plan_of(&state, effect()));
    assert_bonus(&plan_of(&field(NOW, &["brute"]), effect()));
}

#[test]
fn a_riders_value_earns_no_kill_bonus() {
    let state = field(NOW + 1, &["brute"]);
    assert_no_bonus(&state, &plan_of(&state, save(vec![exposed()], vec![])));
}

#[test]
fn repeat_damage_earns_no_kill_bonus() {
    let state = field(NOW + 1, &["brute"]);
    let effect = save(vec![restrained_until_saved()], vec![json!({"dice": "2d6", "type": "force"})]);
    assert_no_bonus(&state, &plan_of(&state, effect));
}

fn delayed_cast(state: &mut EncounterState, delay: &str) -> Json {
    state.homebrew_spells.push(crate::testing::homebrew_spell("ember", 0, "action", json!({
        "effects": [save(vec![], vec![])], "pasted_source": "x",
        "delayed": [{"delay": delay, "trigger": "always", "effect": {"damage": {"dice": "10d1", "type": "fire"}}}]})));
    json!({"cast": {"spell_id": "ember", "slot_level": null, "upcast": false}})
}

#[test]
fn a_delayed_effect_earns_no_kill_bonus_unless_it_is_instant() {
    let mut state = field(NOW + 1, &["brute"]);
    let cast = delayed_cast(&mut state, "until_end_of_next_turn");
    assert_no_bonus(&state, &plan_of(&state, cast));
    let mut state = field(NOW + 1, &["brute"]);
    let cast = delayed_cast(&mut state, "instant");
    assert_bonus(&plan_of(&state, cast));
}

#[test]
fn dropping_to_zero_is_damage_dealt_now() {
    let state = field(200, &["brute"]);
    assert_bonus(&plan_of(&state, save(vec![json!("drop_to_zero")], vec![])));
}

#[test]
fn an_extra_target_earns_no_kill_bonus_from_later_damage() {
    let mut state = field(NOW + 1, &["brute", "second"]);
    state.homebrew_spells.push(crate::testing::homebrew_spell("twin", 0, "action", json!({"target_count": 2, "pasted_source": "x",
        "effects": [save(vec![restrained_until_saved()], vec![json!({"dice": "2d6", "type": "force"})])]})));
    let plan = plan_of(&state, json!({"cast": {"spell_id": "twin", "slot_level": null, "upcast": false}}));
    assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
    assert_eq!(plan.survival, 0.0, "{}", plan.reason);
}

#[test]
fn an_opportunity_attack_with_a_rider_drops_the_mover_only_with_its_own_damage() {
    let pick = |hp: i32| {
        let mut state = field(hp, &["brute"]);
        let sword = &mut snapshot(&mut state, "striker").actions[0];
        let Effect::Attack(attack) = &mut sword.effects[0] else { unreachable!() };
        attack.modifier = 30;
        attack.damage[0].dice = "20d1".into();
        attack.on_hit.push(serde_json::from_value(exposed()).unwrap());
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let (striker, brute) = (ctx.combatant("striker").unwrap(), ctx.combatant("brute").unwrap());
        ctx.opportunity_value(striker, brute).expect("an attack")
    };
    let short = pick(21);
    assert!(!short.drops && close(short.value, 21.0), "{} {}", short.drops, short.value);
    assert!(pick(19).drops);
}
