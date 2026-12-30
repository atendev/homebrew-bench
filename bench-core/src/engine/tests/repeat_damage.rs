//! Repeat-save damage: the `repeat_damage` key on a saving throw (ADR 0032).
use super::*;

fn weird(name: &str, dc: i32, repeat: &str) -> Effect {
    fx(serde_json::json!({"saving_throw": {
        "ability": "wis", "dc": dc, "half_on_success": false, "no_damage_on_success": true, "damage": [],
        "on_failure": [
            {"condition": {"condition": "frightened", "duration": {"until_save": {"ability": "wis"}}, "source_ability": name}},
            {"timed_modifier": {"target": "speed", "change": {"add": -10}, "duration": {"until_save": {"ability": "wis"}}, "source_ability": name}}
        ],
        "repeat_damage": [{"dice": repeat, "type": "force"}]
    }}))
}

fn cast(state: &mut EncounterState, effect: Effect) {
    state.rng = RngState::new(1);
    cast_effect(state, "fighter", effect, &["saver"]).unwrap();
}

/// Lowers the stored DC of every group to 1, so the next repeat save always passes.
fn soften(state: &mut EncounterState) {
    for c in &mut state.combatants[0].conditions {
        if let Duration::UntilSave { dc, .. } = &mut c.duration { *dc = Some(1) }
    }
    for m in &mut state.active_modifiers {
        if let Duration::UntilSave { dc, .. } = &mut m.remaining { *dc = Some(1) }
    }
    for r in &mut state.repeat_damage { r.dc = 1 }
}

#[test]
fn one_failed_group_deals_its_damage_once_however_many_instances_it_holds() {
    let mut state = repeater(true);
    cast(&mut state, weird("weird", 40, "3d1"));
    assert_eq!((state.combatants[0].conditions.len(), state.active_modifiers.len(), state.repeat_damage.len()), (1, 1, 1));
    let events = repeat(&mut state);
    assert_eq!(kinds(&events), ["repeat_save", "repeat_damage", "damage"]);
    assert_eq!(hp(&state, "saver"), 47);
    assert_eq!(state.repeat_damage.len(), 1);
    repeat(&mut state);
    assert_eq!(hp(&state, "saver"), 44);
}

#[test]
fn a_passed_repeat_save_deals_nothing_and_drops_the_record() {
    let mut state = repeater(true);
    cast(&mut state, weird("weird", 40, "3d1"));
    soften(&mut state);
    assert_eq!(state.repeat_damage.len(), 1);
    let events = repeat(&mut state);
    assert!(!kinds(&events).contains(&"repeat_damage"));
    assert_eq!((hp(&state, "saver"), state.repeat_damage.len()), (50, 0));
}

#[test]
fn two_groups_deal_in_group_order_and_each_keeps_its_own_record() {
    let mut state = repeater(true);
    cast(&mut state, weird("first", 40, "2d1"));
    cast(&mut state, weird("second", 40, "5d1"));
    let events = repeat(&mut state);
    let dealt: Vec<&str> = events.iter().filter(|e| e.kind == "repeat_damage").map(|e| e.message.as_str()).collect();
    assert_eq!(dealt.len(), 2, "{dealt:?}");
    assert!(dealt[0].contains("from first") && dealt[1].contains("from second"), "{dealt:?}");
    assert_eq!(hp(&state, "saver"), 43);
}

#[test]
fn a_group_that_passes_keeps_the_other_groups_damage_coming() {
    let mut state = repeater(true);
    cast(&mut state, weird("first", 40, "2d1"));
    soften(&mut state);
    cast(&mut state, weird("second", 40, "5d1"));
    repeat(&mut state);
    assert_eq!((hp(&state, "saver"), state.repeat_damage.len(), state.repeat_damage[0].source_ability.as_str()), (45, 1, "second"));
}

#[test]
fn a_bearer_downed_by_the_first_group_takes_nothing_from_the_next() {
    let mut state = repeater(true);
    state.combatants[0].hp = 3;
    cast(&mut state, weird("first", 40, "3d1"));
    cast(&mut state, weird("second", 40, "9d1"));
    let events = repeat(&mut state);
    assert_eq!(events.iter().filter(|e| e.kind == "repeat_damage").count(), 1);
    assert_eq!(hp(&state, "saver"), 0);
}

#[test]
fn a_bearer_that_is_down_takes_no_repeat_damage() {
    let mut state = repeater(true);
    cast(&mut state, weird("weird", 40, "3d1"));
    state.combatants[0].end_state = EndState::Unconscious;
    state.combatants[0].hp = 0;
    let events = repeat(&mut state);
    assert!(!events.iter().any(|e| e.kind == "repeat_damage"));
    assert_eq!(hp(&state, "saver"), 0);
}

#[test]
fn without_repeat_saves_the_key_is_ignored() {
    let mut state = repeater(false);
    cast(&mut state, weird("weird", 40, "3d1"));
    assert!(state.repeat_damage.is_empty());
    repeat(&mut state);
    assert_eq!(hp(&state, "saver"), 50);
}

#[test]
fn a_save_whose_condition_never_landed_leaves_no_record() {
    let mut state = repeater(true);
    let id = state.combatants[0].stat_block_id.clone();
    state.stat_blocks.iter_mut().find(|s| s.id == id).unwrap().stat_block.condition_immunities.push(Condition::Frightened);
    let mut effect = weird("weird", 40, "3d1");
    if let Effect::SavingThrow(s) = &mut effect {
        s.on_failure.truncate(1);
    }
    cast(&mut state, effect);
    assert!(state.combatants[0].conditions.is_empty());
    assert!(state.repeat_damage.is_empty());
}

fn try_spell(landing: &str, repeat: &str) -> Result<crate::spell::SpellEffect, String> {
    let damage = if landing.is_empty() { serde_json::json!([]) } else { serde_json::json!([{"dice": landing, "type": "force"}]) };
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "dread", "name": "Dread", "source": "homebrew", "pasted_source": "Dread.",
        "level": 3, "casting_time": "action", "concentration": true, "target_count": 1,
        "effects": [{"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": damage,
            "on_failure": [{"condition": {"condition": "frightened", "duration": {"until_save": {"ability": "wis"}}, "source_ability": "dread"}}],
            "repeat_damage": [{"dice": repeat, "type": "force"}]}}],
        "scaling": [{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d6"}}}],
    }))
}

fn spell(landing: &str, repeat: &str) -> crate::spell::SpellEffect {
    try_spell(landing, repeat).unwrap()
}

fn dice_of(effect: &Effect) -> (Vec<String>, Vec<String>) {
    let Effect::SavingThrow(s) = effect else { panic!("{effect:?}") };
    (s.damage.iter().map(|d| d.dice.clone()).collect(), s.repeat_damage.iter().map(|d| d.dice.clone()).collect())
}

#[test]
fn upcast_extra_dice_reach_the_repeat_damage_when_the_die_size_matches() {
    let at = |landing, repeat, level| dice_of(&scaled_effects(&spell(landing, repeat), level).unwrap()[0]);
    assert_eq!(at("1d6", "1d6", 5), (vec!["3d6".into()], vec!["3d6".into()]));
    assert_eq!(at("1d6", "1d8", 5), (vec!["3d6".into()], vec!["1d8".into()]));
    assert_eq!(at("1d8", "1d6", 4), (vec!["1d8".into()], vec!["2d6".into()]));
    assert_eq!(at("", "1d6", 4), (vec![], vec!["2d6".into()]));
    assert!(try_spell("1d8", "1d10").is_err(), "extra dice that fit neither damage are refused");
}

#[test]
fn the_loader_refuses_repeat_damage_with_no_repeat_save_to_ride_on() {
    let build = |on_failure: serde_json::Value, extra: serde_json::Value| {
        let mut save = serde_json::json!({"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure,
            "repeat_damage": [{"dice": "1d6", "type": "force"}]}});
        if !extra.is_null() {
            save["saving_throw"].as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        }
        crate::spell::SpellEffect::parse(serde_json::json!({
            "id": "dread", "name": "Dread", "source": "homebrew", "pasted_source": "Dread.", "level": 3, "casting_time": "action", "concentration": false, "target_count": 1, "effects": [save]
        }))
    };
    let until = |ability: &str, source_ability: serde_json::Value| serde_json::json!({"condition": {"condition": "frightened", "duration": {"until_save": {"ability": ability}}, "source_ability": source_ability}});
    build(serde_json::json!([until("wis", "dread".into())]), serde_json::Value::Null).unwrap();
    assert!(build(serde_json::json!([]), serde_json::Value::Null).is_err());
    assert!(build(serde_json::json!([{"condition": {"condition": "frightened", "duration": {"rounds": 3}}}]), serde_json::Value::Null).is_err());
    assert!(build(serde_json::json!([until("wis", serde_json::Value::Null)]), serde_json::Value::Null).is_err());
    assert!(build(serde_json::json!([until("wis", "dread".into()), until("con", "dread".into())]), serde_json::Value::Null).is_err());
    assert!(build(serde_json::json!([until("wis", "dread".into()), until("wis", "other".into())]), serde_json::Value::Null).is_err());
    assert!(build(serde_json::json!([{"condition": {"condition": "frightened", "duration": {"until_save": {"ability": "wis", "dc": 12}}, "source_ability": "dread"}}]), serde_json::Value::Null).is_err());
    assert!(build(serde_json::json!([until("wis", "dread".into())]), serde_json::json!({"repeat_damage": []})).is_err());
    assert!(build(serde_json::json!([until("wis", "dread".into())]), serde_json::json!({"repeat_save": {"ability": "wis"}})).is_err());
}

#[test]
fn the_repeat_damage_takes_the_player_dice_of_a_pc_source() {
    let mut state = repeater(true);
    state.stat_blocks.iter_mut().find(|b| b.id == "fighter").unwrap().stat_block.class = Some("fighter".into());
    state.settings.pc_dice = PcDice::Ask;
    cast(&mut state, weird("weird", 40, "2d6"));
    state.player_dice.faces = vec![4, 5].into();
    let events = repeat(&mut state);
    let damage: Vec<_> = events.iter().filter(|e| e.kind == "damage").collect();
    assert_eq!(damage.len(), 1);
    assert!(damage[0].player_dice && damage[0].damage == Some(9), "{damage:?}");
    assert_eq!(hp(&state, "saver"), 41);
}

#[test]
fn a_monster_source_rolls_its_repeat_damage_from_the_engine_stream() {
    let mut state = repeater(true);
    state.settings.pc_dice = PcDice::Ask;
    cast(&mut state, weird("weird", 40, "2d6"));
    state.player_dice.faces = vec![4, 5].into();
    let events = repeat(&mut state);
    let damage: Vec<_> = events.iter().filter(|e| e.kind == "damage").collect();
    assert!(!damage[0].player_dice, "{damage:?}");
    assert_eq!(state.player_dice.faces.len(), 2);
}

#[test]
fn repeat_damage_names_the_spell_that_left_it() {
    let mut state = repeater(true);
    state.rng = RngState::new(1);
    on_stream_ok(&mut state, |state, stream| {
        resolve::resolve_spell_effect(state, stream, "fighter", Some("weird"), Magic::Spell, weird("weird", 40, "3d1"), &["saver".to_string()], &mut Vec::new())
    })
    .unwrap();
    let events = repeat(&mut state);
    let damage = events.iter().find(|e| e.kind == "damage").expect("the failed repeat save deals damage");
    assert_eq!(damage.source_spell.as_deref(), Some("weird"));
}
