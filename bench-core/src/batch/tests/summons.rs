use super::*;

/// Fights with no summon draw exactly as they did before summons existed (ADR 0026).
/// The line was captured at the commit before the summon work.
#[test]
fn a_fight_with_no_summon_draws_as_it_did_before_summons() {
    let results = run_fights(&spec(fixture("ogre"), vec![1, 2], 8)).unwrap();
    let line: Vec<String> = results.iter().map(|f| format!("{:?}/{}/{}/{}", f.outcome, f.rounds, f.monster_damage, f.pc_deaths)).collect();
    assert_eq!(line.join(" "), "PartyWin/2/0/0 PartyWin/6/38/1 PartyWin/4/17/0 PartyWin/4/19/0 PartyWin/4/23/0 PartyWin/3/38/0 PartyWin/6/41/0 PartyWin/4/26/0 PartyWin/4/19/0 PartyWin/3/26/0 PartyWin/5/18/0 PartyWin/3/0/0 PartyWin/4/33/0 PartyWin/4/22/0 PartyWin/4/9/0 PartyWin/4/9/0");
}

fn knock_out_all_but_summons(state: &mut EncounterState, side: &str) {
    for c in state.combatants.iter_mut().filter(|c| c.side_id == side && c.summon.is_none()) {
        c.end_state = EndState::Dead;
    }
}

fn bound_summon_turn(commanded: bool) -> (EncounterState, String) {
    let mut state = fight_with_a_summon(MONSTER_SIDE);
    let wolf = state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap();
    let link = wolf.summon.as_mut().unwrap();
    link.command = crate::summon::SummonCommand::BonusAction;
    link.commanded = commanded;
    state.active_turn = Some("wolf".into());
    let mut log = Log::new(true);
    let mut damage = 0;
    take_turn(&mut state, "wolf", &PolicyConstants::default(), &mut log, &mut damage);
    let log = log.finish().unwrap();
    (state, log)
}

#[test]
fn a_caster_casts_a_summon_spell_over_nothing_and_its_summon_joins_the_fight() {
    let mut monster = fixture("ogre");
    let mut wolf = fixture("ogre");
    wolf.id = "wolf".into();
    wolf.name = "Wolf".into();
    monster.actions = vec![serde_json::from_value(serde_json::json!({"id": "rite", "name": "rite", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "pack", "slot_level": null, "upcast": false}}]})).unwrap()];
    let spell: crate::spell::SpellEffect = serde_json::from_value(serde_json::json!({"id": "pack", "name": "pack", "level": 0, "casting_time": "action",
        "concentration": false, "source": "homebrew", "pasted_source": "x",
        "effects": [{"summon": {"count": 1, "command": "free", "stat_block": wolf}}]})).unwrap();
    let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
    entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
    let start = StartSpec {
        id: "t".into(),
        origin_directory: String::new(),
        entrants,
        seed: 1,
        surprised: vec![],
        individual_initiative: true,
        pc_dice: PcDice::Engine,
        lighting: Lighting::Unspecified,
        reaction_windows: true,
        spell_cast_windows: true,
        teleport_near: true,
        long_durations: true,
        round_durations: true,
        flat_save_bonuses: true,
        repeat_saves: true,
        end_of_turn_repeat_saves: true,
        delayed_effects: true,
        homebrew_spells: vec![spell],
        pre_casts: vec![],
    };
    let (mut state, _) = live::start(start).unwrap();
    let ogre = state.combatants.iter().find(|c| c.side_id == MONSTER_SIDE).unwrap().id.clone();
    state.active_turn = Some(ogre.clone());
    let mut log = Log::new(true);
    let mut damage = 0;
    take_turn(&mut state, &ogre, &PolicyConstants::default(), &mut log, &mut damage);
    let log = log.finish().unwrap();
    assert!(log.contains("summons 1,"), "{log}");
    let wolf = state.combatants.iter().find(|c| c.summon.is_some()).expect("the summon joined");
    assert_eq!(wolf.side_id, MONSTER_SIDE);
}

#[test]
fn the_summoner_takes_the_command_bonus_action_and_its_summon_is_then_commanded() {
    let mut state = fight_with_a_summon(MONSTER_SIDE);
    let ogre = summon_owner(&state, MONSTER_SIDE);
    let link = state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().summon.as_mut().unwrap();
    link.command = crate::summon::SummonCommand::BonusAction;
    link.commanded = false;
    state.active_turn = Some(ogre.clone());
    let mut log = Log::new(true);
    let mut damage = 0;
    take_turn(&mut state, &ogre, &PolicyConstants::default(), &mut log, &mut damage);
    let log = log.finish().unwrap();
    assert!(log.contains("commands 1 summons"), "{log}");
    assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().summon.as_ref().unwrap().commanded, "{log}");
    assert!(state.combatants.iter().find(|c| c.id == ogre).unwrap().action_economy.bonus_action_used, "{log}");
}

#[test]
fn an_uncommanded_summon_dodges_and_a_commanded_one_attacks() {
    let (state, log) = bound_summon_turn(false);
    assert!(log.contains("Dodges: not commanded"), "{log}");
    assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().action_economy.action_used, "{log}");
    assert!(!log.contains("wolf attacks"), "{log}");
    let (state, log) = bound_summon_turn(true);
    assert!(!log.contains("Dodges"), "{log}");
    assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().action_economy.action_used, "{log}");
}

#[test]
fn a_standing_summon_does_not_keep_its_side_in_the_fight() {
    let mut state = fight_with_a_summon(PARTY_SIDE);
    assert_eq!(decided(&state), None);
    knock_out_all_but_summons(&mut state, PARTY_SIDE);
    assert_eq!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().end_state, EndState::Active);
    assert_eq!(decided(&state), Some(Outcome::MonsterWin));

    let mut state = fight_with_a_summon(MONSTER_SIDE);
    knock_out_all_but_summons(&mut state, MONSTER_SIDE);
    assert_eq!(decided(&state), Some(Outcome::PartyWin));
}

#[test]
fn a_summon_does_not_stand_in_for_a_party_role_in_the_failure_labels() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let template = state.combatants.iter().find(|c| c.side_id == PARTY_SIDE).unwrap();
    let labels = failure_labels(&state);
    let label = |id: &str| labels.iter().find(|(l, _, _)| l == id).unwrap().clone();
    let (_, name, is_role) = label(&template.id);
    assert!(is_role && name == name[..1].to_uppercase() + &name[1..], "{name}");
    assert_eq!(label("wolf"), ("wolf".into(), "Wolf".into(), false));
}

#[test]
fn a_summons_damage_and_healing_credit_the_spell_that_made_it() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let event = |kind: &str, actor: &str, message: &str, damage: Option<i32>| EngineEvent {
        kind: kind.into(),
        message: message.into(),
        actor_id: Some(actor.into()),
        target_id: None,
        roll: None,
        total: None,
        damage,
        player_dice: false,
    };
    let caster = summon_owner(&state, PARTY_SIDE);
    let events = vec![
        event("cast", &caster, "Cleric casts conjure_animals", None),
        event("damage", "wolf", "Wolf bites Ogre", Some(7)),
        event("heal", "wolf", "Wolf regains 3 HP", None),
        event("damage", "wolf", "Wolf bites Ogre", Some(4)),
    ];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    let tally = &log.casts["conjure_animals"];
    assert_eq!((tally.casts, tally.damage, tally.healing), (1, 11, 3));
    assert_eq!(log.casts.len(), 1);
}

#[test]
fn a_repeats_damage_credits_the_spell_that_made_the_grant_with_no_new_cast() {
    let state = fight_with_a_summon(PARTY_SIDE);
    let caster = summon_owner(&state, PARTY_SIDE);
    let event = |kind: &str, message: &str, damage: Option<i32>| EngineEvent {
        kind: kind.into(),
        message: message.into(),
        actor_id: Some(caster.clone()),
        target_id: None,
        roll: None,
        total: None,
        damage,
        player_dice: false,
    };
    let events = vec![event("repeat", "Cleric repeats spiritual-weapon", None), event("damage", "Cleric hits Ogre", Some(9))];
    let mut log = Log::new(false);
    log.tally_casts(&state, &events);
    let tally = &log.casts["spiritual-weapon"];
    assert_eq!((tally.casts, tally.damage), (0, 9));
}

