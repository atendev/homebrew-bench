//! The planner reads a save's `advantage: "fighting"` as the engine does (ticket 260).
use super::*;
use crate::effect::{Effect, Magic};

#[test]
fn a_foes_fail_chance_is_squared_and_an_allys_is_not() {
    let constants = PolicyConstants::default();
    let state = claw_duel(["1d8", "2d12"], [40, 40]);
    let ctx = ctx(&state, &constants);
    let actor = ctx.combatant("ogre").unwrap();
    let block = ctx.block(actor).unwrap();
    let odds = |advantage: Option<&str>, target: &str| {
        let mut save = serde_json::json!({"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true,
            "damage": [{"dice": "4d8", "type": "psychic"}]});
        if let Some(advantage) = advantage {
            save["advantage"] = advantage.into();
        }
        let effect: Effect = serde_json::from_value(serde_json::json!({ "saving_throw": save })).unwrap();
        let Effect::SavingThrow(save) = &effect else { unreachable!() };
        let target = ctx.combatant(target).unwrap();
        let footing = Footing { magic: Magic::Spell, ..Footing::default() };
        (ctx.failed_save_chance(actor, block, save, target, 0, footing), ctx.effect_value(actor, block, &effect, target, 0, footing).0.damage)
    };
    let (plain, plain_damage) = odds(None, "a");
    let (fighting, fighting_damage) = odds(Some("fighting"), "a");
    assert!((fighting - plain * plain).abs() < 1e-9, "{fighting} {plain}");
    assert!((fighting_damage - plain_damage * plain).abs() < 1e-9, "{fighting_damage} {plain_damage}");
    assert_eq!(odds(Some("fighting"), "ogre"), odds(None, "ogre"));
}
