use super::*;

#[test]
fn ask_mode_prompts_for_pc_initiative_before_round_one() {
    let striker = block("party/standard/standard-striker-03.json");
    let (mut state, started) = start(spec(PcDice::Ask)).unwrap();
    let prompt = started.pending.clone().expect("initiative prompt");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str(), prompt.sides, prompt.remaining), ("dice", "standard-striker-03", Some(20), 1));
    assert!(lines(&started).iter().any(|l| l.starts_with("PROMPT ")), "{:?}", lines(&started));
    assert_eq!((state.round, state.active_turn.clone()), (0, None));
    assert!(matches!(execute(&mut state, Command::end_turn()), Err(LiveError::Pending(_))));

    let answered = execute(&mut state, Command::Respond { values: vec![17], decline: false, take: None }).unwrap();
    assert!(state.pending.is_none());
    assert_eq!(state.initiative_rolls["standard-striker-03"], 17 + striker.initiative);
    assert_eq!(state.round, 1);
    assert!(state.active_turn.is_some());
    assert!(lines(&answered).iter().any(|l| l.contains("answered 17 (player dice)")), "{:?}", lines(&answered));
    let rolled = format!("standard-striker-03 rolled {} (player dice)", 17 + striker.initiative);
    assert!(lines(&answered).contains(&rolled), "{:?}", lines(&answered));
    assert!(replay(&state).matches);

    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), Some(prompt.id));
}

#[test]
fn surprised_pc_enters_both_initiative_dice_and_keeps_the_lower() {
    let striker = block("party/standard/standard-striker-03.json");
    let mut surprised = spec(PcDice::Ask);
    surprised.surprised = vec!["standard-striker-03".into()];
    let (mut state, started) = start(surprised).unwrap();
    assert_eq!(started.pending.as_ref().map(|p| p.remaining), Some(2));
    execute(&mut state, Command::Respond { values: vec![15, 4], decline: false, take: None }).unwrap();
    assert_eq!(state.initiative_rolls["standard-striker-03"], 4 + striker.initiative);
    assert!(replay(&state).matches);
}

#[test]
fn repeated_standing_override_replaces_the_assumption() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    for hp in [5, 3] {
        execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.hp".into(),
                value: Some(Value::from(hp)),
                reason: format!("hp {hp}"),
                rule: None,
                standing: true,
            },
        )
        .unwrap();
    }
    assert_eq!(state.standing_assumptions.len(), 1);
    assert_eq!(state.standing_assumptions[0].value, Value::from(3));
    let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    assert!(lines(&fought).iter().all(|l| l.ends_with(" [standing assumption: goblin-warrior.hp]")), "{:?}", lines(&fought));
}

#[test]
fn declined_pc_initiative_is_not_marked_as_player_dice() {
    let mut two = spec(PcDice::Ask);
    let striker = two.entrants[0].clone();
    two.entrants.insert(1, striker);
    let (mut state, started) = start(two).unwrap();
    assert_eq!(started.pending.as_ref().map(|p| p.actor_id.as_str()), Some("standard-striker-03-1"));
    execute(&mut state, Command::Respond { values: vec![12], decline: false, take: None }).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.actor_id.as_str()), Some("standard-striker-03-2"));
    let declined = execute(&mut state, Command::Respond { values: vec![], decline: true, take: None }).unwrap();
    let line = |id: &str| lines(&declined).into_iter().find(|l| l.starts_with(&format!("{id} rolled "))).expect(id);
    assert!(line("standard-striker-03-1").ends_with("(player dice)"), "{:?}", lines(&declined));
    assert!(!line("standard-striker-03-2").contains("(player dice)"), "{:?}", lines(&declined));
}

#[test]
fn declined_damage_after_an_entered_attack_roll_is_not_marked() {
    let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
    if state.active_turn.as_deref() != Some("standard-striker-03") {
        execute(&mut state, Command::end_turn()).unwrap();
    }
    let asked = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    let d20s = asked.pending.expect("attack roll prompt").remaining as usize;
    let hit = execute(&mut state, Command::Respond { values: vec![20; d20s], decline: false, take: None }).unwrap();
    assert_eq!(hit.pending.as_ref().map(|p| p.kind.as_str()), Some("dice"), "{:?}", lines(&hit));
    let resolved = lines(&execute(&mut state, Command::Respond { values: vec![], decline: true, take: None }).unwrap());
    let attack_line = resolved.iter().find(|l| l.contains(" attacks ")).expect("attack line");
    assert!(attack_line.ends_with("(player dice)"), "{resolved:?}");
    let damage_line = resolved.iter().find(|l| l.starts_with("goblin-warrior takes ")).expect("damage line");
    assert!(!damage_line.contains("(player dice)"), "{resolved:?}");
}

#[test]
fn grouped_ask_initiative_marks_every_pc_sharing_the_roll() {
    let mut grouped = spec(PcDice::Ask);
    let striker = grouped.entrants[0].clone();
    grouped.entrants.insert(1, striker);
    grouped.individual_initiative = false;
    let (mut state, started) = start(grouped).unwrap();
    assert_eq!(started.pending.as_ref().map(|p| p.remaining), Some(1));
    let answered = lines(&execute(&mut state, Command::Respond { values: vec![13], decline: false, take: None }).unwrap());
    assert!(state.pending.is_none());
    for id in ["standard-striker-03-1", "standard-striker-03-2"] {
        let line = answered.iter().find(|l| l.starts_with(&format!("{id} rolled "))).expect(id);
        assert!(line.ends_with("(player dice)"), "{answered:?}");
    }
    let goblin = answered.iter().find(|l| l.starts_with("goblin-warrior rolled ")).unwrap();
    assert!(!goblin.contains("(player dice)"), "{answered:?}");
}

#[test]
fn plain_override_clears_a_standing_assumption_on_the_same_path() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    for standing in [true, false] {
        execute(
            &mut state,
            Command::Override {
                path: "goblin-warrior.hp".into(),
                value: Some(Value::from(5)),
                reason: "t".into(),
                rule: None,
                standing,
            },
        )
        .unwrap();
    }
    assert!(state.standing_assumptions.is_empty());
    let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    assert!(!lines(&fought).iter().any(|l| l.contains("standing assumption")), "{:?}", lines(&fought));
}

#[test]
fn ask_mode_prompts_for_an_added_pc_initiative() {
    let striker = block("party/standard/standard-striker-03.json");
    let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
    let add = |block: &StatBlock, side: &str| Command::Add {
        stat_block: Box::new(block.clone()),
        side: side.into(),
        band: None,
        engaged_with: None,
    };
    let goblin = block("fixtures/goblin-warrior.json");
    assert!(execute(&mut state, add(&goblin, "monsters")).unwrap().pending.is_none());

    let asked = execute(&mut state, add(&striker, PARTY_SIDE)).unwrap();
    let prompt = asked.pending.expect("initiative prompt for the added PC");
    assert_eq!((prompt.sides, prompt.remaining), (Some(20), 1));
    assert!(!state.combatants.iter().any(|c| c.id == "standard-striker-03-2"));
    assert!(matches!(execute(&mut state, Command::end_turn()), Err(LiveError::Pending(_))));

    let added = lines(&execute(&mut state, Command::Respond { values: vec![14], decline: false, take: None }).unwrap());
    assert_eq!(state.initiative_rolls["standard-striker-03-2"], 14 + striker.initiative);
    let line = added.iter().find(|l| l.starts_with("ADD standard-striker-03-2 ")).expect("add line");
    assert!(line.ends_with("(player dice)"), "{added:?}");
    assert!(replay(&state).matches);

    execute(&mut state, Command::Undo).unwrap();
    assert!(state.pending.is_some());
    let declined = lines(&execute(&mut state, Command::Respond { values: vec![], decline: true, take: None }).unwrap());
    let line = declined.iter().find(|l| l.starts_with("ADD standard-striker-03-2 ")).expect("add line");
    assert!(!line.contains("(player dice)"), "{declined:?}");
}

#[test]
fn engine_mode_rolls_pc_initiative_without_a_prompt() {
    let (state, started) = start(spec(PcDice::Engine)).unwrap();
    assert!(started.pending.is_none());
    assert_eq!(state.round, 1);
    assert_eq!(state.initiative_order.len(), 2);
}

#[test]
fn standing_override_records_an_assumption_and_tags_affected_lines() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let set = execute(
        &mut state,
        Command::Override {
            path: "goblin-warrior.hp".into(),
            value: Some(Value::from(5)),
            reason: "wounded scout".into(),
            rule: None,
            standing: true,
        },
    )
    .unwrap();
    assert_eq!(state.standing_assumptions.len(), 1);
    assert_eq!(state.standing_assumptions[0].path, "goblin-warrior.hp");
    assert_eq!(state.standing_assumptions[0].value, Value::from(5));
    assert_eq!(state.standing_assumptions[0].reason, "wounded scout");
    assert!(lines(&set)[0].ends_with("(reason: wounded scout) [standing assumption]"), "{:?}", lines(&set));

    let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    assert!(
        lines(&fought).iter().all(|l| l.ends_with(" [standing assumption: goblin-warrior.hp]")),
        "{:?}",
        lines(&fought)
    );
    let public = crate::log::render_public(&state.log);
    assert!(public.contains("OVERRIDE goblin-warrior.hp (reason: wounded scout) [standing assumption]"), "{public}");
    assert!(!public.contains("hp = 5"), "{public}");
    assert!(crate::log::render(&state.log).contains("OVERRIDE goblin-warrior.hp = 5"));
    assert!(replay(&state).matches);

    execute(&mut state, Command::Undo).unwrap();
    execute(&mut state, Command::Undo).unwrap();
    assert!(state.standing_assumptions.is_empty());
}

#[test]
fn public_view_keeps_the_assumption_tag_on_monster_damage() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    execute(
        &mut state,
        Command::Override {
            path: "goblin-warrior.max_hp".into(),
            value: Some(Value::from(100)),
            reason: "elite".into(),
            rule: None,
            standing: true,
        },
    )
    .unwrap();
    let damage = |state: &EncounterState| {
        crate::log::render_public(&state.log).lines().find(|l| l.contains("goblin-warrior takes damage (")).map(str::to_string)
    };
    for _ in 0..20 {
        if damage(&state).is_some() {
            break;
        }
        if state.active_turn.as_deref() == Some("standard-striker-03") {
            let cmd = attack(&state);
            execute(&mut state, cmd).unwrap();
        }
        execute(&mut state, Command::end_turn()).unwrap();
    }
    let line = damage(&state).expect("the striker hits the goblin within ten rounds");
    assert!(line.ends_with(" [standing assumption: goblin-warrior.max_hp]"), "{line}");
    let full = crate::log::render(&state.log);
    assert!(full.lines().any(|l| l.contains("goblin-warrior takes ") && l.ends_with(" damage [standing assumption: goblin-warrior.max_hp]")), "{full}");
}

#[test]
fn plain_override_sets_no_assumption() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let set = execute(
        &mut state,
        Command::Override { path: "goblin-warrior.hp".into(), value: Some(Value::from(5)), reason: "t".into(), rule: None, standing: false },
    )
    .unwrap();
    assert!(state.standing_assumptions.is_empty());
    assert!(!lines(&set)[0].contains("standing assumption"));
    let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    assert!(!lines(&fought).iter().any(|l| l.contains("standing assumption")));
}

#[test]
fn stat_block_assumption_tags_every_combatant_using_the_block() {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    execute(
        &mut state,
        Command::Override {
            path: "stat_blocks.goblin-warrior.stat_block.armor_class".into(),
            value: Some(serde_json::json!([{ "value": 30 }])),
            reason: "shield wall".into(),
            rule: None,
            standing: true,
        },
    )
    .unwrap();
    let fought = { let cmd = attack(&state); execute(&mut state, cmd) }.unwrap();
    let tag = " [standing assumption: stat_blocks.goblin-warrior.stat_block.armor_class]";
    assert!(lines(&fought).iter().all(|l| l.ends_with(tag)), "{:?}", lines(&fought));
}
