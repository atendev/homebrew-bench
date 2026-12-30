//! The rounds a condition counts over (ADR 0012).
use super::hold::{condition, field, lasting, save, turns, woken, SWORD_HITS};
use super::summons_and_repeats::action_repeat_state;
use super::*;
use serde_json::{json, Value as Json};

fn stunned_for(duration: Json) -> Json {
    save(vec![condition("stunned", duration, false)])
}

#[test]
fn a_two_turn_condition_counts_two_rounds_and_a_one_turn_one_counts_one() {
    let state = field(&["ogre"], true);
    assert!(close(turns(&state, "ogre", save(vec![lasting("stunned")])), 2.0));
    assert!(close(turns(&state, "ogre", stunned_for(json!("until_end_of_next_turn"))), 1.0));
    assert!(close(turns(&state, "ogre", stunned_for(json!({"rounds": 1}))), 1.0));
}

#[test]
fn the_second_round_takes_the_hold_chance_again() {
    let state = field(&["ogre"], false);
    let hold = (-SWORD_HITS).exp();
    let worth = turns(&state, "ogre", save(vec![woken("stunned")]));
    assert!(close(worth, hold + hold * hold), "{worth}");
}

#[test]
fn the_second_round_needs_the_repeat_save_failed_and_concentration_kept() {
    let mut state = field(&["ogre"], true);
    // Alone against the ogre, the caster is the one it claws.
    state.combatants.retain(|c| c.id != "ally");
    state.initiative_order.retain(|id| id != "ally");
    // The repeat save at DC 12 fails 11 times in 20.
    let repeated = turns(&state, "ogre", stunned_for(json!({"until_save": {"ability": "wis", "dc": 12}})));
    assert!(close(repeated, 1.55), "{repeated}");
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let keep = ctx.concentration_keep(ctx.combatant("caster").unwrap());
    assert!(keep < 1.0);
    let held = turns(&state, "ogre", stunned_for(json!("concentration")));
    assert!(close(held, 1.0 + keep), "{held} {keep}");
}

#[test]
fn the_second_round_stops_where_the_fight_does() {
    let mut state = field(&["ogre"], true);
    state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap().hp = 9;
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let left = ctx.rounds_left(ctx.combatant("caster").unwrap());
    assert!(left > 1.0 && left < 2.0, "{left}");
    let worth = turns(&state, "ogre", save(vec![lasting("stunned")]));
    assert!(close(worth, left), "{worth} {left}");
    state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap().hp = 1;
    assert!(close(turns(&state, "ogre", save(vec![lasting("stunned")])), 1.0));
}

/// The control of the cast plan for a homebrew spell of `effects`, for two rounds then one.
fn both_durations(spell: Json) -> (f64, f64) {
    let control = |duration: Json| {
        let mut state = filler("fx", Some(2), &[("a", 30)], 2);
        let text = spell.to_string().replace("\"DURATION\"", &duration.to_string());
        state.homebrew_spells.push(serde_json::from_str(&text).unwrap());
        cast_plan(&state).control
    };
    (control(json!({"rounds": 2})), control(json!("until_end_of_next_turn")))
}

fn stun_save() -> Json {
    save(vec![json!({"condition": {"condition": "stunned", "duration": "DURATION"}})])
}

fn spell(concentration: bool, effects: Json) -> Json {
    json!({"id": "fx", "name": "fx", "level": 2, "casting_time": "action", "concentration": concentration,
        "source": "homebrew", "pasted_source": "x", "target_count": 1, "effects": effects})
}

#[test]
fn a_zone_firing_counts_a_condition_for_one_turn() {
    let zone = json!({"zone": {"area": {"sphere": {"radius": 100}}, "origin": "target_point", "on": ["appear", "end_turn"], "effect": stun_save()}});
    let (two, one) = both_durations(spell(true, json!([zone])));
    assert!(one > 0.0 && close(two, one), "{two} {one}");
}

#[test]
fn a_repeat_counts_a_condition_for_one_turn() {
    let gain = |duration: Json| {
        let score = |repeat: Json| {
            let mut state = filler("fx", Some(2), &[("a", 30)], 2);
            let mut fx = spell(true, json!([stun_save()]));
            fx["repeat"] = repeat;
            let text = fx.to_string().replace("\"DURATION\"", &duration.to_string());
            state.homebrew_spells.push(serde_json::from_str(&text).unwrap());
            cast_plan(&state).score
        };
        score(json!("bonus_action")) - score(Json::Null)
    };
    let (two, one) = (gain(json!({"rounds": 2})), gain(json!("until_end_of_next_turn")));
    assert!(one > 0.0 && close(two, one), "{two} {one}");
}

#[test]
fn a_turn_start_modifier_counts_a_condition_for_one_turn() {
    let state = field(&["ogre"], true);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let (caster, ogre) = (ctx.combatant("caster").unwrap(), ctx.combatant("ogre").unwrap());
    let stun: Effect = serde_json::from_value(save(vec![lasting("stunned")])["saving_throw"]["on_failure"][0].clone()).unwrap();
    let value = ctx.turn_start_value(Scored { actor: caster, magic: Default::default() }, ogre, &[stun], true);
    assert!(close(value.once.control, ctx.threat(ogre)), "{}", value.once.control);
}

#[test]
fn a_save_count_values_each_round_in_its_own_state() {
    let state = field(&["ogre"], true);
    let held = json!({"condition": {"condition": "poisoned", "duration": {"until_save": {"ability": "wis"}}, "source_ability": "stone"}});
    let mut effect = save(vec![held]);
    effect["saving_throw"]["save_count"] = json!({"failures": 2, "successes": 1, "conditions": [{"condition": "stunned", "duration": "permanent"}]});
    // DC 30 is never made: Poisoned holds the first turn and the second failure converts it to Stunned.
    let worth = turns(&state, "ogre", effect);
    assert!(close(worth, 0.25 + 1.0), "{worth}");
}

#[test]
fn the_advantage_damage_counts_a_second_round_short_of_the_dropping_hit() {
    let later = |hp: i32, rounds: u32| {
        let mut state = haste_fight(25, 300);
        state.combatants.iter_mut().find(|c| c.id == "brute").unwrap().hp = hp;
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let (caster, brute) = (ctx.combatant("caster").unwrap(), ctx.combatant("brute").unwrap());
        let effect = serde_json::from_value(json!({"condition": {"condition": "restrained", "duration": {"rounds": rounds}}})).unwrap();
        let Effect::Condition(c) = effect else { unreachable!() };
        let value = ctx.condition_value(Scored { actor: caster, magic: Default::default() }, &c, None, false, brute, 0);
        (value.later, ctx.rounds_to_drop(caster, brute))
    };
    let (one, _) = later(300, 1);
    let (two, drop) = later(300, 2);
    assert!(drop > 3.0 && close(two, 2.0 * one), "{two} {one} {drop}");
    let (one, _) = later(65, 1);
    let (two, drop) = later(65, 2);
    assert!(drop > 1.0 && drop < 2.0, "{drop}");
    assert!(close(two, one * drop), "{two} {one} {drop}");
}

#[test]
fn a_save_counts_second_round_takes_the_hold_chance_again() {
    let state = field(&["ogre"], false);
    let held = json!({"condition": {"condition": "stunned", "duration": {"until_save": {"ability": "wis"}}, "ends_on_damage": true, "source_ability": "stone"}});
    let plain = save(vec![held]);
    let mut counted = plain.clone();
    counted["saving_throw"]["save_count"] = json!({"failures": 3, "successes": 1, "conditions": [{"condition": "petrified", "duration": "permanent"}]});
    // DC 30 is never made and two rounds hold two failures, so nothing converts or ends.
    let (counted, plain) = (turns(&state, "ogre", counted), turns(&state, "ogre", plain));
    assert!(close(counted, plain), "{counted} {plain}");
}

/// `action`, its attack landing Restrained for `duration`.
fn restraining(mut action: AbilityEntry, duration: &Json) -> AbilityEntry {
    let Effect::Attack(attack) = &mut action.effects[0] else { unreachable!() };
    attack.on_hit.push(serde_json::from_value(json!({"condition": {"condition": "restrained", "duration": duration}})).unwrap());
    action
}

/// `read` with the landed Restrained lasting two rounds, then one turn.
fn two_rounds_and_one<T>(read: impl Fn(&Json) -> T) -> (T, T) {
    (read(&json!({"rounds": 2})), read(&json!("until_end_of_next_turn")))
}

#[test]
fn an_extra_action_counts_a_condition_for_one_turn() {
    let (two, one) = two_rounds_and_one(|duration| {
        let mut state = haste_fight(25, 300);
        let sword = &mut snapshot(&mut state, "striker").actions[0];
        *sword = restraining(sword.clone(), duration);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let (caster, striker) = (ctx.combatant("caster").unwrap(), ctx.combatant("striker").unwrap());
        let outlook = BuffOutlook::new(Scored { actor: caster, magic: Default::default() });
        ctx.bearer_value(&outlook, striker, haste_modifiers().iter()).extra_action
    });
    assert!(one > 0.0 && close(two, one), "{two} {one}");
}

#[test]
fn an_action_repeat_nets_out_a_slot_free_condition_counted_for_one_turn() {
    let (two, one) = two_rounds_and_one(|duration| {
        let mut state = action_repeat_state(None);
        snapshot(&mut state, "cleric").actions.push(restraining(melee("cantrip", 5, "1d4"), duration));
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let cleric = ctx.combatant("cleric").unwrap();
        let block = ctx.block(cleric).unwrap();
        let blade = block.actions.iter().find(|a| matches!(&a.effects[..], [Effect::Cast(c)] if c.spell_id == "blade")).unwrap();
        ctx.repeat_gain(cleric, block, blade).map_or(0.0, |g| g.0)
    });
    assert!(one > 0.0 && close(two, one), "{two} {one}");
}

#[test]
fn a_summons_damage_counts_a_condition_for_one_turn() {
    let (two, one) = two_rounds_and_one(|duration| {
        let mut state = filler("pack", Some(2), &[("a", 300)], 2);
        hold_wolf(&mut state, "pack", crate::summon::SummonCommand::BonusAction, false);
        let bite = &mut snapshot(&mut state, "wolf").actions[0];
        *bite = restraining(bite.clone(), duration);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        ctx.commanded_damage_of(ctx.combatant("wolf").unwrap())
    });
    assert!(one > 0.0 && close(two, one), "{two} {one}");
}

#[test]
fn a_save_count_counts_a_behavior_table_once() {
    let state = field(&["ogre"], true);
    let table = json!({"timed_modifier": {"target": {"behavior_table": {"die": 10, "rows": [{"from": 1, "to": 10, "behavior": "nothing"}]}}, "change": "none",
        "duration": {"until_save": {"ability": "wis"}}, "source_ability": "stone"}});
    let plain = save(vec![table]);
    let mut counted = plain.clone();
    counted["saving_throw"]["save_count"] = json!({"failures": 3, "successes": 1, "conditions": [{"condition": "petrified", "duration": "permanent"}]});
    let (counted, plain) = (turns(&state, "ogre", counted), turns(&state, "ogre", plain));
    assert!(plain > 0.0 && close(counted, plain), "{counted} {plain}");
}
