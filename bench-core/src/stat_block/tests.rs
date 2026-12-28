use super::*;

#[test]
fn an_until_save_with_no_dc_outside_a_saves_on_failure_is_refused_at_load() {
    use serde_json::json;
    let load = |section: &str, effect: serde_json::Value| {
        let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
        let entry = json!({"id": "snare", "name": "Snare", "effects": [effect]});
        block.as_object_mut().unwrap().entry(section).or_insert(json!([])).as_array_mut().unwrap().push(entry);
        serde_json::from_value::<StatBlock>(block).map(|_| ()).map_err(|e| e.to_string())
    };
    let until = |dc: serde_json::Value| json!({"until_save": {"ability": "wis", "dc": dc}});
    let bare = json!({"until_save": {"ability": "wis"}});
    let held = |duration: &serde_json::Value| json!({"condition": {"condition": "restrained", "duration": duration}});
    let slowed = |duration: &serde_json::Value, on_end: serde_json::Value| {
        json!({"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": duration, "on_end": on_end}})
    };
    let save = |on_failure: serde_json::Value| {
        json!({"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [on_failure]}})
    };
    let area = |effect: serde_json::Value| json!({"area": {"area": {"sphere": {"radius": 5}}, "origin": "target_point", "effect": effect}});
    let hit = |effect: serde_json::Value| json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1,"damage": [], "on_hit": [effect]}});

    for section in ["actions", "traits", "reactions"] {
        let err = load(section, held(&bare)).unwrap_err();
        assert!(err.starts_with("snare: an until_save duration here needs a \"dc\""), "{err}");
        assert!(err.contains("on_failure"), "{err}");
    }
    for refused in [
        slowed(&bare, json!([])),
        hit(held(&bare)),
        area(held(&bare)),
        save(area(held(&bare))),
        slowed(&json!("permanent"), json!([held(&bare)])),
        save(slowed(&bare, json!([held(&bare)]))),
    ] {
        assert!(load("actions", refused.clone()).unwrap_err().contains("needs a \"dc\""), "{refused}");
    }
    for dc in [0, -1] {
        for effect in [held(&until(dc.into())), save(held(&until(dc.into()))), slowed(&json!("permanent"), json!([held(&until(dc.into()))]))] {
            let err = load("actions", effect).unwrap_err();
            assert!(err.contains(&format!("an until_save dc must be 1 or more, not {dc}")), "{err}");
        }
    }
    for accepted in [
        held(&until(12.into())),
        slowed(&json!("permanent"), json!([held(&until(12.into()))])),
        save(held(&bare)),
        save(slowed(&bare, json!([]))),
        area(save(held(&bare))),
        hit(save(held(&bare))),
    ] {
        load("actions", accepted.clone()).unwrap_or_else(|e| panic!("{accepted}: {e}"));
    }
}

#[test]
fn a_summon_in_a_stat_block_ability_gets_the_loader_rules() {
    use serde_json::json;
    let base: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
    let load = |section: &str, effect: serde_json::Value| {
        let mut block = base.clone();
        let entry = json!({"id": "call", "name": "Call", "effects": [effect]});
        block.as_object_mut().unwrap().entry(section).or_insert(json!([])).as_array_mut().unwrap().push(entry);
        serde_json::from_value::<StatBlock>(block).map(|_| ()).map_err(|e| e.to_string())
    };
    let summon = |count: serde_json::Value, template: &serde_json::Value| json!({"summon": {"count": count, "command": "free", "stat_block": template}});
    let mut template = base.clone();
    for list in ["traits", "actions", "bonus_actions", "reactions", "legendary_actions"] {
        template[list] = json!([]);
    }
    let mut unmodeled = template.clone();
    unmodeled["actions"] = json!([{"id": "gaze", "name": "Gaze", "effects": [], "agent_clauses": ["x"]}]);
    let mut formula = template.clone();
    formula["hit_points"]["average"] = json!({"calc": "10 * cast_level"});
    let hit = |effect: serde_json::Value| json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [], "on_hit": [effect]}});

    for section in ["traits", "actions", "bonus_actions", "reactions", "legendary_actions"] {
        load(section, summon(json!(2), &template)).unwrap_or_else(|e| panic!("{section}: {e}"));
        let err = load(section, summon(json!(11), &template)).unwrap_err();
        assert!(err.starts_with("call: summon count reaches 11"), "{section}: {err}");
    }
    for (effect, expected) in [
        (summon(json!(0), &template), "never makes a creature"),
        (summon(json!(1), &unmodeled), "gaze is unmodeled or has agent_clauses"),
        (summon(json!({"calc": "cast_level"}), &template), "takes no formula"),
        (summon(json!(1), &formula), "takes no formula"),
        (summon(json!(1), &json!({"id": "x"})), "summon stat_block:"),
        (hit(summon(json!(11), &template)), "summon count reaches 11"),
    ] {
        let err = load("actions", effect).unwrap_err();
        assert!(err.starts_with("call: ") && err.contains(expected), "{expected}: {err}");
    }
}

#[test]
fn a_stat_block_action_may_hold_a_concentration_tied_until_save() {
    use serde_json::json;
    let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
    let tied = json!({"until_save": {"ability": "wis", "concentration": true}});
    let entry = json!({"id": "snare", "name": "Snare", "effects": [{"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [{"condition": {"condition": "paralyzed", "duration": tied}}]}}]});
    block.as_object_mut().unwrap().entry("actions").or_insert(json!([])).as_array_mut().unwrap().push(entry);
    let loaded: StatBlock = serde_json::from_value(block).unwrap();
    let text = serde_json::to_string(&loaded).unwrap();
    assert!(text.contains(r#""until_save":{"ability":"wis","concentration":true}"#), "{text}");
}

#[test]
fn a_spell_entrys_effects_and_delayed_list_get_the_same_check() {
    use serde_json::json;
    let parse = |field: &str, value: serde_json::Value| {
        let mut entry = json!({"id": "snare", "name": "Snare", "level": 1,"casting_time": "action", "concentration": false, "effects": [], "source": "srd"});
        entry[field] = value;
        serde_json::from_value::<crate::spell::SpellEffect>(entry).map(|_| ()).map_err(|e| e.to_string())
    };
    let held = |duration: serde_json::Value| json!({"condition": {"condition": "restrained", "duration": duration}});
    let bare = json!({"until_save": {"ability": "wis"}});
    for (field, value) in [
        ("effects", json!([held(bare.clone())])),
        ("delayed", json!([{"delay": {"rounds": 1}, "effect": held(bare.clone())}])),
        ("delayed", json!([{"delay": bare.clone(), "effect": held(json!("permanent"))}])),
    ] {
        let err = parse(field, value).unwrap_err();
        assert!(err.contains("needs a \"dc\""), "{field}: {err}");
    }
    parse("delayed", json!([{"delay": {"rounds": 1}, "effect": held(json!({"until_save": {"ability": "wis", "dc": 13}}))}])).unwrap();
}

#[test]
fn a_multiattack_cast_below_its_spell_level_fails_at_load() {
    let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
    assert!(serde_json::from_value::<StatBlock>(block.clone()).is_ok());
    let text = block.to_string().replace(r#""slot_level":3,"spell_id":"acid-arrow""#, r#""slot_level":1,"spell_id":"acid-arrow""#);
    assert_ne!(text, block.to_string(), "the fixture's acid-arrow cast moved");
    block = serde_json::from_str(&text).unwrap();
    let err = serde_json::from_value::<StatBlock>(block).unwrap_err().to_string();
    assert!(err.starts_with("multiattack: a cast's slot level is below the spell's level (acid-arrow is level 2"), "{err}");
}

#[test]
fn a_cantrip_cast_with_a_slot_level_fails_at_load() {
    let block = |slot: serde_json::Value| {
        let mut block: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("adult-black-dragon").unwrap()).unwrap();
        let bolt = serde_json::json!({"id": "bolt", "name": "Bolt", "effects": [{"cast": {"spell_id": "fire-bolt", "slot_level": slot, "upcast": false}}]});
        block["actions"].as_array_mut().unwrap().push(bolt);
        block
    };
    assert!(serde_json::from_value::<StatBlock>(block(serde_json::Value::Null)).is_ok());
    for slot in [0, 1] {
        let err = serde_json::from_value::<StatBlock>(block(slot.into())).unwrap_err().to_string();
        assert!(err.starts_with("bolt: a cantrip's cast names a slot level (fire-bolt is a cantrip"), "{err}");
    }
}

#[test]
fn a_top_level_modifier_without_a_bearer_warns() {
    let block = serde_json::json!({
        "reactions": [
            {"id": "brace", "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": {"rounds": 1}}}]},
            {"id": "parry", "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "triggering_attack"}}]},
        ],
        "actions": [
            {"id": "howl", "effects": [{"timed_modifier": {"target": "speed", "change": "double", "duration": "concentration", "bearer": "self"}}]},
            {"id": "bite", "effects": [{"attack": {"on_hit": [{"timed_modifier": {"target": "speed", "change": "halve", "duration": {"rounds": 1}}}]}}]},
        ],
    });
    let warnings = bearer_warnings(&block);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].starts_with("reactions brace: "));
}

#[test]
fn ability_modifier() {
    assert_eq!(Ability::modifier(10), 0);
    assert_eq!(Ability::modifier(11), 0);
    assert_eq!(Ability::modifier(12), 1);
    assert_eq!(Ability::modifier(9), -1);
}

#[test]
fn round_trip_minimal_stat_block() {
    let block = StatBlock {
        id: "test-goblin".into(),
        name: "Test Goblin".into(),
        source: "test".into(),
        schema_version: "1".into(),
        size: Size::Small,
        size_choice: vec![],
        creature_type: "humanoid".into(),
        alignment: "neutral evil".into(),
        armor_class: vec![ArmorClass {
            value: 15,
            source: Some("leather armor".into()),
        }],
        hit_points: HitPoints {
            average: 7,
            dice: "2d6".into(),
        },
        speeds: {
            let mut m = FastMap::default();
            m.insert("walk".into(), SpeedValue { feet: 30, hover: false });
            m
        },
        ability_scores: AbilityScores {
            strength: 8,
            dexterity: 14,
            constitution: 10,
            intelligence: 10,
            wisdom: 8,
            charisma: 8,
        },
        saving_throws: Default::default(),
        skills: HashMap::new(),
        initiative: 2,
        proficiency_bonus: 2,
        damage_vulnerabilities: vec![],
        damage_resistances: vec![],
        damage_immunities: vec![],
        condition_immunities: vec![],
        senses: Senses {
            passive_perception: 9,
            ..Default::default()
        },
        languages: vec![],
        challenge_rating: Some(0.25),
        xp: Some(50),
        lair_xp: None,
        traits: vec![],
        actions: vec![],
        bonus_actions: vec![],
        reactions: vec![],
        legendary_actions: vec![],
        legendary_uses_per_round: 0,
        class: None,
        level: None,
        spell_slots: None,
        dying: false,
        death_saves: DeathSaves::default(),
        gear: vec![],
        spellcasting: None,
        notes: vec![],
        pasted_source: None,
        intake_flags: vec![],
    };
    let json = serde_json::to_string(&block).unwrap();
    let parsed: StatBlock = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.id, block.id);
    assert_eq!(parsed.ability_scores.dexterity, 14);
}

fn kobold_with(edit: impl FnOnce(&mut serde_json::Value)) -> Result<StatBlock, String> {
    let mut value: serde_json::Value = serde_json::from_str(crate::embedded::fixture_json("kobold-warrior").unwrap()).unwrap();
    edit(&mut value);
    serde_json::from_value(value).map_err(|e| e.to_string())
}

fn sunlight() -> serde_json::Value {
    serde_json::json!({"roll_modifier": {"lighting": "sunlight", "disposition": "disadvantage", "target": "attack_rolls"}})
}

#[test]
fn a_roll_modifier_on_a_trait_loads() {
    let block = kobold_with(|v| v["traits"][1]["effects"] = serde_json::json!([sunlight()])).unwrap();
    assert!(matches!(block.traits[1].effects[0], Effect::RollModifier(_)));
}

#[test]
fn a_roll_modifier_outside_a_trait_is_refused_at_load() {
    let refused = [
        kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!([sunlight()])),
        kobold_with(|v| v["actions"][0]["effects"][0]["attack"]["on_hit"] = serde_json::json!([sunlight()])),
        kobold_with(|v| v["traits"][1]["effects"] = serde_json::json!([{"area": {"area": {"sphere": {"radius": 10}}, "origin": "target_point", "effect": sunlight(), "target_count": null}}])),
        kobold_with(|v| v["bonus_actions"] = serde_json::json!([{"id": "glare", "name": "Glare", "effects": [sunlight()]}])),
        kobold_with(|v| v["legendary_actions"] = serde_json::json!([{"id": "glare", "name": "Glare", "effects": [sunlight()]}])),
    ];
    for result in refused {
        let err = result.expect_err("refused");
        assert!(err.contains("a roll modifier is a trait effect"), "{err}");
    }
}

#[test]
fn magic_resistance_is_refused_anywhere_but_once_on_a_trait_with_no_usage() {
    let effect = || serde_json::json!({"magic_resistance": {"saves": "advantage"}});
    let resist = |id: &str| serde_json::json!({"id": id, "name": id, "effects": [effect()]});
    let block = kobold_with(|v| v["traits"] = serde_json::json!([resist("a")])).unwrap();
    assert!(block.magic_resistance().is_some());
    let mut limited = resist("a");
    limited["usage"] = serde_json::json!({"per_day": {"uses": 1}});
    let refused = [
        (kobold_with(|v| v["traits"] = serde_json::json!([resist("a"), resist("b")])), "once per stat block"),
        (kobold_with(|v| v["traits"] = serde_json::json!([limited])), "takes no usage"),
        (kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!([effect()])), "a trait effect of its own"),
        (kobold_with(|v| v["actions"][0]["effects"][0]["attack"]["on_hit"] = serde_json::json!([effect()])), "a trait effect of its own"),
    ];
    for (result, why) in refused {
        let err = result.expect_err("refused");
        assert!(err.contains(why), "{err}");
    }
    let spell = serde_json::json!({"id": "ward", "name": "Ward", "source": "homebrew", "pasted_source": "Ward.",
        "level": 1, "casting_time": "action", "concentration": false, "effects": [effect()]});
    let err = crate::spell::SpellEffect::parse(spell).expect_err("refused");
    assert!(err.contains("a trait effect"), "{err}");
}

#[test]
fn a_zone_in_a_stat_block_is_refused_at_load() {
    let zone = serde_json::json!({"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["enter"],
        "effect": {"saving_throw": {"ability": "wis", "dc": 12, "half_on_success": false, "no_damage_on_success": true, "damage": []}}}});
    let err = kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!([zone])).expect_err("refused");
    assert!(err.contains("a zone is only a top-level effect of a spell"), "{err}");
}

#[test]
fn break_concentration_in_a_stat_block_is_allowed_only_in_a_saving_throws_on_failure() {
    let save = |on_failure: serde_json::Value, on_hit: bool| {
        if on_hit {
            serde_json::json!([{"attack": {"modifier": 5, "target_count": 1, "damage": [], "on_hit": on_failure}}])
        } else {
            serde_json::json!([{"saving_throw": {"ability": "con", "dc": 12, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure}}])
        }
    };
    kobold_with(|v| v["actions"][0]["effects"] = save(serde_json::json!(["break_concentration"]), false)).expect("a failed save may break concentration");
    let top = kobold_with(|v| v["actions"][0]["effects"] = serde_json::json!(["break_concentration"])).expect_err("refused at top level");
    assert!(top.contains("break_concentration belongs in"), "{top}");
    let on_hit = kobold_with(|v| v["actions"][0]["effects"] = save(serde_json::json!(["break_concentration"]), true)).expect_err("refused in on_hit");
    assert!(on_hit.contains("break_concentration belongs in"), "{on_hit}");
}

#[test]
fn a_roll_modifier_in_a_timed_modifiers_on_end_is_refused_at_load() {
    let timed = serde_json::json!([{"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1}, "on_end": [sunlight()]}}]);
    let refused = [
        kobold_with(|v| v["actions"][0]["effects"] = timed.clone()),
        kobold_with(|v| v["traits"][1]["effects"] = timed.clone()),
        kobold_with(|v| v["bonus_actions"] = serde_json::json!([{"id": "glare", "name": "Glare", "effects": timed.clone()}])),
    ];
    for result in refused {
        let err = result.expect_err("refused");
        assert!(err.contains("a roll modifier is a trait effect"), "{err}");
    }
}

#[test]
fn a_roll_modifier_keyed_to_unspecified_is_refused_at_load() {
    for key in ["unspecified", "normal"] {
        let err = kobold_with(|v| {
            let mut m = sunlight();
            m["roll_modifier"]["lighting"] = key.into();
            v["traits"][1]["effects"] = serde_json::json!([m]);
        })
        .expect_err("refused");
        assert!(err.contains("can't be keyed to unspecified lighting"), "{err}");
    }
}

fn parry() -> serde_json::Value {
    serde_json::json!({
        "id": "parry", "name": "Parry", "kind": "modeled",
        "trigger": {"hit_by_attack_roll": {"attack": "melee"}},
        "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": "triggering_attack"}}]
    })
}

#[test]
fn a_hit_trigger_on_a_reaction_loads_and_round_trips() {
    let block = kobold_with(|v| v["reactions"] = serde_json::json!([parry()])).unwrap();
    let trigger = block.reactions[0].trigger.expect("trigger");
    assert_eq!(trigger, ReactionTrigger::HitByAttackRoll { attack: crate::effect::AttackFilter::Melee });
    let value = serde_json::to_value(&block.reactions[0]).unwrap();
    assert_eq!(value["trigger"], parry()["trigger"]);
    assert_eq!(value["effects"][0]["timed_modifier"]["duration"], "triggering_attack");
    assert!(serde_json::to_value(&block.actions[0]).unwrap().get("trigger").is_none());
}

#[test]
fn a_trigger_outside_reactions_is_refused_at_load() {
    let refused = [
        kobold_with(|v| v["actions"] = serde_json::json!([parry()])),
        kobold_with(|v| v["bonus_actions"] = serde_json::json!([parry()])),
        kobold_with(|v| v["legendary_actions"] = serde_json::json!([parry()])),
        kobold_with(|v| v["traits"] = serde_json::json!([parry()])),
    ];
    for result in refused {
        let err = result.expect_err("refused");
        assert!(err.contains("a trigger belongs on a reaction"), "{err}");
    }
}

#[test]
fn a_spell_cast_trigger_loads_on_a_reaction_and_is_refused_elsewhere() {
    let counter = || {
        serde_json::json!({
            "id": "counterspell", "name": "Counterspell", "kind": "modeled",
            "trigger": {"spell_cast": {"caster": "enemy"}},
            "effects": [{"counter_spell": {"dc": 0}}]
        })
    };
    let block = kobold_with(|v| v["reactions"] = serde_json::json!([counter()])).unwrap();
    assert_eq!(block.reactions[0].trigger, Some(ReactionTrigger::enemy_spell_cast()));
    assert_eq!(serde_json::to_value(&block.reactions[0]).unwrap()["trigger"], counter()["trigger"]);
    let err = kobold_with(|v| v["actions"] = serde_json::json!([counter()])).expect_err("refused");
    assert!(err.contains("a trigger belongs on a reaction"), "{err}");
}

#[test]
fn a_spell_cast_trigger_reads_within_feet_and_refuses_zero() {
    let counter = |within: serde_json::Value| {
        serde_json::json!({
            "id": "ward", "name": "Ward", "kind": "modeled",
            "trigger": {"spell_cast": {"caster": "enemy", "within_feet": within}},
            "effects": [{"counter_spell": {"dc": 0}}]
        })
    };
    for feet in [5u32, 60] {
        let block = kobold_with(|v| v["reactions"] = serde_json::json!([counter(feet.into())])).unwrap();
        assert_eq!(block.reactions[0].trigger, Some(ReactionTrigger::SpellCast { caster: crate::effect::SpellCaster::Enemy, within_feet: Some(feet) }));
        assert_eq!(serde_json::to_value(&block.reactions[0]).unwrap()["trigger"], counter(feet.into())["trigger"]);
    }
    for bad in [serde_json::json!(0), serde_json::json!(-5), serde_json::json!(2.5)] {
        assert!(kobold_with(|v| v["reactions"] = serde_json::json!([counter(bad)])).is_err());
    }
    let err = kobold_with(|v| v["reactions"] = serde_json::json!([counter(0.into())])).expect_err("refused");
    assert!(err.contains("within_feet must be a positive number of feet"), "{err}");
}

#[test]
fn a_triggering_attack_duration_without_a_hit_trigger_is_refused_at_load() {
    let untriggered = || {
        let mut p = parry();
        p.as_object_mut().unwrap().remove("trigger");
        p
    };
    let nested = serde_json::json!({"id": "slam", "name": "Slam", "effects": [{"attack": {
        "modifier": 4, "reach": 5, "range": null, "target_count": 1, "damage": [],
        "on_hit": [{"condition": {"condition": "prone", "duration": "triggering_attack"}}]}}]});
    let refused = [
        kobold_with(|v| v["reactions"] = serde_json::json!([untriggered()])),
        kobold_with(|v| v["actions"] = serde_json::json!([untriggered()])),
        kobold_with(|v| v["actions"] = serde_json::json!([nested])),
    ];
    for result in refused {
        let err = result.expect_err("refused");
        assert!(err.contains("a triggering_attack duration needs a hit trigger"), "{err}");
    }
}

#[test]
fn every_fixture_and_party_stat_block_loads() {
    for (path, text) in crate::embedded::fixtures().iter().chain(crate::embedded::standard_party_json().collect::<Vec<_>>().iter()) {
        serde_json::from_str::<StatBlock>(text).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}
