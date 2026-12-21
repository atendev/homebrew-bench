use super::*;
use serde_json::json;

fn ctx() -> CastContext {
    CastContext { save_dc: 14, attack_bonus: 6, heal_bonus: 3, dice_multiplier: 2, level: 5, proficiency_bonus: 3 }
}

fn effect(value: serde_json::Value) -> Effect {
    serde_json::from_value(value).unwrap()
}

fn nested_save() -> serde_json::Value {
    json!({"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [{"dice": "1d6", "type": "fire"}]}})
}

fn nested_attack() -> serde_json::Value {
    json!({"attack": {"modifier": 0, "damage": [{"dice": "1d6", "type": "fire"}], "target_count": 1}})
}

#[test]
fn bind_leaves_a_save_nested_in_an_on_hit_list_without_the_casts_dc_today() {
    let outer = effect(json!({"attack": {"modifier": 0, "damage": [], "target_count": 1, "on_hit": [nested_save()]}}));
    let Effect::Attack(bound) = bind_effect(outer, &ctx(), true) else { panic!("not an attack") };
    assert_eq!(bound.modifier, 6);
    let Effect::SavingThrow(ref nested) = bound.on_hit[0] else { panic!("not a save") };
    assert_eq!(nested.dc, 0, "the nested save keeps dc 0: the cast's DC never reaches it");
    assert_eq!(nested.damage[0].dice, "1d6", "cantrip scaling never reaches it");
}

#[test]
fn bind_leaves_an_attack_nested_in_an_on_failure_list_without_the_casts_bonus_today() {
    let outer = effect(json!({"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [nested_attack()]}}));
    let Effect::SavingThrow(bound) = bind_effect(outer, &ctx(), true) else { panic!("not a save") };
    assert_eq!(bound.dc, 14);
    let Effect::Attack(ref nested) = bound.on_failure[0] else { panic!("not an attack") };
    assert_eq!(nested.modifier, 0, "the nested attack gets no cast bonus");
    assert_eq!(nested.damage[0].dice, "1d6");
}

#[test]
fn bind_leaves_effects_nested_in_an_on_end_list_unbound_today() {
    let outer = effect(json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1}, "on_end": [nested_save()]}}));
    let Effect::TimedModifier(bound) = bind_effect(outer, &ctx(), false) else { panic!("not a timed modifier") };
    assert!(matches!(bound.on_end[0], Effect::SavingThrow(ref s) if s.dc == 0));
}

#[test]
fn upcast_dice_and_modifier_do_not_enter_nested_lists_today() {
    let mut outer = effect(json!({"attack": {"modifier": 0, "damage": [], "target_count": 1, "on_hit": [nested_attack()]}}));
    add_dice(&mut outer, "1d6", None, 1);
    add_modifier(&mut outer, 4);
    let Effect::Attack(a) = outer else { panic!("not an attack") };
    let Effect::Attack(ref nested) = a.on_hit[0] else { panic!("not an attack") };
    assert_eq!((nested.damage[0].dice.as_str(), nested.damage[0].modifier), ("1d6", 0));
}

fn spell(effects: serde_json::Value, scaling: serde_json::Value) -> crate::spell::SpellEffect {
    serde_json::from_value(json!({
        "id": "test-nest", "name": "Test Nest", "source": "test", "level": 1, "casting_time": "action", "concentration": false,
        "effects": effects, "scaling": scaling,
    }))
    .unwrap()
}

fn caster() -> StatBlock {
    let mut block = test_stat_block("mage", "Mage", 30, 12);
    block.spellcasting = Some(crate::stat_block::Spellcasting { ability: Ability::Int, save_dc: 15, attack_bonus: 7 });
    block
}

#[test]
fn a_cast_binds_the_top_effect_but_not_the_save_nested_in_it() {
    let nested = json!({"attack": {"modifier": 0, "damage": [{"dice": "1d6", "type": "fire"}], "target_count": 1,
        "on_hit": [nested_save()]}});
    let scaling = json!([{"effect_index": 0, "per_slot": {"extra_modifier": {"amount": 1}}}]);
    let resolved = cast_effects(&spell(json!([nested]), scaling), 3, Some(&caster())).unwrap();
    let Effect::Attack(ref a) = resolved.effects[0] else { panic!("not an attack") };
    assert_eq!((a.modifier, a.damage[0].modifier), (7, 2), "the top attack takes the bonus and the upcast");
    let Effect::SavingThrow(ref s) = a.on_hit[0] else { panic!("not a save") };
    assert_eq!(s.dc, 0, "a full cast leaves the nested save at dc 0: nothing downstream supplies the caster's DC");
}

#[test]
fn a_cast_does_not_scale_dice_nested_in_an_on_failure_list() {
    let outer = json!({"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "1d6", "type": "fire"}], "on_failure": [{"damage": {"dice": "1d6", "type": "fire"}}]}});
    let scaling = json!([{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d6"}}}]);
    let resolved = cast_effects(&spell(json!([outer]), scaling), 3, Some(&caster())).unwrap();
    let Effect::SavingThrow(ref s) = resolved.effects[0] else { panic!("not a save") };
    assert_eq!((s.dc, s.damage[0].dice.as_str()), (15, "3d6"));
    assert!(matches!(&s.on_failure[0], Effect::Damage(d) if d.dice == "1d6"), "{:?}", s.on_failure);
}

#[test]
fn no_spell_in_the_catalog_nests_an_effect_that_needs_binding_or_scaling() {
    let spells: serde_json::Value = serde_json::from_str(include_str!("../../../../data/spells/effects.json")).unwrap();
    let forbidden = ["saving_throw", "attack", "heal", "counter_spell", "summon", "area", "zone", "damage", "temp_hp", "extra_damage", "dice"];
    let mut hits = vec![];
    let mut stack = vec![&spells];
    while let Some(value) = stack.pop() {
        match value {
            serde_json::Value::Object(map) => {
                for key in ["on_hit", "on_failure", "on_end"] {
                    let Some(list) = map.get(key) else { continue };
                    let text = list.to_string();
                    hits.extend(forbidden.iter().filter(|k| text.contains(&format!("\"{k}\""))).map(|k| format!("{key} holds {k}")));
                }
                stack.extend(map.values());
            }
            serde_json::Value::Array(list) => stack.extend(list),
            _ => {}
        }
    }
    assert!(hits.is_empty(), "a spell now nests {hits:?}: bind it (rules change, RULES_EPOCH) or this pin goes");
}

fn resolved_damage(effect: Effect) -> i32 {
    let mut mage = caster();
    mage.spellcasting.as_mut().unwrap().save_dc = 40;
    let mut state = test_encounter(
        vec![mage, test_stat_block("ogre", "Ogre", 59, 11)],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("ogre", "ogre", 59, "enemy")],
    );
    state.combatants[1].hp = 59;
    let mut stream = Stream::from_state(state.rng.clone());
    resolve_effect(&mut state, &mut stream, "mage", effect, &["ogre".to_string()], &mut vec![]).unwrap();
    59 - state.combatants[1].hp
}

#[test]
fn the_engine_gives_a_nested_save_no_dc_of_its_own_when_it_resolves() {
    let nested = |dc: u32| json!({"saving_throw": {"ability": "dex", "dc": dc, "half_on_success": false, "no_damage_on_success": true, "damage": [{"dice": "4d1", "type": "fire"}]}});
    let around = |inner| effect(json!({"saving_throw": {"ability": "dex", "dc": 99, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [inner]}}));
    assert_eq!(resolved_damage(around(nested(99))), 4, "control: an explicit dc 99 save fails and lands");
    assert_eq!(resolved_damage(around(nested(0))), 0, "dc 0 passes, though the caster's save_dc is 40 and no d20 save reaches it: no resolver falls back to it");
}
