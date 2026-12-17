use super::*;

fn zone_event(kind: &str, actor: &str, message: &str, damage: Option<i32>) -> EngineEvent {
    EngineEvent {
        kind: kind.into(),
        message: message.into(),
        actor_id: Some(actor.into()),
        target_id: None,
        roll: None,
        total: None,
        damage,
        player_dice: false,
    }
}

#[test]
fn a_zones_damage_and_healing_credit_the_spell_that_cast_it_with_no_new_cast() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let events = vec![
        zone_event("end_turn", "ogre1", "ogre1 ends its turn", None),
        zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): end_turn for ogre1", None),
        zone_event("save", &caster, "ogre1 fails the save", None),
        zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8)),
        zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): end_turn for ogre2", None),
        zone_event("heal", &caster, "Cleric regains 3 HP", None),
        zone_event("damage", &caster, "ogre2 takes 5 damage", Some(5)),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    let tally = &log.casts["spirit-guardians"];
    assert_eq!((tally.casts, tally.damage, tally.healing), (0, 13, 3));
    assert_eq!(log.casts.len(), 1);
}

#[test]
fn a_zones_credit_ends_at_the_next_event_that_is_not_the_zones_own_effect() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let events = vec![
        zone_event("cast", &caster, "Cleric casts bless", None),
        zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): start_turn for ogre1", None),
        zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8)),
        zone_event("start_turn", "ogre1", "ogre1 starts its turn", None),
        zone_event("damage", &caster, "ogre1 takes 2 damage", Some(2)),
        zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): start_turn for ogre2", None),
        zone_event("damage", &caster, "ogre2 takes 4 damage", Some(4)),
        zone_event("attack", &caster, "Cleric attacks ogre2", None),
        zone_event("damage", &caster, "Cleric hits ogre2", Some(6)),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    assert_eq!(log.casts["spirit-guardians"].damage, 12, "the next turn event and the caster's attack end the span");
    assert_eq!(log.casts["bless"].damage, 8, "damage after the span falls back to the caster's own cast");
}

#[test]
fn a_second_save_after_a_zone_firing_is_another_spells_and_ends_the_credit() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let events = vec![
        zone_event("cast", &caster, "Cleric casts thunderwave", None),
        zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): enter for ogre1", None),
        zone_event("save", &caster, "ogre1 fails the save", None),
        zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8)),
        zone_event("save", &caster, "ogre2 fails the save", None),
        zone_event("damage", &caster, "ogre2 takes 6 damage", Some(6)),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    assert_eq!(log.casts["spirit-guardians"].damage, 8);
    assert_eq!(log.casts["thunderwave"].damage, 6, "the pushing spell keeps the rest of its own damage");
}

#[test]
fn a_zone_a_monster_bears_credits_no_party_spell() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let monster = state.combatants.iter().find(|c| c.side_id != PARTY_SIDE).unwrap().id.clone();
    let events = vec![zone_event("zone", &monster, "ZONE spirit-guardians (zone-1): end_turn for Cleric", None), zone_event("damage", &monster, "Cleric takes 8 damage", Some(8))];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    assert!(log.casts.is_empty());
}

