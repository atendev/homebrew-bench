use super::*;
use crate::spell::{checked_homebrew, SpellEffect};
use serde_json::{json, Value};

const NEW: RulesVintage = RulesVintage::TypedUpcast;

fn stored(effects: &impl serde::Serialize) -> Value {
    serde_json::to_value(effects).unwrap()
}

fn effect(value: Value) -> Effect {
    serde_json::from_value(value).unwrap()
}

/// `effect` after one `1d6` step of `damage_type` under `vintage`, and whether anything grew.
fn grown(value: Value, damage_type: Option<DamageType>, vintage: RulesVintage) -> (Effect, bool) {
    let mut out = effect(value);
    let grew = add_dice(&mut out, "1d6", damage_type, 1, vintage).is_some();
    (out, grew)
}

fn save(damage: Value, rest: Value) -> Value {
    let mut save = json!({"ability": "dex", "dc": 0, "half_on_success": false, "no_damage_on_success": true, "damage": damage});
    save.as_object_mut().unwrap().extend(rest.as_object().unwrap().clone());
    json!({"saving_throw": save})
}

fn fire() -> Value {
    json!([{"dice": "1d6", "type": "fire"}])
}

#[test]
fn a_typed_rule_leaves_other_types_alone_wherever_they_sit() {
    let poison = json!({"dice": "1d6", "type": "poison"});
    let attack = |on_hit: Value| json!({"attack": {"modifier": 0, "damage": [poison], "target_count": 1, "on_hit": on_hit}});
    for value in [
        attack(json!([])),
        save(json!([poison]), json!({})),
        save(json!([]), json!({"repeat_damage": [poison]})),
        json!({"damage": {"dice": "1d6", "type": "poison", "plus": [{"dice": "1d6", "type": "acid"}]}}),
        attack(json!([save(json!([poison]), json!({}))])),
    ] {
        let (out, grew) = grown(value.clone(), Some(DamageType::Fire), NEW);
        assert!(!grew, "{value}");
        assert_eq!(stored(&out), stored(&effect(value.clone())), "{value}");
        assert!(grown(value.clone(), Some(DamageType::Fire), NEW.before()).1, "older saves keep the fallback: {value}");
    }
}

#[test]
fn a_typed_rule_grows_its_own_type_and_no_nested_other_type() {
    let value = json!({"attack": {"modifier": 0, "damage": fire(), "target_count": 1,
        "on_hit": [save(json!([{"dice": "1d6", "type": "poison"}]), json!({}))]}});
    let (out, grew) = grown(value, Some(DamageType::Fire), NEW);
    let Effect::Attack(a) = out else { panic!("not an attack") };
    let Effect::SavingThrow(ref s) = a.on_hit[0] else { panic!("not a save") };
    assert_eq!((grew, a.damage[0].dice.as_str(), s.damage[0].dice.as_str()), (true, "2d6", "1d6"));
}

#[test]
fn a_typed_rule_never_grows_healing_or_temporary_hit_points() {
    for value in [json!({"heal": {"dice": "1d6"}}), json!({"heal": {}}), json!({"temp_hp": {"dice": "1d6"}})] {
        let (out, grew) = grown(value.clone(), Some(DamageType::Fire), NEW);
        assert!(!grew, "{value}");
        assert_eq!(stored(&out), stored(&effect(value.clone())), "{value}");
        assert!(grown(value.clone(), Some(DamageType::Fire), NEW.before()).1, "{value}");
    }
}

#[test]
fn an_untyped_rule_grows_every_match() {
    let value = save(fire(), json!({"on_failure": [{"heal": {"dice": "1d6"}}, {"temp_hp": {"dice": "1d6"}}, {"damage": {"dice": "1d6", "type": "cold"}}]}));
    let (out, _) = grown(value, None, NEW);
    let Effect::SavingThrow(s) = out else { panic!("not a save") };
    assert_eq!(s.damage[0].dice, "2d6");
    assert!(matches!(&s.on_failure[0], Effect::Heal(h) if h.dice.as_deref() == Some("2d6")));
    assert!(matches!(&s.on_failure[1], Effect::TempHp(t) if t.dice == "2d6"));
    assert!(matches!(&s.on_failure[2], Effect::Damage(d) if d.first.dice == "2d6"));
}

#[test]
fn a_heal_with_no_dice_gains_them_only_when_the_rule_names_it() {
    let flat = json!({"heal": {"modifier": 70}});
    let gains = |out: Effect| matches!(out, Effect::Heal(h) if h.dice.as_deref() == Some("1d6"));
    assert!(gains(grown(flat.clone(), None, NEW).0));
    let area = json!({"area": {"area": {"sphere": {"radius": 30}}, "origin": "target_point", "effect": flat}});
    let Effect::Area(a) = grown(area, None, NEW).0 else { panic!("not an area") };
    assert!(gains(*a.effect));

    let nested = save(fire(), json!({"on_failure": [flat]}));
    let heal_of = |vintage| {
        let Effect::SavingThrow(s) = grown(nested.clone(), None, vintage).0 else { panic!("not a save") };
        s.on_failure[0].clone()
    };
    assert_eq!(stored(&heal_of(NEW)), stored(&effect(flat.clone())));
    assert!(gains(heal_of(NEW.before())));
}

#[test]
fn add_modifier_says_whether_it_reached_anything() {
    let reached = |value: Value| add_modifier(&mut effect(value), 2, NEW);
    assert!(reached(json!({"heal": {"dice": "1d6"}})));
    assert!(reached(save(json!([]), json!({"on_failure": [{"temp_hp": {"dice": "1d6"}}]}))));
    assert!(!reached(save(json!([]), json!({"repeat_damage": fire()}))));
    assert!(!reached(json!({"condition": {"condition": "prone", "duration": "instant"}})));
}

fn entry(effects: Value, delayed: Value, scaling: Value) -> Value {
    json!({"id": "ember-ward", "name": "Ember Ward", "source": "homebrew", "pasted_source": "Ember Ward.",
        "level": 1, "casting_time": "action", "concentration": false,
        "effects": effects, "delayed": delayed, "scaling": scaling})
}

fn fire_damage() -> Value {
    json!({"damage": {"dice": "1d6", "type": "fire"}})
}

#[test]
fn a_new_file_with_a_rule_that_grows_nothing_is_refused() {
    let dice = |index: &str, per_slot: Value| json!([{index: 0, "per_slot": per_slot}]);
    let cold = json!({"extra_dice": {"dice": "1d6", "damage_type": "cold"}});
    let wrong_size = json!({"extra_dice": {"dice": "1d8"}});
    let modifier = json!({"extra_modifier": {"amount": 3}});
    let condition = json!({"condition": {"condition": "prone", "duration": "instant"}});
    let delayed = |effect: Value| json!([{"delay": "until_end_of_next_turn", "trigger": "always", "effect": effect}]);
    for (value, needle) in [
        (entry(json!([fire_damage()]), json!([]), dice("effect_index", cold.clone())), "1d6 cold"),
        (entry(json!([fire_damage()]), json!([]), dice("effect_index", wrong_size.clone())), "1d8"),
        (entry(json!([condition]), json!([]), dice("effect_index", modifier.clone())), "3"),
        (entry(json!([]), delayed(fire_damage()), dice("delayed_index", cold)), "1d6 cold"),
        (entry(json!([]), delayed(condition.clone()), dice("delayed_index", modifier)), "3"),
    ] {
        let err = SpellEffect::parse(value).unwrap_err();
        assert!(err.contains("scaling[0]") && err.contains("grows nothing") && err.contains(needle), "{err}");
        assert!(err.contains("upcast_clause"), "{err}");
    }
}

#[derive(Debug, serde::Deserialize)]
struct Saved {
    #[serde(deserialize_with = "checked_homebrew")]
    spells: Vec<SpellEffect>,
}

#[test]
fn an_older_saved_spell_with_a_rule_naming_an_absent_type_loads_and_scales_the_old_way() {
    let mut stored = entry(
        json!([{"attack": {"modifier": 0, "damage": fire(), "target_count": 1}}]),
        json!([]),
        json!([{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d6", "damage_type": "cold"}}}]),
    );
    stored["target_count"] = 1.into();
    assert!(SpellEffect::parse(stored.clone()).unwrap_err().contains("grows nothing"));

    let spell = serde_json::from_value::<Saved>(json!({"spells": [stored]})).unwrap().spells.remove(0);
    let cast = cast_effects(NEW.before(), &spell, 2, None).unwrap();
    assert!(matches!(&cast.effects[0], Effect::Attack(a) if a.damage[0].dice == "2d6"), "{:?}", cast.effects);
    check_target_cap(NEW.before(), "mage", &spell, 2, 1).unwrap();
    crate::cast_card::card(NEW.before(), &spell, None, Some(2)).unwrap();
    assert!(crate::cast_card::card(NEW, &spell, None, Some(2)).is_err());
}

/// Point 10 of ticket 133: while this holds, the step moves no batch row and `RULES_EPOCH` stays.
#[test]
fn no_catalog_spell_scales_differently_under_the_typed_upcast_step() {
    let caster = slotted_caster("fireball", None);
    for spell in crate::spell::SpellBook::srd().unwrap().srd_entries() {
        let top = if spell.level == 0 { 0 } else { 9 };
        for level in spell.level..=top {
            let under = |vintage| {
                let cast = cast_effects(vintage, spell, level, Some(&caster)).unwrap();
                (stored(&cast.effects), stored(&cast_delayed(vintage, spell, level, Some(&caster)).unwrap()))
            };
            assert_eq!(under(NEW), under(NEW.before()), "{} at level {level}", spell.id);
        }
    }
}
