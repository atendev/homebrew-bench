//! Legendary Resistance: the resistance window and the batch spend rule (ticket 217, ADR 0037).
use super::*;

const FAIL: i32 = 30;
const ID: &str = "legendary-resistance";

fn resistance() -> crate::stat_block::AbilityEntry {
    ability(ID, vec![fx(serde_json::json!({"legendary_resistance": {}}))], Some(Usage::PerDay { uses: 3, group: None }))
}

fn homebrew(id: &str, effects: serde_json::Value) -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": id, "name": id, "source": "homebrew", "pasted_source": id,
        "level": 1, "casting_time": "action", "concentration": false, "effects": effects,
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn save(ability: &str, dc: i32, damage: serde_json::Value, on_failure: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": ability, "dc": dc, "half_on_success": false, "no_damage_on_success": true,
        "damage": damage, "on_failure": on_failure}})
}

fn blight(dice: &str) -> crate::spell::SpellEffect {
    let damage = serde_json::json!([{"dice": dice, "type": "necrotic"}]);
    homebrew("blight", serde_json::json!([save("wis", FAIL, damage, serde_json::json!([]))]))
}

fn until_save(condition: &str) -> serde_json::Value {
    serde_json::json!({"condition": {"condition": condition, "duration": {"until_save": {"ability": "wis"}}}})
}

fn hold(conditions: &[&str]) -> crate::spell::SpellEffect {
    let held: Vec<_> = conditions.iter().map(|c| until_save(c)).collect();
    homebrew("hold", serde_json::json!([save("wis", FAIL, serde_json::json!([]), held.into())]))
}

/// Mage holding `spell`, then holders of Legendary Resistance with 500 Hit Points.
fn facing(spell: crate::spell::SpellEffect, holders: &[&str]) -> EncounterState {
    let foes: Vec<(&str, &str)> = holders.iter().map(|id| (*id, *id)).collect();
    let mut state = crate::testing::arena(slotted_caster(&spell.id, Some(spell.level)), 30, &foes, vec![]);
    state.homebrew_spells = vec![spell];
    for block in &mut state.stat_blocks[1..] {
        block.stat_block.traits.push(resistance());
    }
    state
}

fn take() -> ReactionAnswer {
    ReactionAnswer::Take(ID.into())
}

fn spent(state: &EncounterState, id: &str) -> u32 {
    3 - query::resistance_uses_left(state, id)
}

fn detail(state: &EncounterState) -> &str {
    match &state.reactions.waiting.as_ref().expect("window").trigger {
        WindowTrigger::FailedSave { detail, .. } => detail,
        other => panic!("{other:?}"),
    }
}

fn end_turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    step_events(state, StepRequest::end_turn()).unwrap()
}

fn cast_on(state: &mut EncounterState, spell: &str, targets: &[&str]) -> Vec<EngineEvent> {
    state.combatants[0].action_economy.action_used = false;
    act(state, "mage", spell, targets).unwrap()
}

#[test]
fn a_taken_window_turns_the_failure_into_a_success_after_the_same_dice() {
    let state = facing(blight("8d8"), &["ogre"]);
    let mut kept = answering(&state, vec![ReactionAnswer::Pass]);
    let failed = cast_on(&mut kept, "blight", &["ogre"]);
    let mut taken = answering(&state, vec![take()]);
    let succeeded = cast_on(&mut taken, "blight", &["ogre"]);
    let used = succeeded.iter().position(|e| e.kind == "legendary_resistance").expect("used");
    assert_eq!(succeeded[used].message, "ogre uses Legendary Resistance (2 left) and succeeds");
    let seen = |events: &[EngineEvent]| events[..used].iter().map(|e| (e.message.clone(), e.roll, e.total)).collect::<Vec<_>>();
    assert_eq!(seen(&succeeded), seen(&failed));
    assert!(hp(&kept, "ogre") < 500);
    assert_eq!(hp(&taken, "ogre"), 500);
    assert_eq!((spent(&kept, "ogre"), spent(&taken, "ogre")), (0, 1));
}

#[test]
fn a_spent_holder_gets_no_window() {
    let mut state = answering(&facing(blight("8d8"), &["ogre"]), vec![take(), take(), take()]);
    for _ in 0..4 {
        cast_on(&mut state, "blight", &["ogre"]);
    }
    assert!(state.reactions.waiting.is_none());
    assert_eq!(spent(&state, "ogre"), 3);
    assert!(hp(&state, "ogre") < 500);
}

#[test]
fn two_holders_in_one_area_get_a_window_each_in_target_order() {
    let state = facing(blight("8d8"), &["ogre", "troll"]);
    let mut first = answering(&state, vec![]);
    cast_on(&mut first, "blight", &["ogre", "troll"]);
    assert_eq!(first.reactions.waiting.as_ref().unwrap().reactor_id, "ogre");
    assert!(detail(&first).ends_with("later targets with uses: troll"), "{}", detail(&first));

    let mut second = answering(&state, vec![take()]);
    cast_on(&mut second, "blight", &["ogre", "troll"]);
    assert_eq!(second.reactions.waiting.as_ref().unwrap().reactor_id, "troll");
    assert!(!detail(&second).contains("later targets"), "{}", detail(&second));
}

#[test]
fn a_save_set_off_by_the_damage_lists_no_later_target() {
    let mut state = facing(blight("80d8"), &["ogre", "troll"]);
    state.combatants[1].concentration = Some("hold".into());
    let mut state = answering(&state, vec![ReactionAnswer::Pass]);
    cast_on(&mut state, "blight", &["ogre", "troll"]);
    assert!(detail(&state).starts_with("failed a Con save"), "{}", detail(&state));
    assert!(!detail(&state).contains("later targets"), "{}", detail(&state));
}

#[test]
fn an_automatic_failure_opens_a_window() {
    let crush = homebrew("crush", serde_json::json!([save("dex", 5, serde_json::json!([]), serde_json::json!([]))]));
    let mut state = facing(crush, &["ogre"]);
    state.combatants[1].conditions.push(condition_from(Condition::Paralyzed, "mage"));
    let mut asked = answering(&state, vec![]);
    cast_on(&mut asked, "crush", &["ogre"]);
    assert!(detail(&asked).contains("(automatic failure)"), "{}", detail(&asked));
    let mut taken = answering(&state, vec![take()]);
    cast_on(&mut taken, "crush", &["ogre"]);
    assert_eq!(spent(&taken, "ogre"), 1);
}

#[test]
fn a_stat_block_abilitys_save_opens_a_window() {
    let mut state = facing(blight("1d4"), &["ogre"]);
    state.stat_blocks[0].stat_block.traits.push(resistance());
    state.stat_blocks[1].stat_block.actions.push(ability("breath", vec![fx(save("con", FAIL, serde_json::json!([]), serde_json::json!([])))], None));
    state.active_turn = Some("ogre".into());
    let mut state = answering(&state, vec![take()]);
    act(&mut state, "ogre", "breath", &["mage"]).unwrap();
    assert_eq!(spent(&state, "mage"), 1);
}

#[test]
fn a_repeat_save_opens_a_window_and_a_use_ends_the_condition() {
    let mut state = answering(&facing(hold(&["restrained"]), &["ogre"]), vec![ReactionAnswer::Pass, take()]);
    cast_on(&mut state, "hold", &["ogre"]);
    assert_eq!(state.combatants[1].conditions.len(), 1);
    end_turn(&mut state);
    end_turn(&mut state);
    assert!(state.combatants[1].conditions.is_empty());
    assert_eq!(spent(&state, "ogre"), 1);
}

#[test]
fn a_concentration_save_opens_a_window_and_a_use_keeps_it() {
    let harm = serde_json::json!([{"saving_throw": {"ability": "dex", "dc": 1, "half_on_success": true,
        "no_damage_on_success": false, "damage": [{"dice": "80d6", "type": "fire"}]}}]);
    let mut state = facing(homebrew("harm", harm), &["ogre"]);
    state.combatants[1].concentration = Some("hold".into());
    let mut state = answering(&state, vec![take()]);
    let events = cast_on(&mut state, "harm", &["ogre"]);
    assert_eq!(spent(&state, "ogre"), 1, "{events:?}");
    assert_eq!(state.combatants[1].concentration.as_deref(), Some("hold"));
}

#[test]
fn a_use_beats_a_counterspell() {
    let mut state = counter_encounter(FAIL, true);
    state.stat_blocks[0].stat_block.traits.push(resistance());
    let mut asked = answering(&state, vec![ReactionAnswer::Take("counterspell".into())]);
    act(&mut asked, "mage", "fireball", &["other"]).unwrap();
    assert!(detail(&asked).contains("a failure counters fireball"), "{}", detail(&asked));

    let mut state = answering(&state, vec![ReactionAnswer::Take("counterspell".into()), take()]);
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert!(!kinds(&events).contains(&"spell_countered"), "{events:?}");
    assert!(hp(&state, "other") < 60);
}

#[test]
fn batch_keeps_its_uses_against_cantrips_and_spends_on_a_large_hit() {
    let mut state = by_policy(&facing(blight("4d8"), &["ogre"]));
    for _ in 0..3 {
        cast_on(&mut state, "blight", &["ogre"]);
    }
    assert_eq!(spent(&state, "ogre"), 0);

    let mut state = by_policy(&facing(blight("40d8"), &["ogre"]));
    cast_on(&mut state, "blight", &["ogre"]);
    assert_eq!(spent(&state, "ogre"), 1);
}

#[test]
fn batch_spends_on_a_stopping_condition_only_when_it_would_land() {
    let state = facing(hold(&["paralyzed"]), &["ogre"]);
    let mut lands = by_policy(&state);
    cast_on(&mut lands, "hold", &["ogre"]);
    assert_eq!(spent(&lands, "ogre"), 1);

    let mut immune = state.clone();
    immune.stat_blocks[1].stat_block.condition_immunities.push(Condition::Paralyzed);
    let mut immune = by_policy(&immune);
    cast_on(&mut immune, "hold", &["ogre"]);
    assert_eq!(spent(&immune, "ogre"), 0);
}

#[test]
fn batch_spends_a_repeat_save_when_one_condition_of_the_group_stops_it_acting() {
    let spends = |conditions: &[&str]| {
        let mut state = answering(&facing(hold(conditions), &["ogre"]), vec![ReactionAnswer::Pass]);
        cast_on(&mut state, "hold", &["ogre"]);
        let mut state = by_policy(&state);
        end_turn(&mut state);
        end_turn(&mut state);
        spent(&state, "ogre")
    };
    assert_eq!(spends(&["restrained", "stunned"]), 1);
    assert_eq!(spends(&["restrained"]), 0);
}

#[test]
fn an_older_save_holding_the_trait_unmodeled_is_not_asked() {
    let mut state = facing(blight("8d8"), &["ogre"]);
    let trait_ = &mut state.stat_blocks[1].stat_block.traits[0];
    trait_.kind = crate::stat_block::AbilityKind::Unmodeled;
    trait_.effects.clear();
    let mut state = answering(&state, vec![]);
    cast_on(&mut state, "blight", &["ogre"]);
    assert!(state.reactions.waiting.is_none());
    assert!(hp(&state, "ogre") < 500);
}

#[test]
fn the_loader_takes_one_limited_copy_in_traits_only() {
    let load = |edit: &dyn Fn(&mut StatBlock)| {
        let mut block = test_stat_block("ogre", "Ogre", 50, 12);
        edit(&mut block);
        serde_json::from_value::<StatBlock>(serde_json::to_value(block).unwrap()).map(|_| ()).map_err(|e| e.to_string())
    };
    assert_eq!(load(&|b| b.traits.push(resistance())), Ok(()));
    let refused = |edit: &dyn Fn(&mut StatBlock), why: &str| {
        let error = load(edit).unwrap_err();
        assert!(error.contains(why), "{error}");
    };
    refused(&|b| b.traits.push(crate::stat_block::AbilityEntry { usage: None, ..resistance() }), "needs a per_day or per_rest usage");
    refused(&|b| b.traits.push(crate::stat_block::AbilityEntry { usage: Some(Usage::PerDay { uses: 0, group: None }), ..resistance() }), "usage of at least 1");
    refused(&|b| b.traits.extend([resistance(), crate::stat_block::AbilityEntry { id: "again".into(), ..resistance() }]), "once per stat block");
    refused(&|b| b.actions.push(resistance()), "legendary_resistance");
}

#[test]
fn batch_spends_on_the_failure_that_would_complete_a_save_count_into_a_stop() {
    let spends = |failures: u32| {
        let stiffen = serde_json::json!({"saving_throw": {"ability": "wis", "dc": FAIL, "half_on_success": false,
            "no_damage_on_success": true, "damage": [], "on_failure": [{"condition": {"condition": "restrained",
            "duration": {"until_save": {"ability": "wis"}}, "source_ability": "stiffen"}}],
            "save_count": {"successes": 3, "failures": failures, "conditions": [{"condition": "petrified", "duration": "permanent", "source_ability": "stiffen"}]}}});
        let mut base = facing(blight("1d4"), &["ogre"]);
        base.stat_blocks[0].stat_block.actions.push(ability("stiffen", vec![fx(stiffen)], None));
        base.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
        let mut state = answering(&base, vec![ReactionAnswer::Pass]);
        cast_on(&mut state, "stiffen", &["ogre"]);
        let mut state = by_policy(&state);
        end_turn(&mut state);
        end_turn(&mut state);
        spent(&state, "ogre")
    };
    assert_eq!(spends(2), 1);
    assert_eq!(spends(3), 0);
}

#[test]
fn batch_reads_a_damage_triggered_repeat_save_by_the_same_rule() {
    let spends = |condition: Condition| {
        let mut state = facing(blight("1d4"), &["ogre"]);
        let mut held = condition_from(condition, "mage");
        held.duration = serde_json::from_value(serde_json::json!({"until_save": {"ability": "wis", "dc": FAIL, "on_damage": "advantage", "turn_end": false}})).unwrap();
        state.combatants[1].conditions.push(held);
        state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
        let mut state = by_policy(&state);
        crate::testing::strike(&mut state, "mage", "ogre", 5).unwrap();
        spent(&state, "ogre")
    };
    assert_eq!(spends(Condition::Stunned), 1);
    assert_eq!(spends(Condition::Restrained), 0);
}
