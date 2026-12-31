//! A save's `target_sees` (ticket 276).
use super::*;
use crate::effect::{Lighting, TargetSight};
use crate::testing::homebrew_spell;

/// A save nobody makes: it damages and Blinds, unless `target_sees` skips the target.
fn gaze(target_sees: Option<&str>) -> serde_json::Value {
    let mut save = serde_json::json!({"ability": "wis", "dc": 100, "half_on_success": false, "no_damage_on_success": true,
        "immunity_after_success": true, "damage": [{"dice": "3d1", "type": "psychic"}]});
    if let Some(value) = target_sees {
        save["target_sees"] = value.into();
    }
    serde_json::json!({ "saving_throw": save })
}

fn give(state: &mut EncounterState, id: &str, condition: Condition) {
    let i = combatant_index(state, id);
    state.combatants[i].conditions.push(condition_from(condition, "nobody"));
}

/// An ogre with `gaze` and `stare` (the latter also legendary) and two orcs, ogre to act.
fn glaring(target_sees: &str) -> EncounterState {
    let mut ogre = test_stat_block("ogre", "Ogre", 100, 15);
    ogre.actions = vec![ability("gaze", vec![fx(gaze(Some(target_sees)))], None)];
    ogre.legendary_uses_per_round = 1;
    ogre.legendary_actions = vec![ability("stare", vec![fx(gaze(Some(target_sees)))], None)];
    let mut state = test_encounter(
        vec![ogre, test_stat_block("orc", "orc", 40, 10)],
        vec![test_combatant("ogre", "ogre", 100, "enemy"), test_combatant("orc", "orc", 40, "ally"), test_combatant("orc-2", "orc", 40, "ally")],
    );
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state
}

fn skips(events: &[EngineEvent]) -> Vec<&str> {
    events.iter().filter(|e| e.kind == "no_effect").map(|e| e.message.as_str()).collect()
}

#[test]
fn each_value_reads_blinded_invisible_and_darkness_with_and_without_blindsight() {
    #[derive(Debug, Clone, Copy)]
    enum Cause {
        Blinded,
        InvisibleUser,
        Darkness,
    }
    use Cause::*;
    for (key, cause, skipped_without_blindsight) in [
        (Some("user"), Blinded, true),
        (Some("user"), InvisibleUser, true),
        (Some("user"), Darkness, true),
        (Some("effect"), Blinded, true),
        (Some("effect"), InvisibleUser, false),
        (Some("effect"), Darkness, true),
        (None, Blinded, false),
        (None, InvisibleUser, false),
        (None, Darkness, false),
    ] {
        for blindsight in [false, true] {
            let mut state = glaring("user");
            state.stat_blocks[1].stat_block.senses.blindsight = blindsight.then_some(10);
            match cause {
                Blinded => give(&mut state, "orc", Condition::Blinded),
                InvisibleUser => give(&mut state, "ogre", Condition::Invisible),
                Darkness => state.settings.lighting = Lighting::Darkness,
            }
            let events = cast_effect(&mut state, "ogre", fx(gaze(key)), &["orc"]).unwrap();
            let skipped = skipped_without_blindsight && !blindsight;
            assert_eq!(!skips(&events).is_empty(), skipped, "{key:?} {cause:?} blindsight {blindsight}: {events:?}");
            assert_eq!(events.iter().any(|e| e.kind == "save"), !skipped);
        }
    }
}

#[test]
fn a_skip_rolls_nothing_and_records_no_immunity() {
    let mut state = glaring("user");
    give(&mut state, "orc", Condition::Blinded);
    let events = act(&mut state, "ogre", "gaze", &["orc", "orc-2"]).unwrap();
    assert_eq!(skips(&events), ["orc is blinded and cannot see ogre, so it does nothing to it"]);
    assert_eq!(state.combatants[1].hp, 40);
    assert_eq!(state.combatants[2].hp, 37);
    assert!(state.aura_immunities.is_empty());
    let mut alone = glaring("user");
    cast_effect(&mut alone, "ogre", fx(gaze(Some("user"))), &["orc-2"]).unwrap();
    assert_eq!(state.rng, alone.rng, "the skipped orc drew no die");
}

#[test]
fn a_downed_or_sleeping_target_sees_nothing() {
    for key in ["user", "effect"] {
        let mut sleeping = glaring(key);
        give(&mut sleeping, "orc", Condition::Unconscious);
        let mut downed = glaring(key);
        downed.stat_blocks[1].stat_block.dying = true;
        downed.combatants[1].hp = 0;
        downed.combatants[1].end_state = EndState::Unconscious;
        for mut state in [sleeping, downed] {
            let events = cast_effect(&mut state, "ogre", fx(gaze(Some(key))), &["orc"]).unwrap();
            assert_eq!(skips(&events), ["orc is unconscious and cannot see, so it does nothing to it"]);
            assert_eq!(state.combatants[1].death_saves.failures, 0);
        }
    }
}

#[test]
fn a_user_in_its_own_save_only_has_to_see_at_all() {
    let mut invisible = glaring("user");
    give(&mut invisible, "ogre", Condition::Invisible);
    let events = cast_effect(&mut invisible, "ogre", fx(gaze(Some("user"))), &["ogre"]).unwrap();
    assert!(skips(&events).is_empty(), "{events:?}");
    let mut blinded = glaring("user");
    give(&mut blinded, "ogre", Condition::Blinded);
    let events = cast_effect(&mut blinded, "ogre", fx(gaze(Some("user"))), &["ogre"]).unwrap();
    assert_eq!(skips(&events), ["ogre is blinded and cannot see, so it does nothing to it"]);
}

#[test]
fn an_area_skips_only_the_creature_that_cannot_see() {
    let mut state = glaring("effect");
    give(&mut state, "orc", Condition::Blinded);
    let area = serde_json::json!({"area": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "effect": gaze(Some("effect"))}});
    let events = cast_effect(&mut state, "ogre", fx(area), &["orc", "orc-2"]).unwrap();
    assert_eq!(skips(&events).len(), 1, "{events:?}");
    assert_eq!((state.combatants[1].hp, state.combatants[2].hp), (40, 37));
}

#[test]
fn a_repeat_save_does_not_ask_again() {
    let mut state = glaring("user");
    let mut effect = gaze(Some("user"));
    effect["saving_throw"]["on_failure"] = serde_json::json!([{"condition": {"condition": "blinded",
        "duration": {"until_save": {"ability": "wis"}}, "source_ability": "gaze"}}]);
    state.stat_blocks[0].stat_block.actions[0].effects = vec![fx(effect)];
    act(&mut state, "ogre", "gaze", &["orc"]).unwrap();
    step_events(&mut state, StepRequest::end_turn()).unwrap();
    let events = step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(events.iter().any(|e| e.kind == "repeat_save" && e.target_id.as_deref() == Some("orc")), "{events:?}");
}

#[test]
fn an_action_that_would_skip_every_target_names_each_reason() {
    let mut state = glaring("user");
    give(&mut state, "orc", Condition::Blinded);
    state.aura_immunities.push(crate::encounter::SaveImmunity { creature: "orc-2".into(), bearer: "ogre".into(), trait_id: "gaze".into() });
    let targets = ["orc".to_string(), "orc-2".to_string()];
    let message = check_action_targets(&state, "ogre", "gaze", None, &targets).unwrap_err();
    assert!(message.contains("orc is blinded and cannot see ogre"), "{message}");
    assert!(message.contains("orc-2 is immune to it after a successful save"), "{message}");
    state.combatants[1].conditions.clear();
    assert_eq!(check_action_targets(&state, "ogre", "gaze", None, &targets), Ok(()));
}

#[test]
fn a_reaction_only_skips() {
    let mut state = glaring("user");
    state.stat_blocks[0].stat_block.reactions = vec![ability("flare", vec![fx(gaze(Some("user")))], None)];
    give(&mut state, "orc", Condition::Blinded);
    assert_eq!(check_action_targets(&state, "ogre", "flare", None, &["orc".to_string()]), Ok(()));
}

#[test]
fn a_legendary_action_is_refused_the_same_way() {
    let mut state = glaring("user");
    state.active_turn = Some("orc".into());
    give(&mut state, "orc-2", Condition::Blinded);
    give(&mut state, "ogre", Condition::Invisible);
    let before = serde_json::to_value(&state).unwrap();
    let uses = vec![LegendaryUse { holder_id: "ogre".into(), action_id: "stare".into(), target_ids: vec!["orc".into(), "orc-2".into()] }];
    let message = step_events(&mut state, StepRequest::EndTurn { legendary: uses }).unwrap_err().to_string();
    assert!(message.contains("orc cannot see ogre, who is invisible") && message.contains("orc-2 cannot see ogre, who is invisible"), "{message}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
}

#[test]
fn the_policy_leaves_out_a_target_that_cannot_see() {
    use crate::tactics::{choose, PolicyConstants, Section};
    let plan = |state: &EncounterState| choose(state, "ogre", Section::Action, &PolicyConstants::default());
    let mut state = glaring("user");
    give(&mut state, "orc", Condition::Blinded);
    assert_eq!(plan(&state).unwrap().targets, ["orc-2"]);
    give(&mut state, "orc-2", Condition::Blinded);
    assert!(plan(&state).is_none(), "{:?}", plan(&state));
}

fn pattern(target_sees: &str) -> crate::spell::SpellEffect {
    let mut effect = gaze(Some(target_sees));
    effect["saving_throw"].as_object_mut().unwrap().remove("immunity_after_success");
    homebrew_spell("pattern", 1, "action", serde_json::json!({"effects": [{"area": {"area": {"cube": {"size": 30}}, "origin": "target_point", "effect": effect}}]}))
}

#[test]
fn the_cast_card_says_what_a_target_must_see_and_who_cannot() {
    for (key, line) in [("user", "Reaches only creatures that can see the caster."), ("effect", "Reaches only creatures that can see the effect.")] {
        let mut card = crate::cast_card::card(RulesVintage::CURRENT, &pattern(key), None, None).unwrap();
        assert!(card.text.contains(line), "{}", card.text);
        let mut state = glaring(key);
        give(&mut state, "orc", Condition::Blinded);
        let block = state.stat_blocks[0].stat_block.clone();
        card = crate::cast_card::card(RulesVintage::CURRENT, &pattern(key), Some(crate::cast_card::CardCaster { combatant: &state.combatants[0], block: &block }), None).unwrap();
        crate::cast_card::flag_gated_out(&mut card, &state);
        assert_eq!((&card.unseeing[..], &card.unmet[..]), (&["orc".to_string()][..], &[][..]));
        assert!(card.text.contains("Warning: orc would be skipped now for not seeing it"), "{}", card.text);
    }
}

#[test]
fn an_absent_key_is_left_out() {
    let bare = serde_json::to_value(dex_save()).unwrap();
    assert!(bare.get("target_sees").is_none(), "{bare}");
    let Effect::SavingThrow(save) = fx(gaze(Some("user"))) else { unreachable!() };
    assert_eq!(save.target_sees, Some(TargetSight::User));
}
