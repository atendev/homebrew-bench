use super::*;

/// An assassin engaged with a level 5 defender on its own turn.
fn engaged_assassin() -> EncounterState {
    let mut assassin = fixture("assassin");
    assassin.bonus_actions.iter_mut().for_each(|a| a.agent_clauses.clear());
    let defender = standard_party().unwrap()[&5][0].clone();
    let entrants = vec![
        Entrant { stat_block: assassin, side: MONSTER_SIDE.into(), band: RangeBand::Near },
        Entrant { stat_block: defender, side: PARTY_SIDE.into(), band: RangeBand::Near },
    ];
    let start = StartSpec {
        id: "t".into(),
        origin_directory: String::new(),
        entrants,
        seed: 1,
        surprised: vec![],
        individual_initiative: true,
        settings: EncounterSettings::current(),
        homebrew_spells: vec![],
        pre_casts: vec![],
        batch: None,
    };
    let (mut state, _) = live::start(start).unwrap();
    state.reactions.decider = Box::new(PolicyConstants::default());
    let ids: Vec<String> = state.combatants.iter().map(|c| c.id.clone()).collect();
    for (a, b) in [(0, 1), (1, 0)] {
        state.combatants[a].engagement.push(ids[b].clone());
        state.combatants[a].ranges.insert(ids[b].clone(), RangeBand::Engaged);
    }
    state.active_turn = Some(ids[0].clone());
    state
}

#[test]
fn the_assassin_disengages_with_cunning_action_before_it_steps_out() {
    let mut state = engaged_assassin();
    let constants = PolicyConstants::default();
    let plan = tactics::choose(&state, "assassin", Section::Action, &constants).unwrap();
    assert_eq!(plan.disengage, Some(tactics::DisengageBy::Bonus("cunning-action".into())), "{}", plan.reason);
    assert!(plan.reason.contains("steps out of melee, cunning-action avoids"), "{}", plan.reason);
    let events = execute(&mut state, &plan).unwrap();
    assert_eq!(events[0].kind, "disengage");
    assert_eq!(events[0].actor_id.as_deref(), Some("assassin"));
    assert!(events[0].message.contains("Cunning Action"), "{}", events[0].message);
    assert!(events.iter().all(|e| e.kind != "opportunity_attack" && e.kind != "reaction_window"), "{events:?}");
    assert!(tactics::choose(&state, "assassin", Section::Bonus, &constants).is_none(), "the bonus action is spent");
}

#[test]
fn a_disengage_spent_before_a_failed_plan_leaves_a_free_step_out() {
    let mut state = engaged_assassin();
    let constants = PolicyConstants::default();
    let mut plan = tactics::choose(&state, "assassin", Section::Action, &constants).unwrap();
    plan.movement.iter_mut().for_each(|m| m.feet = 0);
    let spent = execute(&mut state, &plan).unwrap_err().spent;
    assert_eq!(spent.len(), 1, "the failed plan still reports the Disengage it spent");
    assert_eq!(spent[0].kind, "disengage");
    let economy = &state.combatants[0].action_economy;
    assert!(economy.disengaged && economy.bonus_action_used);
    let retry = tactics::choose(&state, "assassin", Section::Action, &constants).unwrap();
    assert_eq!(retry.disengage, None);
    assert!(!retry.movement.is_empty() && !retry.reason.contains("opportunity damage"), "{}", retry.reason);
    assert!(execute(&mut state, &retry).is_ok());
}


#[test]
fn a_restrained_creature_with_nothing_in_reach_spends_its_action_to_escape() {
    let mut state = engaged_assassin();
    let block = state.stat_blocks.iter_mut().find(|s| s.id == "assassin").unwrap();
    block.stat_block.actions.retain(|a| !a.id.contains("crossbow"));
    for c in state.combatants.iter_mut() {
        c.engagement.clear();
        c.ranges.values_mut().for_each(|b| *b = RangeBand::Near);
    }
    state.combatants[0].conditions.push(crate::encounter::ConditionInstance { magic: Default::default(),
        condition: crate::stat_block::Condition::Restrained,
        duration: crate::effect::Duration::Permanent,
        source: None,
        ends_on_damage: false,
        started_round: 0,
        source_ability: None,
        zone: None, escape: Some(crate::effect::Escape { check: crate::effect::EscapeCheck::Best, dc: crate::effect::EscapeDc::Fixed(1), disadvantage: false }),
        grapple: None,
    });
    let log = turn_log(&mut state, "assassin");
    assert!(log.contains("DECISION assassin action: escape restrained"), "{log}");
    assert!(log.contains("assassin succeeds to escape restrained"), "{log}");
    assert!(state.combatants[0].conditions.is_empty());
}

fn hexing_ogre_turn() -> (EncounterState, String) {
    let mut monster = fixture("ogre");
    monster.bonus_actions.push(serde_json::from_value(serde_json::json!({"id": "curse", "name": "curse", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "hex", "slot_level": 1, "upcast": false}}]})).unwrap());
    let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
    entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
    let start = StartSpec {
        id: "t".into(),
        origin_directory: String::new(),
        entrants,
        seed: 1,
        surprised: vec![],
        individual_initiative: true,
        settings: EncounterSettings::current(),
        homebrew_spells: vec![],
        pre_casts: vec![],
        batch: None,
    };
    let (mut state, _) = live::start(start).unwrap();
    let ogre = state.combatants[0].id.clone();
    let log = turn_log(&mut state, &ogre);
    (state, log)
}

#[test]
fn a_bonus_plan_that_casts_a_mark_runs_before_the_action_and_its_hit_carries_the_rider() {
    let (state, log) = hexing_ogre_turn();
    let bonus = log.find("DECISION ogre bonus action: curse").unwrap_or_else(|| panic!("no mark cast:\n{log}"));
    let action = log.find("DECISION ogre action:").unwrap();
    assert!(bonus < action, "the mark is cast first:\n{log}");
    assert!(state.active_modifiers.iter().any(|m| m.source_ability.as_deref() == Some("hex")), "{log}");
    let attack = log.find("Ogre attacks").unwrap();
    assert!(log.contains(" Necrotic damage to Ogre's hit on "), "the hit carries the mark's rider:\n{log}");
    assert!(attack > bonus);
}

fn plan_casting(spell: &str, slot: Option<u8>, given: usize) -> (EncounterState, Result<(), String>) {
    let mut monster = fixture("ogre");
    monster.actions.push(serde_json::from_value(serde_json::json!({"id": "rite", "name": "rite", "kind": "modeled",
        "effects": [{"cast": {"spell_id": spell, "slot_level": slot, "upcast": false}}]})).unwrap());
    let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
    entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
    let start = StartSpec {
        id: "t".into(),
        origin_directory: String::new(),
        entrants,
        seed: 1,
        surprised: vec![],
        individual_initiative: true,
        settings: EncounterSettings::current(),
        homebrew_spells: vec![],
        pre_casts: vec![],
        batch: None,
    };
    let (mut state, _) = live::start(start).unwrap();
    let ids: Vec<String> = state.combatants.iter().map(|c| c.id.clone()).collect();
    state.active_turn = Some(ids[0].clone());
    let plan = tactics::Plan {
        kind: tactics::PlanKind::Strike,
        actor_id: ids[0].clone(),
        section: Section::Action,
        action_id: "rite".into(),
        targets: ids[1..=given].to_vec(),
        movement: vec![],
        picks: vec![],
        expected_damage: 0.0,
        control: 0.0,
        survival: 0.0,
        score: 0.0,
        reason: String::new(),
        resource: None,
        area: None,
            choice: None,
        disengage: None,
        zone_moves: Vec::new(),
    };
    let result = execute(&mut state, &plan).map(|_| ()).map_err(|failure| failure.error.to_string());
    (state, result)
}

#[test]
fn a_plan_that_casts_past_the_target_cap_is_an_error() {
    let (state, result) = plan_casting("bless", None, 4);
    let error = result.unwrap_err();
    assert!(error.contains("casts bless at level 1, which takes 1 to 3 target ids; 4 given"), "{error}");
    assert!(!state.combatants[0].action_economy.action_used);
}

#[test]
fn a_plan_that_casts_fly_is_held_to_one_id_at_level_3_and_two_at_level_4() {
    let refused = |slot: u8, given: usize| plan_casting("fly", Some(slot), given).1.unwrap_err();
    assert!(refused(3, 2).contains("casts fly at level 3, which takes 1 target id; 2 given"));
    assert!(refused(3, 0).contains("casts fly at level 3, which takes 1 target id; 0 given"));
    assert!(refused(4, 3).contains("casts fly at level 4, which takes 1 to 2 target ids; 3 given"));
    assert!(plan_casting("fly", Some(3), 1).1.is_ok() && plan_casting("fly", Some(4), 2).1.is_ok());
}

#[test]
fn a_homebrew_teleporter_teleports_itself_and_targets_nobody() {
    let mut blinker = fixture("blink-dog");
    blinker.id = "blinker".into();
    blinker.name = "blinker".into();
    for action in blinker.actions.iter_mut().chain(blinker.bonus_actions.iter_mut()).filter(|a| a.id == "teleport") {
        *action = serde_json::from_value(serde_json::json!({"id": "teleport", "name": "Teleport", "kind": "modeled",
            "usage": {"recharge": {"dice": "4-6"}},
            "effects": [{"teleport": {"range": 40, "destination": "unoccupied space you can see"}}]}))
        .unwrap();
    }
    let mut s = spec(blinker, vec![5], 20);
    s.master_seed = 7;
    let report = run(&s).unwrap();
    let log = report.logs.iter().map(|(_, log)| log.as_str()).find(|log| log.contains("blinker teleports up to 40 feet")).expect("a sampled fight teleports");
    assert!(log.contains("DECISION blinker bonus action: teleport -> none | reason: teleports clear of "), "{log}");
}

#[test]
fn a_blinded_caster_whose_spells_all_need_sight_falls_back_and_submits_nothing_refused() {
    let zap = crate::testing::homebrew_spell("zap", 1, "action", serde_json::json!({"must_see": "target", "effects": [{"damage": {"dice": "1d4", "type": "force"}}]}));
    let mut mage = crate::testing::test_stat_block("mage", "Mage", 30, 12);
    mage.actions.push(serde_json::from_value(serde_json::json!({"id": "zap", "name": "Zap", "kind": "modeled", "effects": [{"cast": {"spell_id": "zap", "upcast": false}}]})).unwrap());
    let mut state = crate::testing::arena(mage, 30, &[("orc", "far")], vec![]);
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
    state.homebrew_spells = vec![zap];
    state.combatants[0].side_id = crate::encounter::PARTY_SIDE.into();
    let id = state.combatants[0].id.clone();
    let constants = crate::tactics::PolicyConstants::default();
    let turn = |state: &EncounterState| {
        let mut state = state.clone();
        let mut log = super::super::log::Log::new(true);
        super::super::fight::take_turn(&mut state, &id, &constants, &mut log, &mut 0);
        assert!(log.failures.is_empty(), "{:?}", log.lines);
        log.lines.unwrap().join("\n")
    };
    let sighted = turn(&state);
    assert!(sighted.contains("zap"), "{sighted}");
    state.combatants[0].conditions.push(serde_json::from_value(serde_json::json!({"condition": "blinded", "duration": {"rounds": 10}})).unwrap());
    let blind = turn(&state);
    assert!(!blind.contains("zap") && blind.contains("no legal plan"), "{blind}");
}
