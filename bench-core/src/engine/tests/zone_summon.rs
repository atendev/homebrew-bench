//! A summon inside a zone (ticket 101). Today the zone resolves its inner effect once per member per moment, so the
//! summon fires once for each member's own firing. Ticket 057 made the loader accept and tag it; no committed entry holds one.
use super::*;

fn conjurer() -> crate::spell::SpellEffect {
    let wolf = serde_json::to_value(test_stat_block("wolf", "Wolf", 11, 13)).unwrap();
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "pack", "name": "Pack", "source": "homebrew", "pasted_source": "Pack.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["end_turn"], "spares": "chosen",
            "effect": {"summon": {"count": 1, "command": "free", "stat_block": wolf}},
        }}],
    }))
    .unwrap()
}

fn arena() -> EncounterState {
    let spell = conjurer();
    let mut state = test_encounter(
        vec![
            slotted_caster("pack", Some(spell.level)),
            test_stat_block("ogre1", "Ogre", 500, 1),
            test_stat_block("ogre2", "Ogre", 500, 1),
        ],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("ogre1", "ogre1", 500, "enemy"), test_combatant("ogre2", "ogre2", 500, "enemy")],
    );
    state.homebrew_spells = vec![spell];
    for ogre in ["ogre1", "ogre2"] {
        let i = index_of(&state, ogre).unwrap();
        state.combatants[i].engagement.push("mage".into());
        state.combatants[0].engagement.push(ogre.into());
    }
    state
}

fn summons(state: &EncounterState) -> usize {
    state.combatants.iter().filter(|c| c.summon.as_ref().is_some_and(|l| l.spell_id == "pack")).count()
}

#[test]
fn a_summon_in_a_zone_fires_once_per_member_on_that_members_own_moment_not_at_the_cast() {
    let mut state = arena();
    act(&mut state, "mage", "pack", &[]).unwrap();
    assert_eq!(state.zones[0].members.len(), 2);
    assert_eq!(summons(&state), 0, "the zone has no `appear` moment, so the cast summons nothing");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert_eq!(summons(&state), 0, "mage's own end_turn is not a member's");
    for expected in [1, 2] {
        while state.active_turn.as_deref().is_some_and(|id| id.starts_with("ogre") || id.starts_with("wolf")) {
            step_events(&mut state, StepRequest::end_turn()).unwrap();
            if summons(&state) == expected {
                break;
            }
        }
    }
    assert_eq!(summons(&state), 2, "each member's end_turn summoned its own wolf, so the count follows the roster, not the cast");
}

#[test]
fn a_zone_summon_carries_its_spell_and_vanishes_when_concentration_ends() {
    let mut state = arena();
    act(&mut state, "mage", "pack", &[]).unwrap();
    for _ in 0..4 {
        step_events(&mut state, StepRequest::end_turn()).unwrap();
    }
    assert!(summons(&state) >= 1, "a zone's summon is stamped with its spell id");
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![];
    concentration::break_concentration(&mut state, &mut stream, "mage", &mut events).unwrap();
    assert!(state.combatants.iter().filter(|c| c.summon.is_some()).all(|c| c.end_state.is_gone()), "no live summon outlives the concentration");
}
