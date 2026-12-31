use super::*;

#[test]
fn an_aura_at_far_has_no_members_and_is_worth_nothing() {
    let mut state = guardians_state(2);
    set_band(&mut state, RangeBand::Far);
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.as_ref().is_none_or(|p| p.expected_damage == 0.0 && p.score <= 0.0), "{plan:?}");
}

#[test]
fn a_projected_aura_is_worth_its_members_times_one_foes_firings() {
    let one = cast_plan(&guardians_state(1));
    let two = cast_plan(&guardians_state(2));
    assert!(two.reason.contains("projected"), "{}", two.reason);
    assert!(two.targets.is_empty());
    assert!(one.expected_damage > 0.0, "{}", one.reason);
    assert!((two.expected_damage - 2.0 * one.expected_damage).abs() < 1e-9, "{} vs {}", two.expected_damage, one.expected_damage);
    assert!(two.reason.contains("2 opponents, 0 allies"), "{}", two.reason);
}

#[test]
fn a_projected_aura_counts_the_size_class_capped_by_living_opponents() {
    let many = cast_plan(&guardians_state(5));
    assert!(many.reason.contains("3 opponents"), "the 15 ft emanation is medium, three foes: {}", many.reason);
    let one = cast_plan(&guardians_state(1));
    assert!(one.reason.contains("1 opponents"), "{}", one.reason);
}

#[test]
fn an_engaged_aura_reads_its_members_and_is_cut_to_the_rounds_the_fight_has_left() {
    let mut state = guardians_state(2);
    engage_pair(&mut state, "cleric", "ogre-0");
    let one = cast_plan(&state);
    assert!(one.reason.contains("read from engagement"), "{}", one.reason);
    assert!(one.expected_damage > 0.0, "{}", one.reason);
    engage_pair(&mut state, "cleric", "ogre-1");
    let both = cast_plan(&state);
    assert!((both.expected_damage - 2.0 * one.expected_damage).abs() < 1e-9, "{} vs {}", both.expected_damage, one.expected_damage);
    let projected = cast_plan(&guardians_state(2));
    assert!(projected.expected_damage > one.expected_damage, "two projected members beat one engaged one");
    let mut ending = filler("spirit-guardians", Some(3), &[("a", 30), ("b", 30)], 2);
    set_band(&mut ending, RangeBand::Near);
    engage_pair(&mut ending, "cleric", "ogre-0");
    for ally in ["a", "b"] {
        snapshot(&mut ending, ally).actions = vec![ranged("cannon", 9, "10d10")];
    }
    let short = cast_plan(&ending);
    assert!(short.expected_damage > 0.0, "{}", short.reason);
    assert!(short.expected_damage < one.expected_damage, "{} vs {}", short.expected_damage, one.expected_damage);
}

#[test]
fn a_zone_that_nets_ally_harm_is_worth_less_than_the_same_zone_that_spares_them() {
    let mut spared = guardians_state(2);
    engage_pair(&mut spared, "cleric", "ogre-0");
    engage_pair(&mut spared, "cleric", "ogre-1");
    engage_pair(&mut spared, "a", "ogre-0");
    let mut unspared = spared.clone();
    let zone = serde_json::json!({"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["enter", "end_turn"],
        "effect": {"saving_throw": {"ability": "wis", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
            "damage": [{"dice": "3d8", "type": "radiant"}]}}});
    unspared.homebrew_spells.push(
        serde_json::from_value(serde_json::json!({"id": "spirit-guardians", "name": "Guardians", "level": 3, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": zone}]}))
        .unwrap(),
    );
    let (spared, unspared) = (cast_plan(&spared), cast_plan(&unspared));
    assert!(unspared.survival < 0.0 && spared.survival == 0.0, "{} / {}", unspared.reason, spared.reason);
    assert!(unspared.score < spared.score, "{} vs {}", unspared.score, spared.score);
}

#[test]
fn an_ally_only_zone_is_not_planned_as_a_zone() {
    let mut state = guardians_state(2);
    engage_pair(&mut state, "cleric", "ogre-0");
    engage_pair(&mut state, "cleric", "ogre-1");
    let zone = serde_json::json!({"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["enter", "end_turn"], "spares": "opponents",
        "effect": {"saving_throw": {"ability": "wis", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
            "damage": [{"dice": "3d8", "type": "radiant"}]}}});
    state.homebrew_spells.push(
        serde_json::from_value(serde_json::json!({"id": "spirit-guardians", "name": "Guardians", "level": 3, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": zone}]}))
        .unwrap(),
    );
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.as_ref().is_none_or(|p| !p.reason.starts_with("zone, ")), "{:?}", plan.map(|p| p.reason));
}

#[test]
fn a_placed_zone_takes_the_area_pick_and_adds_its_appear_value() {
    let mut state = filler("storm-cloud", Some(3), &[("a", 30)], 2);
    let zone = serde_json::json!({"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["appear", "end_turn"],
        "effect": {"saving_throw": {"ability": "dex", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
            "damage": [{"dice": "4d6", "type": "fire"}]}}});
    state.homebrew_spells.push(
        serde_json::from_value(serde_json::json!({"id": "storm-cloud", "name": "Cloud", "level": 3, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": zone}]}))
        .unwrap(),
    );
    let plan = cast_plan(&state);
    assert!(plan.reason.starts_with("zone, "), "{}", plan.reason);
    assert!(plan.expected_damage > 0.0, "{}", plan.reason);
    let area_alone = {
        let mut once = state.clone();
        once.homebrew_spells[0] = serde_json::from_value(serde_json::json!({"id": "storm-cloud", "name": "Cloud", "level": 3, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": {"area": {"sphere": {"radius": 20}}, "origin": "target_point",
            "on": ["appear"], "effect": zone["effect"].clone()}}]}))
        .unwrap();
        cast_plan(&once)
    };
    assert!(plan.expected_damage > area_alone.expected_damage, "{} vs {}: the end_turn firings add to the appear value", plan.expected_damage, area_alone.expected_damage);
}

#[test]
fn a_zone_is_weighted_by_the_chance_concentration_holds() {
    let mut state = filler("spirit-guardians", Some(3), &[], 2);
    engage_pair(&mut state, "cleric", "ogre-0");
    let safe = cast_plan(&state);
    let mut brutal = state.clone();
    for snap in brutal.stat_blocks.iter_mut().filter(|s| s.id.starts_with("ogre")) {
        snap.stat_block.actions[0].effects = melee("claw", 20, "10d10").effects;
    }
    brutal.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().hp = 10;
    let constants = PolicyConstants::default();
    let risky = choose(&brutal, "cleric", Section::Action, &constants);
    assert!(risky.as_ref().is_none_or(|p| p.expected_damage < safe.expected_damage), "{risky:?} vs {}", safe.expected_damage);
}

#[test]
fn a_caster_already_holding_the_zone_does_not_recast_it() {
    let mut state = guardians_state(2);
    let fresh = cast_plan(&state);
    assert!(fresh.expected_damage > 0.0);
    let book = crate::spell::SpellBook::srd().unwrap();
    let spell = book.get("spirit-guardians").unwrap();
    let crate::effect::Effect::Zone(zone) = &spell.effects[0] else { panic!("a zone") };
    state.zones.push(crate::encounter::ZoneInstance {
        id: "z1".into(),
        spell_id: "spirit-guardians".into(),
        source: "cleric".into(),
        level: 3,
        zone: zone.clone(),
        concentration: true,
        members: vec![],
        fill: vec![],
        added: vec![],
        removed: vec![],
        spared: vec![],
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
        trait_aura: false,
        lapsed: false,
        armed: false,
    });
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.is_none_or(|p| p.expected_damage == 0.0), "no second copy while the first holds");
}

#[test]
fn a_caster_concentrating_on_a_zone_does_not_start_another() {
    let mut state = guardians_state(2);
    let mut other = state.zones.clone();
    assert!(other.is_empty());
    let book = crate::spell::SpellBook::srd().unwrap();
    let crate::effect::Effect::Zone(zone) = &book.get("spirit-guardians").unwrap().effects[0] else { panic!("a zone") };
    other.push(crate::encounter::ZoneInstance {
        id: "z1".into(),
        spell_id: "moonbeam".into(),
        source: "cleric".into(),
        level: 2,
        zone: zone.clone(),
        concentration: true,
        members: vec![],
        fill: vec![],
        added: vec![],
        removed: vec![],
        spared: vec![],
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
        trait_aura: false,
        lapsed: false,
        armed: false,
    });
    state.zones = other;
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.is_none_or(|p| p.expected_damage == 0.0), "one concentration zone at a time");
}

/// Hand check (080 build 3c): two Con +0 ogres that deal no damage, DC 14, so a save fails 13 in 20
/// and concentration and the horizon are full: the appear firing plus two end_turn firings.
#[test]
fn cloudkill_and_insect_plague_are_worth_their_hand_computed_firings() {
    for (id, average) in [("cloudkill", 22.5), ("insect-plague", 22.0)] {
        let mut state = filler(id, Some(5), &[], 2);
        for snap in state.stat_blocks.iter_mut().filter(|s| s.id.starts_with("ogre")) {
            snap.stat_block.actions.clear();
        }
        let plan = cast_plan(&state);
        let per_firing = 2.0 * average * (0.65 + 0.35 * 0.5);
        assert!((plan.expected_damage - 3.0 * per_firing).abs() < 1e-9, "{id}: {} vs {}: {}", plan.expected_damage, 3.0 * per_firing, plan.reason);
    }
}

/// A two-ogre state whose ogres deal no damage, so concentration always holds, casting `zones` as a homebrew spell.
fn harmless_cast(zones: &[serde_json::Value]) -> EncounterState {
    let mut state = filler("caster-turns", Some(3), &[("a", 30)], 2);
    for snap in state.stat_blocks.iter_mut().filter(|s| s.id.starts_with("ogre")) {
        snap.stat_block.actions.clear();
    }
    let effects: Vec<serde_json::Value> = zones.iter().map(|z| serde_json::json!({"zone": z})).collect();
    state.homebrew_spells.push(
        serde_json::from_value(serde_json::json!({"id": "caster-turns", "name": "Turns", "level": 3, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": effects}))
        .unwrap(),
    );
    state
}

fn flat_zone(on: &[&str], turns: &[u32], pick: Option<u32>) -> serde_json::Value {
    let mut zone = serde_json::json!({"area": {"sphere": {"radius": 100}}, "origin": "target_point", "on": on, "turns": turns,
        "effect": {"damage": {"dice": "2d6", "type": "cold"}}});
    if let Some(n) = pick {
        zone["pick"] = n.into();
    }
    zone
}

fn zone_damage(zones: &[serde_json::Value]) -> f64 {
    choose(&harmless_cast(zones), "cleric", Section::Action, &PolicyConstants::default()).map_or(0.0, |p| p.expected_damage)
}

#[test]
fn a_caster_turn_zone_is_worth_one_firing_per_caster_turn_inside_the_horizon() {
    let appear = zone_damage(&[flat_zone(&["appear"], &[], None)]);
    assert!((appear - 14.0).abs() < 1e-9, "two foes at 7: {appear}");
    assert!((zone_damage(&[flat_zone(&["appear", "source_end_turn"], &[], None)]) - 2.0 * appear).abs() < 1e-9, "the cast turn fires once");
    assert!((zone_damage(&[flat_zone(&["source_end_turn"], &[], None)]) - 2.0 * appear).abs() < 1e-9);
    assert!((zone_damage(&[flat_zone(&["source_start_turn"], &[], None)]) - appear).abs() < 1e-9, "the cast turn's start has passed");
}

#[test]
fn the_zones_of_one_cast_add_up_and_turns_past_the_horizon_count_zero() {
    let appear = flat_zone(&["appear"], &[], None);
    let turn = |t: u32| flat_zone(&["source_start_turn"], &[t], None);
    assert!((zone_damage(&[appear.clone(), turn(2)]) - 28.0).abs() < 1e-9);
    assert!((zone_damage(&[appear.clone(), turn(2), turn(3), turn(4)]) - 28.0).abs() < 1e-9);
    assert!((zone_damage(&[appear.clone(), appear]) - 14.0).abs() < 1e-9, "one firing per spell per turn");
}

#[test]
fn a_pick_zone_is_worth_the_smaller_of_its_pick_and_the_opponents_caught() {
    let picked = |n| zone_damage(&[flat_zone(&["appear"], &[], Some(n))]);
    assert!((picked(1) - 7.0).abs() < 1e-9, "{}", picked(1));
    assert!((picked(6) - 14.0).abs() < 1e-9, "{}", picked(6));
}

#[test]
fn break_concentration_adds_no_value_to_a_zone() {
    let plain = flat_zone(&["appear"], &[], None);
    let mut breaking = plain.clone();
    breaking["effect"] = serde_json::json!({"saving_throw": {"ability": "dex", "dc": 14, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "2d6", "type": "cold"}], "on_failure": ["break_concentration"]}});
    let mut saving = breaking.clone();
    saving["effect"]["saving_throw"]["on_failure"] = serde_json::json!([]);
    assert_eq!(zone_damage(&[breaking.clone()]), zone_damage(&[saving]));
}

#[test]
fn storm_of_vengeance_is_worth_its_appear_and_second_turn_zones() {
    let storm = |id: &str, slot| {
        let mut state = filler(id, Some(slot), &[], 2);
        for snap in state.stat_blocks.iter_mut().filter(|s| s.id.starts_with("ogre")) {
            snap.stat_block.actions.clear();
        }
        state
    };
    let whole = cast_plan(&storm("storm-of-vengeance", 9));
    let mut cut = storm("storm-of-vengeance", 9);
    let mut spell = crate::spell::SpellBook::new(&[]).unwrap().get("storm-of-vengeance").unwrap().clone();
    spell.effects.truncate(2);
    cut.homebrew_spells.push(spell);
    assert!((whole.expected_damage - cast_plan(&cut).expected_damage).abs() < 1e-9, "turn 3 on is past the horizon: {}", whole.reason);
    let mut appear_only = storm("storm-of-vengeance", 9);
    let mut spell = crate::spell::SpellBook::new(&[]).unwrap().get("storm-of-vengeance").unwrap().clone();
    spell.effects.truncate(1);
    appear_only.homebrew_spells.push(spell);
    let acid = whole.expected_damage - cast_plan(&appear_only).expected_damage;
    assert!((acid - 2.0 * 14.0).abs() < 1e-9, "4d6 acid on two foes: {acid}");
}

#[test]
fn earthquake_is_planned_as_a_zone_with_no_damage() {
    let plan = cast_plan(&filler("earthquake", Some(8), &[], 2));
    assert!(plan.reason.starts_with("zone, "), "{}", plan.reason);
    assert!(plan.control > 0.0 && plan.expected_damage == 0.0, "{}", plan.reason);
}

fn wall_state(on: &[&str]) -> EncounterState {
    let mut state = filler("blades", Some(5), &[("a", 30)], 2);
    state.homebrew_spells.push(
        serde_json::from_value(serde_json::json!({"id": "blades", "name": "Blades", "level": 5, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": {
                "area": {"line": {"length": 100, "width": 5}}, "origin": "target_point", "on": on, "wall": true,
                "effect": {"saving_throw": {"ability": "dex", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
                    "damage": [{"dice": "6d10", "type": "force"}]}}}}]}))
        .unwrap(),
    );
    state
}

#[test]
fn a_wall_is_worth_its_appear_damage_on_members_that_can_step_out() {
    let appear_only = cast_plan(&wall_state(&["appear"]));
    let full = cast_plan(&wall_state(&["appear", "enter", "end_turn"]));
    assert!(appear_only.expected_damage > 0.0, "{}", appear_only.reason);
    assert!((full.expected_damage - appear_only.expected_damage).abs() < 1e-9, "{} vs {}", full.reason, appear_only.reason);
}

#[test]
fn a_wall_counts_its_turn_end_damage_on_members_that_cannot_move() {
    let free = cast_plan(&wall_state(&["appear", "enter", "end_turn"]));
    let mut state = wall_state(&["appear", "enter", "end_turn"]);
    for ogre in state.combatants.iter_mut().filter(|c| c.side_id == "monsters") {
        ogre.conditions.push(serde_json::from_value(serde_json::json!({"condition": "restrained", "duration": "permanent"})).unwrap());
    }
    let held = cast_plan(&state);
    assert!(held.expected_damage > free.expected_damage, "{} vs {}", held.reason, free.reason);
}
