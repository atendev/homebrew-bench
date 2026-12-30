use super::*;

#[test]
fn override_clears_one_array_element() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let set = |state: &mut EncounterState, value: Option<Value>, path: &str| {
        execute(state, Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false })
    };
    set(&mut state, Some(serde_json::json!(["prone", "poisoned"])), "goblin-warrior.conditions").unwrap();
    set(&mut state, None, "goblin-warrior.conditions.0").unwrap();
    let goblin = state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap();
    assert_eq!(goblin.conditions.len(), 1);
    assert!(set(&mut state, None, "goblin-warrior.hp").is_err());
    assert!(set(&mut state, Some(Value::from(1)), "goblin-warrior.id").is_err());
    assert!(set(&mut state, Some(Value::from(1)), "engine_version").is_err());
}

#[test]
fn override_ending_concentration_with_an_incapacitating_condition() {
    let set = |state: &mut EncounterState, path: &str, value: Value| {
        execute(state, Command::Override { path: path.into(), value: Some(value), reason: "t".into(), rule: None, standing: false })
    };
    let concentrating = || {
        let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
        state.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().concentration = Some("bless".into());
        state
    };
    let goblin = |state: &EncounterState| state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration.clone();

    let mut stunned = concentrating();
    stunned.combatants.iter_mut().find(|c| c.id == "standard-striker-03").unwrap().conditions.push(crate::encounter::ConditionInstance { magic: Default::default(),
        source_ability: None,
        condition: crate::stat_block::Condition::Blinded,
        duration: crate::effect::Duration::Concentration,
        source: Some("goblin-warrior".into()),
        ends_on_damage: false,
        started_round: 0, zone: None, escape: None,
        grapple: None,
    });
    let outcome = set(&mut stunned, "goblin-warrior.conditions", serde_json::json!(["stunned"])).unwrap();
    assert_eq!(goblin(&stunned), None);
    assert!(stunned.combatants.iter().find(|c| c.id == "standard-striker-03").unwrap().conditions.is_empty(), "what it held ends");
    assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));

    let mut prone = concentrating();
    set(&mut prone, "goblin-warrior.conditions", serde_json::json!(["prone"])).unwrap();
    assert_eq!(goblin(&prone), Some("bless".into()), "Prone doesn't incapacitate");

    let mut other = concentrating();
    set(&mut other, "goblin-warrior.hp", Value::from(3)).unwrap();
    assert_eq!(goblin(&other), Some("bless".into()), "an unrelated override leaves it");
}

#[test]
fn override_ending_concentration_for_end_state_and_concentration_overrides() {
    let set = |state: &mut EncounterState, path: &str, value: Value| {
        execute(state, Command::Override { path: path.into(), value: Some(value), reason: "t".into(), rule: None, standing: false })
    };
    let fresh = || start(spec(PcDice::Engine)).unwrap().0;
    let concentrating = || {
        let mut state = fresh();
        state.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().concentration = Some("bless".into());
        state
    };
    let goblin = |state: &EncounterState| state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration.clone();

    for end_state in ["unconscious", "dead", "stable"] {
        let mut state = concentrating();
        let outcome = set(&mut state, "goblin-warrior.end_state", Value::from(end_state)).unwrap();
        assert_eq!(goblin(&state), None, "{end_state}");
        assert!(replay(&state).matches, "{end_state}");
        assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{end_state}: {:?}", lines_of(&outcome));
    }

    let mut active = concentrating();
    set(&mut active, "goblin-warrior.end_state", Value::from("active")).unwrap();
    assert_eq!(goblin(&active), Some("bless".into()), "Active leaves it");

    let mut stunned = fresh();
    set(&mut stunned, "goblin-warrior.conditions", serde_json::json!(["stunned"])).unwrap();
    let outcome = set(&mut stunned, "goblin-warrior.concentration", Value::from("bless")).unwrap();
    assert_eq!(goblin(&stunned), None, "an incapacitated creature can't hold it");
    assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));

    assert!(replay(&stunned).matches);

    let mut able = fresh();
    set(&mut able, "goblin-warrior.concentration", Value::from("bless")).unwrap();
    assert_eq!(goblin(&able), Some("bless".into()), "an able creature keeps it");

    let mut holding = concentrating();
    holding.combatants.iter_mut().find(|c| c.id == "standard-striker-03").unwrap().conditions.push(crate::encounter::ConditionInstance { magic: Default::default(),
        source_ability: None,
        condition: crate::stat_block::Condition::Blinded,
        duration: crate::effect::Duration::Concentration,
        source: Some("goblin-warrior".into()),
        ends_on_damage: false,
        started_round: 0, zone: None, escape: None,
        grapple: None,
    });
    set(&mut holding, "goblin-warrior.end_state", Value::from("dead")).unwrap();
    assert!(holding.combatants.iter().find(|c| c.id == "standard-striker-03").unwrap().conditions.is_empty(), "what it held ends");

    let mut stale = concentrating();
    stale.combatants.iter_mut().find(|c| c.id == "goblin-warrior").unwrap().end_state = EndState::Dead;
    set(&mut stale, "settings.lighting", Value::from("dim_light")).unwrap();
    assert_eq!(goblin(&stale), Some("bless".into()), "an override elsewhere leaves a creature it didn't touch");

    let mut by_id = concentrating();
    set(&mut by_id, "combatants.goblin-warrior.end_state", Value::from("dead")).unwrap();
    assert_eq!(goblin(&by_id), None, "the combatants.<id> path");
    assert!(replay(&by_id).matches);

    let mut by_index = concentrating();
    let index = by_index.combatants.iter().position(|c| c.id == "goblin-warrior").unwrap();
    set(&mut by_index, &format!("combatants.{index}.conditions"), serde_json::json!(["stunned"])).unwrap();
    assert_eq!(goblin(&by_index), None, "the combatants.<index> path");
}

#[test]
fn removal_ending_concentration() {
    let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
    let holding = || {
        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        execute(&mut state, override_cmd("goblin-warrior.concentration", Some(Value::from("haste")))).unwrap();
        execute(
            &mut state,
            override_cmd(
                "standard-striker-03.conditions",
                Some(serde_json::json!([{"condition": "blinded", "duration": "concentration", "source": "goblin-warrior"}])),
            ),
        )
        .unwrap();
        execute(
            &mut state,
            override_cmd(
                "active_modifiers",
                Some(serde_json::json!([{
                    "target": {"extra_action": {"only": ["one_attack"]}},
                    "change": "none",
                    "remaining": "concentration",
                    "source": "goblin-warrior",
                    "bearer": "standard-striker-03",
                    "on_end": [{"condition": {"condition": "incapacitated", "duration": "until_end_of_next_turn", "source_ability": "haste-lethargy"}}]
                }])),
            ),
        )
        .unwrap();
        state
    };
    let striker = |state: &EncounterState| {
        let c = state.combatants.iter().find(|c| c.id == "standard-striker-03").unwrap();
        c.conditions.iter().map(|x| x.condition).collect::<Vec<_>>()
    };
    let held = |state: &EncounterState| state.active_modifiers.iter().any(|m| m.source.as_deref() == Some("goblin-warrior"));
    let lethargy = vec![crate::stat_block::Condition::Incapacitated];
    let clear = |state: &mut EncounterState, path: &str| execute(state, override_cmd(path, None));

    let before = holding();
    assert_eq!(striker(&before), vec![crate::stat_block::Condition::Blinded]);
    assert!(held(&before));

    let mut removed = holding();
    let outcome = execute(&mut removed, Command::Remove { id: "goblin-warrior".into(), reason: "flees".into() }).unwrap();
    assert_eq!(striker(&removed), lethargy, "bench remove ends the held condition and fires the modifier's on_end");
    assert!(!held(&removed), "bench remove ends the held modifier");
    let lines = lines_of(&outcome);
    assert_eq!(lines.first().map(String::as_str), Some("REMOVE goblin-warrior (reason: flees)"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "goblin-warrior loses concentration"), "{lines:?}");
    assert!(replay(&removed).matches, "bench remove replays");
    execute(&mut removed, Command::Undo).unwrap();
    assert_eq!(striker(&removed), vec![crate::stat_block::Condition::Blinded], "undo restores what it held");
    assert!(held(&removed));
    assert_eq!(removed.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration, Some("haste".into()));

    let mut by_id = holding();
    let outcome = clear(&mut by_id, "combatants.goblin-warrior").unwrap();
    assert!(!by_id.combatants.iter().any(|c| c.id == "goblin-warrior"));
    assert_eq!(striker(&by_id), lethargy, "clearing combatants.<id> ends what it held");
    assert!(!held(&by_id));
    assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));
    assert!(replay(&by_id).matches, "clearing combatants.<id> replays");

    let mut by_index = holding();
    let index = by_index.combatants.iter().position(|c| c.id == "goblin-warrior").unwrap();
    clear(&mut by_index, &format!("combatants.{index}")).unwrap();
    assert!(!by_index.combatants.iter().any(|c| c.id == "goblin-warrior"));
    assert_eq!(striker(&by_index), lethargy, "clearing combatants.<index> ends what it held");
    assert!(replay(&by_index).matches);
    execute(&mut by_index, Command::Undo).unwrap();
    assert_eq!(striker(&by_index), vec![crate::stat_block::Condition::Blinded], "undo of an override removal restores what it held");
    assert!(held(&by_index));

    for remove in [true, false] {
        let mut cleared = holding();
        execute(&mut cleared, override_cmd("goblin-warrior.concentration", None)).unwrap();
        assert!(held(&cleared), "clearing the field alone leaves what it held");
        let outcome = if remove {
            execute(&mut cleared, Command::Remove { id: "goblin-warrior".into(), reason: "flees".into() }).unwrap()
        } else {
            clear(&mut cleared, "combatants.goblin-warrior").unwrap()
        };
        assert_eq!(striker(&cleared), lethargy, "remove {remove}: a creature that leaves ends what it held");
        assert!(!held(&cleared), "remove {remove}");
        let lines = lines_of(&outcome);
        assert!(lines.iter().any(|l| l == "goblin-warrior leaves; the effects it held by concentration end"), "{lines:?}");
        assert!(!lines.iter().any(|l| l == "goblin-warrior loses concentration"), "{lines:?}");
        assert!(replay(&cleared).matches, "remove {remove}");
    }

    let mut replaced = holding();
    let others: Vec<Value> = replaced
        .combatants
        .iter()
        .filter(|c| c.id != "goblin-warrior")
        .map(|c| serde_json::to_value(c).unwrap())
        .collect();
    let outcome = execute(&mut replaced, override_cmd("combatants", Some(Value::Array(others)))).unwrap();
    assert!(!replaced.combatants.iter().any(|c| c.id == "goblin-warrior"));
    assert_eq!(striker(&replaced), lethargy, "replacing combatants without it ends the condition it held on the bearer");
    assert!(!held(&replaced), "replacing combatants without it ends what it held");
    assert!(lines_of(&outcome).iter().any(|l| l == "goblin-warrior loses concentration"), "{:?}", lines_of(&outcome));
    assert!(replay(&replaced).matches, "replacing combatants replays");

    let mut other = holding();
    let striker_index = other.combatants.iter().position(|c| c.id == "standard-striker-03").unwrap();
    let outcome = clear(&mut other, &format!("combatants.{striker_index}.conditions")).unwrap();
    assert_eq!(other.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().concentration, Some("haste".into()), "an override that removes nobody leaves it");
    assert!(held(&other));
    assert!(!lines_of(&outcome).iter().any(|l| l.contains("loses concentration")));

    let mut failed = holding();
    let snapshot = serde_json::to_value(&failed).unwrap();
    assert!(execute(&mut failed, override_cmd("combatants.goblin-warrior.hp", Some(Value::from("many")))).is_err());
    assert_eq!(serde_json::to_value(&failed).unwrap(), snapshot, "a refused override changes nothing");

    let mut plain = start(spec(PcDice::Engine)).unwrap().0;
    execute(&mut plain, Command::Remove { id: "goblin-warrior".into(), reason: "flees".into() }).unwrap();
    assert!(replay(&plain).matches, "bench remove of a creature that isn't concentrating replays");
    let mut plain = start(spec(PcDice::Engine)).unwrap().0;
    clear(&mut plain, "combatants.goblin-warrior").unwrap();
    assert!(replay(&plain).matches, "an override removal of a creature that isn't concentrating replays");
}

#[test]
fn override_removal_cleans_up_the_encounter() {
    let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
    let mentions = |state: &EncounterState, id: &str| {
        state.initiative_order.iter().any(|c| c == id)
            || state.initiative_rolls.contains_key(id)
            || state.active_turn.as_deref() == Some(id)
            || state.combatants.iter().any(|c| c.engagement.iter().any(|e| e == id) || c.ranges.contains_key(id))
    };
    for form in ["id", "index", "list"] {
        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        let victim = state.initiative_order.iter().find(|id| Some(id.as_str()) != state.active_turn.as_deref()).cloned().unwrap();
        let other = state.combatants.iter().find(|c| c.id != victim).unwrap().id.clone();
        state.combatants.iter_mut().find(|c| c.id == other).unwrap().engagement.push(victim.clone());
        state.combatants.iter_mut().find(|c| c.id == other).unwrap().ranges.insert(victim.clone(), RangeBand::Near);
        let before = state.active_turn.clone();
        let remove = match form {
            "id" => override_cmd(&format!("combatants.{victim}"), None),
            "index" => override_cmd(&format!("combatants.{}", state.combatants.iter().position(|c| c.id == victim).unwrap()), None),
            _ => {
                let rest: Vec<Value> = state.combatants.iter().filter(|c| c.id != victim).map(|c| serde_json::to_value(c).unwrap()).collect();
                override_cmd("combatants", Some(Value::Array(rest)))
            }
        };
        execute(&mut state, remove).unwrap();
        assert!(!state.combatants.iter().any(|c| c.id == victim));
        assert!(!mentions(&state, &victim), "{form}: nothing keeps `{victim}`");
        assert_eq!(state.active_turn, before, "{form}: the active turn stays");
        assert!(replay(&state).matches, "{form} replays");
        execute(&mut state, Command::Undo).unwrap();
        assert!(state.combatants.iter().any(|c| c.id == victim) && state.initiative_order.contains(&victim), "{form}: undo restores it");
    }

    for form in ["id", "index", "list"] {
        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        let active = state.active_turn.clone().unwrap();
        let remove = match form {
            "id" => override_cmd(&format!("combatants.{active}"), None),
            "index" => override_cmd(&format!("combatants.{}", state.combatants.iter().position(|c| c.id == active).unwrap()), None),
            _ => {
                let rest: Vec<Value> = state.combatants.iter().filter(|c| c.id != active).map(|c| serde_json::to_value(c).unwrap()).collect();
                override_cmd("combatants", Some(Value::Array(rest)))
            }
        };
        let snapshot = serde_json::to_value(&state).unwrap();
        let err = execute(&mut state, remove).unwrap_err();
        assert!(matches!(err, LiveError::Invalid(ref m) if m.contains("bench remove")), "{form}: {err:?}");
        assert_eq!(serde_json::to_value(&state).unwrap(), snapshot, "{form}: a refused override changes nothing");
        execute(&mut state, Command::Remove { id: active.clone(), reason: "t".into() }).unwrap();
        assert!(!mentions(&state, &active), "{form}");
    }

    let mut prompted = start(spec(PcDice::Ask)).unwrap().0;
    assert!(prompted.pending.is_some());
    let snapshot = serde_json::to_value(&prompted).unwrap();
    let err = execute(&mut prompted, override_cmd("combatants.goblin-warrior", None)).unwrap_err();
    assert!(matches!(err, LiveError::Pending(ref m) if m.contains("bench respond")), "{err:?}");
    assert_eq!(serde_json::to_value(&prompted).unwrap(), snapshot, "a refused override changes nothing");
    execute(&mut prompted, override_cmd("goblin-warrior.hp", Some(Value::from(3)))).unwrap();
    assert!(prompted.pending.is_some(), "an override that removes nobody still works while a prompt is pending");
}

#[test]
fn override_refuses_added_ids() {
    let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
    for form in ["list", "rename", "index"] {
        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        let add = match form {
            "list" => {
                let mut all: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
                let mut copy = all[0].clone();
                copy["id"] = Value::from("goblin-copy");
                all.push(copy);
                override_cmd("combatants", Some(Value::Array(all)))
            }
            "index" => {
                let mut entry = serde_json::to_value(&state.combatants[0]).unwrap();
                entry["id"] = Value::from("goblin-copy");
                override_cmd("combatants.0", Some(entry))
            }
            _ => {
                let mut all: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
                let goblin = all.iter_mut().find(|c| c["id"] == "goblin-warrior").unwrap();
                goblin["id"] = Value::from("goblin-copy");
                override_cmd("combatants", Some(Value::Array(all)))
            }
        };
        let snapshot = serde_json::to_value(&state).unwrap();
        let err = execute(&mut state, add).unwrap_err();
        assert!(matches!(err, LiveError::Invalid(ref m) if m.contains("goblin-copy") && m.contains("bench add")), "{form}: {err:?}");
        assert_eq!(serde_json::to_value(&state).unwrap(), snapshot, "{form}: a refused override changes nothing");
    }

    let mut state = start(spec(PcDice::Engine)).unwrap().0;
    let same: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
    execute(&mut state, override_cmd("combatants", Some(Value::Array(same)))).unwrap();
    execute(&mut state, override_cmd("combatants.goblin-warrior.hp", Some(Value::from(3)))).unwrap();
    assert_eq!(state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().hp, 3);
    assert!(replay(&state).matches);
}

#[test]
fn override_refuses_duplicate_ids() {
    let override_cmd = |path: &str, value: Option<Value>| Command::Override { path: path.into(), value, reason: "t".into(), rule: None, standing: false };
    for form in ["list", "index"] {
        let mut state = start(spec(PcDice::Engine)).unwrap().0;
        let goblin = state.combatants.iter().position(|c| c.id == "goblin-warrior").unwrap();
        let other = (goblin + 1) % state.combatants.len();
        let duplicate = match form {
            "list" => {
                let mut all: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
                all.push(all[goblin].clone());
                override_cmd("combatants", Some(Value::Array(all)))
            }
            _ => override_cmd(&format!("combatants.{other}"), Some(serde_json::to_value(&state.combatants[goblin]).unwrap())),
        };
        let snapshot = serde_json::to_value(&state).unwrap();
        let err = execute(&mut state, duplicate).unwrap_err();
        assert!(matches!(err, LiveError::Invalid(ref m) if m.contains("goblin-warrior") && m.contains("twice")), "{form}: {err:?}");
        assert_eq!(serde_json::to_value(&state).unwrap(), snapshot, "{form}: a refused override changes nothing");
    }

    let mut state = start(spec(PcDice::Engine)).unwrap().0;
    let same: Vec<Value> = state.combatants.iter().map(|c| serde_json::to_value(c).unwrap()).collect();
    execute(&mut state, override_cmd("combatants", Some(Value::Array(same)))).unwrap();
    execute(&mut state, override_cmd("combatants.goblin-warrior.hp", Some(Value::from(3)))).unwrap();
    assert_eq!(state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().hp, 3);

    let copy = state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().clone();
    state.combatants.push(copy);
    execute(&mut state, override_cmd("combatants.goblin-warrior.hp", Some(Value::from(5)))).unwrap();
    assert_eq!(state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().hp, 5, "a duplicate the override didn't make doesn't block it");
}

#[test]
fn start_suffixes_past_ids_already_taken() {
    let goblin = block("fixtures/goblin-warrior.json");
    let mut second = goblin.clone();
    second.id = "goblin-warrior-2".into();
    second.name = "Goblin Boss".into();
    let monster = |stat_block: StatBlock| Entrant { stat_block, side: "monsters".into(), band: RangeBand::Near };
    let mut spec = spec(PcDice::Engine);
    spec.entrants.truncate(1);
    spec.entrants.extend([monster(goblin.clone()), monster(second), monster(goblin)]);
    let (state, _) = start(spec).unwrap();
    let ids: Vec<(&str, &str)> = state.combatants.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
    assert_eq!(
        ids,
        [
            ("standard-striker-03", "Standard Striker (Level 3)"),
            ("goblin-warrior-1", "Goblin Warrior 1"),
            ("goblin-warrior-2", "Goblin Boss"),
            ("goblin-warrior-3", "Goblin Warrior 3"),
        ]
    );
    assert_eq!(state.initiative_order.len(), 4);
    assert_eq!(state.combatants[0].ranges.len(), 3);
}

#[test]
fn roll_expression_parses_terms() {
    let mut stream = Stream::from_seed(5);
    let (total, faces) = roll_expression(&mut stream, "2d6+3").unwrap();
    assert_eq!(faces.len(), 2);
    assert_eq!(total, faces.iter().sum::<u32>() as i32 + 3);
    let (total, faces) = roll_expression(&mut stream, "d20 - 1").unwrap();
    assert_eq!(faces.len(), 1);
    assert_eq!(total, faces[0] as i32 - 1);
    for bad in ["", "2x6", "d", "2d", "3+", "+-2", "0d6"] {
        assert!(roll_expression(&mut stream, bad).is_err(), "{bad}");
    }
}
