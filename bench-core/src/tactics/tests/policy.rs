use super::*;

#[test]
fn target_priority_prefers_higher_threat() {
    let state = claw_duel(["1d4", "2d12"], [20, 20]);
    assert_eq!(choose_action(&state, "ogre").targets, vec!["b"]);
}

#[test]
fn target_ties_break_on_immediate_damage() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let b = state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap();
    b.stat_block.damage_resistances.push(DamageType::Slashing);
    assert_eq!(choose_action(&state, "ogre").targets, vec!["a"]);
}

#[test]
fn target_ties_break_on_lowest_hp_fraction_then_id() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    state.combatants[2].hp = 10;
    assert_eq!(choose_action(&state, "ogre").targets, vec!["b"]);
    state.combatants[2].hp = 20;
    assert_eq!(choose_action(&state, "ogre").targets, vec!["a"]);
}

#[test]
fn downed_opponents_are_not_targets_unless_enabled() {
    let mut state = claw_duel(["1d4", "2d12"], [20, 20]);
    state.combatants[2].end_state = EndState::Unconscious;
    state.combatants[2].hp = 0;
    assert_eq!(choose_action(&state, "ogre").targets, vec!["a"]);
    let mut constants = PolicyConstants::default();
    constants.apply("policy.target_downed", &serde_json::json!(true)).unwrap();
    let plan = choose(&state, "ogre", Section::Action, &constants).unwrap();
    assert!(plan.targets == vec!["a"] || plan.targets == vec!["b"]);
}

#[test]
fn melee_plan_moves_in_only_when_needed() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let plan = choose_action(&state, "ogre");
    assert_eq!(plan.movement.len(), 1);
    assert_eq!(plan.movement[0].band, RangeBand::Engaged);
    state.combatants[0].engagement.push(plan.targets[0].clone());
    assert!(choose_action(&state, "ogre").movement.is_empty());
}

#[test]
fn melee_is_illegal_without_movement_and_fallback_closes() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    for c in &mut state.combatants {
        for band in c.ranges.values_mut() {
            *band = RangeBand::Far;
        }
    }
    assert!(choose(&state, "ogre", Section::Action, &PolicyConstants::default()).is_none());
    let fb = fallback(&state, "ogre", &PolicyConstants::default());
    assert_eq!(fb.movement[0].band, RangeBand::Near);
    assert!(fb.log_line().contains("no legal plan"));
}

#[test]
fn limited_use_only_when_it_beats_at_will() {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    let ogre = state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap();
    let mut weak = melee("weak-burst", 5, "1d4");
    weak.usage = Some(Usage::PerDay { uses: 1, group: None });
    let mut big = melee("big-burst", 5, "6d10");
    big.usage = Some(Usage::Recharge { dice: "5-6".into(), group: None });
    ogre.stat_block.actions.push(weak);
    ogre.stat_block.actions.push(big);
    let plan = choose_action(&state, "ogre");
    assert_eq!(plan.action_id, "big-burst");
    assert_eq!(plan.resource.as_deref(), Some("recharge 5-6"));
    state.combatants[0].resources.insert("ogre:big-burst".into(), 0);
    assert_eq!(choose_action(&state, "ogre").action_id, "claw");
}

#[test]
fn multiattack_choice_picks_best_options() {
    let mut state = claw_duel(["1d8", "1d8"], [40, 40]);
    let ogre = state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap();
    ogre.stat_block.actions.push(melee("bite", 5, "4d10"));
    ogre.stat_block.actions.push(AbilityEntry {
        effects: vec![Effect::Multiattack(Multiattack {
            steps: vec![MultiattackStep::Action { action_id: "claw".into(), count: 1, cast: None }, MultiattackStep::Choice {
                options: vec![
                    ChoiceOption { action_id: "claw".into(), count: 1, cast: None },
                    ChoiceOption { action_id: "bite".into(), count: 1, cast: None },
                ],
                pick: 1,
            }],
        })],
        ..melee("multiattack", 0, "1d1")
    });
    let plan = choose_action(&state, "ogre");
    assert_eq!(plan.action_id, "multiattack");
    assert_eq!(plan.picks, vec![vec![1]]);
}

#[test]
fn healer_heals_only_low_ally_likely_downed() {
    let mut state = claw_duel(["1d8", "1d8"], [30, 30]);
    let heal = AbilityEntry {
        effects: vec![Effect::Cast(crate::effect::Cast { spell_id: "cure-wounds".into(), slot_level: Some(1), upcast: false })],
        ..melee("cure", 0, "1d1")
    };
    state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap().stat_block.actions.push(heal);
    state.active_turn = Some("b".into());
    state.combatants[2].engagement.push("ogre".into());
    assert_eq!(choose_action(&state, "b").action_id, "sword");
    state.combatants[1].hp = 6;
    let plan = choose_action(&state, "b");
    assert_eq!((plan.action_id.as_str(), plan.targets[0].as_str()), ("cure", "a"));
    state.combatants[1].hp = 0;
    state.combatants[1].end_state = EndState::Unconscious;
    let plan = choose_action(&state, "b");
    assert_eq!(plan.kind, PlanKind::Revive, "{}", plan.reason);
}

#[test]
fn a_plans_kind_and_not_its_reason_decides_whether_a_heal_must_beat_the_best_attack() {
    let state = claw_duel(["1d4", "1d4"], [20, 20]);
    let block = &state.stat_blocks[0].stat_block;
    let plan = |kind, score, reason: &str| Plan {
        kind,
        actor_id: "b".into(),
        section: Section::Action,
        action_id: format!("{kind:?}"),
        targets: vec![],
        movement: vec![],
        picks: vec![],
        expected_damage: 0.0,
        control: 0.0,
        survival: 0.0,
        score,
        reason: reason.into(),
        resource: None,
        area: None,
        choice: None,
        disengage: None,
        zone_moves: Vec::new(),
    };
    let book = SpellBook::new(&[]).unwrap();
    let pick = |first: (PlanKind, &str)| pick_best(block, &book, &[], vec![plan(first.0, 5.0, first.1), Plan { action_id: "Other".into(), ..plan(PlanKind::Strike, 5.0, "hits") }]).unwrap().action_id;
    assert_eq!(pick((PlanKind::Heal, "heals a")), "Other");
    assert_eq!(pick((PlanKind::Heal, "mends a")), "Other");
    assert_eq!(pick((PlanKind::Strike, "heals a")), "Strike");
    assert_eq!(pick((PlanKind::Revive, "raises a")), "Revive");
}

#[test]
fn a_slotless_leveled_cast_uses_a_slot_only_when_the_caster_has_slots() {
    let book = &SpellBook::srd().unwrap();
    let cast = |spell: &str, slot_level: Option<u8>| AbilityEntry {
        effects: vec![Effect::Cast(crate::effect::Cast { spell_id: spell.into(), slot_level, upcast: false })],
        ..melee("cast", 0, "1d1")
    };
    let mut pc = block("cleric", 20, 10);
    pc.spell_slots = Some(vec![2]);
    let monster = block("fey", 20, 10);
    let cure = cast("cure-wounds", None);
    assert!(is_limited(&pc, book, &cure));
    assert_eq!(slot_level(&pc, book, &cure), 1);
    assert_eq!(usage_word(&pc, book, &cure).as_deref(), Some("level 1 slot"));
    assert!(!is_limited(&monster, book, &cure));
    assert_eq!(usage_word(&monster, book, &cure), None);
    let bolt = cast("fire-bolt", None);
    assert!(!is_limited(&pc, book, &bolt));
    assert_eq!(usage_word(&pc, book, &bolt), None);
    let upcast = cast("guiding-bolt", Some(2));
    assert!(is_limited(&monster, book, &upcast));
    assert_eq!(usage_word(&monster, book, &upcast).as_deref(), Some("level 2 slot"));
}

#[test]
fn bare_heal_is_self_only_and_never_revives() {
    let mut state = claw_duel(["1d8", "1d8"], [30, 30]);
    let second_wind = AbilityEntry {
        effects: vec![Effect::Heal(crate::effect::Heal { dice: Some("1d10".into()), modifier: 1, spellcasting_modifier: true })],
        usage: Some(Usage::PerRest { rest: crate::effect::RestLength::Short, uses: 1 }),
        ..melee("second-wind", 0, "1d1")
    };
    state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap().stat_block.bonus_actions.push(second_wind);
    state.active_turn = Some("b".into());
    state.combatants[1].hp = 0;
    state.combatants[1].end_state = EndState::Unconscious;
    state.combatants[2].hp = 3;
    let plan = choose(&state, "b", Section::Bonus, &PolicyConstants::default()).unwrap();
    assert_eq!(plan.targets, vec!["b"]);
    state.combatants[2].hp = 30;
    assert!(choose(&state, "b", Section::Bonus, &PolicyConstants::default()).is_none());
}

#[test]
fn area_counts_and_ally_harm_are_logged() {
    let mut caster = block("mage", 20, 10);
    caster.actions.push(AbilityEntry {
        effects: vec![Effect::Area(crate::effect::AreaEffect {
            area: Area::Sphere { radius: 20 },
            origin: crate::effect::AreaOrigin::TargetPoint,
            effect: Box::new(Effect::Damage(DamageEffect { first: Damage { dice: "8d6".into(), damage_type: DamageType::Fire, modifier: 0, magical: true, if_target: None, if_target_from_actor: false }, plus: vec![] })),
            target_count: None,
            spares: None,
        })],
        ..melee("fireball", 0, "1d1")
    });
    let mut ogre = block("ogre", 50, 12);
    ogre.actions.push(melee("claw", 5, "2d8"));
    let state = encounter(vec![caster, ogre], vec![fighter("mage", "party", 20), fighter("ogre", "monsters", 50)]);
    let plan = choose_action(&state, "mage");
    assert!(plan.area.as_deref().is_some_and(|a| a.contains("3 targets assumed") && a.contains("1 opponents, 0 allies, 2 wasted")), "{:?}", plan.area);
    let mut constants = PolicyConstants::default();
    constants.apply("policy.area_counts.medium", &serde_json::json!(1)).unwrap();
    let plan = choose(&state, "mage", Section::Action, &constants).unwrap();
    assert!(plan.area.as_deref().unwrap().contains("1 targets assumed"));
    assert!(plan.log_line().contains("area: medium area"));
}

#[test]
fn an_area_of_chosen_creatures_leaves_engaged_allies_out() {
    let word = |spares: serde_json::Value| -> AbilityEntry {
        serde_json::from_value(serde_json::json!({"id": "word", "name": "Word", "kind": "modeled",
            "effects": [{"area": {"area": {"sphere": {"radius": 30}}, "origin": "self_", "spares": spares,
                "effect": {"damage": {"dice": "8d6", "type": "radiant"}}}}]}))
        .unwrap()
    };
    for (spares, note) in [(serde_json::Value::Null, "placed on ogre alone to spare allies"), (serde_json::json!("chosen"), "1 opponents, 0 allies")] {
        let mut caster = block("cleric", 20, 10);
        caster.actions.push(word(spares));
        let mut state = encounter(
            vec![caster, block("friend", 20, 10), block("ogre", 50, 12)],
            vec![fighter("cleric", "party", 20), fighter("friend", "party", 20), fighter("ogre", "monsters", 50)],
        );
        state.combatants[1].engagement = vec!["ogre".into()];
        state.combatants[2].engagement = vec!["friend".into()];
        let plan = choose_action(&state, "cleric");
        assert!(plan.area.as_deref().unwrap().contains(note), "{:?}", plan.area);
        assert_eq!(plan.targets, vec!["ogre"]);
    }
}

fn prose_plan(shape: &str) -> Plan {
    let breath: AbilityEntry = serde_json::from_value(serde_json::json!({
        "id": "fire-breath", "name": "Fire Breath", "kind": "modeled",
        "desc": format!("Dexterity Saving Throw: DC 21, each creature in a {shape}. Failure: 59 (17d6) Fire damage."),
        "effects": [{"saving_throw": {"ability": "dex", "dc": 21, "half_on_success": true, "no_damage_on_success": false,
            "repeat_save": null, "two_stage": null, "hp_gate": null, "creature_type_gate": null,
            "damage": [{"dice": "17d6", "type": "fire"}]}}]
    }))
    .unwrap();
    let mut state = claw_duel(["1d8", "1d8"], [80, 80]);
    state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap().stat_block.actions.push(breath);
    choose_action(&state, "ogre")
}

#[test]
fn breath_shape_is_read_from_prose() {
    let plan = prose_plan("60-foot Cone");
    assert_eq!(plan.action_id, "fire-breath");
    assert_eq!(plan.targets.len(), 2);
    assert!(plan.area.unwrap().contains("large area, 4 targets assumed (2 opponents, 0 allies, 2 wasted); shape read"));
}

#[test]
fn a_shape_with_two_sizes_is_planned_as_an_area() {
    // The import dropped the second hyphen of most "5-foot-wide" texts.
    for (shape, class) in [
        ("90-foot-long, 5-footwide Line", "medium area"),
        ("120-foot-long, 10-foot-wide Line", "large area"),
        ("10-foot-radius, 40-foot-high Cylinder", "small area"),
    ] {
        let plan = prose_plan(shape);
        assert_eq!(plan.targets.len(), 2, "{shape}");
        assert!(plan.area.as_deref().is_some_and(|a| a.contains(class)), "{shape}: {:?}", plan.area);
    }
}

#[test]
fn fingerprint_changes_with_any_constant() {
    let base = fingerprint(&PolicyConstants::default());
    assert_eq!(base, fingerprint(&PolicyConstants::default()));
    let mut c = PolicyConstants::default();
    c.apply("policy.weights.control", &serde_json::json!(0.5)).unwrap();
    assert_ne!(base, fingerprint(&c));
    assert_eq!(c.apply("hp", &serde_json::json!(1)), Ok(false));
    assert!(c.apply("policy.nope", &serde_json::json!(1)).is_err());
}

#[test]
fn decisions_are_deterministic() {
    let state = claw_duel(["1d8", "1d8"], [20, 20]);
    let a = choose_action(&state, "ogre").log_line();
    let b = choose_action(&state, "ogre").log_line();
    assert_eq!(a, b);
    assert!(a.starts_with("DECISION ogre action: claw -> a | reason: top-priority target a"), "{a}");
}

#[test]
fn standard_party_blocks_yield_plans() {
    let mut ogre = block("ogre", 59, 11);
    ogre.actions.push(melee("club", 6, "2d8"));
    for archetype in crate::party::ARCHETYPES {
        for level in [1u8, 5, 11, 20] {
            let id = crate::party::block_id(archetype, level);
            let pc: StatBlock = serde_json::from_str(crate::embedded::party_member_json(&id).unwrap()).unwrap();
            let hp = pc.hit_points.average;
            let state = encounter(vec![pc, ogre.clone()], vec![fighter(&id, "party", hp), fighter("ogre", "monsters", 59)]);
            let plan = choose(&state, &id, Section::Action, &PolicyConstants::default()).unwrap_or_else(|| panic!("{id} found no plan"));
            assert_eq!(plan.actor_id, id);
            assert_eq!(plan.targets, ["ogre"], "{id}: {}", plan.reason);
        }
    }
}
