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

const NEW: RulesVintage = RulesVintage::NestedBinding;

#[test]
fn bind_gives_a_save_nested_in_an_on_hit_list_the_casts_dc() {
    let outer = effect(json!({"attack": {"modifier": 0, "damage": [], "target_count": 1, "on_hit": [nested_save()]}}));
    let Effect::Attack(bound) = bind_effect(outer, &ctx(), true, NEW) else { panic!("not an attack") };
    assert_eq!(bound.modifier, 6);
    let Effect::SavingThrow(ref nested) = bound.on_hit[0] else { panic!("not a save") };
    assert_eq!((nested.dc, nested.damage[0].dice.as_str()), (14, "2d6"));
}

#[test]
fn bind_gives_an_attack_nested_in_an_on_failure_list_the_casts_bonus() {
    let outer = effect(json!({"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": [nested_attack()]}}));
    let Effect::SavingThrow(bound) = bind_effect(outer, &ctx(), true, NEW) else { panic!("not a save") };
    assert_eq!(bound.dc, 14);
    let Effect::Attack(ref nested) = bound.on_failure[0] else { panic!("not an attack") };
    assert_eq!((nested.modifier, nested.damage[0].dice.as_str()), (6, "2d6"));
}

#[test]
fn bind_reaches_effects_nested_in_an_on_end_list() {
    let outer = effect(json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1}, "on_end": [nested_save()]}}));
    let Effect::TimedModifier(bound) = bind_effect(outer, &ctx(), false, NEW) else { panic!("not a timed modifier") };
    assert!(matches!(bound.on_end[0], Effect::SavingThrow(ref s) if s.dc == 14));
}

#[test]
fn upcast_dice_and_modifier_enter_nested_lists() {
    let mut outer = effect(json!({"attack": {"modifier": 0, "damage": [], "target_count": 1, "on_hit": [nested_attack()]}}));
    assert!(add_dice(&mut outer, "1d6", None, 1, NEW).is_some(), "the nested dice alone satisfy the rule");
    add_modifier(&mut outer, 4, NEW);
    let Effect::Attack(a) = outer else { panic!("not an attack") };
    let Effect::Attack(ref nested) = a.on_hit[0] else { panic!("not an attack") };
    assert_eq!((nested.damage[0].dice.as_str(), nested.damage[0].modifier), ("2d6", 4));
}

#[test]
fn before_the_nested_binding_vintage_the_lists_are_left_alone() {
    let old = NEW.before();
    let mut outer = effect(json!({"attack": {"modifier": 0, "damage": [], "target_count": 1, "on_hit": [nested_attack()]}}));
    assert!(add_dice(&mut outer, "1d6", None, 1, old).is_none());
    add_modifier(&mut outer, 4, old);
    let Effect::Attack(bound) = bind_effect(outer, &ctx(), true, old) else { panic!("not an attack") };
    let Effect::Attack(ref nested) = bound.on_hit[0] else { panic!("not an attack") };
    assert_eq!((nested.modifier, nested.damage[0].dice.as_str(), nested.damage[0].modifier), (0, "1d6", 0));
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
fn a_cast_binds_the_save_nested_in_its_top_effect() {
    let nested = json!({"attack": {"modifier": 0, "damage": [{"dice": "1d6", "type": "fire"}], "target_count": 1,
        "on_hit": [nested_save()]}});
    let scaling = json!([{"effect_index": 0, "per_slot": {"extra_modifier": {"amount": 1}}}]);
    let resolved = cast_effects(RulesVintage::CURRENT, &spell(json!([nested]), scaling), 3, Some(&caster())).unwrap();
    let Effect::Attack(ref a) = resolved.effects[0] else { panic!("not an attack") };
    assert_eq!((a.modifier, a.damage[0].modifier), (7, 2), "the top attack takes the bonus and the upcast");
    let Effect::SavingThrow(ref s) = a.on_hit[0] else { panic!("not a save") };
    assert_eq!(s.dc, 15);
}

#[test]
fn a_cast_scales_dice_nested_in_an_on_failure_list() {
    let outer = json!({"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "1d6", "type": "fire"}], "on_failure": [{"damage": {"dice": "1d6", "type": "fire"}}]}});
    let scaling = json!([{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d6"}}}]);
    let resolved = cast_effects(RulesVintage::CURRENT, &spell(json!([outer]), scaling), 3, Some(&caster())).unwrap();
    let Effect::SavingThrow(ref s) = resolved.effects[0] else { panic!("not a save") };
    assert_eq!((s.dc, s.damage[0].dice.as_str()), (15, "3d6"));
    assert!(matches!(&s.on_failure[0], Effect::Damage(d) if d.first.dice == "3d6"), "{:?}", s.on_failure);
}

#[test]
fn a_live_cast_binds_a_nested_save_only_from_its_vintage() {
    let damage_under = |vintage: RulesVintage| {
        let mut mage = caster();
        mage.spellcasting.as_mut().unwrap().save_dc = 40;
        let mut state = test_encounter(
            vec![mage, test_stat_block("ogre", "Ogre", 59, 11)],
            vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("ogre", "ogre", 59, "enemy")],
        );
        state.settings.rules_vintage = vintage;
        state.combatants[1].hp = 59;
        let nest = json!({"saving_throw": {"ability": "dex", "dc": 99, "half_on_success": false, "no_damage_on_success": true, "damage": [],
            "on_failure": [{"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": [{"dice": "4d1", "type": "fire"}]}}]}});
        state.homebrew_spells = vec![spell(json!([nest]), json!([]))];
        cast_effect(&mut state, "mage", Effect::Cast(crate::effect::Cast { spell_id: "test-nest".into(), slot_level: None, upcast: false }), &["ogre"]).unwrap();
        59 - state.combatants[1].hp
    };
    assert_eq!(damage_under(NEW), 4, "the caster's DC 40 reaches the nested save");
    assert_eq!(damage_under(NEW.before()), 0, "an older save replays the dc 0 save it was played with");
}
