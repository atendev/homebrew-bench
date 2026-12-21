use super::*;

/// A party fight with a wolf of the striker's, summoned by `conjure`.
fn with_a_wolf(command: crate::summon::SummonCommand) -> EncounterState {
    let (mut state, _) = start(spec(PcDice::Engine)).unwrap();
    let mut wolf = state.combatants.iter().find(|c| c.id == "goblin-warrior").unwrap().clone();
    wolf.id = "wolf".into();
    wolf.name = "Wolf".into();
    wolf.side_id = PARTY_SIDE.into();
    wolf.summon = Some(crate::encounter::SummonLink { summoner: "standard-striker-03".into(), spell_id: "conjure".into(), command, commanded: false });
    state.combatants.push(wolf);
    state.initiative_order.push("wolf".into());
    state.initiative_rolls.insert("wolf".into(), 1);
    state
}

#[test]
fn the_digest_shows_who_a_summon_belongs_to() {
    let state = with_a_wolf(crate::summon::SummonCommand::BonusAction);
    for view in [crate::digest::digest(&state, false), crate::digest::digest(&state, true)] {
        let wolf = view["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "wolf").unwrap().clone();
        assert_eq!(wolf["summoner"], "standard-striker-03");
        assert_eq!(wolf["summon_spell"], "conjure");
        assert_eq!(wolf["summon_command"], "bonus_action");
        assert_eq!(wolf["commanded"], false);
        let striker = view["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "standard-striker-03").unwrap().clone();
        assert!(striker.get("summoner").is_none());
    }
}

#[test]
fn removing_a_summoner_live_vanishes_its_summons() {
    let mut state = with_a_wolf(crate::summon::SummonCommand::Free);
    let outcome = execute(&mut state, Command::Remove { id: "standard-striker-03".into(), reason: "leaves".into() }).unwrap();
    assert!(lines(&outcome).iter().any(|l| l.contains("wolf vanishes")), "{:?}", lines(&outcome));
    assert_eq!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().end_state, EndState::Vanished);
}

#[test]
fn live_refuses_an_uncommanded_summon_any_action_but_dodge() {
    let mut state = with_a_wolf(crate::summon::SummonCommand::BonusAction);
    state.active_turn = Some("wolf".into());
    let action = |id: &str| Command::Action { actor: "wolf".into(), action: id.into(), targets: vec!["goblin-warrior".into()], slot: None, extra: false, choose: None };
    let name = state.combatants.iter().find(|c| c.id == "wolf").unwrap().stat_block_id.clone();
    let refused = state.stat_blocks.iter().find(|s| s.id == name).unwrap().stat_block.actions[0].id.clone();
    let err = execute(&mut state, action(&refused)).unwrap_err();
    assert!(err.to_string().contains("command first or Dodge"), "{err}");
    assert!(execute(&mut state, action("dodge")).is_ok());
}
