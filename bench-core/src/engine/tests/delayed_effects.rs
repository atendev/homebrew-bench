use super::*;
use crate::rules_vintage::RulesVintage;
use crate::stat_block::Ability;

fn arena(spell: &str, slot: Option<u8>) -> EncounterState {
    let mut state = crate::testing::arena(slotted_caster(spell, slot), 30, &[("ogre", "Ogre"), ("imp", "Imp")], vec![]);
    state.settings.rules_vintage = RulesVintage::DelayedEffects;
    state
}

fn set_homebrew(state: &mut EncounterState, value: serde_json::Value) {
    state.homebrew_spells = vec![crate::spell::SpellEffect::parse(value).unwrap()];
}

fn lingering(concentration: bool, delay: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": "linger", "name": "Linger", "source": "homebrew", "pasted_source": "Linger.",
        "level": 1, "casting_time": "action", "concentration": concentration, "effects": [],
        "delayed": [{"delay": delay, "trigger": "always", "effect": {"damage": {"dice": "2d4", "type": "acid"}}}],
    })
}

fn linger_arena(concentration: bool, delay: serde_json::Value) -> EncounterState {
    let mut state = arena("linger", Some(1));
    set_homebrew(&mut state, lingering(concentration, delay));
    state
}

fn turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    step_events(state, StepRequest::end_turn()).unwrap()
}

fn fired(events: &[EngineEvent]) -> usize {
    events.iter().filter(|e| e.kind == "delayed_effect").count()
}

fn dex_save(state: &mut EncounterState, block: usize, bonus: i32) {
    state.stat_blocks[block].stat_block.saving_throws.insert(Ability::Dex, bonus);
}

fn engage(state: &mut EncounterState, a: &str, b: &str) {
    let (i, j) = (combatant_index(state, a), combatant_index(state, b));
    state.combatants[i].engagement.push(b.into());
    state.combatants[j].engagement.push(a.into());
}

#[test]
fn acid_arrow_deals_its_later_damage_at_the_end_of_the_targets_next_turn() {
    let mut state = arena("acid-arrow", None);
    act(&mut state, "mage", "acid-arrow", &["ogre"]).unwrap();
    let after_hit = hp(&state, "ogre");
    assert!(after_hit < 500);
    assert_eq!(fired(&turn(&mut state)), 0);
    assert_eq!(hp(&state, "ogre"), after_hit);
    assert_eq!(fired(&turn(&mut state)), 1);
    assert!((after_hit - 8..=after_hit - 2).contains(&hp(&state, "ogre")));
    assert!(state.pending_delayed.is_empty());
}

#[test]
fn a_missed_acid_arrow_queues_nothing() {
    let mut state = arena("acid-arrow", None);
    state.stat_blocks[1].stat_block.armor_class[0].value = 99;
    act(&mut state, "mage", "acid-arrow", &["ogre"]).unwrap();
    assert_eq!(hp(&state, "ogre"), 500);
    assert!(state.pending_delayed.is_empty());
}

#[test]
fn an_encounter_without_the_setting_queues_nothing() {
    let mut state = arena("acid-arrow", None);
    state.settings.rules_vintage = RulesVintage::DelayedEffects.before();
    act(&mut state, "mage", "acid-arrow", &["ogre"]).unwrap();
    assert!(state.pending_delayed.is_empty());
    assert!(state.rolled.is_empty());
}

#[test]
fn a_turn_under_way_when_the_effect_lands_does_not_count() {
    let mut state = linger_arena(false, serde_json::json!("until_end_of_next_turn"));
    act(&mut state, "mage", "linger", &["mage"]).unwrap();
    for _ in 0..3 {
        assert_eq!(fired(&turn(&mut state)), 0);
    }
    assert_eq!(fired(&turn(&mut state)), 1);
}

#[test]
fn a_turn_end_runs_expiries_then_repeat_saves_then_delayed_effects() {
    let mut state = linger_arena(false, serde_json::json!("until_end_of_next_turn"));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    turn(&mut state);
    let ogre = combatant_index(&state, "ogre");
    for (condition, duration) in [
        (Condition::Restrained, Duration::UntilEndOfTurn),
        (Condition::Frightened, Duration::UntilSave { ability: Ability::Wis, dc: Some(30), concentration: false, on_damage: None, turn_end: true }),
    ] {
        state.combatants[ogre].conditions.push(ConditionInstance { magic: Default::default(), condition, duration, source: None, ends_on_damage: false, started_round: state.round, source_ability: None, zone: None, escape: None, grapple: None });
    }
    let kinds: Vec<String> = turn(&mut state).into_iter().map(|e| e.kind).collect();
    let at = |kind: &str| kinds.iter().position(|k| k == kind).unwrap_or_else(|| panic!("no {kind} in {kinds:?}"));
    assert!(at("condition_expire") < at("repeat_save") && at("repeat_save") < at("delayed_effect"), "{kinds:?}");
}

#[test]
fn two_casts_on_one_target_both_fire() {
    let mut state = linger_arena(false, serde_json::json!("until_end_of_next_turn"));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    state.combatants[0].action_economy = ActionEconomy::default();
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    turn(&mut state);
    assert_eq!(fired(&turn(&mut state)), 2);
}

#[test]
fn vitriolic_spheres_later_damage_lands_only_on_failed_saves() {
    let mut state = arena("vitriolic-sphere", None);
    dex_save(&mut state, 1, -100);
    dex_save(&mut state, 2, 100);
    act(&mut state, "mage", "vitriolic-sphere", &["ogre", "imp"]).unwrap();
    let bearers: Vec<&str> = state.pending_delayed.iter().map(|p| p.bearer.as_str()).collect();
    assert_eq!(bearers, ["ogre"]);
}

#[test]
fn ice_knife_explodes_around_the_target_and_not_the_caster() {
    for ac in [1, 99] {
        let mut state = arena("ice-knife", None);
        state.stat_blocks[1].stat_block.armor_class[0].value = ac;
        dex_save(&mut state, 0, -100);
        dex_save(&mut state, 1, -100);
        dex_save(&mut state, 2, -100);
        engage(&mut state, "ogre", "imp");
        let events = act(&mut state, "mage", "ice-knife", &["ogre"]).unwrap();
        assert_eq!(fired(&events), 1);
        assert!(hp(&state, "ogre") <= 498);
        assert!(hp(&state, "imp") <= 498);
        assert_eq!(hp(&state, "mage"), 30);
        assert!(state.pending_delayed.is_empty());
    }
}

#[test]
fn ice_knife_explodes_after_the_piercing_damage_kills_the_target() {
    let mut state = arena("ice-knife", None);
    state.combatants[1].hp = 1;
    dex_save(&mut state, 2, -100);
    engage(&mut state, "ogre", "imp");
    act(&mut state, "mage", "ice-knife", &["ogre"]).unwrap();
    assert!(hp(&state, "ogre") <= 0);
    assert!(hp(&state, "imp") <= 498);
}

#[test]
fn ice_knifes_cold_damage_is_nothing_on_a_success() {
    let mut state = arena("ice-knife", None);
    state.stat_blocks[1].stat_block.armor_class[0].value = 99;
    dex_save(&mut state, 1, 100);
    act(&mut state, "mage", "ice-knife", &["ogre"]).unwrap();
    assert_eq!(hp(&state, "ogre"), 500);
}

#[test]
fn upcasts_scale_the_delayed_damage() {
    let dice = |id: &str, level: u8| {
        let spell = crate::spell::SpellBook::srd().unwrap().get(id).cloned();
        let spell = spell.unwrap_or_else(|| panic!("{id}"));
        let delayed = cast_delayed(RulesVintage::CURRENT, &spell, level, None).unwrap();
        serde_json::to_string(&(delayed, scaled_effects(&spell, level).unwrap())).unwrap()
    };
    let acid = dice("acid-arrow", 4);
    assert!(acid.contains("\"4d4\"") && acid.contains("\"6d4\""), "{acid}");
    let ice = dice("ice-knife", 3);
    assert!(ice.contains("\"4d6\"") && ice.contains("\"1d10\""), "{ice}");
}

#[test]
fn a_countered_cast_queues_nothing() {
    let mut state = counter_encounter(40, true);
    let mut mage = slotted_caster("acid-arrow", None);
    mage.id = "mage".into();
    state.stat_blocks[0].stat_block = mage;
    state.settings.rules_vintage = RulesVintage::DelayedEffects;
    let mut state = answering(&state, vec![ReactionAnswer::Take("counterspell".into())]);
    let events = act(&mut state, "mage", "acid-arrow", &["other"]).unwrap();
    assert_eq!(hp(&state, "other"), 60, "{events:?}");
    assert!(state.pending_delayed.is_empty());
}

#[test]
fn a_dead_bearer_drops_the_effect() {
    let mut state = linger_arena(false, serde_json::json!("until_end_of_next_turn"));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    state.combatants[1].hp = 0;
    state.combatants[1].end_state = EndState::Dead;
    assert_eq!(fired(&turn(&mut state)), 0);
    assert!(state.pending_delayed.is_empty());
}

#[test]
fn a_bearer_at_0_hit_points_takes_it_as_damage() {
    let mut state = linger_arena(false, serde_json::json!("until_end_of_next_turn"));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    state.combatants[1].hp = 0;
    state.combatants[1].end_state = EndState::Stable;
    let events = turn(&mut state);
    assert_eq!(fired(&events), 1);
    let ogre = &state.combatants[1];
    assert_eq!((ogre.hp, ogre.death_saves.failures, ogre.end_state), (0, 1, EndState::Unconscious), "{events:?}");
}

#[test]
fn ending_concentration_drops_the_delayed_effect() {
    let mut state = linger_arena(true, serde_json::json!("until_end_of_next_turn"));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    assert_eq!(state.pending_delayed.len(), 1);
    end_concentration(&mut state, &["mage".to_string()]).unwrap();
    assert!(state.pending_delayed.is_empty());
}

#[test]
fn a_rounds_clock_fires_on_a_dead_sources_slot_credited_to_it() {
    let mut state = linger_arena(false, serde_json::json!({"rounds": 2}));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    state.combatants[0].hp = 0;
    state.combatants[0].end_state = EndState::Dead;
    let mut seen = Vec::new();
    while state.round < 3 {
        seen.extend(turn(&mut state));
    }
    assert_eq!(state.round, 3);
    let firing: Vec<_> = seen.iter().filter(|e| e.kind == "delayed_effect").collect();
    assert_eq!(firing.len(), 1, "{seen:?}");
    assert!(firing[0].message.contains("from mage"));
}

#[test]
fn a_rounds_clock_waits_for_the_sources_nth_turn() {
    let mut state = linger_arena(false, serde_json::json!({"rounds": 2}));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    for _ in 0..5 {
        assert_eq!(fired(&turn(&mut state)), 0);
    }
    assert_eq!(fired(&turn(&mut state)), 1);
    assert_eq!(state.active_turn.as_deref(), Some("mage"));
}

#[test]
fn a_rounds_clock_without_its_source_in_the_order_uses_the_round_clock() {
    let mut state = linger_arena(false, serde_json::json!({"rounds": 2}));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    turn(&mut state);
    state.initiative_order.retain(|c| c != "mage");
    let mut seen = Vec::new();
    while state.round < 3 {
        assert_eq!(fired(&seen), 0);
        seen = turn(&mut state);
    }
    assert_eq!(fired(&seen), 1);
}

#[test]
fn a_source_that_leaves_the_order_after_counting_a_turn_keeps_the_round_count() {
    let mut state = linger_arena(false, serde_json::json!({"rounds": 3}));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    while !(state.round == 2 && state.active_turn.as_deref() == Some("mage")) {
        assert_eq!(fired(&turn(&mut state)), 0);
    }
    assert_eq!(fired(&turn(&mut state)), 0);
    state.initiative_order.retain(|c| c != "mage");
    let mut seen = Vec::new();
    while state.round < 4 {
        assert_eq!(fired(&seen), 0, "fired in round {}", state.round);
        seen = turn(&mut state);
    }
    assert_eq!(fired(&seen), 1);
}

#[test]
fn the_entry_check_refuses_bad_delayed_entries() {
    let base = || lingering(false, serde_json::json!("until_end_of_next_turn"));
    let refusal = |value: serde_json::Value| crate::spell::SpellEffect::parse(value).unwrap_err();

    let mut no_trigger = base();
    no_trigger["delayed"][0].as_object_mut().unwrap().remove("trigger");
    let error = refusal(no_trigger);
    for word in ["trigger", "always", "hit", "failed_save"] {
        assert!(error.contains(word), "{error}");
    }

    let mut unit = base();
    unit["delayed"][0]["delay"] = serde_json::json!({"minutes": 1});
    assert!(refusal(unit).contains("delay"));

    let mut area = base();
    area["delayed"][0]["effect"] = serde_json::json!({"area": {"area": {"sphere": {"radius": 5}}, "origin": "target_creature", "effect": {"damage": {"dice": "1d6", "type": "acid"}}}});
    assert!(refusal(area).contains("area"));

    let mut both = base();
    both["effects"] = serde_json::json!([{"damage": {"dice": "1d6", "type": "acid"}}]);
    both["scaling"] = serde_json::json!([{"effect_index": 0, "delayed_index": 0, "per_slot": {"extra_dice": {"dice": "1d4"}}}]);
    assert!(refusal(both).contains("delayed_index"));
}

#[test]
fn a_save_from_before_the_setting_loads_a_delayed_entry_without_a_trigger() {
    let mut state = linger_arena(false, serde_json::json!("until_end_of_next_turn"));
    state.homebrew_spells[0].delayed[0].trigger = None;
    state.settings.rules_vintage = RulesVintage::DelayedEffects.before();
    let text = serde_json::to_string(&state.homebrew_spells).unwrap();
    let spells = crate::spell::checked_homebrew(&mut serde_json::Deserializer::from_str(&text)).unwrap();
    assert!(spells[0].delayed[0].trigger.is_none());
}

#[test]
fn a_delayed_spell_attack_never_carries_a_weapon_rider() {
    let attack = Effect::Attack(Attack { modifier: 100, reach: None, range: Some((120, 120)), target_count: 1, damage: vec![], on_hit: vec![] });
    let mut state = arena("linger", Some(1));
    set_homebrew(&mut state, serde_json::json!({
        "id": "linger", "name": "Linger", "source": "homebrew", "pasted_source": "Linger.",
        "level": 1, "casting_time": "action", "concentration": false, "effects": [],
        "delayed": [{"delay": "until_end_of_next_turn", "trigger": "always", "effect": attack}],
    }));
    let rider = ModifierTarget::ExtraDamage { dice: "1d1".into(), damage_type: DamageType::Necrotic, from: crate::effect::RiderFrom::Source, attack: crate::effect::AttackFilter::Weapon, spell_damage: false };
    state.active_modifiers.push(borne("ogre", "mage", Some("hex"), rider, ModifierChange::None));
    act(&mut state, "mage", "linger", &["ogre"]).unwrap();
    turn(&mut state);
    let events = turn(&mut state);
    assert!(events.iter().any(|e| e.kind == "attack"), "{events:?}");
    assert!(!events.iter().any(|e| e.kind == "rider"), "a weapon rider fired on a spell's attack");
    assert!(!state.by_spell, "the spell flag is put back");
}
