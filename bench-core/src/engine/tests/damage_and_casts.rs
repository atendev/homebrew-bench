use super::*;

#[test]
fn conditional_damage_is_skipped_without_the_condition() {
    let mut state = attack_state(
        vec![gated("1d1", 4, DamageType::Piercing, None, false), gated("1d1", 9, DamageType::Piercing, Some(Condition::Grappled), false)],
        vec![],
        |_, _| {},
    );
    assert_eq!(bite_damage(&mut state), 5);
}

#[test]
fn conditional_damage_applies_with_the_condition() {
    let mut state = attack_state(
        vec![gated("1d1", 4, DamageType::Piercing, None, false), gated("1d1", 9, DamageType::Piercing, Some(Condition::Grappled), false)],
        vec![],
        |_, fighter| fighter.conditions.push(condition_from(Condition::Grappled, "someone-else")),
    );
    assert_eq!(bite_damage(&mut state), 15);
}

#[test]
fn conditional_damage_from_actor_needs_the_condition_applied_by_the_actor() {
    let damage = || vec![gated("1d1", 4, DamageType::Piercing, None, false), gated("1d1", 9, DamageType::Piercing, Some(Condition::Grappled), true)];
    let mut by_other = attack_state(damage(), vec![], |_, fighter| fighter.conditions.push(condition_from(Condition::Grappled, "ogre")));
    assert_eq!(bite_damage(&mut by_other), 5);
    let mut by_actor = attack_state(damage(), vec![], |_, fighter| fighter.conditions.push(condition_from(Condition::Grappled, "goblin")));
    assert_eq!(bite_damage(&mut by_actor), 15);
}

#[test]
fn resistance_applies_to_each_damage_entry_separately() {
    let mut state = attack_state(
        vec![gated("1d1", 9, DamageType::Piercing, None, false), gated("1d1", 9, DamageType::Slashing, None, false)],
        vec![],
        |block, _| block.damage_resistances.push(DamageType::Slashing),
    );
    assert_eq!(bite_damage(&mut state), 10 + 5);
}

#[test]
fn on_hit_damage_effect_resolves_after_the_attack() {
    let mut state = attack_state(
        vec![gated("1d1", 4, DamageType::Piercing, None, false)],
        vec![Effect::Damage(DamageEffect { first: gated("1d1", 3, DamageType::Fire, None, false), plus: vec![] })],
        |_, _| {},
    );
    assert_eq!(bite_damage(&mut state), 5 + 4);
}

#[test]
fn conditional_damage_gates_failed_save_damage() {
    let damage = || vec![gated("1d1", 4, DamageType::Fire, None, false), gated("1d1", 9, DamageType::Fire, Some(Condition::Restrained), false)];
    assert_eq!(save_damage(1000, false, damage(), |_, _| {}), 5);
    let restrained = |_: &mut StatBlock, fighter: &mut Combatant| fighter.conditions.push(condition_from(Condition::Restrained, "goblin"));
    assert_eq!(save_damage(1000, false, damage(), restrained), 15);
}

#[test]
fn resistance_applies_before_halving_on_a_successful_save() {
    let damage = vec![gated("1d1", 9, DamageType::Slashing, None, false)];
    assert_eq!(save_damage(-1000, true, damage.clone(), |_, _| {}), 5);
    assert_eq!(save_damage(-1000, true, damage, |block, _| block.damage_resistances.push(DamageType::Slashing)), 2);
}

#[test]
fn conditional_effect_damage_skips_targets_without_the_condition() {
    let damage = || vec![gated("1d1", 4, DamageType::Piercing, None, false)];
    let on_hit = || vec![Effect::Damage(DamageEffect { first: gated("1d1", 9, DamageType::Fire, Some(Condition::Prone), false), plus: vec![] })];
    assert_eq!(bite_damage(&mut attack_state(damage(), on_hit(), |_, _| {})), 5);
    let prone = |_: &mut StatBlock, fighter: &mut Combatant| fighter.conditions.push(condition_from(Condition::Prone, "goblin"));
    assert_eq!(bite_damage(&mut attack_state(damage(), on_hit(), prone)), 15);
}

#[test]
fn conditional_damage_serializes_only_when_set() {
    let plain = serde_json::to_value(gated("1d6", 0, DamageType::Fire, None, false)).unwrap();
    assert!(plain.get("if_target").is_none() && plain.get("if_target_from_actor").is_none());
    let json = r#"{"dice":"1d6","type":"fire","if_target":"grappled","if_target_from_actor":true}"#;
    let parsed: Damage = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.if_target, Some(Condition::Grappled));
    assert!(parsed.if_target_from_actor);
}

#[test]
fn damage_entries_refuse_unknown_keys() {
    let entry = r#""dice":"1d6","type":"fire""#;
    let nested = format!(r#"{{{entry},"plus":[{{{entry}}}]}}"#);
    let attack = |damage: &str| format!(r#"{{"attack":{{"modifier":5,"reach":5,"target_count":1,"damage":[{damage}]}}}}"#);
    let effect = |fields: &str| format!(r#"{{"damage":{{{fields}}}}}"#);
    let refused = |json: String, key: &str| {
        let error = serde_json::from_str::<Effect>(&json).expect_err(&json).to_string();
        assert!(error.contains(&format!("unknown field `{key}`")), "{error}");
    };
    serde_json::from_str::<Effect>(&attack(&format!("{{{entry}}}"))).unwrap();
    serde_json::from_str::<Effect>(&effect(&format!(r#"{entry},"plus":[{{{entry}}}]"#))).unwrap();
    refused(attack(&nested), "plus");
    refused(effect(&format!(r#"{entry},"plus":[{nested}]"#)), "plus");
    refused(effect(&format!(r#"{entry},"magcial":true"#)), "magcial");
}

#[test]
fn casts_take_save_dc_and_attack_bonus_from_the_caster() {
    let block = caster_block(1);
    let (effects, _) = bound_cast_effects(&block, &SpellBook::srd().unwrap(), &cast("fireball", Some(3))).unwrap();
    assert!(matches!(&effects[0], Effect::Area(a) if matches!(&*a.effect, Effect::SavingThrow(s) if s.dc == 15)));
    let (effects, _) = bound_cast_effects(&block, &SpellBook::srd().unwrap(), &cast("fire-bolt", None)).unwrap();
    assert!(matches!(&effects[0], Effect::Attack(a) if a.modifier == 7));
}

#[test]
fn heal_casts_add_the_spellcasting_modifier() {
    let (effects, _) = bound_cast_effects(&caster_block(1), &SpellBook::srd().unwrap(), &cast("cure-wounds", Some(1))).unwrap();
    assert!(matches!(&effects[0], Effect::Heal(h) if h.modifier == 3));
}

#[test]
fn cantrip_dice_scale_at_levels_5_11_and_17() {
    for (level, dice) in [(4, "1d10"), (5, "2d10"), (11, "3d10"), (17, "4d10")] {
        let (effects, _) = bound_cast_effects(&caster_block(level), &SpellBook::srd().unwrap(), &cast("fire-bolt", None)).unwrap();
        let Effect::Attack(a) = &effects[0] else { panic!("fire bolt is an attack") };
        assert_eq!(a.damage[0].dice, dice, "level {level}");
    }
    let (effects, _) = bound_cast_effects(&caster_block(17), &SpellBook::srd().unwrap(), &cast("fireball", Some(3))).unwrap();
    assert!(
        matches!(&effects[0], Effect::Area(a) if matches!(&*a.effect, Effect::SavingThrow(s) if s.damage[0].dice == "8d6")),
        "leveled spells do not scale"
    );
}

#[test]
fn srd_combat_cantrips_scale_their_damage_dice() {
    let cantrips = [
        ("acid-splash", "d6"),
        ("chill-touch", "d10"),
        ("poison-spray", "d12"),
        ("ray-of-frost", "d8"),
        ("sacred-flame", "d8"),
        ("shocking-grasp", "d8"),
        ("starry-wisp", "d8"),
        ("vicious-mockery", "d6"),
    ];
    let book = SpellBook::srd().unwrap();
    for (id, die) in cantrips {
        let spell = book.get(id).unwrap_or_else(|| panic!("{id} is modeled"));
        assert_eq!(spell.level, 0, "{id}");
        for (level, count) in [(4, 1), (5, 2), (10, 2), (11, 3), (17, 4)] {
            let (effects, _) = bound_cast_effects(&caster_block(level), &book, &cast(id, None)).unwrap();
            assert_eq!(damage_dice(&effects[0]), vec![(format!("{count}{die}"), 0)], "{id} at level {level}");
        }
    }
}

#[test]
fn save_cantrips_deal_nothing_on_a_success() {
    let book = SpellBook::srd().unwrap();
    for id in ["acid-splash", "sacred-flame", "vicious-mockery"] {
        let effect = &book.get(id).unwrap().effects[0];
        let save = match effect {
            Effect::Area(a) => match a.effect.as_ref() {
                Effect::SavingThrow(s) => s,
                _ => panic!("{id} wraps a save"),
            },
            Effect::SavingThrow(s) => s,
            _ => panic!("{id} is a save"),
        };
        assert!(save.no_damage_on_success && !save.half_on_success, "{id}");
    }
    let Effect::Area(splash) = &book.get("acid-splash").unwrap().effects[0] else { panic!("acid splash is an area") };
    assert!(matches!(splash.area, crate::effect::Area::Sphere { radius: 5 }) && matches!(splash.origin, crate::effect::AreaOrigin::TargetPoint));
}

#[test]
fn disintegrate_deals_nothing_on_a_success() {
    let book = SpellBook::srd().unwrap();
    let Effect::SavingThrow(save) = &book.get("disintegrate").unwrap().effects[0] else { panic!("disintegrate is a save") };
    assert!(save.no_damage_on_success && !save.half_on_success);
}

#[test]
fn every_srd_damaging_save_says_what_a_success_does() {
    fn walk(value: &serde_json::Value, path: String, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(save) = map.get("saving_throw") {
                    let damages = save["damage"].as_array().is_some_and(|d| !d.is_empty());
                    let flagged = save["half_on_success"] == true || save["no_damage_on_success"] == true;
                    if damages && !flagged {
                        out.push(path.clone());
                    }
                }
                for (key, child) in map {
                    walk(child, format!("{path}.{key}"), out);
                }
            }
            serde_json::Value::Array(items) => {
                for (i, child) in items.iter().enumerate() {
                    walk(child, format!("{path}[{i}]"), out);
                }
            }
            _ => {}
        }
    }
    let file: serde_json::Value = serde_json::from_str(crate::embedded::spell_effects_json()).unwrap();
    let mut unflagged = Vec::new();
    walk(&file, String::new(), &mut unflagged);
    assert!(unflagged.is_empty(), "damaging saves with full damage on a success: {unflagged:?}");
}

#[test]
fn ray_of_frost_slows_the_target_through_its_next_turn() {
    let book = SpellBook::srd().unwrap();
    let Effect::Attack(ray) = &book.get("ray-of-frost").unwrap().effects[0] else { panic!("ray of frost is an attack") };
    assert!(matches!(
        &ray.on_hit[..],
        [Effect::TimedModifier(m)] if m.target == ModifierTarget::Speed
            && matches!(m.change, ModifierChange::Add(-10))
            && matches!(m.duration, Duration::UntilEndOfNextTurn)
            && m.bearer == crate::effect::ModifierBearer::Target
    ));
    for id in ["chill-touch", "shocking-grasp"] {
        let Effect::Attack(touch) = &book.get(id).unwrap().effects[0] else { panic!("{id} is an attack") };
        assert!(touch.reach == Some(5) && touch.range.is_none(), "{id} is a melee spell attack");
    }
}

#[test]
fn fireball_at_level_5_rolls_10d6() {
    assert_eq!(
        damage_dice(&bound("fireball", Some(5))[0]),
        [("10d6".to_string(), 0)]
    );
    assert_eq!(
        damage_dice(&bound("fireball", Some(3))[0]),
        [("8d6".to_string(), 0)]
    );
}

#[test]
fn magic_missile_at_level_3_makes_five_darts() {
    let effects = bound("magic-missile", Some(3));
    assert_eq!(effects.len(), 5);
    assert!(
        effects
            .iter()
            .all(|e| damage_dice(e) == [("1d4".to_string(), 1)]),
        "{effects:?}"
    );
}

#[test]
fn scorching_ray_at_level_3_makes_four_rays() {
    let effects = bound("scorching-ray", Some(3));
    assert_eq!(effects.len(), 4);
    assert!(effects
        .iter()
        .all(|e| matches!(e, Effect::Attack(a) if a.target_count == 1)));
}

#[test]
fn cure_wounds_at_level_2_heals_4d8_plus_the_modifier() {
    let effects = bound("cure-wounds", Some(2));
    assert!(
        matches!(&effects[0], Effect::Heal(h) if h.dice.as_deref() == Some("4d8") && h.modifier == 3),
        "{effects:?}"
    );
}

#[test]
fn disintegrate_deals_10d6_plus_40() {
    assert_eq!(
        damage_dice(&bound("disintegrate", None)[0]),
        [("10d6".to_string(), 40)]
    );
    assert_eq!(
        damage_dice(&bound("disintegrate", Some(7))[0]),
        [("13d6".to_string(), 40)]
    );
}

#[test]
fn heal_at_level_7_heals_exactly_80_without_dice() {
    let mut ally = test_combatant("pc", "pc", 200, "ally");
    ally.hp = 1;
    let mut state = test_encounter(
        vec![slotted_caster("heal", Some(7)), pc_block("pc", 200)],
        vec![test_combatant("mage", "mage", 30, "ally"), ally],
    );
    state.settings.pc_dice = PcDice::Ask;
    let cursor = state.rng.cursor;
    let events = act(&mut state, "mage", "heal", &["pc"]).unwrap();
    assert!(state.pending.is_none(), "{events:?}");
    assert_eq!(state.rng.cursor, cursor, "no dice drawn");
    assert_eq!(state.combatants[1].hp, 81);
    assert_eq!(state.combatants[0].resources["mage:slot:7"], 1);
}

#[test]
fn a_homebrew_entry_in_state_resolves_a_cast_and_a_missing_id_stays_unmodeled() {
    let with = ember_duel(vec![ember_bolt()]);
    assert!(with.iter().all(|e| e.kind != "unmodeled_cast"), "{with:?}");
    assert!(with.iter().any(|e| e.kind == "attack"), "{with:?}");
    let without = ember_duel(vec![]);
    assert!(without.iter().any(|e| e.kind == "unmodeled_cast"), "{without:?}");
}

#[test]
fn homebrew_spells_stay_out_of_a_state_that_has_none() {
    let state = test_encounter(vec![pc_block("pc", 20)], vec![test_combatant("pc", "pc", 20, "ally")]);
    let text = serde_json::to_string(&state).unwrap();
    assert!(!text.contains("homebrew_spells"));
    let loaded: EncounterState = serde_json::from_str(&text).unwrap();
    assert!(loaded.homebrew_spells.is_empty());
    assert_eq!(serde_json::to_string(&loaded).unwrap(), text);
    let mut with = state.clone();
    with.homebrew_spells = vec![ember_bolt()];
    assert_ne!(with.game_hash(), state.game_hash());
}

#[test]
fn an_extra_targets_rule_raises_an_attack_target_count() {
    let spell: crate::spell::SpellEffect = serde_json::from_value(serde_json::json!({
        "id": "test-bolts", "name": "Test Bolts", "source": "test", "level": 2, "casting_time": "action", "concentration": false,
        "effects": [{"attack": {"modifier": 0, "target_count": 1, "damage": [{"dice": "1d6", "type": "fire"}]}}],
        "scaling": [{"effect_index": 0, "per_slot": {"extra_targets": {"count": 1}}}],
    }))
    .unwrap();
    let effects = scaled_effects(&spell, 4).unwrap();
    assert!(
        matches!(&effects[0], Effect::Attack(a) if a.target_count == 3),
        "{effects:?}"
    );
    assert!(
        matches!(&scaled_effects(&spell, 2).unwrap()[0], Effect::Attack(a) if a.target_count == 1)
    );
}

#[test]
fn hold_monster_at_level_6_resolves_against_every_target() {
    let mut blocks = vec![slotted_caster("hold-monster", Some(6))];
    let mut combatants = vec![test_combatant("mage", "mage", 30, "ally")];
    for id in ["a", "b"] {
        blocks.push(test_stat_block(id, id, 20, 10));
        combatants.push(test_combatant(id, id, 20, "enemy"));
    }
    let mut state = test_encounter(blocks, combatants);
    let events = act(&mut state, "mage", "hold-monster", &["a", "b"]).unwrap();
    let saves: Vec<_> = events
        .iter()
        .filter(|e| e.kind == "save")
        .filter_map(|e| e.target_id.clone())
        .collect();
    assert_eq!(saves, ["a", "b"]);
}

#[test]
fn a_slot_below_the_spell_level_or_on_a_cantrip_is_refused() {
    let mut state = test_encounter(
        vec![
            slotted_caster("fireball", Some(2)),
            test_stat_block("ogre", "Ogre", 50, 10),
        ],
        vec![
            test_combatant("mage", "mage", 30, "ally"),
            test_combatant("ogre", "ogre", 50, "enemy"),
        ],
    );
    let err = act(&mut state, "mage", "fireball", &["ogre"]).unwrap_err();
    assert!(
        matches!(&err, EngineError::Invalid(m) if m.contains("level 3") && m.contains("level 2")),
        "{err:?}"
    );
    assert!(!state.combatants[0].resources.contains_key("mage:slot:2"));
    let mut state = test_encounter(
        vec![
            slotted_caster("fire-bolt", Some(1)),
            test_stat_block("ogre", "Ogre", 50, 10),
        ],
        vec![
            test_combatant("mage", "mage", 30, "ally"),
            test_combatant("ogre", "ogre", 50, "enemy"),
        ],
    );
    let err = act(&mut state, "mage", "fire-bolt", &["ogre"]).unwrap_err();
    assert!(
        matches!(&err, EngineError::Invalid(m) if m.contains("cantrip")),
        "{err:?}"
    );
}

#[test]
fn a_leveled_spell_with_no_slot_level_does_not_scale_with_caster_level() {
    let (effects, _) = bound_cast_effects(&caster_block(17), &SpellBook::srd().unwrap(), &cast("fireball", None)).unwrap();
    assert_eq!(damage_dice(&effects[0]), [("8d6".to_string(), 0)]);
    let (effects, _) = bound_cast_effects(&caster_block(17), &SpellBook::srd().unwrap(), &cast("fire-bolt", None)).unwrap();
    assert_eq!(damage_dice(&effects[0]), [("4d10".to_string(), 0)]);
}

#[test]
fn an_upcast_clause_event_appears_only_on_an_upcast() {
    let clause_lines = |slot: Option<u8>| {
        let mut state = test_encounter(
            vec![
                slotted_caster("dominate-person", slot),
                test_stat_block("ogre", "Ogre", 500, 10),
            ],
            vec![
                test_combatant("mage", "mage", 30, "ally"),
                test_combatant("ogre", "ogre", 500, "enemy"),
            ],
        );
        let events = act(&mut state, "mage", "dominate-person", &["ogre"]).unwrap();
        events
            .into_iter()
            .filter(|e| e.kind == "upcast_clause")
            .map(|e| e.message)
            .collect::<Vec<_>>()
    };
    let at_six = clause_lines(Some(6));
    assert_eq!(at_six.len(), 1, "{at_six:?}");
    assert!(at_six[0].starts_with("mage casts dominate-person at level 6") && at_six[0].contains("Concentration can last longer") && at_six[0].contains("7 (up to 1 hour)"), "{at_six:?}");
    assert!(clause_lines(Some(5)).is_empty());
    assert!(clause_lines(None).is_empty());
}

#[test]
fn leveled_casts_spend_a_slot_and_refuse_without_one() {
    let mut block = caster_block(1);
    block.spell_slots = Some(vec![1]);
    block.actions.push(ability("cure-wounds", vec![Effect::Cast(cast("cure-wounds", Some(1)))], None));
    let mut state = test_encounter(vec![block], vec![test_combatant("mage", "mage", 30, "ally")]);
    let entry = state.stat_blocks[0].stat_block.actions[0].clone();
    assert!(ability_ready(&state, "mage", &entry));
    act(&mut state, "mage", "cure-wounds", &["mage"]).unwrap();
    assert_eq!(state.combatants[0].resources["mage:slot:1"], 1);
    assert!(!ability_ready(&state, "mage", &entry));
    state.combatants[0].action_economy = ActionEconomy::default();
    let err = act(&mut state, "mage", "cure-wounds", &["mage"]).unwrap_err();
    assert!(matches!(err, EngineError::Illegal(m) if m.contains("spell slot")));
}

#[test]
fn bonus_action_runs_once_per_turn_beside_the_action() {
    let mut block = pc_block("pc", 40);
    block.bonus_actions.push(ability("second-wind", vec![fx(serde_json::json!({"heal": {"dice": "1d1", "modifier": 9}}))], None));
    block.actions.push(ability("wait", vec![], None));
    let mut pc = test_combatant("pc", "pc", 40, "ally");
    pc.hp = 10;
    let mut state = test_encounter(vec![block], vec![pc]);
    act(&mut state, "pc", "second-wind", &["pc"]).unwrap();
    assert_eq!(state.combatants[0].hp, 20);
    assert!(state.combatants[0].action_economy.bonus_action_used);
    let err = act(&mut state, "pc", "second-wind", &["pc"]).unwrap_err();
    assert!(matches!(err, EngineError::Illegal(m) if m.contains("bonus action")));
    act(&mut state, "pc", "wait", &[]).unwrap();
}

#[test]
fn reactions_run_off_turn_once_until_the_owner_starts_a_turn() {
    let mut block = caster_block(1);
    block.spell_slots = Some(vec![4]);
    block.reactions.push(ability("shield", vec![Effect::Cast(cast("shield", Some(1)))], None));
    let mut state = test_encounter(
        vec![block, test_stat_block("brute", "Brute", 50, 10)],
        vec![test_combatant("brute", "brute", 50, "enemy"), test_combatant("mage", "mage", 30, "ally")],
    );
    assert_eq!(state.active_turn.as_deref(), Some("brute"));
    act(&mut state, "mage", "shield", &["mage"]).unwrap();
    assert_eq!(ac_modifier(&state, &state.combatants[1].clone()), 5);
    let err = act(&mut state, "mage", "shield", &["mage"]).unwrap_err();
    assert!(matches!(err, EngineError::Illegal(m) if m.contains("reaction")));
    end_turn_step(&mut state).unwrap();
    assert!(!state.combatants[1].action_economy.reaction_used);
}
