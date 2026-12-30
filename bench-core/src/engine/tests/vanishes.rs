//! The `vanishes` effect: a creature that cannot come back leaves the fight without dying (ticket 186).
use super::*;
use crate::effect::Effect;
use crate::rules_vintage::RulesVintage;
use crate::summon::SummonCommand;

fn trip() -> Effect {
    fx(serde_json::json!({"vanishes": {"creature_types": ["celestial", "elemental", "fey", "fiend"]}}))
}

fn link() -> crate::encounter::SummonLink {
    crate::encounter::SummonLink { summoner: "goblin".into(), spell_id: "conjure".into(), command: SummonCommand::Free, commanded: false }
}

/// The goblin resolves `effects` against the fighter, a `creature_type` at `hp` Hit Points.
fn land(effects: Vec<Effect>, creature_type: &str, hp: i32, setup: impl FnOnce(&mut Combatant)) -> (EncounterState, Vec<EngineEvent>) {
    let mut state = attack_state(vec![], vec![], |block, c| {
        block.creature_type = creature_type.into();
        c.hp = hp;
        setup(c);
    });
    state.rng = RngState::new(1);
    let mut events = Vec::new();
    for effect in effects {
        events.extend(cast_effect(&mut state, "goblin", effect, &["fighter"]).unwrap());
    }
    (state, events)
}

fn divine_word_trip() -> Vec<Effect> {
    vec![fx(serde_json::json!({"hit_point_bands": {"bands": [{"max": 20, "effects": ["dies"]}]}})), trip()]
}

#[test]
fn a_fiend_in_the_band_dies_and_any_above_it_is_sent_away() {
    for (hp, after) in [(20, EndState::Dead), (21, EndState::Vanished), (25, EndState::Vanished), (200, EndState::Vanished)] {
        let (state, events) = land(divine_word_trip(), "Fiend (devil)", hp, |_| {});
        let fighter = &state.combatants[0];
        assert_eq!((fighter.hp, fighter.end_state), (0, after), "at {hp}");
        let sent = events.iter().any(|e| e.kind == "vanish" && e.message == "fighter is sent away");
        assert_eq!(sent, after == EndState::Vanished, "at {hp}: {events:?}");
    }
    let (state, events) = land(divine_word_trip(), "humanoid", 200, |_| {});
    assert_eq!((state.combatants[0].hp, state.combatants[0].end_state), (200, EndState::Active));
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn no_type_list_reaches_everyone() {
    let (state, _) = land(vec![fx(serde_json::json!({"vanishes": {}}))], "humanoid", 30, |_| {});
    assert_eq!(state.combatants[0].end_state, EndState::Vanished);
}

#[test]
fn leaving_ends_what_death_ends() {
    let (state, events) = land(vec![trip()], "fey", 30, |c| {
        c.temp_hp = 5;
        c.concentration = Some("bless".into());
        c.engagement = vec!["goblin".into()];
        c.conditions.push(crate::encounter::ConditionInstance { magic: Default::default(),
            condition: Condition::Prone, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None,
            grapple: None,
        });
    });
    let fighter = &state.combatants[0];
    assert_eq!((fighter.temp_hp, fighter.concentration.clone()), (0, None));
    assert!(fighter.conditions.is_empty() && fighter.engagement.is_empty());
    assert!(events.iter().all(|e| e.roll.is_none() && e.kind != "dies"), "{events:?}");
}

#[test]
fn leaving_takes_the_creatures_summons_with_it() {
    let mut state = attack_state(vec![], vec![], |block, _| block.creature_type = "fey".into());
    let goblin = state.combatants.iter().position(|c| c.id == "goblin").unwrap();
    state.combatants[goblin].summon = Some(crate::encounter::SummonLink { summoner: "fighter".into(), ..link() });
    cast_effect(&mut state, "goblin", trip(), &["fighter"]).unwrap();
    assert_eq!(state.combatants[goblin].end_state, EndState::Vanished);
    let shown = crate::digest::digest(&state, true);
    let seen = shown["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "goblin").unwrap();
    assert!(seen.get("wounded").is_none(), "a creature that left is not wounded or down: {seen}");
}

#[test]
fn dead_and_vanished_targets_are_left_alone() {
    for gone in [EndState::Dead, EndState::Vanished] {
        let (state, events) = land(vec![trip()], "fiend", 0, |c| c.end_state = gone);
        assert_eq!(state.combatants[0].end_state, gone);
        assert!(events.is_empty(), "{events:?}");
    }
}

#[test]
fn a_heal_leaves_a_vanished_creature_vanished() {
    let heal = fx(serde_json::json!({"heal": {"dice": "1d4"}}));
    let (state, events) = land(vec![trip(), heal.clone()], "fiend", 30, |_| {});
    assert_eq!((state.combatants[0].hp, state.combatants[0].end_state), (0, EndState::Vanished));
    assert!(events.iter().all(|e| e.kind != "heal"), "{events:?}");

    let mut state = state;
    state.combatants[0].summon = Some(link());
    state.settings.rules_vintage = RulesVintage::Departures.before();
    cast_effect(&mut state, "goblin", heal, &["fighter"]).unwrap();
    assert!(state.combatants[0].hp > 0, "an older save keeps healing a vanished summon's Hit Points");
}

#[test]
fn the_loader_takes_vanishes_only_where_dies_may_sit() {
    for ok in [
        serde_json::json!({"hit_point_bands": {"bands": [{"max": 20, "effects": [{"vanishes": {}}]}]}}),
        serde_json::json!({"saving_throw": {"ability": "cha", "dc": 15, "half_on_success": false, "no_damage_on_success": true,
            "damage": [], "on_failure": [{"vanishes": {}}]}}),
    ] {
        fx(ok).check_bands(false).unwrap();
    }
    assert!(trip().check_bands(false).unwrap_err().contains("vanishes"));
    for bad in [serde_json::json!({"vanishes": {"creature_types": []}}), serde_json::json!({"vanishes": {"creature_type": ["fey"]}})] {
        assert!(serde_json::from_value::<Effect>(bad.clone()).is_err(), "{bad}");
    }
}
