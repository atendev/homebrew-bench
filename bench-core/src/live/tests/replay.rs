use super::*;

/// The goblin and the striker each carry a "toughen" action that grants 7 temporary HP.
fn temp_hp_spec() -> StartSpec {
    let mut spec = spec(PcDice::Engine);
    for entrant in &mut spec.entrants {
        let toughen = serde_json::json!({"id": "toughen", "name": "Toughen", "effects": [{"temp_hp": {"dice": "1d1", "modifier": 6}}]});
        entrant.stat_block.actions.push(serde_json::from_value(toughen).unwrap());
    }
    spec
}

/// `actor` takes "toughen" on its own turn, ending turns until it comes up.
fn toughen(state: &mut EncounterState, actor: &str) -> Outcome {
    while state.active_turn.as_deref() != Some(actor) {
        execute(state, Command::end_turn()).unwrap();
    }
    execute(state, Command::Action { actor: actor.into(), action: "toughen".into(), targets: vec![], slot: None, extra: false, choose: None }).unwrap()
}

#[test]
fn public_view_hides_monster_temp_hp_amounts() {
    let (mut state, _) = start(temp_hp_spec()).unwrap();
    let monster = toughen(&mut state, "goblin-warrior");
    let pc = toughen(&mut state, "standard-striker-03");
    assert!(lines(&monster).contains(&"goblin-warrior gains 7 temporary HP".to_string()), "{:?}", lines(&monster));
    assert!(lines(&pc).contains(&"standard-striker-03 gains 7 temporary HP".to_string()), "{:?}", lines(&pc));
    let public = crate::log::render_public(&state.log);
    assert!(public.contains("goblin-warrior gains temporary HP"), "{public}");
    assert!(!public.contains("goblin-warrior gains 7 temporary HP"), "{public}");
    assert!(public.contains("standard-striker-03 gains 7 temporary HP"), "{public}");
}

#[test]
fn undo_restores_the_dice_stream() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let first = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    let undone = execute(&mut state, Command::Undo).unwrap();
    assert!(undone.events[0].line.starts_with("UNDO reverts entry [1] (action)"), "{:?}", lines(&undone));
    let again = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    assert_eq!(lines(&first), lines(&again));
    assert_eq!(state.command_history.len(), 3);
    assert!(replay(&state).matches);
}

#[test]
fn replay_matches_and_finds_divergence() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    execute(&mut state, Command::end_turn()).unwrap();
    execute(
        &mut state,
        Command::Override {
            path: "goblin-warrior.hp".into(),
            value: Some(Value::from(3)),
            reason: "test".into(),
            rule: None,
            standing: false,
        },
    )
    .unwrap();
    execute(&mut state, Command::Roll { expression: "1d6".into(), reason: "luck".into(), rule: None }).unwrap();
    let report = replay(&state);
    assert!(report.matches, "{report:?}");
    assert_eq!(report.commands, 4);

    state.command_history[1].state_hash = "bogus".into();
    assert_eq!(replay(&state).first_divergence, Some(1));
}

#[test]
fn a_commands_outcome_pairs_each_event_with_its_line() {
    let (mut state, _) = start(temp_hp_spec()).unwrap();
    let outcome = toughen(&mut state, "goblin-warrior");
    let temp = outcome.events.iter().find(|e| e.event.kind == "temp_hp").expect("a temp_hp event");
    assert_eq!(temp.line, "goblin-warrior gains 7 temporary HP");
}
