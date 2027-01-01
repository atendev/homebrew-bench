use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn without_repeat_saves_each_condition_rolls_alone_against_dc_10_and_modifiers_never_roll() {
    for seed in 0..20 {
        let mut state = repeater(false);
        state.rng = Stream::from_seed(seed).state();
        state.combatants[0].conditions = vec![held(Condition::Restrained, Ability::Wis, Some(40), Some("web")), held(Condition::Poisoned, Ability::Wis, Some(40), Some("web"))];
        state.active_modifiers.push(dragging(Ability::Wis, Some(1), Some("web"), vec![]));
        let mut probe = Stream::from_seed(seed);
        let (poisoned, restrained) = (probe.roll_die(20), probe.roll_die(20));
        let events = repeat(&mut state);
        assert_eq!(events.iter().map(|e| e.roll).collect::<Vec<_>>(), [Some(poisoned), Some(restrained)]);
        assert!(events.iter().all(|e| e.message.ends_with(" repeat save DC 10")), "{events:?}");
        let left: Vec<Condition> = [(Condition::Restrained, restrained), (Condition::Poisoned, poisoned)].into_iter().filter(|(_, roll)| *roll < 10).map(|(c, _)| c).collect();
        assert_eq!((held_conditions(&state), state.active_modifiers.len(), state.rng), (left, 1, probe.state()));
    }
}

#[test]
fn a_repeat_save_rolls_against_the_stored_dc() {
    let mut state = repeater(true);
    state.combatants[0].conditions = vec![held(Condition::Restrained, Ability::Wis, Some(40), None), held(Condition::Poisoned, Ability::Con, Some(1), None)];
    let events = repeat(&mut state);
    assert_eq!(events[0].message, "saver fails repeat save DC 40");
    assert_eq!(events[1].message, "saver passes repeat save DC 1");
    assert_eq!(held_conditions(&state), [Condition::Restrained]);
}

#[test]
fn a_failed_save_writes_its_dc_into_its_direct_on_failure_effects_only_with_repeat_saves() {
    let save = fx(serde_json::json!({"saving_throw": {"ability": "str", "dc": 17, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [
        {"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "wis"}}, "source_ability": "web"}},
        {"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": {"until_save": {"ability": "con", "dc": 5}}, "source_ability": "web"}},
        {"timed_modifier": {"target": "speed", "change": {"add": -10}, "duration": {"until_save": {"ability": "wis"}}}}
    ]}}));
    for (on, written, source_ability) in [(true, Some(17), Some("web")), (false, None, None)] {
        let mut state = saver_with(&[Condition::Stunned]);
        state.settings.rules_vintage = RulesVintage::RepeatSaves.gate(on);
        state.rng = RngState::new(1);
        cast_effect(&mut state, "fighter", save.clone(), &["saver"]).unwrap();
        let restrained = &state.combatants[0].conditions[1];
        assert!(matches!(restrained.duration, Duration::UntilSave { dc, .. } if dc == written), "{restrained:?}");
        assert_eq!(restrained.source_ability.as_deref(), source_ability);
        let stored: Vec<Option<i32>> = state.active_modifiers.iter().map(|m| match m.remaining { Duration::UntilSave { dc, .. } => dc, _ => panic!("{m:?}") }).collect();
        assert_eq!(stored, [Some(5), written]);
    }
}

#[test]
fn a_dc_0_spell_save_stores_the_casters_spell_save_dc() {
    let mut spell = clause_bolt();
    spell.id = "binding-light".into();
    spell.effects = serde_json::from_value(serde_json::json!([{"saving_throw": {
        "ability": "str", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "str"}}}}]
    }}])).unwrap();
    let mut state = answering(&clause_encounter(spell, 40), vec![ReactionAnswer::Pass]);
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    let other = state.combatants.iter().position(|c| c.id == "other").unwrap();
    state.combatants[other].conditions.push(sourced(Condition::Stunned, None));
    let dc = block_of(&state, &state.combatants[0].id).spellcasting.as_ref().unwrap().save_dc;
    act(&mut state, "mage", "binding-light", &["other"]).unwrap();
    let restrained = state.combatants[other].conditions.iter().find(|c| c.condition == Condition::Restrained).expect("restrained");
    assert!(matches!(restrained.duration, Duration::UntilSave { dc: Some(stored), .. } if stored == dc), "{restrained:?}");
}

#[test]
fn an_until_save_modifier_ends_on_a_success_and_fires_its_on_end() {
    let lethargy = || vec![fx(serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}}))];
    let mut failing = repeater(true);
    failing.active_modifiers.push(dragging(Ability::Wis, Some(40), Some("slow"), lethargy()));
    repeat(&mut failing);
    assert_eq!((failing.active_modifiers.len(), held_conditions(&failing)), (1, vec![]));

    let mut passing = repeater(true);
    passing.active_modifiers.push(dragging(Ability::Wis, Some(1), Some("slow"), lethargy()));
    let events = repeat(&mut passing);
    assert_eq!(kinds(&events), ["repeat_save", "modifier_end", "condition"]);
    assert_eq!((passing.active_modifiers.len(), held_conditions(&passing)), (0, vec![Condition::Prone]));
}

#[test]
fn instances_from_one_ability_share_one_repeat_save() {
    for (dc, left) in [(1, 0), (40, 3)] {
        let mut state = repeater(true);
        state.rng = Stream::from_seed(3).state();
        state.combatants[0].conditions = vec![held(Condition::Restrained, Ability::Wis, Some(dc), Some("web")), held(Condition::Poisoned, Ability::Wis, Some(dc), Some("web"))];
        state.active_modifiers.push(dragging(Ability::Wis, Some(dc), Some("web"), vec![]));
        let events = repeat(&mut state);
        assert_eq!(kinds(&events), ["repeat_save"]);
        assert_eq!(state.combatants[0].conditions.len() + state.active_modifiers.len(), left);
        assert_eq!(state.rng, after_d20s(3, 1));
    }
}

#[test]
fn hold_person_and_hold_monster_bind_the_casters_dc_and_end_on_a_save_or_when_concentration_ends() {
    for (spell, level) in [("hold-person", 2), ("hold-monster", 5)] {
        let landed = |s: &EncounterState| other_holds(s, Condition::Paralyzed);
        let state = srd_cast_landing(spell, level, landed);
        assert_eq!(state.combatants[0].concentration.as_deref(), Some(spell));
        let paralyzed = state.combatants[1].conditions.iter().find(|c| c.condition == Condition::Paralyzed).unwrap();
        assert!(matches!(paralyzed.duration, Duration::UntilSave { ability: Ability::Wis, dc: Some(15), concentration: true, on_damage: None, turn_end: true }), "{spell}: {paralyzed:?}");

        let mut failing = state.clone();
        for c in &mut failing.combatants[1].conditions {
            if let Duration::UntilSave { dc, .. } = &mut c.duration {
                *dc = Some(40);
            }
        }
        other_repeats(&mut failing);
        assert!(other_holds(&failing, Condition::Paralyzed), "{spell} holds on a failed save");

        let mut saving = state.clone();
        make_saves_pass(&mut saving);
        other_repeats(&mut saving);
        assert!(!other_holds(&saving, Condition::Paralyzed), "{spell} ends on a successful save");

        let mut broken = state.clone();
        drop_concentration(&mut broken, "mage");
        assert!(!other_holds(&broken, Condition::Paralyzed), "{spell} ends with concentration");
    }
}

#[test]
fn hold_person_skips_a_creature_outside_its_type_limit_and_logs_no_effect() {
    for (creature_type, reached) in [("Humanoid", true), ("undead", false)] {
        let mut other = test_stat_block("other", "Other", 400, 12);
        other.creature_type = creature_type.into();
        let mut state = test_encounter(
            vec![slotted_caster("hold-person", Some(2)), other],
            vec![test_combatant("mage", "mage", 30, "enemy"), test_combatant("other", "other", 400, "ally")],
        );
        let events = act(&mut state, "mage", "hold-person", &["other"]).unwrap();
        let rolled = events.iter().any(|e| e.kind.contains("save"));
        let skipped = events.iter().any(|e| e.kind == "no_effect");
        assert_eq!((rolled, skipped), (reached, !reached), "{creature_type}: {:?}", kinds(&events));
        if !reached {
            assert!(!other_holds(&state, Condition::Paralyzed), "{creature_type} was paralyzed");
        }
    }
}

#[test]
fn hold_monster_skips_undead_by_any_word_of_the_type_and_reaches_every_other_type() {
    for (creature_type, reached) in [("Humanoid", true), ("monstrosity", true), ("swarm of tiny beasts", true), ("undead", false), ("Swarm of Tiny Undead", false)] {
        let mut other = test_stat_block("other", "Other", 400, 12);
        other.creature_type = creature_type.into();
        let mut state = test_encounter(
            vec![slotted_caster("hold-monster", Some(5)), other],
            vec![test_combatant("mage", "mage", 30, "enemy"), test_combatant("other", "other", 400, "ally")],
        );
        let events = act(&mut state, "mage", "hold-monster", &["other"]).unwrap();
        let rolled = events.iter().any(|e| e.kind.contains("save"));
        let skipped = events.iter().any(|e| e.kind == "no_effect");
        assert_eq!((rolled, skipped), (reached, !reached), "{creature_type}: {:?}", kinds(&events));
        if !reached {
            assert!(!other_holds(&state, Condition::Paralyzed), "{creature_type} was paralyzed");
        }
    }
}

#[test]
fn a_slow_target_clears_all_four_modifiers_on_one_successful_save() {
    let state = srd_cast_landing("slow", 3, |s| s.active_modifiers.len() == 4);
    assert!(state.active_modifiers.iter().all(|m| m.bearer.as_deref() == Some("other") && m.source_ability.as_deref() == Some("slow")));
    assert!(state.active_modifiers.iter().all(|m| matches!(m.remaining, Duration::UntilSave { ability: Ability::Wis, dc: Some(15), concentration: true, on_damage: None, turn_end: true })), "{:?}", state.active_modifiers);

    let mut failing = state.clone();
    for m in &mut failing.active_modifiers {
        if let Duration::UntilSave { dc, .. } = &mut m.remaining {
            *dc = Some(40);
        }
    }
    let events = other_repeats(&mut failing);
    assert_eq!((kinds(&events), failing.active_modifiers.len()), (vec!["repeat_save"], 4));

    let mut saving = state.clone();
    make_saves_pass(&mut saving);
    let events = other_repeats(&mut saving);
    assert_eq!(events.iter().filter(|e| e.kind == "repeat_save").count(), 1, "{:?}", kinds(&events));
    assert!(saving.active_modifiers.is_empty());

    let mut broken = state.clone();
    drop_concentration(&mut broken, "mage");
    assert!(broken.active_modifiers.is_empty());
}

#[test]
fn sunburst_blindness_ends_on_a_successful_constitution_save_and_is_not_tied_to_concentration() {
    let state = srd_cast_landing("sunburst", 8, |s| other_holds(s, Condition::Blinded));
    assert_eq!(state.combatants[0].concentration, None);
    let blinded = state.combatants[1].conditions.iter().find(|c| c.condition == Condition::Blinded).unwrap();
    assert!(matches!(blinded.duration, Duration::UntilSave { ability: Ability::Con, dc: Some(15), concentration: false, on_damage: None, turn_end: true }), "{blinded:?}");

    let mut failing = state.clone();
    for c in &mut failing.combatants[1].conditions {
        if let Duration::UntilSave { dc, .. } = &mut c.duration {
            *dc = Some(40);
        }
    }
    other_repeats(&mut failing);
    assert!(other_holds(&failing, Condition::Blinded));
    failing.round += 20;
    other_repeats(&mut failing);
    assert!(other_holds(&failing, Condition::Blinded), "no round cap");

    let mut saving = state.clone();
    make_saves_pass(&mut saving);
    other_repeats(&mut saving);
    assert!(!other_holds(&saving, Condition::Blinded));
}

#[test]
fn a_different_source_ability_source_save_ability_or_dc_rolls_apart() {
    let base = || held(Condition::Restrained, Ability::Wis, Some(40), Some("web"));
    let other_source = ConditionInstance { source: Some("saver".into()), ..base() };
    for second in [
        held(Condition::Poisoned, Ability::Wis, Some(40), Some("slow")),
        held(Condition::Poisoned, Ability::Con, Some(40), Some("web")),
        held(Condition::Poisoned, Ability::Wis, Some(39), Some("web")),
        held(Condition::Poisoned, Ability::Wis, Some(40), None),
        other_source,
    ] {
        let mut state = repeater(true);
        state.combatants[0].conditions = vec![base(), second];
        assert_eq!(kinds(&repeat(&mut state)), ["repeat_save", "repeat_save"]);
    }
    let mut unnamed = repeater(true);
    unnamed.combatants[0].conditions = vec![held(Condition::Restrained, Ability::Wis, Some(40), None), held(Condition::Poisoned, Ability::Wis, Some(40), None)];
    assert_eq!(kinds(&repeat(&mut unnamed)), ["repeat_save", "repeat_save"]);
}

#[test]
fn groups_roll_in_order_of_their_first_member_and_every_roll_comes_before_any_on_end() {
    let mut state = repeater(true);
    state.combatants[0].conditions = vec![
        held(Condition::Restrained, Ability::Wis, Some(1), Some("a")),
        held(Condition::Poisoned, Ability::Wis, Some(40), Some("b")),
        held(Condition::Blinded, Ability::Wis, Some(1), Some("a")),
    ];
    let prone = vec![fx(serde_json::json!({"condition": {"condition": "prone", "duration": "permanent"}}))];
    state.active_modifiers.push(dragging(Ability::Wis, Some(2), Some("c"), prone));
    state.active_modifiers.push(dragging(Ability::Wis, Some(39), Some("d"), vec![]));
    let events = repeat(&mut state);
    assert_eq!(kinds(&events), ["repeat_save", "repeat_save", "repeat_save", "repeat_save", "modifier_end", "condition"]);
    let dcs: Vec<&str> = events[..4].iter().map(|e| e.message.rsplit(' ').next().unwrap()).collect();
    assert_eq!(dcs, ["1", "40", "2", "39"]);
    assert_eq!(held_conditions(&state), [Condition::Poisoned, Condition::Prone]);
    assert_eq!(state.active_modifiers.len(), 1);
}

#[test]
fn a_modifier_borne_by_another_creature_gets_no_repeat_save_here() {
    let mut state = repeater(true);
    let mut elsewhere = dragging(Ability::Wis, Some(1), Some("slow"), vec![]);
    elsewhere.bearer = Some("fighter".into());
    state.active_modifiers.push(elsewhere);
    assert!(repeat(&mut state).is_empty());
    assert_eq!(state.active_modifiers.len(), 1);
}

#[test]
fn an_instance_with_no_stored_dc_rolls_at_dc_10_and_says_so() {
    let mut state = repeater(true);
    state.combatants[0].conditions = vec![held(Condition::Restrained, Ability::Wis, None, None)];
    let events = repeat(&mut state);
    assert!(events[0].message.ends_with(" repeat save (no DC recorded, DC 10)"), "{}", events[0].message);
    assert_eq!(held_conditions(&state).is_empty(), events[0].total.unwrap() >= 10);
}

#[test]
fn an_automatic_failure_covers_the_whole_group_without_a_die() {
    let mut state = repeater(true);
    state.combatants[0].conditions = vec![sourced(Condition::Stunned, None), held(Condition::Restrained, Ability::Str, Some(1), Some("web"))];
    state.active_modifiers.push(dragging(Ability::Str, Some(1), Some("web"), vec![]));
    let before = state.rng.clone();
    let events = repeat(&mut state);
    assert_eq!(kinds(&events), ["repeat_save"]);
    assert!(events[0].message.contains("(stunned, Strength)"), "{}", events[0].message);
    assert_eq!((state.combatants[0].conditions.len(), state.active_modifiers.len(), state.rng), (2, 1, before));
}

#[test]
fn a_no_ability_save_die_reaches_death_saves_but_a_flat_bonus_does_not() {
    let (plain, plain_rng) = downed_pc(None);
    let (flat, flat_rng) = downed_pc(Some(dice("pc", "aura", all_saves(), ModifierChange::Add(5))));
    assert_eq!((flat.message.clone(), flat.total, flat_rng), (plain.message.clone(), None, plain_rng.clone()));
    let (blessed, blessed_rng) = downed_pc(Some(bless_on("pc", all_saves())));
    assert_eq!(blessed.roll, plain.roll);
    assert_ne!(blessed_rng, plain_rng, "the die draws after the d20");
    let roll = blessed.roll.unwrap();
    if roll != 1 && roll != 20 {
        let total = roll as i32 + face_after(&blessed.message, "(+1d4 bless:");
        assert_eq!(blessed.total, Some(total));
        assert_eq!(blessed.message.contains("succeeds"), total >= 10, "{}", blessed.message);
    }
    let (con_only, _) = downed_pc(Some(bless_on("pc", ModifierTarget::SavingThrows { ability: Some(Ability::Con) })));
    assert_eq!(con_only.message, plain.message, "a die tied to one ability stays off death saves");
}

/// The downed PC's death save at the start of its turn after the brute's, and the stream it left.
fn death_save_at(vintage: RulesVintage, modifier: Option<ActiveModifier>) -> (EngineEvent, RngState) {
    let mut state = downed_pc_state(modifier);
    state.settings.rules_vintage = vintage;
    state.initiative_order = vec!["brute".into(), "pc".into()];
    let events = step_events(&mut state, StepRequest::EndTurn { legendary: vec![] }).unwrap();
    (events.into_iter().find(|e| e.kind == "death_save").unwrap(), state.rng)
}

#[test]
fn a_death_save_keeps_the_die_a_no_ability_save_modifier_picks() {
    let current = |modifier| death_save_at(RulesVintage::DeathSaveModifiers, modifier);
    let (plain, plain_rng) = current(None);
    let mut stream = Stream::from_state(plain_rng.clone());
    let other = stream.roll_die(20);
    let second = stream.state();
    let first = plain.roll.unwrap();
    assert_ne!(first, other, "the two dice must differ to tell which one is kept");
    let foresight = |change| Some(dice("pc", "foresight", all_saves(), change));
    for (change, kept, note) in [
        (ModifierChange::Advantage, first.max(other), "(Advantage: foresight)"),
        (ModifierChange::Disadvantage, first.min(other), "(Disadvantage: foresight)"),
    ] {
        let (save, rng) = current(foresight(change));
        assert_eq!((save.roll, rng), (Some(kept), second.clone()));
        assert!(save.message.ends_with(note), "{}", save.message);
    }
    let (dex_only, rng) = current(Some(dice("pc", "haste", ModifierTarget::SavingThrows { ability: Some(Ability::Dex) }, ModifierChange::Advantage)));
    assert_eq!((dex_only.message, rng), (plain.message.clone(), plain_rng.clone()));
    let (old, rng) = death_save_at(RulesVintage::DeathSaveModifiers.before(), foresight(ModifierChange::Advantage));
    assert_eq!((old.message, rng), (plain.message, plain_rng));
}

#[test]
fn an_ask_mode_pc_is_prompted_for_its_die_and_the_attack_is_marked() {
    let mut state = duel(|blocks, _| blocks[0].class = Some("fighter".into()));
    state.settings.pc_dice = PcDice::Ask;
    state.active_modifiers.push(bless_on("fighter", ModifierTarget::AttackRolls));
    state.player_dice.faces = [15].into_iter().collect();
    fighter_swings(&mut state, 1);
    assert_eq!(state.player_dice.next_prompt(), Some((4, "fighter".into(), 1)), "the d4 is asked for after the d20");

    let mut state = duel(|blocks, _| blocks[0].class = Some("fighter".into()));
    state.settings.pc_dice = PcDice::Ask;
    state.active_modifiers.push(bless_on("fighter", ModifierTarget::AttackRolls));
    state.player_dice.faces = [15, 3].into_iter().collect();
    let (event, _) = fighter_swings(&mut state, 1);
    assert_eq!(event.total, Some(18));
    assert!(event.player_dice && event.message.ends_with(" (+1d4 bless: 3)"), "{event:?}");
}

#[test]
fn bane_lands_only_on_targets_that_fail_its_charisma_save() {
    let mut state = bane_state(1, Some("b"));
    act(&mut state, "mage", "bane", &["a", "b", "c"]).unwrap();
    assert_eq!(dice_bearers(&state, "bane"), ["a", "c"]);
    assert!(state.active_modifiers.iter().all(|m| matches!(&m.change, ModifierChange::SubtractDice(d) if d == "1d4")));
    assert_eq!(state.active_modifiers.len(), 4, "attack rolls and saves on each");
}

#[test]
fn an_upcast_bane_or_bless_takes_a_fourth_target() {
    let mut state = bane_state(2, None);
    act(&mut state, "mage", "bane", &["a", "b", "c", "d"]).unwrap();
    assert_eq!(dice_bearers(&state, "bane"), ["a", "b", "c", "d"]);

    let mut blocks = vec![sure_caster("mage", "bless")];
    blocks[0].actions[0].effects = vec![Effect::Cast(cast("bless", Some(2)))];
    let mut combatants = vec![test_combatant("mage", "mage", 30, "ally")];
    for id in ["a", "b", "c", "d"] {
        blocks.push(test_stat_block(id, id, 40, 12));
        combatants.push(test_combatant(id, id, 40, "ally"));
    }
    let mut state = test_encounter(blocks, combatants);
    act(&mut state, "mage", "bless", &["a", "b", "c", "d"]).unwrap();
    assert_eq!(dice_bearers(&state, "bless"), ["a", "b", "c", "d"]);
    assert!(state.active_modifiers.iter().all(|m| matches!(&m.change, ModifierChange::AddDice(d) if d == "1d4")));
}
