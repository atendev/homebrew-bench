use super::*;

#[test]
fn public_view_hides_monster_temp_hp_amounts() {
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    let gained = |target: &str| EngineEvent {
        kind: "temp_hp".into(),
        message: format!("{target} gains 7 temporary HP"),
        actor_id: Some(target.into()),
        target_id: Some(target.into()),
        roll: None,
        total: None,
        damage: None,
        player_dice: false,
        ..Default::default()
    };
    let monster = event_line(&state, &gained("goblin-warrior"));
    assert_eq!(monster, LogLine::replaced("goblin-warrior gains 7 temporary HP", "goblin-warrior gains temporary HP"));
    let pc = event_line(&state, &gained("standard-striker-03"));
    assert_eq!(pc, LogLine::same("standard-striker-03 gains 7 temporary HP"));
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
fn push_events_adds_each_event_with_its_line() {
    let (state, _) = start(spec(PcDice::Engine)).unwrap();
    let gained = |target: &str| EngineEvent {
        kind: "temp_hp".into(),
        message: format!("{target} gains 7 temporary HP"),
        actor_id: Some(target.into()),
        target_id: Some(target.into()),
        roll: None,
        total: None,
        damage: None,
        player_dice: false,
        ..Default::default()
    };
    let mut applied = Applied::none();
    applied.push_events(&state, vec![gained("goblin-warrior"), gained("standard-striker-03")]);
    let texts: Vec<_> = applied.items.iter().map(|(_, line)| line.clone()).collect();
    assert_eq!(
        texts,
        vec![
            LogLine::replaced("goblin-warrior gains 7 temporary HP", "goblin-warrior gains temporary HP"),
            LogLine::same("standard-striker-03 gains 7 temporary HP"),
        ]
    );
    assert_eq!(applied.items[0].0.kind, "temp_hp");
}
