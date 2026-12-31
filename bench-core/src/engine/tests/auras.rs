//! Trait auras (ADR 0025, stat block auras).
use super::*;
use crate::effect::Duration;

const PC: &str = "pc";

/// A Poisoned aura on the start of a turn; `extra` adds zone keys and `save` adds save keys.
fn stench(dc: i32, extra: serde_json::Value, save: serde_json::Value) -> crate::stat_block::AbilityEntry {
    let mut zone = serde_json::json!({
        "area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["start_turn"],
        "effect": {"saving_throw": {"ability": "con", "dc": dc, "half_on_success": false, "no_damage_on_success": true,
            "damage": [], "on_failure": [{"condition": {"condition": "poisoned", "duration": "until_start_of_next_turn"}}]}},
    });
    for (key, value) in extra.as_object().unwrap() {
        zone[key] = value.clone();
    }
    for (key, value) in save.as_object().unwrap() {
        zone["effect"]["saving_throw"][key] = value.clone();
    }
    ability("stench", vec![fx(serde_json::json!({ "zone": zone }))], None)
}

fn none() -> serde_json::Value {
    serde_json::json!({})
}

/// Mage, ghast1, ghast2 and a pc in that order, mage to act, the pc engaged with both ghasts.
fn fight(aura: crate::stat_block::AbilityEntry) -> EncounterState {
    let caster = test_stat_block("mage", "Mage", 30, 1);
    let mut state = crate::testing::arena(caster, 30, &[("ghast1", "Ghast"), ("ghast2", "Ghast")], vec![pc_block(PC, 500)]);
    for snapshot in state.stat_blocks.iter_mut().filter(|s| s.id.starts_with("ghast")) {
        snapshot.stat_block.traits = vec![aura.clone()];
    }
    for ghast in ["ghast1", "ghast2"] {
        let (p, g) = (combatant_index(&state, PC), combatant_index(&state, ghast));
        state.combatants[p].engagement.push(ghast.into());
        state.combatants[g].engagement.push(PC.into());
    }
    crate::engine::raise_auras(&mut state, &["ghast1".into(), "ghast2".into()]).unwrap();
    state
}

/// End turns until `who` starts one, returning that start's events.
fn to_turn(state: &mut EncounterState, who: &str) -> Vec<EngineEvent> {
    loop {
        let events = step_events(state, StepRequest::end_turn()).unwrap();
        if state.active_turn.as_deref() == Some(who) {
            return events;
        }
    }
}

fn count(events: &[EngineEvent], kind: &str) -> usize {
    events.iter().filter(|e| e.kind == kind).count()
}

fn poisons(state: &EncounterState, id: &str) -> usize {
    state.combatants[combatant_index(state, id)].conditions.iter().filter(|c| c.condition == Condition::Poisoned).count()
}

fn give(state: &mut EncounterState, id: &str, condition: Condition) {
    let i = combatant_index(state, id);
    state.combatants[i].conditions.push(ConditionInstance { magic: Default::default(),
        condition,
        duration: Duration::Permanent,
        source: None,
        ends_on_damage: false,
        started_round: 1,
        source_ability: None,
        zone: None,
        escape: None,
        grapple: None,
    });
}

#[test]
fn each_bearer_saves_the_same_creature_and_the_old_poison_ends_first() {
    let mut state = fight(stench(30, none(), none()));
    let events = to_turn(&mut state, PC);
    assert_eq!((count(&events, "save"), poisons(&state, PC)), (2, 2));
    assert!(events.iter().all(|e| e.source_spell.is_none()));
    let events = to_turn(&mut state, PC);
    let expired = events.iter().position(|e| e.kind == "condition_expire").unwrap();
    assert!(expired < events.iter().position(|e| e.kind == "save").unwrap());
    assert_eq!(poisons(&state, PC), 2);
}

#[test]
fn a_success_makes_the_creature_immune_to_that_bearer_only() {
    let mut state = fight(stench(0, none(), serde_json::json!({"immunity_after_success": true})));
    state.combatants.iter_mut().for_each(|c| c.engagement.retain(|e| e != "ghast2"));
    let g = combatant_index(&state, "ghast2");
    state.combatants[g].engagement.clear();
    crate::engine::zone_engagement_changed(&mut state, &["ghast2", PC]).unwrap();
    assert_eq!(count(&to_turn(&mut state, PC), "save"), 1);
    let events = to_turn(&mut state, PC);
    assert_eq!((count(&events, "save"), count(&events, "zone_skip")), (0, 1));
    step_events(&mut state, StepRequest::Zone { zone: "zone-2".into(), creature_id: PC.into(), enter: true }).unwrap();
    assert_eq!(state.aura_immunities.len(), 1);
    let events = to_turn(&mut state, PC);
    assert_eq!((count(&events, "save"), state.aura_immunities.len()), (1, 2));
}

#[test]
fn the_poison_ends_on_a_skipped_slot_and_after_a_round_outside_the_order() {
    let mut state = fight(stench(30, none(), none()));
    to_turn(&mut state, PC);
    let p = combatant_index(&state, PC);
    state.combatants[p].end_state = EndState::Unconscious;
    state.combatants[p].hp = 0;
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::RoundDurations;
    to_turn(&mut state, "ghast2");
    to_turn(&mut state, "ghast1");
    assert_eq!(poisons(&state, PC), 0);

    let mut state = fight(stench(30, none(), none()));
    to_turn(&mut state, PC);
    state.initiative_order.retain(|id| id != PC);
    state.active_turn = Some("mage".into());
    to_turn(&mut state, "mage");
    assert_eq!(poisons(&state, PC), 0);
}

#[test]
fn an_incapacitated_bearer_with_while_able_does_nothing() {
    let mut state = fight(stench(30, serde_json::json!({"while_able": true}), none()));
    give(&mut state, "ghast1", Condition::Incapacitated);
    assert_eq!(count(&to_turn(&mut state, PC), "save"), 1);
}

#[test]
fn needs_sight_skips_a_blinded_member_and_an_invisible_bearer() {
    let sighted = serde_json::json!({"needs_sight": true});
    let mut state = fight(stench(30, sighted.clone(), none()));
    give(&mut state, PC, Condition::Blinded);
    assert_eq!(count(&to_turn(&mut state, PC), "save"), 0);
    let mut state = fight(stench(30, sighted, none()));
    give(&mut state, "ghast1", Condition::Invisible);
    assert_eq!(count(&to_turn(&mut state, PC), "save"), 1);
}

#[test]
fn needs_sight_skips_a_sleeping_member_except_in_an_older_save() {
    use crate::rules_vintage::RulesVintage;
    for (vintage, saves) in [(RulesVintage::CURRENT, 0), (RulesVintage::UnawareTargets.before(), 2)] {
        let mut state = fight(stench(30, serde_json::json!({"needs_sight": true}), none()));
        state.settings.rules_vintage = vintage;
        let reloaded: crate::encounter::EncounterSettings = serde_json::from_value(serde_json::to_value(state.settings).unwrap()).unwrap();
        assert_eq!(reloaded.rules_vintage, vintage);
        give(&mut state, PC, Condition::Unconscious);
        assert_eq!(count(&to_turn(&mut state, PC), "save"), saves, "{vintage:?}");
    }
}

#[test]
fn a_trait_aura_save_takes_target_sees_effect_but_not_user() {
    let load = |extra: serde_json::Value, key: &str| {
        let mut block = serde_json::to_value(test_stat_block("g", "G", 10, 1)).unwrap();
        block["traits"] = serde_json::json!([stench(10, extra, serde_json::json!({"target_sees": key}))]);
        serde_json::from_value::<StatBlock>(block).map_err(|e| e.to_string())
    };
    for extra in [none(), serde_json::json!({"needs_sight": true})] {
        load(extra.clone(), "effect").unwrap();
        assert!(load(extra, "user").unwrap_err().contains("needs_sight, not target_sees user"));
    }
}

#[test]
fn the_type_gate_skips_an_undead_without_recording_immunity() {
    let mut state = fight(stench(0, none(), serde_json::json!({"creature_type_gate": ["beast"], "immunity_after_success": true})));
    let events = to_turn(&mut state, PC);
    assert_eq!((count(&events, "no_effect"), state.aura_immunities.len()), (2, 0));
}

#[test]
fn a_creature_that_enters_is_not_hit_again_at_a_second_moment_that_turn() {
    let mut state = fight(stench(30, serde_json::json!({"on": ["enter", "end_turn"]}), none()));
    let zone = |enter| StepRequest::Zone { zone: "zone-1".into(), creature_id: PC.into(), enter };
    to_turn(&mut state, PC);
    to_turn(&mut state, "mage");
    step_events(&mut state, zone(false)).unwrap();
    to_turn(&mut state, PC);
    assert_eq!(count(&step_events(&mut state, zone(true)).unwrap(), "save"), 1);
    let events = step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "save" && e.actor_id.as_deref() == Some("ghast1")).count(), 0);
}

#[test]
fn a_downed_bearer_has_no_members_a_healed_one_does_again_and_a_dead_one_loses_the_aura() {
    let mut state = fight(stench(30, none(), none()));
    let g = combatant_index(&state, "ghast1");
    state.combatants[g].end_state = EndState::Unconscious;
    let enter = StepRequest::Zone { zone: "zone-1".into(), creature_id: PC.into(), enter: true };
    assert!(step_events(&mut state, enter).is_err());
    assert_eq!(count(&to_turn(&mut state, PC), "save"), 1);
    assert!(state.zones[0].members.is_empty());
    state.combatants[g].end_state = EndState::Active;
    assert_eq!(count(&to_turn(&mut state, PC), "save"), 2);
    state.combatants[g].end_state = EndState::Dead;
    to_turn(&mut state, PC);
    assert_eq!(state.zones.len(), 1);
}

#[test]
fn rolling_initiative_raises_each_aura_once() {
    let mut state = fight(stench(30, none(), none()));
    state.zones.clear();
    step_events(&mut state, StepRequest::RollInitiative(InitiativeOptions { individual: true, surprised: vec![], pre_casts: vec![] })).unwrap();
    assert_eq!(state.zones.len(), 2);
    crate::engine::raise_auras(&mut state, &["ghast1".into()]).unwrap();
    assert_eq!(state.zones.len(), 2);
}

#[test]
fn the_loader_refuses_what_a_trait_aura_cannot_take() {
    let load = |section: &str, edit: &dyn Fn(&mut serde_json::Value)| {
        let mut block = serde_json::to_value(test_stat_block("g", "G", 10, 1)).unwrap();
        let mut entry = serde_json::to_value(stench(10, none(), serde_json::json!({"immunity_after_success": true}))).unwrap();
        edit(&mut entry);
        block[section] = serde_json::json!([entry]);
        serde_json::from_value::<StatBlock>(block)
    };
    load("traits", &|_| {}).unwrap();
    assert!(load("actions", &|_| {}).is_err());
    for (key, value) in [
        ("origin", serde_json::json!("target_point")),
        ("duration", serde_json::json!({"rounds": 1})),
        ("turns", serde_json::json!([1])),
        ("move", serde_json::json!("with_caster")),
        ("hold", serde_json::json!(1)),
        ("on", serde_json::json!(["appear"])),
    ] {
        assert!(load("traits", &|e| e["effects"][0]["zone"][key] = value.clone()).is_err(), "{key}");
    }
    assert!(load("traits", &|e| e["usage"] = serde_json::json!({"per_day": {"uses": 1}})).is_err());
    let save = serde_json::json!({"saving_throw": {"ability": "con", "dc": 10, "half_on_success": false, "no_damage_on_success": true, "immunity_after_success": true, "damage": []}});
    assert!(load("traits", &|e| e["effects"] = serde_json::json!([save])).is_err(), "immunity outside an aura");
    let mut spell_zone = serde_json::json!({"id": "s", "name": "S", "source": "homebrew", "pasted_source": "S.", "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["start_turn"],
            "effect": {"saving_throw": {"ability": "con", "dc": 10, "half_on_success": false, "no_damage_on_success": true, "damage": []}}}}]});
    crate::spell::SpellEffect::parse(spell_zone.clone()).unwrap();
    for key in ["while_able", "needs_sight"] {
        let mut zone = spell_zone.clone();
        zone["effects"][0]["zone"][key] = true.into();
        assert!(crate::spell::SpellEffect::parse(zone).is_err(), "{key}");
    }
    spell_zone["effects"][0]["zone"]["effect"]["saving_throw"]["immunity_after_success"] = true.into();
    assert!(crate::spell::SpellEffect::parse(spell_zone).is_err());
}
