use super::*;

fn zone_event(kind: &str, actor: &str, message: &str, damage: Option<i32>) -> EngineEvent {
    EngineEvent { kind: kind.into(), message: message.into(), actor_id: Some(actor.into()), damage, ..Default::default() }
}

fn of_spell(spell: &str, event: EngineEvent) -> EngineEvent {
    EngineEvent { source_spell: Some(spell.into()), cast_id: Some(1), ..event }
}

fn healing(actor: &str, message: &str, amount: i32) -> EngineEvent {
    EngineEvent { amount: Some(amount), ..zone_event("heal", actor, message, None) }
}

#[test]
fn a_zones_damage_and_healing_credit_the_spell_that_cast_it_with_no_new_cast() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let events = vec![
        zone_event("end_turn", "ogre1", "ogre1 ends its turn", None),
        of_spell("spirit-guardians", zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): end_turn for ogre1", None)),
        of_spell("spirit-guardians", zone_event("save", &caster, "ogre1 fails the save", None)),
        of_spell("spirit-guardians", zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8))),
        of_spell("spirit-guardians", zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): end_turn for ogre2", None)),
        of_spell("spirit-guardians", healing(&caster, "Cleric regains 3 HP", 3)),
        of_spell("spirit-guardians", zone_event("damage", &caster, "ogre2 takes 5 damage", Some(5))),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    let tally = &log.casts["spirit-guardians"];
    assert_eq!((tally.casts, tally.damage, tally.healing), (0, 13, 3));
    assert_eq!(log.casts.len(), 1);
}

#[test]
fn rewording_the_log_lines_leaves_the_credit_unchanged() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let stream = |casts: &str, zone: &str, heal: &str, hit: &str| {
        let mut events = vec![
            EngineEvent { source_spell: Some("bless".into()), ..zone_event("cast", &caster, casts, None) },
            zone_event("damage", &caster, hit, Some(4)),
            of_spell("spirit-guardians", zone_event("zone", &caster, zone, None)),
            of_spell("spirit-guardians", healing(&caster, heal, 3)),
            of_spell("spirit-guardians", zone_event("damage", &caster, hit, Some(8))),
        ];
        events.push(zone_event("damage", &caster, hit, Some(1)));
        let mut log = Log::new(false);
        log.tally_casts(&state, &events);
        log.casts.iter().map(|(spell, t)| (spell.clone(), t.casts, t.damage, t.healing)).collect::<Vec<_>>()
    };
    let before = stream("Cleric casts bless", "ZONE spirit-guardians (zone-1): end_turn for ogre1", "Cleric regains 3 HP", "ogre1 takes 8 damage");
    let after = stream("Cleric invokes bless", "the zone stirs", "Cleric is restored by 3", "ogre1 is hurt");
    assert_eq!(before, after);
    assert_eq!(before, vec![("bless".to_string(), 1, 5, 0), ("spirit-guardians".to_string(), 0, 8, 3)]);
}

#[test]
fn a_zones_credit_covers_only_the_events_that_name_its_spell() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let events = vec![
        EngineEvent { source_spell: Some("bless".into()), ..zone_event("cast", &caster, "Cleric casts bless", None) },
        of_spell("spirit-guardians", zone_event("zone", &caster, "ZONE spirit-guardians (zone-1): start_turn for ogre1", None)),
        of_spell("spirit-guardians", zone_event("damage", &caster, "ogre1 takes 8 damage", Some(8))),
        zone_event("start_turn", "ogre1", "ogre1 starts its turn", None),
        zone_event("damage", &caster, "ogre1 takes 2 damage", Some(2)),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    assert_eq!(log.casts["spirit-guardians"].damage, 8);
    assert_eq!(log.casts["bless"].damage, 2, "damage that names no spell falls back to the caster's own cast");
}

#[test]
fn a_zone_a_monster_bears_credits_no_party_spell() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let monster = state.combatants.iter().find(|c| c.side_id != PARTY_SIDE).unwrap().id.clone();
    let events = vec![
        of_spell("spirit-guardians", zone_event("zone", &monster, "ZONE spirit-guardians (zone-1): end_turn for Cleric", None)),
        of_spell("spirit-guardians", zone_event("damage", &monster, "Cleric takes 8 damage", Some(8))),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    assert!(log.casts.is_empty());
}
