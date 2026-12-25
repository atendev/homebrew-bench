use super::*;

#[test]
fn an_enemys_leveled_cast_holds_on_a_window_before_its_slot() {
    let mut state = answering(&counter_encounter(40, true), vec![]);
    act(&mut state, "mage", "fireball", &["other"]).unwrap();
    let window = state.reactions.waiting.clone().expect("window");
    assert_eq!(window.reactor_id, "warlock");
    assert_eq!(window.options, vec![ReactionOption { id: "counterspell".into(), name: "Counterspell".into() }]);
    assert_eq!(window.trigger, WindowTrigger::SpellCast { caster_id: "mage".into(), spell_id: "fireball".into(), level: 3, target_ids: vec!["other".into()], origin: Some("fireball".into()) });
    assert!(!state.combatants[0].resources.contains_key("mage:slot:3"));
}

#[test]
fn a_five_foot_spell_cast_option_opens_a_window_only_when_engaged() {
    assert_eq!(window_options(warlock_reaction_distances(&[Some(5)], true)), Some(vec!["option-0".into()]));
    assert_eq!(window_options(warlock_reaction_distances(&[Some(5)], false)), None);
    let mut state = warlock_reaction_distances(&[Some(5)], false);
    state.combatants[0].engagement.push("warlock".into());
    assert_eq!(window_options(state), Some(vec!["option-0".into()]), "either side's engagement list counts");
}

#[test]
fn a_mixed_cast_window_lists_only_the_options_in_range() {
    assert_eq!(window_options(warlock_reaction_distances(&[Some(60), Some(5)], false)), Some(vec!["option-0".into()]));
    assert_eq!(window_options(warlock_reaction_distances(&[Some(60), Some(5)], true)), Some(vec!["option-0".into(), "option-1".into()]));
}

#[test]
fn a_sixty_foot_or_absent_distance_still_opens_a_window_unengaged() {
    assert_eq!(window_options(warlock_reaction_distances(&[Some(60)], false)), Some(vec!["option-0".into()]));
    assert_eq!(window_options(warlock_reaction_distances(&[None], false)), Some(vec!["option-0".into()]));
    assert_eq!(window_options(warlock_reaction_distances(&[Some(6)], false)), Some(vec!["option-0".into()]));
}

#[test]
fn a_melee_reaction_attack_is_listed_only_when_the_reactor_is_engaged_with_the_caster() {
    assert_eq!(reaction_window(vec![melee_attack(5)], true), Some(vec!["counterspell".into()]));
    assert_eq!(reaction_window(vec![melee_attack(5)], false), None);
}

#[test]
fn a_reach_ten_reaction_attack_on_an_unengaged_caster_is_dropped() {
    assert_eq!(reaction_window(vec![melee_attack(10)], false), None);
    assert_eq!(reaction_window(vec![melee_attack(10)], true), Some(vec!["counterspell".into()]));
}

#[test]
fn a_thrown_reaction_attack_is_kept_unengaged() {
    let thrown = serde_json::json!({"attack": {"modifier": 5, "reach": 5, "range": [20, 60], "target_count": 1, "damage": []}});
    assert_eq!(reaction_window(vec![thrown], false), Some(vec!["counterspell".into()]));
}

#[test]
fn a_ranged_reaction_attack_is_kept_unengaged() {
    let ranged = serde_json::json!({"attack": {"modifier": 5, "range": [30, 90], "target_count": 1, "damage": []}});
    assert_eq!(reaction_window(vec![ranged], false), Some(vec!["counterspell".into()]));
}

#[test]
fn a_move_then_attack_reaction_is_kept_unengaged() {
    let state = warlock_reaction_effects(vec![serde_json::json!({"move_then_attack": {"move_feet": 30, "attack_id": "smite"}})], false);
    assert_eq!(window_options(state), Some(vec!["counterspell".into()]));
}

#[test]
fn a_bound_melee_spell_attack_is_dropped_unengaged_and_listed_engaged() {
    let grasp = serde_json::json!({"cast": {"spell_id": "shocking-grasp", "slot_level": null, "upcast": false}});
    assert_eq!(reaction_window(vec![grasp.clone()], false), None);
    assert_eq!(reaction_window(vec![grasp], true), Some(vec!["counterspell".into()]));
}

#[test]
fn a_mixed_counter_plus_melee_option_is_dropped_whole_unengaged() {
    let counter = serde_json::json!({"cast": {"spell_id": "counterspell", "slot_level": 3, "upcast": false}});
    assert_eq!(reaction_window(vec![counter.clone(), melee_attack(5)], false), None);
    assert_eq!(reaction_window(vec![counter, melee_attack(5)], true), Some(vec!["counterspell".into()]));
}

#[test]
fn an_unengaged_melee_option_leaves_the_other_options_listed() {
    let mut state = warlock_reaction_distances(&[None, None], false);
    state.stat_blocks[1].stat_block.reactions[1].effects = vec![fx(melee_attack(5))];
    assert_eq!(window_options(state), Some(vec!["option-0".into()]));
}

#[test]
fn a_reaction_with_no_melee_attack_is_unchanged_unengaged() {
    assert_eq!(window_options(warlock_reaction_distances(&[None], false)), Some(vec!["option-0".into()]));
    let save = serde_json::json!({"saving_throw": {"ability": "dex", "dc": 12, "half_on_success": false, "no_damage_on_success": false, "damage": []}});
    assert_eq!(reaction_window(vec![save], false), Some(vec!["counterspell".into()]));
}

#[test]
fn the_window_reads_the_casting_ability_after_its_use_is_spent_and_before_its_slot() {
    let held = |uses: Option<u32>| {
        let mut state = counter_encounter(40, true);
        state.stat_blocks[0].stat_block.actions[0].usage = uses.map(|uses| Usage::PerDay { uses, group: None });
        let mut state = answering(&state, vec![]);
        act(&mut state, "mage", "fireball", &["other"]).unwrap();
        let window = state.reactions.waiting.clone().expect("window");
        let WindowTrigger::SpellCast { origin, .. } = window.trigger else { panic!("not a spell-cast window") };
        let ability = block_of(&state, &state.combatants[0].id).actions[0].clone();
        (origin, ability_ready(&state, "mage", &ability))
    };
    assert_eq!(held(None), (Some("fireball".into()), true));
    assert_eq!(held(Some(2)), (Some("fireball".into()), true), "one of two uses is spent, one is left to redo");
    assert_eq!(held(Some(1)), (Some("fireball".into()), false), "the only use is spent when the window opens");
}

#[test]
fn the_origin_is_cleared_again_once_the_action_finishes() {
    let mut state = answering(&counter_encounter(40, true), vec![]);
    assert_eq!(state.reactions.origin, None);
    act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert_eq!(state.reactions.origin, None);
}

#[test]
fn a_homebrew_leveled_cast_opens_a_window_and_a_homebrew_cantrip_or_reaction_cast_does_not() {
    let homebrew_caster = |spell: crate::spell::SpellEffect, slot: Option<u8>, as_reaction: bool| {
        let mut block = slotted_caster(&spell.id, slot);
        block.id = "mage".into();
        if as_reaction {
            let entry = block.actions.pop().unwrap();
            block.reactions.push(entry);
        }
        let mut state = counter_encounter(40, true);
        state.stat_blocks[0].stat_block = block;
        state.homebrew_spells = vec![spell];
        answering(&state, vec![])
    };
    let mut leveled = homebrew_caster(ember_bolt(), Some(1), false);
    act(&mut leveled, "mage", "ember-bolt", &["other"]).unwrap();
    let window = leveled.reactions.waiting.clone().expect("window");
    assert_eq!(window.trigger, WindowTrigger::SpellCast { caster_id: "mage".into(), spell_id: "ember-bolt".into(), level: 1, target_ids: vec!["other".into()], origin: Some("ember-bolt".into()) });

    let mut cantrip_entry = ember_bolt();
    cantrip_entry.level = 0;
    let mut cantrip = homebrew_caster(cantrip_entry, None, false);
    act(&mut cantrip, "mage", "ember-bolt", &["other"]).unwrap();
    assert!(cantrip.reactions.waiting.is_none());

    let mut reaction_entry = ember_bolt();
    reaction_entry.casting_time = crate::spell::CastingTime::Reaction;
    let mut reaction = homebrew_caster(reaction_entry, Some(1), true);
    act(&mut reaction, "mage", "ember-bolt", &["other"]).unwrap();
    assert!(reaction.reactions.waiting.is_none());
    assert!(reaction.combatants[0].action_economy.reaction_used);
}

#[test]
fn a_counter_that_lands_cancels_the_cast_and_keeps_the_slot() {
    let mut state = answering(&counter_encounter(40, true), vec![ReactionAnswer::Take("counterspell".into())]);
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert_eq!(
        kinds(&events).into_iter().filter(|k| *k != "cast").collect::<Vec<_>>(),
        vec!["reaction", "save", "spell_countered"]
    );
    assert!(events.iter().any(|e| e.kind == "reaction" && e.actor_id.as_deref() == Some("warlock") && e.message.contains("Counterspell")));
    assert!(events.last().unwrap().message.contains("mage's fireball is countered by warlock (slot not expended)"));
    assert!(!state.combatants[0].resources.contains_key("mage:slot:3"));
    assert!(state.combatants[0].action_economy.action_used);
    assert_eq!(state.combatants[2].hp, 60);
    let warlock = &state.combatants[1];
    assert!(warlock.action_economy.reaction_used);
    assert_eq!(warlock.resources["warlock:slot:3"], 1);
    assert!(state.reactions.waiting.is_none());
}

#[test]
fn a_homebrew_cast_logs_its_clauses_after_the_window_closes_and_before_its_effects() {
    let mut state = answering(&clause_encounter(clause_bolt(), -100), vec![ReactionAnswer::Take("counterspell".into())]);
    let events = act(&mut state, "mage", "ember-bolt", &["other"]).unwrap();
    let order = kinds(&events);
    let at = |kind: &str| order.iter().position(|k| *k == kind).unwrap_or_else(|| panic!("{kind} in {order:?}"));
    assert!(at("cast") < at("reaction") && at("reaction") < at("save") && at("save") < at("agent_clause"), "{order:?}");
    let clauses: Vec<&str> = events.iter().filter(|e| e.kind == "agent_clause").map(|e| e.message.as_str()).collect();
    assert_eq!(clauses.len(), 2);
    assert!(clauses[0].contains("The target smolders.") && clauses[1].contains("Light spreads."), "{clauses:?}");
    assert!(at("agent_clause") < at("upcast_clause") && at("upcast_clause") < at("attack"), "{order:?}");
    assert!(events[at("upcast_clause")].message.contains("at level 2; agent clause: One more target per slot level."));
}

#[test]
fn a_homebrew_save_spell_logs_its_clauses_before_its_own_save() {
    let mut spell = clause_bolt();
    spell.id = "cinder-fan".into();
    spell.effects = serde_json::from_value(serde_json::json!([{"saving_throw": {
        "ability": "dex", "dc": 0, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "2d6", "type": "fire"}]
    }}])).unwrap();
    let mut state = answering(&clause_encounter(spell, 40), vec![ReactionAnswer::Pass]);
    let events = act(&mut state, "mage", "cinder-fan", &["other"]).unwrap();
    assert_eq!(kinds(&events)[..4], ["cast", "agent_clause", "agent_clause", "upcast_clause"], "{:?}", kinds(&events));
    let save = events.iter().position(|e| e.kind == "save").expect("the spell's own save");
    assert!(save > 3 && events[save].target_id.as_deref() == Some("other"), "{:?}", kinds(&events));
    assert!(events.iter().any(|e| e.kind == "damage"), "{:?}", kinds(&events));
}

#[test]
fn a_countered_homebrew_cast_emits_no_clauses() {
    let mut state = answering(&clause_encounter(clause_bolt(), 40), vec![ReactionAnswer::Take("counterspell".into())]);
    let events = act(&mut state, "mage", "ember-bolt", &["other"]).unwrap();
    assert!(kinds(&events).contains(&"spell_countered"));
    assert!(!kinds(&events).iter().any(|k| *k == "agent_clause" || *k == "upcast_clause"), "{events:?}");
}

#[test]
fn a_cast_at_the_entrys_own_level_has_no_upcast_clause_and_an_unmodeled_cast_has_no_clauses() {
    let mut state = clause_encounter(clause_bolt(), -100);
    state.stat_blocks[0].stat_block.actions[0].effects = vec![Effect::Cast(cast("ember-bolt", Some(1)))];
    let mut state = answering(&state, vec![ReactionAnswer::Pass]);
    let events = act(&mut state, "mage", "ember-bolt", &["other"]).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "agent_clause").count(), 2);
    assert!(!kinds(&events).contains(&"upcast_clause"));
    let unmodeled = ember_duel(vec![]);
    assert!(!kinds(&unmodeled).contains(&"agent_clause"));
}

#[test]
fn an_srd_cast_logs_its_clauses_after_concentration_and_before_the_upcast_clause_and_effects() {
    let events = srd_clause_cast(40, ReactionAnswer::Pass);
    let clauses: Vec<&str> = events.iter().filter(|e| e.kind == "agent_clause").map(|e| e.message.as_str()).collect();
    assert_eq!(clauses.len(), 2, "{clauses:?}");
    for (clause, text) in clauses.iter().zip(["Advantage on the save", "telepathic link"]) {
        assert!(clause.starts_with("mage dominate-person") && clause.contains(text), "{clause}");
    }
    assert_eq!(
        kinds(&events)[..6],
        ["cast", "concentration", "agent_clause", "agent_clause", "upcast_clause", "save"],
        "{:?}",
        kinds(&events)
    );
}

#[test]
fn an_srd_dominate_rolls_its_save_again_when_the_target_takes_damage() {
    let mut state = counter_encounter(40, true);
    state.settings.rules_vintage = RulesVintage::CURRENT;
    let mut block = slotted_caster("dominate-person", Some(6));
    block.id = "mage".into();
    state.stat_blocks[0].stat_block = block;
    let mut state = answering(&state, vec![ReactionAnswer::Pass]);
    act(&mut state, "mage", "dominate-person", &["other"]).unwrap();
    let charmed = |s: &EncounterState| s.combatants.iter().find(|c| c.id == "other").unwrap().conditions.iter().any(|c| c.condition == Condition::Charmed);
    assert!(charmed(&state));
    let mut events = vec![];
    apply_damage(&mut state, &mut Stream::from_seed(1), "other", 1, Some("mage"), false, false, &mut events).unwrap();
    assert!(events.iter().any(|e| e.kind == "repeat_save" && e.message.contains("after taking damage")), "{events:?}");
}

#[test]
fn a_countered_srd_cast_emits_no_clauses() {
    let events = srd_clause_cast(40, ReactionAnswer::Take("counterspell".into()));
    assert!(kinds(&events).contains(&"spell_countered"), "{events:?}");
    assert!(!kinds(&events).iter().any(|k| *k == "agent_clause" || *k == "upcast_clause"), "{events:?}");
}

#[test]
fn a_melee_reaction_attack_resolves_when_engaged_and_is_not_offered_when_not() {
    let mut state = counter_encounter(40, true);
    let warlock = &mut state.stat_blocks[1].stat_block;
    let smite: Effect = serde_json::from_value(serde_json::json!({"attack": {"modifier": 30, "reach": 5, "target_count": 1,
        "damage": [{"dice": "1d6", "type": "bludgeoning"}]}}))
    .unwrap();
    let mut entry = ability("smite", vec![smite], None);
    entry.name = "Smite".into();
    entry.trigger = Some(ReactionTrigger::enemy_spell_cast());
    warlock.reactions.push(entry);
    assert!(state.combatants[1].engagement.is_empty());
    assert!(reaction_refusal(&state, "warlock", &state.stat_blocks[1].stat_block.reactions[1], &["mage".to_string()]).is_ok());
    let mut unengaged = answering(&state, vec![ReactionAnswer::Take("smite".into())]);
    act(&mut unengaged, "mage", "fireball", &["other"]).unwrap_err();
    let listed = window_options(answering(&state, vec![])).unwrap();
    assert_eq!(listed, vec!["counterspell".to_string()], "smite is not offered unengaged; the counter still is");
    state.combatants[1].engagement.push("mage".into());
    let mut state = answering(&state, vec![ReactionAnswer::Take("smite".into())]);
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert!(kinds(&events).contains(&"attack"), "{:?}", kinds(&events));
    assert!(state.combatants[1].action_economy.reaction_used);
}

#[test]
fn a_declined_window_lets_the_cast_resolve() {
    let mut state = answering(&counter_encounter(40, true), vec![ReactionAnswer::Pass]);
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert!(kinds(&events).contains(&"cast"));
    assert!(!kinds(&events).contains(&"spell_countered"));
    assert_eq!(state.combatants[0].resources["mage:slot:3"], 1);
    assert!(!state.combatants[1].action_economy.reaction_used);
}

#[test]
fn a_counter_whose_save_is_passed_leaves_the_cast_live_and_spends_the_reaction() {
    let mut state = answering(&counter_encounter(-100, true), vec![ReactionAnswer::Take("counterspell".into())]);
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert!(!kinds(&events).contains(&"spell_countered"));
    assert_eq!(state.combatants[0].resources["mage:slot:3"], 1);
    assert!(state.combatants[1].action_economy.reaction_used);
}

#[test]
fn the_first_counter_that_lands_ends_the_cast_for_later_reactors() {
    let mut state = counter_encounter(40, true);
    state.combatants.push(test_combatant("warlock2", "warlock2", 30, "ally"));
    state.stat_blocks.push(state.stat_blocks[1].clone());
    state.stat_blocks[3].id = "warlock2".into();
    state.stat_blocks[3].stat_block.id = "warlock2".into();
    let mut state = answering(&state, vec![ReactionAnswer::Take("counterspell".into())]);
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert!(kinds(&events).contains(&"spell_countered"));
    assert!(state.reactions.waiting.is_none());
    assert!(!state.combatants[3].action_economy.reaction_used);
}

#[test]
fn the_gate_cantrips_allies_and_reaction_casts_open_no_window() {
    let mut off = answering(&counter_encounter(40, false), vec![]);
    act(&mut off, "mage", "fireball", &["other"]).unwrap();
    assert!(off.reactions.waiting.is_none());
    assert_eq!(off.combatants[0].resources["mage:slot:3"], 1);

    let mut cantrip_block = slotted_caster("fire-bolt", None);
    cantrip_block.id = "mage".into();
    let mut cantrip = counter_encounter(40, true);
    cantrip.stat_blocks[0].stat_block = cantrip_block;
    let mut cantrip = answering(&cantrip, vec![]);
    act(&mut cantrip, "mage", "fire-bolt", &["other"]).unwrap();
    assert!(cantrip.reactions.waiting.is_none());

    let mut ally = counter_encounter(40, true);
    ally.combatants[0].side_id = "ally".into();
    let mut ally = answering(&ally, vec![]);
    act(&mut ally, "mage", "fireball", &["other"]).unwrap();
    assert!(ally.reactions.waiting.is_none());

    let mut both = counter_encounter(40, true);
    let counter = both.stat_blocks[1].stat_block.reactions[0].clone();
    both.stat_blocks[0].stat_block.reactions.push(counter);
    let mut both = answering(&both, vec![ReactionAnswer::Take("counterspell".into())]);
    act(&mut both, "mage", "fireball", &["other"]).unwrap();
    assert!(both.reactions.waiting.is_none(), "the counter's own cast opens no window");
}

#[test]
fn a_reactor_that_cannot_react_or_has_no_usage_left_gets_no_window() {
    let mut spent = counter_encounter(40, true);
    spent.combatants[1].action_economy.reaction_used = true;
    let mut spent = answering(&spent, vec![]);
    act(&mut spent, "mage", "fireball", &["other"]).unwrap();
    assert!(spent.reactions.waiting.is_none());
    let mut no_slot = counter_encounter(40, true);
    no_slot.combatants[1].resources.insert("warlock:slot:3".into(), 3);
    let mut no_slot = answering(&no_slot, vec![]);
    act(&mut no_slot, "mage", "fireball", &["other"]).unwrap();
    assert!(no_slot.reactions.waiting.is_none());
}

#[test]
fn the_batch_policy_counters_and_logs_its_reason() {
    let mut state = counter_encounter(40, true);
    state.reactions.decider = Box::new(crate::tactics::PolicyConstants::default());
    let events = act(&mut state, "mage", "fireball", &["other"]).unwrap();
    assert!(events.iter().any(|e| e.kind == "reaction_reason" && e.message.starts_with("warlock: Counterspell on mage's fireball (expected ")), "{events:?}");
    assert!(kinds(&events).contains(&"spell_countered"));
    assert_eq!(state.combatants[2].hp, 60);
}

/// `id` takes its ability `action` with a fresh action, so one test can use several in a row.
fn use_ability(state: &mut EncounterState, id: &str, action: &str) -> Result<Vec<EngineEvent>, EngineError> {
    let i = combatant_index(state, id);
    state.combatants[i].action_economy.action_used = false;
    act(state, id, action, &[])
}

#[test]
fn per_day_entries_sharing_a_group_draw_on_one_pool() {
    let shared = || Usage::PerDay { uses: 2, group: Some("magic".into()) };
    let mut block = test_stat_block("mage", "Mage", 30, 12);
    block.actions.push(ability("ward", vec![], Some(shared())));
    block.actions.push(ability("counter", vec![], Some(shared())));
    block.actions.push(ability("alone", vec![], Some(Usage::PerDay { uses: 2, group: None })));
    let mut state = test_encounter(vec![block.clone()], vec![test_combatant("mage", "mage", 30, "enemy")]);
    use_ability(&mut state, "mage", "ward").unwrap();
    assert!(ability_ready(&state, "mage", &block.actions[1]));
    use_ability(&mut state, "mage", "counter").unwrap();
    assert_eq!(state.combatants[0].resources["mage:magic"], 2);
    assert!(!ability_ready(&state, "mage", &block.actions[0]));
    assert!(!ability_ready(&state, "mage", &block.actions[1]));
    assert!(use_ability(&mut state, "mage", "ward").is_err());
    assert!(ability_ready(&state, "mage", &block.actions[2]), "an entry with no group keeps its own count");
}

#[test]
fn can_spend_agrees_with_using_the_ability_and_changes_nothing() {
    let usage = Usage::PerDay { uses: 1, group: None };
    let mut block = test_stat_block("mage", "Mage", 30, 12);
    block.actions.push(ability("bolt", vec![], Some(usage.clone())));
    let mut state = test_encounter(vec![block], vec![test_combatant("mage", "mage", 30, "enemy")]);
    assert!(can_spend(&state, 0, "bolt", &usage).is_ok());
    assert!(state.combatants[0].resources.is_empty());
    use_ability(&mut state, "mage", "bolt").unwrap();
    assert!(can_spend(&state, 0, "bolt", &usage).is_err());
    assert_eq!(state.combatants[0].resources["mage:bolt"], 1);
}

#[test]
fn a_per_day_group_is_optional_and_left_out_when_absent() {
    let plain: Usage = serde_json::from_str(r#"{"per_day": {"uses": 3}}"#).unwrap();
    assert!(matches!(&plain, Usage::PerDay { uses: 3, group: None }));
    assert_eq!(serde_json::to_string(&plain).unwrap(), r#"{"per_day":{"uses":3}}"#);
    let grouped: Usage = serde_json::from_str(r#"{"per_day": {"uses": 3, "group": "magic"}}"#).unwrap();
    assert!(matches!(&grouped, Usage::PerDay { group: Some(g), .. } if g == "magic"));
}

#[test]
fn the_spell_cast_trigger_belongs_on_a_reaction_and_counter_spell_binds_the_cast_dc() {
    let on_action = r#"{"id":"x","name":"X","kind":"modeled","trigger":{"spell_cast":{"caster":"enemy"}}}"#;
    let entry: crate::stat_block::AbilityEntry = serde_json::from_str(on_action).unwrap();
    assert_eq!(entry.trigger, Some(ReactionTrigger::enemy_spell_cast()));
    let (effects, _) = bound_cast_effects(&counterer("warlock", 19), &SpellBook::srd().unwrap(), &cast("counterspell", Some(3))).unwrap();
    assert!(matches!(&effects[0], Effect::CounterSpell(c) if c.dc == 19));
}

#[test]
fn a_counterspells_save_is_against_magic() {
    let mut state = answering(&counter_encounter(40, true), vec![ReactionAnswer::Take("counterspell".into())]);
    let resistance = fx(serde_json::json!({"magic_resistance": {"saves": "advantage"}}));
    state.stat_blocks[0].stat_block.traits.push(ability("magic-resistance", vec![resistance], None));
    let events = act(&mut state, "mage", "fireball", &["warlock"]).unwrap();
    let save = events.iter().find(|e| e.kind == "save").unwrap();
    assert!(save.message.contains("Magic Resistance"), "{save:?}");
}
