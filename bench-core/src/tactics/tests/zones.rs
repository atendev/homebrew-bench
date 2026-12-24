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
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
        trait_aura: false,
        lapsed: false,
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
        started_round: 1,
        rounds_left: None,
        by_source: false,
        cast: 1,
        source_turn: 1,
        trait_aura: false,
        lapsed: false,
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
