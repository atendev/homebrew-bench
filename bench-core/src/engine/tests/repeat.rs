//! Repeating spell attacks: the Bonus Action a spell grants on the caster's later turns (ADR 0030).
use super::*;

fn blade() -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "blade", "name": "Blade", "source": "homebrew", "pasted_source": "Blade.",
        "level": 2, "casting_time": "bonus_action", "concentration": true, "repeat": "bonus_action", "target_count": 1,
        "effects": [{"attack": {"modifier": 100, "reach": 5, "target_count": 1,
            "damage": [{"dice": "1d8", "type": "force", "magical": true}]}}],
        "scaling": [{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d8"}}}],
    }))
    .unwrap()
}

fn other_spell() -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "other", "name": "Other", "source": "homebrew", "pasted_source": "Other.",
        "level": 1, "casting_time": "action", "concentration": true,
        "effects": [{"attack": {"modifier": 100, "reach": 5, "target_count": 1,
            "damage": [{"dice": "1d4", "type": "force", "magical": true}]}}],
    }))
    .unwrap()
}

/// Mage (initiative first), two ogres and an ally; the mage casts `blade` at `slot` with `upcast`.
fn arena(slot: u8) -> EncounterState {
    let mut mage = caster_block(17);
    mage.spell_slots = Some(vec![4, 3, 3, 3, 3, 2, 2, 1, 1]);
    let cast_of = |spell: &str, slot: u8| ability(spell, vec![Effect::Cast(crate::effect::Cast { spell_id: spell.into(), slot_level: Some(slot), upcast: true })], None);
    mage.bonus_actions.push(cast_of("blade", slot));
    mage.actions.push(cast_of("other", 1));
    let mut state = crate::testing::arena(mage, 60, &[("ogre1", "Ogre"), ("ogre2", "Ogre")], vec![]);
    state.homebrew_spells = vec![blade(), other_spell()];
    state
}

fn grant(state: &EncounterState) -> Option<crate::encounter::RepeatGrant> {
    state.combatants[0].repeat.clone()
}

fn end_turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    step_events(state, StepRequest::end_turn()).unwrap()
}

/// The mage casts on its turn, then the round comes back to it.
fn cast_and_return(slot: u8) -> EncounterState {
    let mut state = arena(slot);
    act(&mut state, "mage", "blade", &["ogre1"]).unwrap();
    while state.active_turn.as_deref() != Some("mage") || state.combatants[0].action_economy.bonus_action_used {
        end_turn(&mut state);
    }
    state
}

#[test]
fn a_cast_records_the_grant_at_the_cast_level_and_never_on_the_cast_turn() {
    let mut state = arena(3);
    act(&mut state, "mage", "blade", &["ogre1"]).unwrap();
    let held = grant(&state).unwrap();
    assert_eq!((held.spell_id.as_str(), held.level, held.armed), ("blade", 3, false));
    let err = act(&mut state, "mage", "repeat", &["ogre1"]).unwrap_err().to_string();
    assert!(err.contains("later turn"), "{err}");
    end_turn(&mut state);
    assert!(grant(&state).unwrap().armed, "the cast turn ended");
}

#[test]
fn a_later_turn_repeat_spends_the_bonus_action_and_hits_at_the_cast_level() {
    let mut state = cast_and_return(3);
    let before = hp(&state, "ogre2");
    let events = act(&mut state, "mage", "repeat", &["ogre2"]).unwrap();
    assert_eq!(events[0].kind, "repeat");
    assert!(events[0].message.contains("repeats blade"));
    let dealt = before - hp(&state, "ogre2");
    assert!((3..=24).contains(&dealt), "3d8 at slot 3: {dealt}");
    assert!(state.combatants[0].action_economy.bonus_action_used);
    assert!(act(&mut state, "mage", "repeat", &["ogre2"]).unwrap_err().to_string().contains("bonus action already used"));
}

#[test]
fn the_repeat_binds_the_spell_effects_at_the_cast_level() {
    let state = cast_and_return(4);
    let ability = repeat_ability(&state, "mage").unwrap();
    let Effect::Attack(attack) = &ability.effects[0] else { panic!("not an attack") };
    assert_eq!(attack.damage[0].dice, "3d8", "1d8 plus one per level above 2, at slot 4 is 3d8");
    assert_eq!(attack.modifier, 100 + 7, "the caster's spell attack bonus is bound in");
}

#[test]
fn a_repeat_takes_any_enemy_with_no_engagement_and_obeys_the_target_cap() {
    let mut state = cast_and_return(2);
    assert!(state.combatants[0].engagement.is_empty());
    let err = act(&mut state, "mage", "repeat", &["ogre1", "ogre2"]).unwrap_err().to_string();
    assert!(err.contains("blade"), "{err}");
    act(&mut state, "mage", "repeat", &["ogre2"]).unwrap();
}

#[test]
fn losing_concentration_or_casting_another_spell_ends_the_grant() {
    let mut state = cast_and_return(2);
    act(&mut state, "mage", "other", &["ogre1"]).unwrap();
    assert!(grant(&state).is_none());
    assert!(act(&mut state, "mage", "repeat", &["ogre1"]).is_err());

    let mut state = cast_and_return(2);
    end_concentration(&mut state, &["mage".to_string()]).unwrap();
    assert!(grant(&state).is_none());
}

#[test]
fn a_caster_who_is_down_has_no_grant() {
    let mut state = cast_and_return(2);
    strike(&mut state, "ogre1", "mage", 500).unwrap();
    assert!(grant(&state).is_none());
    assert!(act(&mut state, "mage", "repeat", &["ogre1"]).is_err());
}

#[test]
fn a_pre_cast_grant_is_ready_on_the_casters_first_turn() {
    let mut state = arena(2);
    let mut long_blade = serde_json::to_value(blade()).unwrap();
    long_blade["casting_time"] = serde_json::json!("long");
    state.homebrew_spells = vec![crate::spell::SpellEffect::parse(long_blade).unwrap()];
    let declaration = Declaration { caster: "mage".into(), spell_id: "blade".into(), slot_level: Some(2), targets: vec![] };
    pre_cast::at_start(&mut state, &[declaration], &[]).unwrap();
    assert!(grant(&state).unwrap().armed);
}

#[test]
fn a_creature_with_no_grant_has_no_repeat_action() {
    let mut state = arena(2);
    let err = act(&mut state, "mage", "repeat", &["ogre1"]).unwrap_err().to_string();
    assert!(err.contains("not found"), "{err}");
}

#[test]
fn a_repeat_is_a_spell_attack_so_a_weapon_rider_skips_it() {
    use crate::effect::{AttackFilter, RiderFrom};
    let rider = |filter| borne("ogre2", "mage", Some("hex"), ModifierTarget::ExtraDamage { dice: "1d1".into(), damage_type: DamageType::Necrotic, from: RiderFrom::Source, attack: filter, spell_damage: false }, ModifierChange::None);
    let riders_on_hits = |filter: AttackFilter| {
        let mut hits = 0;
        let mut riders = 0;
        for seed in 1..=20 {
            let mut state = cast_and_return(2);
            state.active_modifiers.push(rider(filter));
            state.rng = crate::rng::RngState::new(seed);
            let events = act(&mut state, "mage", "repeat", &["ogre2"]).unwrap();
            hits += events.iter().filter(|e| e.kind == "attack" && (e.message.contains("(hit") || e.message.contains("critical"))).count();
            riders += events.iter().filter(|e| e.kind == "rider").count();
        }
        (hits, riders)
    };
    let (hits, riders) = riders_on_hits(AttackFilter::Weapon);
    assert!(hits > 0, "some repeat hits across 20 seeds");
    assert_eq!(riders, 0, "a weapon rider fired on a repeated spell attack");
    let (hits, riders) = riders_on_hits(AttackFilter::Any);
    assert_eq!(riders, hits, "an any rider fires on every repeat hit");
}

fn storm() -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "storm", "name": "Storm", "source": "homebrew", "pasted_source": "Storm.",
        "level": 2, "casting_time": "action", "concentration": true, "repeat": "action",
        "effects": [{"area": {"area": {"sphere": {"radius": 5}}, "origin": "target_point",
            "effect": {"attack": {"modifier": 100, "reach": 5, "target_count": 2,
                "damage": [{"dice": "1d8", "type": "lightning", "magical": true}]}}}}],
    }))
    .unwrap()
}

/// The mage casts `storm` on its turn, then the round comes back to it.
fn storm_and_return() -> EncounterState {
    let mut state = arena(2);
    state.homebrew_spells.push(storm());
    state.stat_blocks[0].stat_block.actions.push(ability("storm", vec![Effect::Cast(crate::effect::Cast { spell_id: "storm".into(), slot_level: Some(2), upcast: false })], None));
    act(&mut state, "mage", "storm", &["ogre1"]).unwrap();
    end_turn(&mut state);
    while state.active_turn.as_deref() != Some("mage") {
        end_turn(&mut state);
    }
    state
}

#[test]
fn an_action_repeat_spends_the_action_and_picks_its_targets_afresh() {
    let mut state = storm_and_return();
    let events = act(&mut state, "mage", "repeat", &["ogre2"]).unwrap();
    assert!(events.iter().any(|e| e.kind == "area"), "{events:?}");
    assert!(events.iter().any(|e| e.kind == "attack" && e.target_id.as_deref() == Some("ogre2")), "{events:?}");
    let economy = &state.combatants[0].action_economy;
    assert!(economy.action_used && !economy.bonus_action_used);
    assert!(act(&mut state, "mage", "repeat", &["ogre1"]).unwrap_err().to_string().contains("action already used"));
}

#[test]
fn each_area_repeat_takes_the_creatures_named_that_time() {
    let mut state = storm_and_return();
    let attacked = |events: &[EngineEvent]| events.iter().filter(|e| e.kind == "attack").filter_map(|e| e.target_id.clone()).collect::<Vec<_>>();
    let events = act(&mut state, "mage", "repeat", &["ogre1", "ogre2"]).unwrap();
    assert_eq!(attacked(&events), ["ogre1", "ogre2"]);
    end_turn(&mut state);
    while state.active_turn.as_deref() != Some("mage") {
        end_turn(&mut state);
    }
    let events = act(&mut state, "mage", "repeat", &["ogre2"]).unwrap();
    assert_eq!(attacked(&events), ["ogre2"]);
}

#[test]
fn an_area_repeat_takes_an_attack_or_a_save_and_no_zone() {
    let area = |inner: serde_json::Value| {
        let mut entry = serde_json::to_value(storm()).unwrap();
        entry["effects"] = serde_json::json!([{"area": {"area": {"sphere": {"radius": 5}}, "origin": "target_point", "effect": inner}}]);
        crate::spell::SpellEffect::parse(entry)
    };
    let damage = serde_json::json!([{"dice": "1d4", "type": "acid", "magical": true}]);
    area(serde_json::json!({"saving_throw": {"ability": "dex", "dc": 0, "damage": damage, "half_on_success": true, "no_damage_on_success": false}})).unwrap();
    let err = area(serde_json::json!({"damage": {"dice": "1d4", "type": "acid", "magical": true}})).unwrap_err();
    assert!(err.contains("effects[0] cannot repeat"), "{err}");
}

#[test]
fn the_loader_refuses_a_boolean_repeat_and_names_both_values() {
    let mut entry = serde_json::to_value(blade()).unwrap();
    entry["repeat"] = true.into();
    let err = crate::spell::SpellEffect::parse(entry).unwrap_err();
    assert!(err.contains("bonus_action") && err.contains("action"), "{err}");
}
