use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn a_hit_the_caster_can_shield_waits_on_a_window_naming_shield() {
    let mut state = answering(&shieldable(), vec![]);
    let events = act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
    let window = state.reactions.waiting.clone().expect("window");
    assert_eq!(window.reactor_id, CASTER);
    assert_eq!(window.options, vec![ReactionOption { id: "shield".into(), name: "Shield".into() }]);
    let (_, total) = attack_roll(&events);
    assert_eq!(window.trigger, WindowTrigger::Hit { attacker_id: "ogre".into(), total, ac: 12, critical: false });
}

#[test]
fn taking_shield_turns_the_same_hit_into_a_miss_and_spends_the_reaction_and_slot() {
    let base = shieldable();
    let mut taken = answering(&base, vec![ReactionAnswer::Take("shield".into())]);
    let events = act(&mut taken, "ogre", "greatclub", &[CASTER]).unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).collect();
    let reaction = kinds.iter().position(|k| *k == "reaction").expect("reaction");
    assert_eq!(events[reaction].actor_id.as_deref(), Some(CASTER));
    assert!(events[reaction].message.contains("Shield"));
    let recheck = events.iter().find(|e| e.kind == "attack_rechecked").expect("recheck");
    assert!(recheck.message.ends_with("vs AC 17 (miss) after Shield"), "{}", recheck.message);
    assert!(events.iter().all(|e| e.kind != "damage"), "{kinds:?}");
    let caster = &taken.combatants[1];
    assert!(caster.action_economy.reaction_used);
    assert_eq!(caster.resources[&format!("{CASTER}:slot:1")], 1);
    assert_eq!(caster.hp, caster.max_hp);

    let mut declined = answering(&base, vec![ReactionAnswer::Pass]);
    act(&mut declined, "ogre", "greatclub", &[CASTER]).unwrap();
    let mut before = base.clone();
    before.settings.rules_vintage = RulesVintage::ReactionWindows.before();
    act(&mut before, "ogre", "greatclub", &[CASTER]).unwrap();
    assert!(declined.combatants[1].hp < declined.combatants[1].max_hp);
    assert_eq!(declined.combatants[1].hp, before.combatants[1].hp);
    assert_eq!(declined.rng, before.rng);
    assert!(!declined.combatants[1].action_economy.reaction_used);
}

#[test]
fn a_natural_20_still_hits_after_shield() {
    let mut state = answering(&ogre_on_caster(|roll, _| roll == 20), vec![ReactionAnswer::Take("shield".into())]);
    let events = act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
    assert!(events.iter().any(|e| e.kind == "reaction"));
    let recheck = events.iter().find(|e| e.kind == "attack_rechecked").unwrap();
    assert!(recheck.message.contains("(hit) after Shield"), "{}", recheck.message);
    assert!(events.iter().any(|e| e.kind == "damage"));
}

#[test]
fn a_caster_that_cannot_react_or_cast_gets_no_window() {
    let base = shieldable();
    let setups: [fn(&mut EncounterState); 4] = [
        |s| s.combatants[1].action_economy.reaction_used = true,
        |s| {
            s.combatants[1].resources.insert(format!("{CASTER}:slot:1"), 4);
        },
        |s| s.combatants[1].conditions.push(ConditionInstance { magic: Default::default(), condition: Condition::Incapacitated, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None }),
        |s| s.active_modifiers.push(ActiveModifier { magic: Default::default(), target: ModifierTarget::Reactions, change: ModifierChange::None, remaining: Duration::Rounds(1), source: Some(CASTER.into()), bearer: None, source_ability: None, ends_on_damage: false, on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None, started_round: 0, while_condition: None }),
    ];
    for setup in setups {
        let mut state = answering(&base, vec![]);
        setup(&mut state);
        act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
        assert!(state.reactions.waiting.is_none());
    }
}

#[test]
fn parry_opens_on_a_melee_hit_and_not_on_a_ranged_one() {
    for seed in 1..200 {
        let mut melee = answering(&knight_state(seed), vec![]);
        let events = act(&mut melee, "ogre", "greatclub", &["knight"]).unwrap();
        let hit = events.iter().any(|e| e.kind == "attack" && e.message.contains("(hit)"));
        assert_eq!(melee.reactions.waiting.as_ref().map(|w| w.options[0].id.as_str()), hit.then_some("parry"));
        let mut ranged = answering(&knight_state(seed), vec![]);
        act(&mut ranged, "ogre", "javelin", &["knight"]).unwrap();
        assert!(ranged.reactions.waiting.is_none());
    }
}

#[test]
fn parry_raises_ac_against_the_triggering_attack_only() {
    let mut ogre = fixture_block("ogre");
    ogre.actions.push(ability("pummel", vec![fx(serde_json::json!({"multiattack": {"steps": [{"action": {"action_id": "fist", "count": 2}}]}}))], None));
    ogre.actions.push(smash(100, "1d4", 0));
    ogre.actions.last_mut().unwrap().id = "fist".into();
    let mut state = answering(&windowed(ogre, fixture_block("knight"), "ally", 1), vec![ReactionAnswer::Take("parry".into())]);
    let events = act(&mut state, "ogre", "pummel", &["knight"]).unwrap();
    let attacks: Vec<&str> = events.iter().filter(|e| e.kind.starts_with("attack")).map(|e| e.message.as_str()).collect();
    assert_eq!(attacks.len(), 3, "{attacks:?}");
    assert!(attacks[1].contains("vs AC 20 (hit) after Parry"), "{attacks:?}");
    assert!(attacks[2].contains("vs AC 18 ("), "{attacks:?}");
    assert!(state.active_modifiers.is_empty(), "{:?}", state.active_modifiers);
}

#[test]
fn riposte_shows_its_agent_clause_after_the_recheck() {
    for seed in 1..400 {
        let mut state = answering(&windowed(fixture_block("ogre"), fixture_block("pirate-captain"), "ally", seed), vec![ReactionAnswer::Take("riposte".into())]);
        let events = act(&mut state, "ogre", "greatclub", &["pirate-captain"]).unwrap();
        let Some(recheck) = events.iter().position(|e| e.kind == "attack_rechecked") else { continue };
        let clause = events.iter().position(|e| e.kind == "agent_clause").expect("clause");
        assert_eq!(clause, recheck + 1);
        assert!(events[clause].message.starts_with("pirate-captain Riposte, agent clause: On a miss"), "{}", events[clause].message);
        return;
    }
    panic!("no seed hit");
}

#[test]
fn opportunity_windows_open_in_initiative_order_before_any_attack() {
    let base = windowed_move(1);
    let mut first = base.clone();
    assert!(move_away(&mut first, &[], &[]).is_empty());
    assert_eq!(first.reactions.waiting.as_ref().unwrap().reactor_id, "b");
    assert_eq!(first.reactions.waiting.as_ref().unwrap().trigger, WindowTrigger::Opportunity { mover_id: "a".into() });
    let mut second = base.clone();
    assert!(move_away(&mut second, &[oa("b", Some("claw"))], &[]).is_empty(), "b's attack waits for c's window");
    assert_eq!(second.reactions.waiting.as_ref().unwrap().reactor_id, "c");
    assert_eq!(second.combatants[0].hp, base.combatants[0].hp);
}

#[test]
fn a_reactor_named_on_the_move_gets_no_window() {
    let mut state = windowed_move(1);
    move_away(&mut state, &[oa("c", None)], &[]);
    assert_eq!(state.reactions.waiting.as_ref().unwrap().reactor_id, "b");
}

#[test]
fn taking_one_window_and_declining_the_other_makes_one_attack() {
    let mut state = windowed_move(1);
    let events = move_away(&mut state, &[oa("b", Some("claw"))], &["c"]);
    assert!(state.reactions.waiting.is_none());
    assert_eq!(events.iter().filter(|e| e.kind == "attack").count(), 1);
    assert!(state.combatants[1].action_economy.reaction_used);
    assert!(!state.combatants[2].action_economy.reaction_used);
    assert!(events.iter().all(|e| e.actor_id.as_deref() != Some("c")), "a declined reactor leaves no notice: {events:?}");
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Far);
}

#[test]
fn a_mover_downed_by_a_window_attack_stops() {
    let mut state = windowed_move(50);
    let events = move_away(&mut state, &[oa("b", Some("claw")), oa("c", Some("claw"))], &[]);
    assert_eq!(events.last().unwrap().kind, "move_stopped");
    assert!(!state.combatants[2].action_economy.reaction_used);
    assert_eq!(state.combatants[0].ranges["b"], RangeBand::Engaged);
}

#[test]
fn passing_every_window_moves_like_before_with_the_notices() {
    let mut passing = provoking_encounter(1);
    passing.settings.rules_vintage = RulesVintage::ReactionWindows;
    let mut before = provoking_encounter(1);
    let passed = move_away(&mut passing, &[], &[]);
    let old = move_away(&mut before, &[], &[]);
    assert_eq!(serde_json::to_value(&passed).unwrap(), serde_json::to_value(&old).unwrap());
    assert_eq!(passed.iter().filter(|e| e.kind == "opportunity_attack").count(), 2);
    assert_eq!(passing.game_hash(), { before.settings.rules_vintage = RulesVintage::ReactionWindows; before.game_hash() });
}

#[test]
fn a_window_attack_that_hits_the_moving_caster_opens_shield_inside_the_move() {
    for seed in 1..400 {
        let mut state = windowed(fixture_block("ogre"), party_block(CASTER), "ally", seed);
        state.active_turn = Some(CASTER.into());
        engage(&mut state, CASTER, "ogre");
        let state = answering(&state, vec![]);
        let mut run = state.clone();
        let mover = |s: &mut EncounterState, oas: &[OpportunityAttack]| move_step(s, CASTER, None, RangeBand::Near, 5, oas, &[]).unwrap();
        assert!(mover(&mut run, &[]).is_empty());
        assert_eq!(run.reactions.waiting.as_ref().unwrap().reactor_id, "ogre");
        let mut taken = state.clone();
        let events = mover(&mut taken, &[oa("ogre", Some("greatclub"))]);
        if !events.iter().any(|e| e.kind == "attack" && e.message.contains("(hit)")) {
            continue;
        }
        let window = taken.reactions.waiting.expect("shield window");
        assert_eq!((window.reactor_id.as_str(), window.options[0].id.as_str()), (CASTER, "shield"));
        let mut shielded = answering(&state, vec![ReactionAnswer::Take("shield".into())]);
        let events = mover(&mut shielded, &[oa("ogre", Some("greatclub"))]);
        let kinds: Vec<&str> = events.iter().map(|e| e.kind.as_str()).collect();
        assert!(kinds.windows(2).any(|w| w == ["attack", "reaction"]), "{kinds:?}");
        assert!(kinds.contains(&"movement"), "{kinds:?}");
        return;
    }
    panic!("no seed hit");
}

#[test]
fn windows_stay_shut_when_the_encounter_does_not_open_them() {
    let mut state = answering(&shieldable(), vec![]);
    state.settings.rules_vintage = RulesVintage::ReactionWindows.before();
    act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
    assert!(state.reactions.waiting.is_none());
    let mut moving = provoking_encounter(1);
    moving.reactions.decider = Box::new(crate::live::PromptAnswers(Default::default()));
    assert!(!move_away(&mut moving, &[], &[]).is_empty());
    assert!(moving.reactions.waiting.is_none());
}

#[test]
fn an_old_stored_move_without_declined_still_loads() {
    let old = serde_json::json!({"move": {"actor_id": "a", "target_id": null, "band": "far", "feet": 35}});
    let request: StepRequest = serde_json::from_value(old.clone()).unwrap();
    assert!(matches!(&request, StepRequest::Move { declined, .. } if declined.is_empty()));
    assert_eq!(serde_json::to_value(&request).unwrap(), old);
}

#[test]
fn the_policy_shields_a_hit_inside_the_band_and_misses_it() {
    let mut state = by_policy(&shieldable());
    let events = act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
    let (_, total) = attack_roll(&events);
    assert_sole_reason(&events, CASTER, &["Shield", &format!("{total} vs AC 12+5")]);
    assert!(events.iter().any(|e| e.kind == "attack_rechecked" && e.message.contains("(miss) after Shield")));
    let caster = &state.combatants[1];
    assert!(caster.action_economy.reaction_used);
    assert_eq!(caster.resources[&format!("{CASTER}:slot:1")], 1);
    assert_eq!(caster.hp, caster.max_hp);
}

#[test]
fn the_policy_holds_shield_on_a_hit_it_cannot_stop_or_a_critical() {
    let unstoppable = |roll: u32, total: i32| roll != 20 && total >= 17;
    let critical = |roll: u32, _: i32| roll == 20;
    for (state, why) in [(ogre_on_caster(unstoppable), "still hits"), (ogre_on_caster(critical), "critical hit")] {
        let mut state = by_policy(&state);
        let events = act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
        let lines = reasons(&events);
        assert!(lines.len() == 1 && lines[0].starts_with(&format!("{CASTER}: holds its reaction (")) && lines[0].contains(why), "{lines:?}");
        assert!(!state.combatants[1].action_economy.reaction_used);
        assert!(state.combatants[1].hp < state.combatants[1].max_hp);
    }
    let mut spent = by_policy(&shieldable());
    spent.combatants[1].resources.insert(format!("{CASTER}:slot:1"), 4);
    let events = act(&mut spent, "ogre", "greatclub", &[CASTER]).unwrap();
    assert!(reasons(&events).is_empty() && !spent.combatants[1].action_economy.reaction_used);
    assert!(spent.combatants[1].hp < spent.combatants[1].max_hp);
}

#[test]
fn the_policy_parries_melee_hits_inside_its_band_only() {
    let (mut inside, mut outside) = (false, false);
    for seed in 1..300 {
        let mut melee = by_policy(&knight_state(seed));
        let events = act(&mut melee, "ogre", "greatclub", &["knight"]).unwrap();
        let lines = reasons(&events);
        if let Some(attack) = events.iter().find(|e| e.kind == "attack" && e.message.contains("(hit)")) {
            let (roll, total) = (attack.roll.unwrap(), attack.total.unwrap());
            if roll != 20 && total < 20 {
                assert_sole_reason(&events, "knight", &["Parry", &format!("{total} vs AC 18+2")]);
                assert!(melee.combatants[1].action_economy.reaction_used);
                inside = true;
            } else {
                assert!(lines[0].starts_with("knight: holds its reaction"), "{lines:?}");
                assert!(!melee.combatants[1].action_economy.reaction_used);
                outside = true;
            }
        }
        let mut ranged = by_policy(&knight_state(seed));
        let events = act(&mut ranged, "ogre", "javelin", &["knight"]).unwrap();
        assert!(reasons(&events).is_empty());
    }
    assert!(inside && outside);
}

#[test]
fn of_two_reactions_that_stop_the_hit_the_one_without_a_slot_wins() {
    let mut caster = party_block(CASTER);
    let mut deflect = fixture_block("knight").reactions[0].clone();
    deflect.id = "deflect".into();
    deflect.name = "Deflect".into();
    deflect.trigger = Some(crate::effect::ReactionTrigger::HitByAttackRoll { attack: crate::effect::AttackFilter::Any });
    caster.reactions.push(deflect);
    for seed in 1..2000 {
        let state = windowed(fixture_block("ogre"), caster.clone(), "ally", seed);
        let mut probe = state.clone();
        probe.settings.rules_vintage = RulesVintage::ReactionWindows.before();
        let (roll, total) = attack_roll(&act(&mut probe, "ogre", "greatclub", &[CASTER]).unwrap());
        if roll == 20 || !(12..14).contains(&total) {
            continue;
        }
        let mut state = by_policy(&state);
        let events = act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
        assert_sole_reason(&events, CASTER, &["Deflect", &format!("{total} vs AC 12+2")]);
        assert!(!state.combatants[1].resources.contains_key(&format!("{CASTER}:slot:1")));
        return;
    }
    panic!("no seed");
}

#[test]
fn a_mage_casts_shield_through_protective_magic_when_it_stops_the_hit() {
    for seed in 1..2000 {
        let state = windowed(fixture_block("ogre"), fixture_block("mage"), "ally", seed);
        let ac = fixture_block("mage").armor_class[0].value;
        let mut probe = state.clone();
        probe.settings.rules_vintage = RulesVintage::ReactionWindows.before();
        let (roll, total) = attack_roll(&act(&mut probe, "ogre", "greatclub", &["mage"]).unwrap());
        if roll == 20 || !(ac..ac + 5).contains(&total) {
            continue;
        }
        let mut state = by_policy(&state);
        let events = act(&mut state, "ogre", "greatclub", &["mage"]).unwrap();
        assert_sole_reason(&events, "mage", &["Protective Magic (Shield)", &format!("{total} vs AC {ac}+5")]);
        assert!(events.iter().any(|e| e.kind == "attack_rechecked" && e.message.contains("(miss) after Protective Magic")), "{events:?}");
        let clauses: Vec<&str> = events.iter().filter(|e| e.kind == "agent_clause").map(|e| e.message.as_str()).collect();
        assert_eq!(clauses.len(), 1, "{events:?}");
        assert!(clauses[0].contains("No damage from Magic Missile"), "{events:?}");
        assert_eq!(state.combatants[1].resources.get("mage:protective-magic"), Some(&1));
        assert!(state.combatants[1].action_economy.reaction_used);
        return;
    }
    panic!("no seed");
}

#[test]
fn a_mage_out_of_protective_magic_uses_opens_no_hit_window() {
    for seed in 1..2000 {
        let mut state = windowed(fixture_block("ogre"), fixture_block("mage"), "ally", seed);
        state.combatants[1].resources.insert("mage:protective-magic".into(), 3);
        let mut state = by_policy(&state);
        let events = act(&mut state, "ogre", "greatclub", &["mage"]).unwrap();
        if events.iter().any(|e| e.kind == "attack" && e.message.contains("(hit)")) {
            assert!(reasons(&events).is_empty(), "{events:?}");
            assert!(!state.combatants[1].action_economy.reaction_used);
            return;
        }
    }
    panic!("no seed");
}

#[test]
fn a_goblin_with_no_hit_reaction_attacks_a_caster_stepping_out() {
    let mut state = stepping_out(party_block(CASTER), fixture_block("goblin-warrior"));
    let events = step_out(&mut state);
    let lines = reasons(&events);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with(&format!("goblin-warrior: Opportunity Attack on {CASTER} (scimitar, expected ")) && lines[0].ends_with("> reserve 0.0)"), "{lines:?}");
    assert!(events.iter().any(|e| e.kind == "reaction" && e.message.starts_with("OPPORTUNITY ATTACK goblin-warrior")));
    assert!(state.combatants[1].action_economy.reaction_used);
}

#[test]
fn a_caster_holds_its_reaction_for_shield_until_its_slots_run_out() {
    let base = stepping_out(fixture_block("ogre"), party_block(CASTER));
    let mut held = base.clone();
    let events = step_out(&mut held);
    let lines = reasons(&events);
    assert!(lines.len() == 1 && lines[0].starts_with(&format!("{CASTER}: holds its reaction against ogre (dagger, expected ")), "{lines:?}");
    assert!(events.iter().all(|e| e.kind != "opportunity_attack"), "a held reaction leaves no notice: {events:?}");
    assert!(!held.combatants[1].action_economy.reaction_used);
    let mut spent = base.clone();
    spent.combatants[1].resources.insert(format!("{CASTER}:slot:1"), 4);
    let events = step_out(&mut spent);
    assert!(reasons(&events)[0].starts_with(&format!("{CASTER}: Opportunity Attack on ogre (dagger, expected ")), "{:?}", reasons(&events));
    assert!(spent.combatants[1].action_economy.reaction_used);
}

#[test]
fn the_opportunity_attack_is_the_higher_damage_melee_leaf() {
    let mut reactor = fixture_block("goblin-warrior");
    reactor.actions.insert(0, smash(4, "1d4", 0));
    reactor.actions[0].id = "jab".into();
    reactor.actions.push(smash(4, "2d10", 2));
    reactor.actions.last_mut().unwrap().id = "slam".into();
    let mut state = stepping_out(party_block(CASTER), reactor);
    let events = step_out(&mut state);
    assert!(reasons(&events)[0].contains("(slam, expected "), "{:?}", reasons(&events));
}
