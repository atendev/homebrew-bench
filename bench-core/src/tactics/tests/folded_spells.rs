use super::*;

fn choice(state: &EncounterState) -> Option<(f64, String)> {
    choose(state, "cleric", Section::Action, &PolicyConstants::default()).map(|p| (p.score, p.reason))
}

fn hold_empty(state: &mut EncounterState) {
    state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("delayed-blast-fireball".into());
}

/// A condition from the cleric that its concentration does not hold, such as a Sunburst blind.
fn blind_an_ogre(state: &mut EncounterState) {
    state.combatants.iter_mut().find(|c| c.id == "ogre-0").unwrap().conditions.push(crate::encounter::ConditionInstance { magic: Default::default(), grapple: None,
        condition: Condition::Blinded, duration: Duration::Minutes(1), source: Some("cleric".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
}

#[test]
fn replacing_an_empty_hold_costs_nothing() {
    let mut attack = filler("blade", Some(2), &[("a", 30)], 2);
    blade_spell(&mut attack, false);
    let mut summon = filler("pack", Some(2), &[("a", 30)], 2);
    summon_spell(&mut summon, "pack", 1, "free", true);
    for mut state in [attack, summon] {
        blind_an_ogre(&mut state);
        let free = choice(&state);
        assert!(free.is_some());
        hold_empty(&mut state);
        assert_eq!(choice(&state), free);
    }
}

#[test]
fn an_empty_hold_moves_no_opponent_zone_or_non_concentration_choice() {
    let mut zone = filler("cloud", Some(3), &[("a", 30)], 2);
    zone.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "cloud", "name": "Cloud", "level": 3, "casting_time": "action",
        "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": {"area": {"sphere": {"radius": 20}}, "origin": "target_point",
        "on": ["appear"], "effect": {"saving_throw": {"ability": "dex", "damage": [{"dice": "4d6", "type": "fire"}], "dc": 0,
        "half_on_success": true, "no_damage_on_success": false}}}}]})).unwrap());
    let mut blast = filler("blast", Some(2), &[("a", 30)], 2);
    gated_area_homebrew(&mut blast, "blast", serde_json::json!({}));
    for mut state in [zone, blast] {
        blind_an_ogre(&mut state);
        let ogre = |s: &EncounterState| choose(s, "ogre-1", Section::Action, &PolicyConstants::default()).map(|p| (p.score, p.reason));
        let free = (choice(&state), ogre(&state));
        assert!(free.0.is_some() && free.1.is_some());
        hold_empty(&mut state);
        assert_eq!((choice(&state), ogre(&state)), free);
    }
}
