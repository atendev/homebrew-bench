//! Magic Resistance and the magic a resolution carries (ticket 216).
use super::*;
use crate::effect::Magic;

const FAIL: i32 = 30;

fn advantage() -> serde_json::Value {
    serde_json::json!({"saves": "advantage"})
}

fn greater() -> serde_json::Value {
    serde_json::json!({"saves": "succeed", "spell_attacks_miss": true})
}

fn resists(block: &mut StatBlock, with: serde_json::Value) {
    block.traits.push(ability("magic-resistance", vec![fx(serde_json::json!({ "magic_resistance": with }))], None));
}

fn homebrew(id: &str, effects: serde_json::Value) -> crate::spell::SpellEffect {
    let concentration = effects.as_array().unwrap().iter().any(|e| e.get("zone").is_some());
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": id, "name": id, "source": "homebrew", "pasted_source": id,
        "level": 1, "casting_time": "action", "concentration": concentration, "effects": effects,
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn save(ability: &str, dc: i32, on_failure: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": ability, "dc": dc, "half_on_success": false, "no_damage_on_success": true,
        "damage": [], "on_failure": on_failure}})
}

fn snare() -> crate::spell::SpellEffect {
    let held = serde_json::json!([{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "wis"}}}}]);
    homebrew("snare", serde_json::json!([save("wis", FAIL, held)]))
}

/// Mage, then an ogre with `with` as its Magic Resistance, holding `spell`.
fn facing(spell: crate::spell::SpellEffect, with: Option<serde_json::Value>) -> EncounterState {
    let mut state = crate::testing::arena(slotted_caster(&spell.id, Some(spell.level)), 30, &[("ogre", "Ogre")], vec![]);
    state.homebrew_spells = vec![spell];
    if let Some(with) = with {
        resists(&mut state.stat_blocks[1].stat_block, with);
    }
    state
}

fn says(events: &[EngineEvent], kind: &str) -> Vec<String> {
    events.iter().filter(|e| e.kind == kind).map(|e| e.message.clone()).collect()
}

fn resisted(messages: &[String]) -> bool {
    assert!(!messages.is_empty());
    messages.iter().all(|m| m.to_lowercase().contains("magic resistance"))
}

fn end_turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    step_events(state, StepRequest::end_turn()).unwrap()
}

#[test]
fn a_spells_save_and_its_repeat_save_have_advantage() {
    let mut state = facing(snare(), Some(advantage()));
    let cast = act(&mut state, "mage", "snare", &["ogre"]).unwrap();
    assert!(resisted(&says(&cast, "save")), "{cast:?}");
    assert_eq!(state.combatants[1].conditions[0].magic, Magic::Spell);
    let turn = end_turn(&mut state);
    assert!(resisted(&says(&turn, "repeat_save")), "{turn:?}");
}

#[test]
fn a_spells_zone_save_has_advantage() {
    let zone = serde_json::json!([{"zone": {"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["end_turn"],
        "effect": save("wis", FAIL, serde_json::json!([]))}}]);
    let mut state = facing(homebrew("mire", zone), Some(advantage()));
    state.combatants[1].engagement.push("mage".into());
    state.combatants[0].engagement.push("ogre".into());
    act(&mut state, "mage", "mire", &[]).unwrap();
    end_turn(&mut state);
    let turn = end_turn(&mut state);
    assert!(resisted(&says(&turn, "save")), "{turn:?}");
}

/// The mage, with Magic Resistance, saves against what the ogre does.
fn against_ogre(setup: impl FnOnce(&mut StatBlock)) -> EncounterState {
    let mut state = facing(snare(), None);
    resists(&mut state.stat_blocks[0].stat_block, advantage());
    setup(&mut state.stat_blocks[1].stat_block);
    state.active_turn = Some("ogre".into());
    state
}

fn breathes(magical_effect: bool) -> Vec<String> {
    let mut state = against_ogre(|ogre| {
        let mut breath = ability("breath", vec![fx(save("con", FAIL, serde_json::json!([])))], None);
        breath.magical_effect = magical_effect;
        ogre.actions.push(breath);
    });
    says(&act(&mut state, "ogre", "breath", &["mage"]).unwrap(), "save")
}

#[test]
fn a_breath_is_magical_only_when_marked() {
    assert!(!resisted(&breathes(false)));
    assert!(resisted(&breathes(true)));
}

fn aura_saves(magical_effect: bool) -> Vec<String> {
    let mut state = against_ogre(|ogre| {
        let zone = serde_json::json!({"zone": {"area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["start_turn"],
            "effect": save("con", FAIL, serde_json::json!([]))}});
        let mut aura = ability("stench", vec![fx(zone)], None);
        aura.magical_effect = magical_effect;
        ogre.traits.push(aura);
    });
    state.combatants[1].engagement.push("mage".into());
    state.combatants[0].engagement.push("ogre".into());
    crate::engine::raise_auras(&mut state, &["ogre".into()]).unwrap();
    state.active_turn = Some("ogre".into());
    says(&end_turn(&mut state), "save")
}

#[test]
fn a_stat_block_aura_is_magical_only_when_marked() {
    assert!(!resisted(&aura_saves(false)));
    assert!(resisted(&aura_saves(true)));
}

#[test]
fn a_concentration_save_is_not_against_magic() {
    let burn = serde_json::json!([{"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": true,
        "no_damage_on_success": false, "damage": [{"dice": "4d6", "type": "fire"}]}}]);
    let mut state = facing(homebrew("burn", burn), Some(greater()));
    state.combatants[1].concentration = Some("snare".into());
    let events = act(&mut state, "mage", "burn", &["ogre"]).unwrap();
    assert!(resisted(&says(&events, "save")), "{events:?}");
    assert!(!resisted(&says(&events, "concentration_save")), "{events:?}");
}

#[test]
fn a_repeated_spell_is_still_a_spell() {
    let mut spell = serde_json::to_value(snare()).unwrap();
    spell["concentration"] = true.into();
    spell["repeat"] = "bonus_action".into();
    let spell = crate::spell::SpellEffect::parse(spell).unwrap();
    let mut state = facing(spell, Some(advantage()));
    act(&mut state, "mage", "snare", &["ogre"]).unwrap();
    end_turn(&mut state);
    end_turn(&mut state);
    assert_eq!(Magic::of(&repeat_ability(&state, "mage").unwrap()), Magic::Spell);
    let repeated = act(&mut state, "mage", REPEAT_ABILITY_ID, &["ogre"]).unwrap();
    assert!(resisted(&says(&repeated, "save")), "{repeated:?}");
}

#[test]
fn a_spells_on_end_effect_is_still_a_spells() {
    let lapse = serde_json::json!([{"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1},
        "on_end": [swing()]}}]);
    let mut state = facing(homebrew("lapse", lapse), Some(greater()));
    act(&mut state, "mage", "lapse", &["ogre"]).unwrap();
    let mut events = end_turn(&mut state);
    events.extend(end_turn(&mut state));
    assert!(resisted(&says(&events, "attack")), "{events:?}");
    assert_eq!(hp(&state, "ogre"), 500);
}

#[test]
fn any_disadvantage_cancels_it() {
    let mut state = facing(snare(), Some(advantage()));
    let disposition = |state: &EncounterState| save_disposition(state, &state.combatants[1], Ability::Dex, true);
    assert_eq!(disposition(&state), RollDisposition::Advantage);
    state.combatants[1].conditions.push(condition_from(Condition::Restrained, "mage"));
    assert_eq!(disposition(&state), RollDisposition::Normal);
}

#[test]
fn greater_resistance_beats_an_automatic_failure_on_a_save_and_a_repeat_save() {
    let held = serde_json::json!([{"condition": {"condition": "restrained", "duration": "permanent"}}]);
    let mut state = facing(homebrew("crush", serde_json::json!([save("dex", FAIL, held)])), Some(greater()));
    state.combatants[1].conditions.push(condition_from(Condition::Paralyzed, "mage"));
    let cast = act(&mut state, "mage", "crush", &["ogre"]).unwrap();
    assert_eq!(says(&cast, "save"), ["ogre succeeds on the save without rolling (magic resistance)"]);

    let mut state = facing(snare(), Some(greater()));
    let mut stuck = condition_from(Condition::Restrained, "mage");
    stuck.duration = serde_json::from_value(serde_json::json!({"until_save": {"ability": "dex", "dc": FAIL}})).unwrap();
    stuck.magic = Magic::Spell;
    state.combatants[1].conditions.extend([stuck, condition_from(Condition::Paralyzed, "mage")]);
    let turn = end_turn(&mut state);
    assert_eq!(says(&turn, "repeat_save"), ["ogre succeeds on the repeat save without rolling (magic resistance)"]);
}

fn swing() -> serde_json::Value {
    serde_json::json!({"attack": {"modifier": 50, "target_count": 1, "damage": [{"dice": "1d4", "type": "force"}]}})
}

#[test]
fn greater_resistance_turns_aside_a_spells_attack_and_no_other() {
    let mut state = facing(homebrew("dart", serde_json::json!([swing()])), Some(greater()));
    let cast = act(&mut state, "mage", "dart", &["ogre"]).unwrap();
    assert!(resisted(&says(&cast, "attack")), "{cast:?}");
    assert_eq!(hp(&state, "ogre"), 500);

    let mut wand = ability("wand", vec![fx(swing())], None);
    wand.magical_effect = true;
    assert_eq!(Magic::of(&wand), Magic::Other);
    state.stat_blocks[0].stat_block.actions.push(wand);
    state.combatants[0].action_economy.action_used = false;
    act(&mut state, "mage", "wand", &["ogre"]).unwrap();
    assert!(hp(&state, "ogre") < 500);
}

#[test]
fn an_older_save_with_a_zone_and_a_repeat_save_in_progress_rolls_as_before() {
    let held = serde_json::json!([{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "wis"}}}}]);
    let zone = serde_json::json!({"zone": {"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["end_turn"],
        "effect": save("wis", FAIL, serde_json::json!([]))}});
    let spell = homebrew("mire", serde_json::json!([save("wis", FAIL, held), zone]));
    let run = |unmodeled: bool| {
        let mut state = facing(spell.clone(), None);
        if unmodeled {
            let mut old = ability("magic-resistance", vec![], None);
            old.kind = crate::stat_block::AbilityKind::Unmodeled;
            state.stat_blocks[1].stat_block.traits.push(old);
        }
        state.combatants[1].engagement.push("mage".into());
        state.combatants[0].engagement.push("ogre".into());
        state.rng = RngState::new(7);
        act(&mut state, "mage", "mire", &["ogre"]).unwrap();
        let saved = serde_json::to_string(&state).unwrap();
        let mut state: EncounterState = serde_json::from_str(&saved.replace("\"magical\":true,", "").replace(",\"magical\":true", "")).unwrap();
        assert_eq!(state.combatants[1].conditions[0].magic, Magic::None);
        let mut events = end_turn(&mut state);
        events.extend(end_turn(&mut state));
        assert!(["repeat_save", "zone"].iter().all(|kind| events.iter().any(|e| e.kind == *kind)), "{events:?}");
        events.into_iter().map(|e| e.message).collect::<Vec<_>>()
    };
    let replayed = run(true);
    assert_eq!(replayed, run(false));
    assert!(replayed.iter().all(|m| !m.to_lowercase().contains("magic resistance")));
}

#[test]
fn a_spells_magic_is_saved_as_older_engines_wrote_it() {
    let mut state = facing(snare(), None);
    act(&mut state, "mage", "snare", &["ogre"]).unwrap();
    let saved = serde_json::to_string(&state).unwrap();
    assert!(saved.contains("\"magical\":true"), "{saved}");
    let loaded: EncounterState = serde_json::from_str(&saved).unwrap();
    assert_eq!(loaded.combatants[1].conditions[0].magic, Magic::Spell);
    assert_eq!(loaded.game_hash(), state.game_hash());

    assert_eq!(serde_json::to_string(&Magic::Other).unwrap(), "\"other\"");
    assert_eq!(serde_json::from_str::<Magic>("\"other\"").unwrap(), Magic::Other);
}
