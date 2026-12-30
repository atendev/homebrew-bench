use super::*;

#[test]
fn a_buff_fills_to_its_cap_and_names_every_target() {
    let state = filler("bless", Some(1), &[("a", 30), ("b", 30), ("c", 30)], 1);
    let plan = cast_plan(&state);
    assert_eq!(plan.targets.len(), 3, "{}", plan.reason);
    assert!(plan.reason.starts_with(&format!("cast on {} (3 of 3)", plan.targets.join(", "))), "{}", plan.reason);
    assert_eq!(cast_plan(&state).targets, plan.targets, "same state, same ids in the same order");
    let upcast = cast_plan(&filler("bless", Some(3), &[("a", 30), ("b", 30), ("c", 30), ("d", 30)], 1));
    assert_eq!(upcast.targets.len(), 4, "{}", upcast.reason);
    assert!(upcast.reason.contains("(4 of 5)"), "{}", upcast.reason);
}

#[test]
fn a_buff_takes_fewer_ids_than_its_cap_when_fewer_candidates_are_worth_it() {
    let state = filler("bless", Some(1), &[("a", 30)], 1);
    let plan = cast_plan(&state);
    assert_eq!(plan.targets, ["a"], "the caster's own attack gains nothing from the buff, so it is not padded in: {}", plan.reason);
    assert!(plan.reason.contains("(1 of 3)"), "{}", plan.reason);
}

#[test]
fn a_filled_buff_scores_the_sum_of_its_targets_and_pays_the_resource_cost_once() {
    let one = cast_plan(&filler("bless", Some(1), &[("a", 30)], 1));
    let two = cast_plan(&filler("bless", Some(1), &[("a", 30), ("b", 30)], 1));
    let w = PolicyConstants::default().weights;
    assert_eq!((one.targets.len(), two.targets.len()), (1, 2));
    assert!(two.score > one.score);
    let sum = w.expected_damage * two.expected_damage + w.control * two.control + w.survival * two.survival;
    assert!((two.score - (sum - w.resource_cost)).abs() < 1e-9, "{} vs {}", two.score, sum - w.resource_cost);
}

#[test]
fn an_opponent_debuff_fills_with_opponents_in_ranked_order_up_to_its_cap() {
    let full = cast_plan(&filler("bane", Some(1), &[("a", 30)], 5));
    assert_eq!(full.targets.len(), 3, "{}", full.reason);
    assert!(full.targets.iter().all(|t| t.starts_with("ogre-")), "{}", full.reason);
    assert!(full.reason.starts_with(&format!("cast on {} (3 of 3)", full.targets.join(", "))), "{}", full.reason);
    let short = cast_plan(&filler("bane", Some(1), &[("a", 30)], 2));
    assert_eq!(short.targets.len(), 2, "{}", short.reason);
    assert!(short.reason.contains("(2 of 3)"), "{}", short.reason);
    assert!(short.score < full.score);
}

#[test]
fn a_target_the_spell_cannot_affect_is_not_padded_in() {
    let mut state = filler("hold-person", Some(3), &[("a", 30)], 2);
    let both = cast_plan(&state);
    assert_eq!(both.targets.len(), 2, "{}", both.reason);
    snapshot(&mut state, "ogre-1").condition_immunities.push(Condition::Paralyzed);
    let one = cast_plan(&state);
    assert_eq!(one.targets, ["ogre-0"], "{}", one.reason);
    assert!(one.reason.contains("(1 of 2)"), "{}", one.reason);
}

#[test]
fn a_target_outside_the_spells_creature_type_limit_is_not_planned_or_padded_in() {
    let mut state = filler("hold-person", Some(3), &[("a", 30)], 3);
    snapshot(&mut state, "ogre-0").creature_type = "undead".into();
    let plan = cast_plan(&state);
    assert!(!plan.targets.contains(&"ogre-0".to_string()), "{}", plan.reason);
    assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
    assert!(plan.reason.contains("(2 of 2)"), "{}", plan.reason);
}

#[test]
fn hold_monster_drops_an_undead_target_and_fills_with_the_rest() {
    let mut state = filler("hold-monster", Some(6), &[("a", 30)], 3);
    snapshot(&mut state, "ogre-0").creature_type = "undead".into();
    snapshot(&mut state, "ogre-1").creature_type = "monstrosity".into();
    let plan = cast_plan(&state);
    assert!(!plan.targets.contains(&"ogre-0".to_string()), "{}", plan.reason);
    assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
}

#[test]
fn a_party_facing_only_undead_gets_no_hold_person_plan() {
    let mut state = filler("hold-person", Some(2), &[("a", 30)], 2);
    for id in ["ogre-0", "ogre-1"] {
        snapshot(&mut state, id).creature_type = "Undead".into();
    }
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.is_none(), "no cast may list an undead target: {:?}", plan.map(|p| (p.reason, p.targets)));
}

#[test]
fn a_gated_area_save_lists_neither_a_barred_foe_nor_a_barred_ally() {
    for gate in [serde_json::json!({"creature_type_gate": ["humanoid"]}), serde_json::json!({"creature_type_exclude": ["undead"]})] {
        let mut state = filler("zone", Some(2), &[("a", 30), ("b", 30)], 3);
        gated_area_homebrew(&mut state, "zone", gate.clone());
        engage(&mut state, "b", "ogre-0");
        engage(&mut state, "b", "ogre-1");
        let open = cast_plan(&state);
        assert!(open.targets.contains(&"ogre-0".to_string()) && open.targets.contains(&"b".to_string()), "{gate}: {} {:?}", open.reason, open.targets);
        snapshot(&mut state, "ogre-0").creature_type = "undead".into();
        snapshot(&mut state, "b").creature_type = "undead".into();
        let plan = cast_plan(&state);
        assert!(!plan.targets.contains(&"ogre-0".to_string()), "{gate}: {} {:?}", plan.reason, plan.targets);
        assert!(!plan.targets.contains(&"b".to_string()), "{gate}: {} {:?}", plan.reason, plan.targets);
    }
}

#[test]
fn a_party_facing_only_barred_foes_gets_no_gated_area_plan() {
    let mut state = filler("zone", Some(2), &[("a", 30)], 2);
    gated_area_homebrew(&mut state, "zone", serde_json::json!({"creature_type_exclude": ["undead"]}));
    for id in ["ogre-0", "ogre-1"] {
        snapshot(&mut state, id).creature_type = "Undead".into();
    }
    let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
    assert!(plan.is_none(), "no cast may list an undead target: {:?}", plan.map(|p| (p.reason, p.targets)));
}

#[test]
fn a_gated_modifier_save_drops_a_barred_target_and_fills_with_the_rest() {
    let mut state = filler("bane-like", Some(2), &[("a", 30)], 3);
    state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "bane-like", "name": "bane-like", "level": 2, "casting_time": "action",
        "concentration": true, "target_count": 3, "source": "homebrew", "pasted_source": "x", "effects": [{"saving_throw": {"ability": "cha", "damage": [],
        "dc": 0, "half_on_success": false, "no_damage_on_success": false, "creature_type_exclude": ["undead"],
        "on_failure": [{"timed_modifier": {"change": {"subtract_dice": "1d4"}, "duration": {"concentration": null}, "source_ability": "bane-like",
        "target": {"attack_rolls": null}}}]}}]})).unwrap());
    let open = cast_plan(&state);
    assert!(open.targets.contains(&"ogre-0".to_string()), "{}", open.reason);
    snapshot(&mut state, "ogre-0").creature_type = "undead".into();
    let plan = cast_plan(&state);
    assert!(!plan.targets.contains(&"ogre-0".to_string()), "{}", plan.reason);
    assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
    assert!(plan.reason.contains("(2 of 3)"), "{}", plan.reason);
}

#[test]
fn modifier_plan_reads_the_same_filter_when_handed_a_gated_save() {
    let mut state = filler("bane-like", Some(2), &[("a", 30)], 3);
    let save: Effect = serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "cha", "damage": [], "dc": 15, "half_on_success": false,
        "no_damage_on_success": false, "creature_type_exclude": ["undead"],
        "on_failure": [{"timed_modifier": {"change": {"subtract_dice": "1d4"}, "duration": {"concentration": null}, "source_ability": "bane-like",
        "target": {"attack_rolls": null}}}]}}))
    .unwrap();
    let ability = AbilityEntry { effects: vec![save], ..melee("bane-like", 0, "1d1") };
    snapshot(&mut state, "cleric").actions = vec![ability];
    let open = cast_plan(&state);
    assert_eq!(open.targets, ["ogre-0"], "{}", open.reason);
    snapshot(&mut state, "ogre-0").creature_type = "undead".into();
    let plan = cast_plan(&state);
    assert_eq!(plan.targets, ["ogre-1"], "{}", plan.reason);
}

#[test]
fn a_heal_fills_with_the_most_hurt_allies_and_skips_those_at_full_health() {
    let mut state = filler("mass-healing-word", Some(3), &[("a", 30), ("b", 30), ("c", 30), ("d", 30)], 1);
    combatant(&mut state, "a").hp = 4;
    combatant(&mut state, "b").hp = 28;
    combatant(&mut state, "c").hp = 26;
    let plan = cast_plan(&state);
    assert_eq!(plan.targets, ["a", "c", "b"], "{}", plan.reason);
    assert_eq!(plan.kind, PlanKind::Heal);
    assert!(plan.reason.contains("(3 of 6)"), "{}", plan.reason);
    assert!(plan.survival > 0.0 && (plan.score - PolicyConstants::default().weights.survival * plan.survival).abs() < 1e-9);
}

#[test]
fn a_filled_heal_does_not_bar_a_single_heal_that_scores_the_same() {
    let mut state = filler("mass-healing-word", Some(3), &[("a", 30), ("b", 30)], 1);
    let ally = combatant(&mut state, "a");
    (ally.hp, ally.max_hp) = (1, 3);
    assert_eq!(cast_plan(&state).action_id, "cast");
    let cleric = snapshot(&mut state, "cleric");
    let cast = Effect::Cast(crate::effect::Cast { spell_id: "healing-word".into(), slot_level: Some(3), upcast: false });
    cleric.actions.insert(0, AbilityEntry { effects: vec![cast], ..melee("single", 0, "1d1") });
    let plan = cast_plan(&state);
    assert_eq!(plan.action_id, "single", "{}", plan.reason);
}

#[test]
fn a_revive_takes_downed_allies_first_and_spills_the_rest_into_the_hurt() {
    let mut state = filler("mass-healing-word", Some(3), &[("a", 30), ("b", 30), ("c", 30)], 1);
    for id in ["a", "b"] {
        let ally = combatant(&mut state, id);
        ally.hp = 0;
        ally.end_state = EndState::Unconscious;
    }
    combatant(&mut state, "c").hp = 12;
    let plan = cast_plan(&state);
    assert_eq!(plan.targets.len(), 3, "{}", plan.reason);
    assert_eq!(&plan.targets[..2], ["a", "b"], "{}", plan.reason);
    assert_eq!(plan.targets[2], "c", "{}", plan.reason);
    assert!(plan.reason.contains("2 revived"), "{}", plan.reason);
    assert_eq!(plan.kind, PlanKind::Revive);
}

#[test]
fn an_uncapped_or_cap_of_one_spell_keeps_one_id() {
    let attack = cast_plan(&filler("fire-bolt", None, &[("a", 30)], 3));
    assert_eq!(attack.targets.len(), 1, "{}", attack.reason);
    let held = cast_plan(&filler("hold-person", Some(2), &[("a", 30)], 3));
    assert_eq!(held.targets.len(), 1, "{}", held.reason);
    assert!(!held.reason.contains(" of "), "{}", held.reason);
    let mut foe = filler("fire-bolt", None, &[("a", 30)], 3);
    snapshot(&mut foe, "cleric").actions.retain(|a| a.id == "cast");
    assert_eq!(cast_plan(&foe).targets.len(), 1);
}

#[test]
fn an_ability_that_mixes_an_attack_with_a_capped_cast_keeps_one_id() {
    let book = SpellBook::srd().unwrap();
    let mut state = filler("bless", Some(1), &[("pc-00", 30)], 1);
    let block = snapshot(&mut state, "cleric");
    let cast = Effect::Cast(crate::effect::Cast { spell_id: "bless".into(), slot_level: Some(1), upcast: false });
    let mut ability = AbilityEntry { effects: vec![cast.clone()], ..melee("mixed", 0, "1d1") };
    assert_eq!(fill_cap(block, &book, &ability), 3);
    ability.effects.push(melee("x", 0, "1d1").effects.remove(0));
    assert_eq!(fill_cap(block, &book, &ability), 1);
}

#[test]
fn every_capped_srd_spell_the_planners_can_plan_casts_at_each_level_without_a_refusal() {
    let book = SpellBook::srd().unwrap();
    let allies: Vec<(String, i32)> = (0..12).map(|n| (format!("pc-{n:02}"), 30)).collect();
    let allies: Vec<(&str, i32)> = allies.iter().map(|(id, hp)| (id.as_str(), *hp)).collect();
    let mut planned = 0;
    for spell in book.srd_entries().into_iter().filter(|s| s.target_count.is_some() && !s.effects.is_empty() && s.casting_time != crate::spell::CastingTime::Long ) {
        let levels: Vec<u8> = if spell.level == 0 { vec![0] } else { (spell.level..=9).collect() };
        for level in levels {
            let mut state = filler(&spell.id, (spell.level > 0).then_some(level), &allies, 12);
            combatant(&mut state, "pc-00").hp = 3;
            combatant(&mut state, "pc-01").hp = 8;
            let Some(plan) = choose(&state, "cleric", Section::Action, &PolicyConstants::default()) else { continue };
            if plan.action_id != "cast" {
                continue;
            }
            planned += 1;
            let cast = crate::effect::Cast { spell_id: spell.id.clone(), slot_level: (spell.level > 0).then_some(level), upcast: false };
            let cap = fill_cap(snapshot(&mut state, "cleric"), &book, &AbilityEntry { effects: vec![Effect::Cast(cast)], ..melee("cast", 0, "1d1") });
            assert!(plan.targets.len() <= cap, "{} at {level}: {} ids over cap {cap}", spell.id, plan.targets.len());
            let result = engine::step_events(
                &mut state,
                crate::engine::StepRequest::Action { actor_id: plan.actor_id.clone(), action_id: plan.action_id.clone(), target_ids: plan.targets.clone(), slot_level: None, extra: false, choice: plan.choice.clone() },
            );
            if let Err(e) = result {
                panic!("{} at {level} was refused: {e} ({})", spell.id, plan.reason);
            }
        }
    }
    assert!(planned >= 20, "only {planned} capped casts planned");
}

#[test]
fn a_save_the_target_lacks_the_condition_for_is_not_planned_and_drop_to_zero_is_worth_its_hit_points() {
    let glare = serde_json::json!({"saving_throw": {
        "ability": "wis", "dc": 100, "half_on_success": false, "no_damage_on_success": true,
        "target_has": {"any_of": ["frightened"]}, "damage": [], "on_failure": ["drop_to_zero"]
    }});
    let mut state = skirmish();
    combatant(&mut state, "brute").temp_hp = 4;
    assert!(effect_plan(&state, "archer", "glare", vec![glare.clone()]).is_none());
    combatant(&mut state, "brute").conditions.push(crate::encounter::ConditionInstance { magic: Default::default(),
        condition: Condition::Frightened, duration: Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None,
        grapple: None,
    });
    let plan = effect_plan(&state, "archer", "glare", vec![glare]).expect("a frightened brute is a target");
    assert_eq!(plan.expected_damage, 34.0, "{}", plan.reason);
}

#[test]
fn a_list_that_removes_the_target_is_worth_its_hit_points_once() {
    let word = |max: u32| serde_json::json!({"saving_throw": {
        "ability": "cha", "dc": 100, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [
            {"hit_point_bands": {"bands": [{"max": max, "effects": ["dies"]}], "otherwise": [{"condition": {"condition": "stunned", "duration": {"rounds": 10}}}]}},
            {"vanishes": {"creature_types": ["fiend"]}}
        ]
    }});
    // The brute has 30 Hit Points and 4 temporary: a band of 30 holds it, a band of 20 does not.
    for (max, creature_type, removed) in [(30, "Fiend (demon)", true), (20, "Fiend (demon)", true), (30, "humanoid", true), (20, "humanoid", false)] {
        let mut state = skirmish();
        combatant(&mut state, "brute").temp_hp = 4;
        let id = combatant(&mut state, "brute").stat_block_id.clone();
        state.stat_blocks.iter_mut().find(|s| s.id == id).unwrap().stat_block.creature_type = creature_type.into();
        let damage = effect_plan(&state, "archer", "word", vec![word(max)]).map_or(0.0, |p| p.expected_damage);
        assert_eq!(damage == 34.0, removed, "{creature_type} under {max}: {damage}");
        assert!(damage <= 34.0, "{creature_type} under {max}: {damage}");
    }
}
