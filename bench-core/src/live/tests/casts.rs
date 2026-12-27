use super::*;

#[test]
fn the_cast_card_names_a_combatant_the_type_limit_skips() {
    let (mut state, _) = start(caster_spec()).unwrap();
    let hold = crate::spell::SpellBook::srd().unwrap().get("hold-person").unwrap().clone();
    let card_for = |state: &EncounterState| {
        let caster = crate::cast_card::CardCaster::find(state, CASTER).unwrap();
        let mut card = crate::cast_card::card(state.settings.rules_vintage, &hold, Some(caster), None).unwrap();
        crate::cast_card::flag_gated_out(&mut card, state);
        card
    };
    let set_type = |state: &mut EncounterState, creature_type: &str| {
        for stat in state.stat_blocks.iter_mut().filter(|s| s.stat_block.id == "goblin-warrior") {
            stat.stat_block.creature_type = creature_type.into();
        }
    };
    set_type(&mut state, "Undead");
    let card = card_for(&state);
    assert_eq!(card.gated_out.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(), ["goblin-warrior"]);
    assert!(card.text.contains("goblin-warrior (Undead)") && card.text.contains("skipped"), "{}", card.text);
    set_type(&mut state, "Humanoid");
    assert!(card_for(&state).gated_out.is_empty(), "a humanoid is reached");
    set_type(&mut state, "Undead");
    state.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().end_state = crate::encounter::EndState::Dead;
    assert!(card_for(&state).gated_out.is_empty(), "a dead combatant is not a target");
}

#[test]
fn a_wrong_target_count_is_refused_with_the_cast_cards_sentence() {
    let (mut state, _) = start(caster_spec()).unwrap();
    turn_of(&mut state, CASTER);
    let fire_bolt = crate::spell::SpellBook::srd().unwrap().get("fire-bolt").unwrap().clone();
    let caster = crate::cast_card::CardCaster::find(&state, CASTER).unwrap();
    let card = crate::cast_card::card(state.settings.rules_vintage, &fire_bolt, Some(caster), None).unwrap();
    let mut two = cast_at(CASTER, "fire-bolt", None);
    if let Command::Action { targets, .. } = &mut two {
        targets.push(CASTER.into());
    }
    let err = execute(&mut state, two).unwrap_err().to_string();
    assert!(err.contains(&card.targets.to_string()) && card.text.contains(&card.targets.to_string()), "{err}");
    assert!(err.contains("takes 1 target id; 2 given"), "{err}");
    let mut none = cast_at(CASTER, "fire-bolt", None);
    if let Command::Action { targets, .. } = &mut none {
        targets.clear();
    }
    assert!(execute(&mut state, none).unwrap_err().to_string().contains("0 given"));
    execute(&mut state, cast_at(CASTER, "fire-bolt", None)).unwrap();
}

#[test]
fn fly_takes_one_id_at_level_3_two_at_level_4_and_refuses_the_rest() {
    let mut spec = caster_spec();
    let block = &mut spec.entrants[0].stat_block;
    block.spell_slots.as_mut().unwrap()[3] = 1;
    block.actions.push(serde_json::from_value(serde_json::json!({"id": "fly", "name": "Fly", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "fly", "slot_level": 3, "upcast": false}}]})).unwrap());
    let (mut state, _) = start(spec).unwrap();
    turn_of(&mut state, CASTER);
    let fly = |slot: Option<u8>, ids: &[&str]| Command::Action {
        actor: CASTER.into(),
        action: "fly".into(),
        targets: ids.iter().map(|i| i.to_string()).collect(),
        slot,
        extra: false,
        choose: None,
    };
    let refused = |state: &mut EncounterState, slot: Option<u8>, ids: &[&str]| execute(state, fly(slot, ids)).unwrap_err().to_string();
    let before = serde_json::to_value(&state).unwrap();
    assert!(refused(&mut state, None, &[CASTER, "goblin-warrior"]).contains("casts fly at level 3, which takes 1 target id; 2 given"));
    assert!(refused(&mut state, None, &[]).contains("takes 1 target id; 0 given"));
    assert!(refused(&mut state, Some(4), &[CASTER, "goblin-warrior", "standard-striker-03"]).contains("casts fly at level 4, which takes 1 to 2 target ids; 3 given"));
    assert_eq!(serde_json::to_value(&state).unwrap(), before, "a refused cast spends nothing");
    execute(&mut state, fly(Some(4), &[CASTER, "standard-striker-03"])).unwrap();
    let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
    assert_eq!(caster.resources.get(&format!("{CASTER}:slot:4")), Some(&1));
}

#[test]
fn build_matches_start_without_the_bookkeeping() {
    let spec = caster_spec();
    let built = encounter::build(&spec).unwrap();
    let (mut started, _) = start(spec).unwrap();
    started.log.clear();
    started.initial_snapshot = None;
    started.tamper_hash.clear();
    assert_eq!(serde_json::to_value(&built).unwrap(), serde_json::to_value(&started).unwrap());
}

#[test]
fn slot_spends_the_named_slot_and_scales_the_spell() {
    let (mut state, _) = start(caster_spec()).unwrap();
    execute(
        &mut state,
        Command::Override {
            path: "goblin-warrior.hp".into(),
            value: Some(Value::from(500)),
            reason: "test".into(),
            rule: None,
            standing: false,
        },
    )
    .unwrap();
    turn_of(&mut state, CASTER);
    let outcome = execute(&mut state, cast_at(CASTER, "magic-missile", Some(3))).unwrap();
    let darts = outcome
        .events
        .iter()
        .filter(|e| e.event.kind == "damage")
        .count();
    assert_eq!(darts, 5, "{:?}", lines(&outcome));
    let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
    assert_eq!(caster.resources.get(&format!("{CASTER}:slot:3")), Some(&1));
    assert_eq!(caster.resources.get(&format!("{CASTER}:slot:1")), None);
    assert!(replay(&state).matches);
}

#[test]
fn slot_refusals_give_their_reason() {
    let (mut state, _) = start(caster_spec()).unwrap();
    turn_of(&mut state, CASTER);
    let refused =
        |state: &mut EncounterState, cmd: Command| execute(state, cmd).unwrap_err().to_string();
    assert!(refused(&mut state, cast_at(CASTER, "fire-bolt", Some(1)))
        .contains("casts no leveled spell"));
    assert!(refused(&mut state, cast_at(CASTER, "fireball", Some(2))).contains("level 3 spell"));
    assert!(
        refused(&mut state, cast_at(CASTER, "magic-missile", Some(4)))
            .contains("no level 4 spell slot left")
    );
    turn_of(&mut state, "standard-striker-03");
    assert!(refused(
        &mut state,
        cast_at("standard-striker-03", "longbow", Some(1))
    )
    .contains("has no spell slots"));
}

#[test]
fn a_history_without_a_slot_replays() {
    let (mut state, _) = start(caster_spec()).unwrap();
    turn_of(&mut state, CASTER);
    execute(&mut state, cast_at(CASTER, "magic-missile", None)).unwrap();
    let record = state.command_history.last().unwrap();
    assert!(
        record.args.to_string().contains("magic-missile")
            && !record.args.to_string().contains("slot"),
        "{}",
        record.args
    );
    assert!(replay(&state).matches);
}
