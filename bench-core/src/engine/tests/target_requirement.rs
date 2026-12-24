//! A save's `target_has` and the `drop_to_zero` effect (ticket 179).
use super::*;

/// The Sea Hag's Death Glare, with a DC nobody makes.
fn glare(requirement: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"saving_throw": {
        "ability": "wis", "dc": 100, "half_on_success": false, "no_damage_on_success": true,
        "target_has": requirement,
        "damage": [],
        "on_failure": [{"hit_point_bands": {
            "bands": [{"max": 20, "effects": ["drop_to_zero"]}],
            "otherwise": [{"damage": {"dice": "3d1", "type": "psychic"}}]
        }}]
    }})
}

fn frightened_glare() -> Effect {
    fx(glare(serde_json::json!({"any_of": ["frightened"]})))
}

/// The goblin resolves `effect` against the fighter, who has `hp` Hit Points and `setup` applied.
fn land(effect: Effect, hp: i32, setup: impl FnOnce(&mut StatBlock, &mut Combatant)) -> (Combatant, Vec<EngineEvent>) {
    let mut state = attack_state(vec![], vec![], |b, c| {
        c.hp = hp;
        setup(b, c);
    });
    state.rng = RngState::new(1);
    let events = cast_effect(&mut state, "goblin", effect, &["fighter"]).unwrap();
    (state.combatants.swap_remove(0), events)
}

fn frighten(c: &mut Combatant) {
    c.conditions.push(condition_from(Condition::Frightened, "goblin"));
}

#[test]
fn a_frightened_party_member_falls_at_20_and_takes_damage_at_21() {
    let dying = |b: &mut StatBlock, c: &mut Combatant| {
        b.dying = true;
        frighten(c);
    };
    let (fighter, events) = land(frightened_glare(), 20, dying);
    assert_eq!((fighter.hp, fighter.end_state), (0, EndState::Unconscious), "{events:?}");
    assert_eq!(fighter.death_saves.failures, 0);
    assert!(events.iter().all(|e| e.kind != "damage"), "{events:?}");
    let (fighter, events) = land(frightened_glare(), 21, dying);
    assert_eq!((fighter.hp, fighter.end_state), (18, EndState::Active), "{events:?}");
}

#[test]
fn an_unafraid_target_takes_no_save_at_20_or_21() {
    for hp in [20, 21] {
        let (fighter, events) = land(frightened_glare(), hp, |_, _| {});
        assert_eq!((fighter.hp, fighter.end_state), (hp, EndState::Active));
        let messages: Vec<_> = events.iter().map(|e| (e.kind.as_str(), e.message.as_str())).collect();
        assert_eq!(messages, [("no_effect", "fighter is not Frightened, which this effect needs")]);
    }
}

#[test]
fn a_monster_dropped_to_zero_dies_and_keeps_temporary_hit_points_out_of_it() {
    let (fighter, events) = land(Effect::DropToZero, 100, |_, c| {
        c.temp_hp = 7;
        c.concentration = Some("bless".into());
    });
    assert_eq!((fighter.hp, fighter.temp_hp, fighter.end_state), (0, 7, EndState::Dead));
    assert!(fighter.concentration.is_none());
    assert!(events.iter().all(|e| e.roll.is_none()), "{events:?}");
}

#[test]
fn a_creature_already_at_zero_dead_or_vanished_is_unchanged() {
    for (hp, state) in [(0, EndState::Unconscious), (0, EndState::Stable), (0, EndState::Dead), (0, EndState::Vanished)] {
        let (fighter, events) = land(Effect::DropToZero, hp, |b, c| {
            b.dying = true;
            c.end_state = state;
        });
        assert_eq!((fighter.hp, fighter.end_state, fighter.death_saves.failures), (0, state, 0));
        assert!(events.is_empty(), "{events:?}");
    }
}

#[test]
fn a_summon_dropped_to_zero_vanishes() {
    let (fighter, _) = land(Effect::DropToZero, 30, |_, c| {
        c.summon = Some(crate::encounter::SummonLink { summoner: "goblin".into(), spell_id: "conjure".into(), command: crate::summon::SummonCommand::Free, commanded: false });
    });
    assert_eq!((fighter.hp, fighter.end_state), (0, EndState::Vanished));
}

#[test]
fn a_multiattack_step_can_use_a_condition_an_earlier_step_landed() {
    let mut state = attack_state(vec![], vec![], |_, c| c.hp = 20);
    let scare = fx(serde_json::json!({"saving_throw": {"ability": "wis", "dc": 100, "half_on_success": false, "no_damage_on_success": true,
        "damage": [], "on_failure": [{"condition": {"condition": "frightened", "duration": {"rounds": 1}}}]}}));
    let combo = fx(serde_json::json!({"multiattack": {"steps": [
        {"action": {"action_id": "scare", "count": 1}}, {"action": {"action_id": "glare", "count": 1}}]}}));
    let goblin = &mut state.stat_blocks.iter_mut().find(|s| s.id == "goblin").unwrap().stat_block;
    goblin.actions.extend([ability("scare", vec![scare], None), ability("glare", vec![frightened_glare()], None), ability("combo", vec![combo], None)]);
    act(&mut state, "goblin", "combo", &["fighter"]).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Dead);
}

#[test]
fn from_actor_reads_the_source_of_the_condition() {
    let requirement = serde_json::json!({"any_of": ["grappled"], "from_actor": true});
    for (sources, reached) in [(&["ogre"][..], false), (&["ogre", "goblin"][..], true)] {
        let (fighter, events) = land(fx(glare(requirement.clone())), 20, |_, c| {
            c.conditions.extend(sources.iter().map(|s| condition_from(Condition::Grappled, s)));
        });
        assert_eq!(fighter.end_state == EndState::Dead, reached, "{sources:?}: {events:?}");
        if !reached {
            assert_eq!(events[0].message, "fighter is not Grappled because of goblin, which this effect needs");
        }
    }
}

#[test]
fn implied_conditions_count() {
    let reaches = |any_of: &str, held: Condition, from_actor: bool| {
        let requirement = serde_json::json!({"any_of": [any_of], "from_actor": from_actor});
        let (fighter, _) = land(fx(glare(requirement)), 20, |_, c| c.conditions.push(condition_from(held, "goblin")));
        fighter.end_state == EndState::Dead
    };
    for held in [Condition::Paralyzed, Condition::Petrified, Condition::Stunned, Condition::Unconscious] {
        assert!(reaches("incapacitated", held, true), "{held:?}");
    }
    assert!(reaches("prone", Condition::Unconscious, true));
    assert!(!reaches("stunned", Condition::Paralyzed, false));
    assert!(!reaches("incapacitated", Condition::Prone, false));
}

#[test]
fn a_downed_creature_counts_as_unconscious_but_has_no_source() {
    let downed = |b: &mut StatBlock, c: &mut Combatant| {
        b.dying = true;
        c.end_state = EndState::Unconscious;
    };
    for (from_actor, expected) in [(false, "save"), (true, "no_effect")] {
        let requirement = serde_json::json!({"any_of": ["prone"], "from_actor": from_actor});
        let (_, events) = land(fx(glare(requirement)), 0, downed);
        assert_eq!(events[0].kind, expected, "{events:?}");
    }
}

#[test]
fn a_requirement_needs_distinct_conditions_and_is_left_out_when_absent() {
    for any_of in [serde_json::json!([]), serde_json::json!(["prone", "prone"])] {
        let parsed = serde_json::from_value::<Effect>(glare(serde_json::json!({"any_of": any_of})));
        assert!(parsed.is_err(), "{any_of}");
    }
    let bare = serde_json::to_value(dex_save()).unwrap();
    assert!(bare.get("target_has").is_none(), "{bare}");
}

#[test]
fn drop_to_zero_is_allowed_only_where_dies_is() {
    assert!(Effect::DropToZero.check_bands(false).is_err());
    assert!(frightened_glare().check_bands(false).is_ok());
}
