use super::*;

fn step_to(actor: &str, band: RangeBand, target: Option<&str>) -> Command {
    Command::Move { actor: actor.into(), target: target.map(Into::into), band, feet: None, opportunity: vec![] }
}

fn window(state: &EncounterState) -> ReactionWindow {
    let held: Held = serde_json::from_value(state.pending.as_ref().expect("prompt").metadata.clone()).unwrap();
    held.window.expect("reaction window")
}

/// An ogre's greatclub hit that Shield would turn into a miss, held on its prompt.
fn ogre_hits_the_caster() -> (EncounterState, i32) {
    for seed in 1..300 {
        let (mut state, _) = start(reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/ogre.json", "monsters")], seed, PcDice::Engine)).unwrap();
        turn_of(&mut state, "ogre");
        execute(&mut state, step_to("ogre", RangeBand::Engaged, Some(CASTER))).unwrap();
        execute(&mut state, swing("ogre", "greatclub", CASTER)).unwrap();
        if state.pending.is_none() {
            continue;
        }
        let WindowTrigger::Hit { total, critical, .. } = window(&state).trigger else { panic!("hit window") };
        if !critical && total < 17 {
            return (state, total);
        }
    }
    panic!("no seed");
}

#[test]
fn a_hit_holds_the_action_on_a_reaction_prompt_and_take_answers_it() {
    let (mut state, total) = ogre_hits_the_caster();
    let prompt = state.pending.clone().unwrap();
    assert_eq!(prompt.kind, "reaction");
    assert_eq!(prompt.actor_id, CASTER);
    assert!(prompt.id.starts_with("reaction-"), "{}", prompt.id);
    assert!(prompt.message.starts_with(CASTER) && prompt.message.contains("hit by ogre") && prompt.message.contains(&format!("attack {total} vs AC 12")) && prompt.message.ends_with("take shield?"), "{}", prompt.message);
    assert_eq!(state.log.last().unwrap().lines[0].text, format!("PROMPT {}", prompt.message));
    let hp = state.combatants.iter().find(|c| c.id == CASTER).unwrap().max_hp;

    let taken = execute(&mut state, take("")).unwrap();
    assert_eq!(state.command_history.last().unwrap().args["take"], "shield");
    let lines = lines(&taken);
    assert_eq!(lines[0], format!("PROMPT {} answered: takes Shield", prompt.message));
    assert!(lines.contains(&format!("REACTION {CASTER}: Shield (hit by ogre)")), "{lines:?}");
    assert!(lines.iter().any(|l| l.ends_with("vs AC 17 (miss) after Shield")), "{lines:?}");
    let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
    assert_eq!(caster.hp, hp);
    assert!(caster.action_economy.reaction_used);
    assert!(state.pending.is_none());
    assert!(replay(&state).matches);

    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), Some(prompt.id.clone()));
    let declined = execute(&mut state, decline()).unwrap();
    assert_eq!(lines_of(&declined)[0], format!("PROMPT {} declined", prompt.message));
    assert!(state.combatants.iter().find(|c| c.id == CASTER).unwrap().hp < hp);
    assert!(replay(&state).matches);
    let public = crate::log::render_public(&state.log);
    assert!(public.contains(&format!("PROMPT {} declined", prompt.message)), "a PC's window stays public: {public}");
}

#[test]
fn a_reaction_prompt_refuses_dice_bad_ids_and_mixed_answers() {
    let (mut state, _) = ogre_hits_the_caster();
    let refused = |state: &mut EncounterState, cmd: Command| match execute(state, cmd) {
        Err(LiveError::Invalid(why)) => why,
        other => panic!("{other:?}"),
    };
    assert!(refused(&mut state, Command::Respond { values: vec![3], decline: false, take: None }).contains("not dice faces"));
    assert!(refused(&mut state, take("parry")).contains("parry is not on offer; the options are shield"));
    assert!(refused(&mut state, Command::Respond { values: vec![], decline: true, take: Some("shield".into()) }).contains("not both"));
    assert!(refused(&mut state, Command::Respond { values: vec![], decline: false, take: None }).contains("--take"));
    assert_eq!(state.pending.as_ref().unwrap().kind, "reaction");
}

#[test]
fn take_on_a_dice_prompt_is_refused() {
    let (mut state, _) = start(spec(PcDice::Ask)).unwrap();
    assert_eq!(state.pending.as_ref().unwrap().kind, "dice");
    assert!(matches!(execute(&mut state, take("")), Err(LiveError::Invalid(why)) if why.contains("asks for dice")));
}

#[test]
fn opportunity_windows_ask_each_reactor_in_initiative_order_and_nest_shield() {
    let goblin = "fixtures/goblin-warrior.json";
    for seed in 1..300 {
        let (mut state, _) = start(reaction_spec(&[(CASTER_FILE, PARTY_SIDE), (goblin, "monsters"), (goblin, "monsters")], seed, PcDice::Engine)).unwrap();
        turn_of(&mut state, CASTER);
        for g in ["goblin-warrior-1", "goblin-warrior-2"] {
            execute(&mut state, step_to(CASTER, RangeBand::Engaged, Some(g))).unwrap();
        }
        let order: Vec<String> = state.initiative_order.iter().filter(|id| id.starts_with("goblin")).cloned().collect();
        let asked = execute(&mut state, step_to(CASTER, RangeBand::Near, None)).unwrap();
        let first = state.pending.clone().expect("first window");
        assert_eq!(first.actor_id, order[0]);
        assert!(first.message.starts_with(order[0].as_str()) && first.message.contains(&format!("Opportunity Attack on {CASTER}")) && first.message.contains("scimitar"), "{}", first.message);
        assert_eq!(lines(&asked), [format!("PROMPT {}", first.message)]);
        let second = execute(&mut state, take("")).unwrap();
        let next = state.pending.clone().expect("second window");
        assert_eq!(next.actor_id, order[1]);
        assert_ne!(next.id, first.id);
        assert!(lines(&second).iter().all(|l| !l.starts_with("OPPORTUNITY ATTACK")), "asked before any attack: {:?}", lines(&second));
        assert!(crate::digest::digest(&state, true)["pending"].is_null(), "a monster's open window stays private");
        assert_eq!(crate::digest::digest(&state, false)["pending"]["kind"], "reaction");
        let declined_from = state.log.len();
        let resolved = execute(&mut state, decline()).unwrap();
        let Some(shield) = state.pending.clone() else { continue };
        assert_eq!((shield.kind.as_str(), shield.actor_id.as_str()), ("reaction", CASTER), "{:?}", lines(&resolved));
        let nested = execute(&mut state, take("shield")).unwrap();
        let nested = lines(&nested);
        assert_eq!(nested.iter().filter(|l| l.starts_with("OPPORTUNITY ATTACK")).count(), 1, "{nested:?}");
        assert!(nested.contains(&format!("REACTION {CASTER}: Shield (hit by {})", order[0])), "{nested:?}");
        assert!(nested.iter().any(|l| l == &format!("{CASTER} moves to near")), "{nested:?}");
        let declined = state.combatants.iter().find(|c| c.id == order[1]).unwrap();
        assert!(!declined.action_economy.reaction_used);
        assert!(replay(&state).matches, "{:?}", replay(&state));

        let public = crate::log::render_public(&state.log);
        assert!(public.contains(&format!("PROMPT {} answered: takes Scimitar", first.message)), "{public}");
        assert!(!public.contains(&next.message), "a declined monster window stays private: {public}");
        let after_decline = crate::log::render_public(&state.log[declined_from..]);
        assert!(!after_decline.contains(&order[1]), "nothing about the declined reactor: {after_decline}");
        assert!(crate::log::render(&state.log).contains(&format!("PROMPT {} declined", next.message)));

        execute(&mut state, Command::Undo).unwrap();
        assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), Some(shield.id));
        assert!(replay(&state).matches);
        return;
    }
    panic!("no seed where the first goblin hits");
}

#[test]
fn a_legendary_hit_holds_the_end_turn_on_shield_and_ticks_durations_once() {
    let mut ogre = block("fixtures/ogre.json");
    let mut club = ogre.actions[0].clone();
    club.id = "club".into();
    ogre.legendary_actions.push(club);
    ogre.legendary_uses_per_round = 1;
    for seed in 1..300 {
        let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE)], seed, PcDice::Engine);
        spec.entrants.push(Entrant { stat_block: ogre.clone(), side: "monsters".into(), band: RangeBand::Near });
        let (mut state, _) = start(spec).unwrap();
        turn_of(&mut state, CASTER);
        let round = state.round;
        let ending = Command::EndTurn { legendary: vec![LegendaryUse { holder_id: "ogre".into(), action_id: "club".into(), target_ids: vec![CASTER.into()] }] };
        execute(&mut state, ending).unwrap();
        let Some(prompt) = state.pending.clone() else { continue };
        assert_eq!(prompt.kind, "reaction");
        assert_eq!(state.active_turn.as_deref(), Some(CASTER), "the end-turn is held");
        let answered = lines(&execute(&mut state, take("shield")).unwrap());
        assert_eq!(answered.iter().filter(|l| l.ends_with("ends its turn")).count(), 1, "{answered:?}");
        assert_eq!(state.active_turn.as_deref(), Some("ogre"));
        assert!(state.round == round || state.round == round + 1);
        let shield = state.active_modifiers.iter().find(|m| m.source.as_deref() == Some(CASTER)).expect("shield");
        assert!(matches!(shield.remaining, crate::effect::Duration::Rounds(1)));
        assert!(replay(&state).matches);
        return;
    }
    panic!("no seed hit");
}

fn striker_vs_knight(seed: u64) -> EncounterState {
    let (mut state, _) = start(reaction_spec(&[("party/standard/standard-striker-03.json", PARTY_SIDE), ("fixtures/knight.json", "monsters")], seed, PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
    while state.active_turn.as_deref() != Some("standard-striker-03") {
        execute(&mut state, Command::end_turn()).unwrap();
        while state.pending.is_some() {
            execute(&mut state, decline()).unwrap();
        }
    }
    state
}

#[test]
fn ask_mode_interleaves_dice_and_a_monster_parry_window_keeping_the_faces() {
    let mut state = striker_vs_knight(1);
    let attack = execute(&mut state, swing("standard-striker-03", "shortsword", "knight")).unwrap();
    assert_eq!(state.pending.as_ref().unwrap().kind, "dice", "{:?}", lines(&attack));
    execute(&mut state, Command::Respond { values: vec![19], decline: false, take: None }).unwrap();
    let parry = state.pending.clone().expect("parry window");
    assert_eq!((parry.kind.as_str(), parry.actor_id.as_str()), ("reaction", "knight"));
    assert!(parry.message.starts_with("knight: hit by standard-striker-03"), "{}", parry.message);
    let taken = execute(&mut state, take("parry")).unwrap();
    let mut all = lines(&taken);
    while let Some(p) = state.pending.clone() {
        assert_eq!(p.kind, "dice");
        all.extend(lines(&execute(&mut state, Command::Respond { values: vec![1; p.remaining as usize], decline: false, take: None }).unwrap()));
    }
    let attack = all.iter().find(|l| l.contains("attacks Knight")).expect("attack line");
    assert!(attack.contains("[d20 19] (player dice)"), "{all:?}");
    assert!(all.iter().any(|l| l.contains("after Parry")), "{all:?}");
    assert!(replay(&state).matches);
}

#[test]
fn a_declined_dice_prompt_stays_engine_filled_through_a_reaction_window() {
    for seed in 1..300 {
        let mut state = striker_vs_knight(seed);
        execute(&mut state, swing("standard-striker-03", "shortsword", "knight")).unwrap();
        execute(&mut state, decline()).unwrap();
        let Some(parry) = state.pending.clone() else { continue };
        assert_eq!(parry.kind, "reaction");
        assert_eq!(parry.metadata["engine_fills_rest"], true);
        execute(&mut state, decline()).unwrap();
        assert!(state.pending.is_none(), "the declined dice are not asked again: {:?}", state.pending);
        assert!(replay(&state).matches);
        return;
    }
    panic!("no seed hit");
}

#[test]
fn a_dice_prompt_holds_only_the_request_and_faces_and_old_ones_still_load() {
    let (state, _) = start(spec(PcDice::Ask)).unwrap();
    let metadata = state.pending.unwrap().metadata;
    let keys: Vec<&String> = metadata.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["faces", "request"]);
    let old: Held = serde_json::from_value(serde_json::json!({"request": "end_turn", "faces": [3]})).unwrap();
    assert!(matches!(old.request, super::super::prompt::Request::Step(StepRequest::EndTurn { .. })) && old.faces == [3] && !old.engine_fills_rest);
    let bare = serde_json::json!({"command": "respond", "values": [4]});
    let cmd: Command = serde_json::from_value(bare.clone()).unwrap();
    assert!(matches!(&cmd, Command::Respond { take: None, .. }));
    assert_eq!(serde_json::to_value(&cmd).unwrap(), serde_json::json!({"command": "respond", "values": [4], "decline": false}));
}
