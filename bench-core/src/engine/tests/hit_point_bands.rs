//! Hit Point bands and the `dies` effect (ticket 118).
use super::*;

fn bands() -> Effect {
    fx(serde_json::json!({"hit_point_bands": {
        "bands": [
            {"max": 20, "effects": ["dies"]},
            {"max": 50, "effects": [{"damage": {"dice": "1d1", "type": "psychic"}}]}],
        "otherwise": [{"damage": {"dice": "3d1", "type": "psychic"}}]
    }}))
}

/// The goblin resolves `effect` against the fighter, who has `hp` Hit Points and `setup` applied.
fn land(effect: Effect, hp: i32, setup: impl FnOnce(&mut Combatant)) -> (Combatant, Vec<EngineEvent>) {
    let mut state = attack_state(vec![], vec![], |_, c| {
        c.hp = hp;
        setup(c);
    });
    let mut events = vec![];
    resolve_effect(&mut state, &mut Stream::from_seed(1), "goblin", effect, &["fighter".to_string()], &mut events).unwrap();
    (state.combatants.swap_remove(0), events)
}

#[test]
fn only_the_first_band_that_fits_applies() {
    let (dead, _) = land(bands(), 20, |_| {});
    assert_eq!((dead.hp, dead.end_state), (0, EndState::Dead));
    for (hp, after) in [(21, 20), (50, 49), (51, 48)] {
        let (fighter, _) = land(bands(), hp, |_| {});
        assert_eq!((fighter.hp, fighter.end_state), (after, EndState::Active), "at {hp}");
    }
}

#[test]
fn temporary_hit_points_do_not_count_and_dies_clears_them() {
    let (fighter, _) = land(bands(), 20, |c| c.temp_hp = 100);
    assert_eq!((fighter.hp, fighter.temp_hp, fighter.end_state), (0, 0, EndState::Dead));
}

#[test]
fn a_creature_above_every_band_with_no_otherwise_is_untouched() {
    let only = fx(serde_json::json!({"hit_point_bands": {"bands": [{"max": 20, "effects": ["dies"]}]}}));
    let (fighter, events) = land(only, 21, |_| {});
    assert_eq!((fighter.hp, fighter.end_state), (21, EndState::Active));
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn a_party_member_at_zero_is_in_the_lowest_band() {
    let (fighter, events) = land(bands(), 0, |c| c.end_state = EndState::Unconscious);
    assert_eq!(fighter.end_state, EndState::Dead);
    assert!(events.iter().any(|e| e.message == "fighter dies"), "{events:?}");
}

#[test]
fn dead_and_vanished_targets_are_skipped() {
    for gone in [EndState::Dead, EndState::Vanished] {
        let (fighter, events) = land(bands(), 0, |c| c.end_state = gone);
        assert_eq!(fighter.end_state, gone);
        assert!(events.is_empty(), "{events:?}");
    }
}

#[test]
fn dies_ends_concentration_without_a_save() {
    let (fighter, events) = land(Effect::Dies, 100, |c| {
        c.concentration = Some("bless".into());
    });
    assert!(fighter.concentration.is_none());
    assert!(events.iter().all(|e| e.roll.is_none()), "{events:?}");
}

#[test]
fn a_summon_that_dies_vanishes_instead() {
    let (fighter, _) = land(Effect::Dies, 100, |c| {
        c.summon = Some(crate::encounter::SummonLink { summoner: "goblin".into(), spell_id: "conjure".into(), command: crate::summon::SummonCommand::Free, commanded: false });
    });
    assert_eq!((fighter.hp, fighter.end_state), (0, EndState::Vanished));
}
