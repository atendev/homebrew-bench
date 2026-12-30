use super::*;

/// Engage the two combatants, then end turns until `mover` is active.
fn engage_then_turn_of(state: &mut EncounterState, mover: &str) {
    let actor = state.active_turn.clone().expect("active turn");
    let other = if actor == STRIKER { GOBLIN } else { STRIKER };
    let engage = Command::Move { actor, target: Some(other.into()), band: RangeBand::Engaged, feet: None, opportunity: vec![] };
    execute(state, engage).unwrap();
    while state.active_turn.as_deref() != Some(mover) || state.combatants.iter().any(|c| c.id == mover && c.action_economy.movement_used_feet > 0) {
        execute(state, Command::end_turn()).unwrap();
    }
}

fn move_away(mover: &str, reactor: &str) -> Command {
    Command::Move {
        actor: mover.into(),
        target: Some(reactor.into()),
        band: RangeBand::Near,
        feet: None,
        opportunity: vec![OpportunityAttack { reactor_id: reactor.into(), attack_id: None }],
    }
}

#[test]
fn opportunity_attack_on_a_move_undoes_and_replays() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    engage_then_turn_of(&mut state, STRIKER);
    let first = execute(&mut state, move_away(STRIKER, GOBLIN)).unwrap();
    let first_lines = lines(&first);
    assert_eq!(first_lines[0], "OPPORTUNITY ATTACK goblin-warrior on standard-striker-03 (reaction)", "{first_lines:?}");
    assert!(first_lines[1].starts_with("Goblin Warrior attacks"), "{first_lines:?}");
    assert!(state.combatants.iter().find(|c| c.id == GOBLIN).unwrap().action_economy.reaction_used);
    let stored = state.command_history.last().unwrap().args.clone();
    assert_eq!(stored["opportunity"][0]["reactor_id"], GOBLIN);

    execute(&mut state, Command::Undo).unwrap();
    assert!(!state.combatants.iter().find(|c| c.id == GOBLIN).unwrap().action_economy.reaction_used);
    let again = execute(&mut state, move_away(STRIKER, GOBLIN)).unwrap();
    assert_eq!(first_lines, lines(&again));
    assert!(replay(&state).matches);
}

#[test]
fn disengage_stops_provocation_and_undoes_and_replays() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    engage_then_turn_of(&mut state, STRIKER);
    let out = execute(&mut state, Command::Disengage { actor: STRIKER.into(), extra: false }).unwrap();
    assert!(lines(&out)[0].contains("Disengage"), "{:?}", lines(&out));
    assert!(state.combatants.iter().find(|c| c.id == STRIKER).unwrap().action_economy.disengaged);
    let refused = execute(&mut state, move_away(STRIKER, GOBLIN));
    assert!(matches!(&refused, Err(e) if format!("{e:?}").contains("has disengaged")), "{refused:?}");
    let moved = execute(&mut state, Command::Move { actor: STRIKER.into(), target: Some(GOBLIN.into()), band: RangeBand::Near, feet: None, opportunity: vec![] }).unwrap();
    assert!(lines(&moved).iter().all(|l| !l.contains("Opportunity Attack")), "{:?}", lines(&moved));
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    execute(&mut state, Command::Undo).unwrap();
    assert!(!state.combatants.iter().find(|c| c.id == STRIKER).unwrap().action_economy.disengaged);
    assert!(replay(&state).matches);
}

#[test]
fn the_zone_command_and_a_joining_creature_fire_enter_and_undo_and_replay() {
    let mut spec = caster_spec();
    spec.homebrew_spells = vec![crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "guardians", "name": "Guardians", "source": "homebrew", "pasted_source": "Guardians.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["enter"], "spares": "chosen",
            "effect": {"saving_throw": {"ability": "wis", "dc": 30, "half_on_success": false, "no_damage_on_success": false,
                "damage": [{"dice": "3d8", "type": "radiant"}]}}}}],
    }))
    .unwrap()];
    spec.entrants[0].stat_block.actions.push(
        serde_json::from_value(serde_json::json!({"id": "guardians", "name": "Guardians", "effects": [{"cast": {"spell_id": "guardians", "slot_level": 3, "upcast": false}}]})).unwrap(),
    );
    let (mut state, _) = start(spec).unwrap();
    turn_of(&mut state, CASTER);
    execute(&mut state, Command::Action { actor: CASTER.into(), action: "guardians".into(), targets: vec![], slot: Some(3), extra: false, choose: None }).unwrap();
    assert_eq!(state.zones.len(), 1);
    let zone = |creature: &str, enter: bool| Command::Zone { zone: "guardians".into(), creature: creature.into(), enter };
    let hp = |state: &EncounterState| state.combatants.iter().find(|c| c.id == GOBLIN).unwrap().hp;
    let before = hp(&state);
    let out = execute(&mut state, zone(GOBLIN, true)).unwrap();
    let got = lines(&out);
    assert!(got.iter().any(|l| l.contains("goblin-warrior enters the zone")), "{got:?}");
    assert!(hp(&state) < before, "enter fired: {got:?}");
    let out = execute(&mut state, zone(GOBLIN, false)).unwrap();
    assert!(lines(&out).iter().any(|l| l.contains("goblin-warrior leaves the zone")));
    assert!(execute(&mut state, zone(GOBLIN, false)).is_err(), "not a member any more");
    let late = block("fixtures/goblin-warrior.json");
    let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: Some(CASTER.into()) };
    let out = execute(&mut state, add).unwrap();
    let got = lines(&out);
    assert!(got.iter().any(|l| l.contains("enter for goblin-warrior-2")), "a creature added in melee fires enter: {got:?}");
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    assert!(!state.combatants.iter().any(|c| c.id == "goblin-warrior-2"));
    assert!(replay(&state).matches);
}

#[test]
fn escape_ends_the_condition_and_undoes_and_replays() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let actor = state.active_turn.clone().expect("active turn");
    let held = serde_json::json!([{"condition": "restrained", "duration": "permanent", "escape": {"check": "best", "dc": {"fixed": 1}}}]);
    execute(&mut state, Command::Override { path: format!("{actor}.conditions"), value: Some(held), reason: "held".into(), rule: None, standing: false }).unwrap();
    let out = execute(&mut state, Command::Escape { actor: actor.clone(), target: None }).unwrap();
    let got = lines(&out);
    assert!(got.iter().any(|l| l.contains("succeeds to escape restrained")), "{got:?}");
    let me = |state: &EncounterState| state.combatants.iter().find(|c| c.id == actor).unwrap().clone();
    assert!(me(&state).conditions.is_empty());
    assert!(me(&state).action_economy.action_used);
    assert!(replay(&state).matches);
    let refused = execute(&mut state, Command::Escape { actor: actor.clone(), target: None });
    assert!(refused.is_err(), "{refused:?}");
    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(me(&state).conditions.len(), 1);
    assert!(!me(&state).action_economy.action_used);
    assert!(replay(&state).matches);
}

#[test]
fn ask_mode_holds_the_move_on_a_pc_reactors_dice() {
    let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
    engage_then_turn_of(&mut state, GOBLIN);
    let before = state.combatants.clone();
    let asked = execute(&mut state, move_away(GOBLIN, STRIKER)).unwrap();
    let prompt = asked.pending.clone().expect("dice prompt");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str(), prompt.sides), ("dice", STRIKER, Some(20)));
    assert_eq!(serde_json::to_value(&state.combatants).unwrap(), serde_json::to_value(&before).unwrap());

    let mut answered = vec![];
    while let Some(p) = state.pending.clone() {
        let out = execute(&mut state, Command::Respond { values: vec![p.sides.unwrap(); p.remaining as usize], decline: false, take: None }).unwrap();
        answered.extend(lines(&out));
    }
    assert!(answered.contains(&"OPPORTUNITY ATTACK standard-striker-03 on goblin-warrior (reaction)".to_string()), "{answered:?}");
    assert!(answered.iter().any(|l| l.contains("attacks") && l.contains("(player dice)")), "{answered:?}");
    assert!(state.combatants.iter().find(|c| c.id == STRIKER).unwrap().action_economy.reaction_used);
    assert!(replay(&state).matches);
}

#[test]
fn pending_dice_prompt_gates_commands() {
    let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
    if state.active_turn.as_deref() != Some("standard-striker-03") {
        execute(&mut state, Command::end_turn()).unwrap();
    }
    let asked = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    let prompt = asked.pending.clone().expect("dice prompt");
    assert_eq!(prompt.kind, "dice");
    assert!(asked.events[0].line.starts_with("PROMPT "));
    assert!(matches!(execute(&mut state, Command::end_turn()), Err(LiveError::Pending(_))));
    assert!(matches!(
        execute(&mut state, Command::Respond { values: vec![1; prompt.remaining as usize + 1], decline: false, take: None }),
        Err(LiveError::Invalid(_))
    ));

    let mut answered = vec![];
    while let Some(p) = state.pending.clone() {
        let face = p.sides.unwrap();
        let out = execute(&mut state, Command::Respond { values: vec![face; p.remaining as usize], decline: false, take: None }).unwrap();
        answered.extend(lines(&out));
    }
    assert!(answered.iter().any(|l| l.contains("(player dice)")), "{answered:?}");
    execute(&mut state, Command::end_turn()).unwrap();
    let report = replay(&state);
    let names: Vec<_> = state.command_history.iter().map(|r| (r.name.clone(), r.args.clone())).collect();
    assert!(report.matches, "{report:?} {names:?}");
}

#[test]
fn public_view_hides_monster_numbers() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    execute(
        &mut state,
        Command::Override {
            path: "goblin-warrior.hp".into(),
            value: Some(Value::from(5)),
            reason: "earlier fight".into(),
            rule: None,
            standing: false,
        },
    )
    .unwrap();
    let public = crate::digest::digest(&state, true);
    let goblin = public["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "goblin-warrior").unwrap();
    assert_eq!(goblin["wounded"], "bloodied");
    assert!(goblin.get("hp").is_none());
    assert!(goblin.get("ac").is_some());
    let pc = public["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "standard-striker-03").unwrap();
    assert_eq!(pc["hp"], 28);

    let text = crate::log::render_public(&state.log);
    assert!(text.contains("OVERRIDE goblin-warrior.hp (reason: earlier fight)"), "{text}");
    assert!(!text.contains("= 5"), "{text}");
    assert!(crate::log::render(&state.log).contains("goblin-warrior.hp = 5"));
}

#[test]
fn an_escape_is_stored_under_the_key_its_target_names() {
    for (stored, target) in [
        (serde_json::json!({"command": "escape", "actor": "a"}), None),
        (serde_json::json!({"command": "escape", "actor": "a", "condition": "restrained"}), Some(crate::engine::EscapeTarget::Condition(crate::stat_block::Condition::Restrained))),
        (serde_json::json!({"command": "escape", "actor": "a", "ability": "force"}), Some(crate::engine::EscapeTarget::Ability("force".into()))),
    ] {
        let command = Command::Escape { actor: "a".into(), target };
        assert_eq!(serde_json::to_value(&command).unwrap(), stored);
        let read: Command = serde_json::from_value(stored.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), stored);
    }
}

#[test]
fn an_escape_with_an_unknown_condition_or_both_keys_is_refused() {
    for bad in [
        serde_json::json!({"command": "escape", "actor": "a", "condition": "bogus"}),
        serde_json::json!({"command": "escape", "actor": "a", "condition": "restrained", "ability": "force"}),
    ] {
        assert!(serde_json::from_value::<Command>(bad.clone()).is_err(), "{bad}");
    }
}
