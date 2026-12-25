//! The `death_ward` modifier (ticket 208).
use super::*;

fn ward(bearer: &str) -> ActiveModifier {
    ActiveModifier { remaining: Duration::Hours(8), ..borne(bearer, "goblin", Some("death-ward"), ModifierTarget::DeathWard, ModifierChange::None) }
}

/// The fighter with `hp` Hit Points, `setup` applied and `wards` wards, against the goblin.
fn warded(hp: i32, wards: usize, setup: impl FnOnce(&mut StatBlock, &mut Combatant)) -> EncounterState {
    let mut state = attack_state(vec![], vec![], |b, c| {
        b.dying = true;
        c.hp = hp;
        setup(b, c);
    });
    state.rng = RngState::new(1);
    state.active_modifiers.extend((0..wards).map(|_| ward("fighter")));
    state
}

fn land(state: &mut EncounterState, effect: Effect) -> Vec<EngineEvent> {
    cast_effect(state, "goblin", effect, &["fighter"]).unwrap()
}

fn hit(amount: i32) -> Effect {
    fx(serde_json::json!({"damage": {"dice": "1d1", "modifier": amount - 1, "type": "fire"}}))
}

fn fighter(state: &EncounterState) -> (i32, i32, EndState) {
    let c = &state.combatants[0];
    (c.hp, c.temp_hp, c.end_state)
}

fn kinds(events: &[EngineEvent]) -> Vec<&str> {
    events.iter().map(|e| e.kind.as_str()).collect()
}

#[test]
fn damage_that_would_down_a_warded_creature_leaves_it_at_1() {
    for (amount, dying) in [(20, true), (500, true), (20, false)] {
        let mut state = warded(20, 1, |b, c| {
            b.dying = dying;
            c.temp_hp = 3;
        });
        let events = land(&mut state, hit(amount + 3));
        assert_eq!(fighter(&state), (1, 0, EndState::Active), "{amount} {dying}");
        assert_eq!(kinds(&events), ["damage", "death_ward"]);
        assert_eq!(events[0].damage, Some(amount + 3));
        assert!(events[1].message.contains("death-ward"), "{}", events[1].message);
        assert!(state.active_modifiers.is_empty());
    }
}

#[test]
fn damage_that_leaves_hit_points_keeps_the_ward() {
    let mut state = warded(20, 1, |_, _| {});
    land(&mut state, hit(19));
    assert_eq!((fighter(&state).0, state.active_modifiers.len()), (1, 1));
}

#[test]
fn a_ward_cast_on_a_downed_creature_waits_for_a_drop() {
    let mut state = warded(0, 1, |_, c| c.end_state = EndState::Unconscious);
    land(&mut state, hit(3));
    assert_eq!((state.combatants[0].death_saves.failures, state.active_modifiers.len()), (1, 1));
    land(&mut state, hit(500));
    assert_eq!((fighter(&state).2, state.active_modifiers.len()), (EndState::Dead, 1));

    let mut state = warded(0, 1, |_, c| c.end_state = EndState::Unconscious);
    land(&mut state, fx(serde_json::json!({"heal": {"modifier": 5}})));
    land(&mut state, hit(9));
    assert_eq!((fighter(&state), state.active_modifiers.len()), ((1, 0, EndState::Active), 0));
}

#[test]
fn each_drop_spends_one_of_two_wards() {
    let mut state = warded(20, 2, |_, _| {});
    land(&mut state, hit(20));
    assert_eq!((fighter(&state).0, state.active_modifiers.len()), (1, 1));
    land(&mut state, hit(1));
    assert_eq!((fighter(&state), state.active_modifiers.len()), ((1, 0, EndState::Active), 0));
    land(&mut state, hit(1));
    assert_eq!(fighter(&state).2, EndState::Unconscious);
}

#[test]
fn a_warded_concentrating_creature_rolls_its_save_instead_of_losing_it() {
    let mut state = warded(20, 1, |_, c| c.concentration = Some("bless".into()));
    let events = land(&mut state, hit(20));
    assert!(events.iter().any(|e| e.kind == "concentration" || e.roll.is_some()), "{events:?}");
    assert!(!events.iter().any(|e| e.kind == "unconscious"), "{events:?}");
}

#[test]
fn a_warded_summon_stays() {
    for effect in [hit(20), Effect::DropToZero, Effect::Dies] {
        let mut state = warded(20, 1, |b, c| {
            b.dying = false;
            c.summon = Some(crate::encounter::SummonLink { summoner: "goblin".into(), spell_id: "conjure".into(), command: crate::summon::SummonCommand::Free, commanded: false });
        });
        land(&mut state, effect);
        assert_eq!(state.combatants[0].end_state, EndState::Active);
    }
}

#[test]
fn a_ward_negates_dies_at_any_hit_points() {
    for (hp, end) in [(20, EndState::Active), (0, EndState::Unconscious), (0, EndState::Stable)] {
        let mut state = warded(hp, 1, |_, c| {
            c.temp_hp = 7;
            c.end_state = end;
        });
        let events = land(&mut state, Effect::Dies);
        assert_eq!(fighter(&state), (hp, 7, end));
        assert_eq!(kinds(&events), ["death_ward"]);
        assert!(state.active_modifiers.is_empty());
    }
}

#[test]
fn a_ward_turns_drop_to_zero_into_1_hit_point() {
    let mut state = warded(20, 1, |_, c| c.temp_hp = 7);
    let events = land(&mut state, Effect::DropToZero);
    assert_eq!(fighter(&state), (1, 7, EndState::Active));
    assert_eq!(kinds(&events), ["death_ward"]);
}

#[test]
fn a_passed_save_keeps_the_ward() {
    let mut state = warded(20, 1, |_, _| {});
    let mut save = dex_save();
    save.dc = 0;
    save.on_failure = vec![Effect::Dies];
    land(&mut state, Effect::SavingThrow(save));
    assert_eq!((fighter(&state).0, state.active_modifiers.len()), (20, 1));
}

#[test]
fn a_ward_does_not_stop_vanishing() {
    let mut state = warded(20, 1, |_, _| {});
    land(&mut state, fx(serde_json::json!({"vanishes": {"creature_types": ["humanoid"]}})));
    state.stat_blocks.iter_mut().for_each(|s| s.stat_block.creature_type = "humanoid".into());
    land(&mut state, fx(serde_json::json!({"vanishes": {"creature_types": ["humanoid"]}})));
    assert_eq!(fighter(&state).2, EndState::Vanished);
}

#[test]
fn spending_a_ward_fires_its_on_end() {
    let mut state = warded(20, 1, |_, _| {});
    state.active_modifiers[0].on_end = vec![fx(serde_json::json!({"temp_hp": {"dice": "4d1"}}))];
    land(&mut state, hit(20));
    assert_eq!(fighter(&state), (1, 4, EndState::Active));
}

#[test]
fn a_ward_takes_only_the_change_none_and_never_ends_on_damage() {
    let refusal = |modifier: serde_json::Value| {
        let spell = serde_json::json!({"id": "ward", "name": "Ward", "level": 4, "casting_time": "action", "concentration": false, "source": "test",
            "effects": [{"timed_modifier": modifier}]});
        serde_json::from_value::<crate::spell::SpellEffect>(spell).unwrap_err().to_string()
    };
    let added = refusal(serde_json::json!({"target": "death_ward", "change": {"add": 1}, "duration": {"hours": 8}}));
    assert!(added.contains("death_ward takes only the change none"), "{added}");
    let fragile = refusal(serde_json::json!({"target": "death_ward", "change": "none", "duration": {"hours": 8}, "ends_on_damage": true}));
    assert!(fragile.contains("the hit it exists for would strip it"), "{fragile}");

    let mut state = warded(20, 1, |_, _| {});
    state.active_modifiers[0].ends_on_damage = true;
    let saved = serde_json::to_value(&state).unwrap();
    assert!(serde_json::from_value::<EncounterState>(saved).unwrap_err().to_string().contains("strip"));
}

#[test]
fn the_death_ward_entry_wards_its_target() {
    let spell = crate::spell::SpellBook::srd().unwrap().get("death-ward").unwrap().clone();
    assert!(spell.agent_clauses.is_empty());
    let mut state = warded(20, 0, |_, _| {});
    for effect in spell.effects {
        land(&mut state, effect);
    }
    land(&mut state, hit(20));
    assert_eq!(fighter(&state), (1, 0, EndState::Active));
}
