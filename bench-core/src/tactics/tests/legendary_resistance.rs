//! The planner's credit for stripping a Legendary Resistance use (ticket 217).
use super::*;
use crate::effect::{Magic, SavingThrow};

#[test]
fn a_save_the_target_would_spend_on_is_worth_its_success_plus_a_share_of_the_loss() {
    let constants = PolicyConstants::default();
    let mut state = claw_duel(["1d8", "2d12"], [40, 40]);
    state.stat_blocks[1].stat_block.traits.push(serde_json::from_value(serde_json::json!({"id": "legendary-resistance", "name": "Legendary Resistance",
        "effects": [{"legendary_resistance": {}}], "usage": {"per_day": {"uses": 3}}}))
    .unwrap());
    let value = |state: &EncounterState, dice: &str| {
        let save: SavingThrow = serde_json::from_value(serde_json::json!({"ability": "wis", "dc": 15, "half_on_success": false,
            "no_damage_on_success": true, "damage": [{"dice": dice, "type": "force"}]}))
        .unwrap();
        let ctx = ctx(state, &constants);
        let actor = ctx.combatant(&state.stat_blocks[0].id).unwrap();
        let target = ctx.combatant(&state.stat_blocks[1].id).unwrap();
        let block = ctx.block(actor).unwrap();
        let target_block = ctx.block(target).unwrap();
        let p = ctx.save_success(target, save.ability, save.dc, Magic::Spell);
        let footing = Footing { magic: Magic::Spell, ..Footing::default() };
        let credited = ctx.credited_save_value(actor, block, &save, target, target_block, 0, footing, p);
        let plain = ctx.save_value(actor, block, &save, target, target_block, 0, footing, p);
        let success = ctx.save_value(actor, block, &save, target, target_block, 0, footing, 1.0);
        let chance = ctx.failed_save_chance(actor, block, &save, target, 0, footing);
        (constants.weights.value(credited.damage, credited.control, credited.survival), constants.weights.value(plain.damage, plain.control, plain.survival), constants.weights.value(success.damage, success.control, success.survival), chance)
    };
    let (credited, plain, _, chance) = value(&state, "1d4");
    assert_eq!((credited, chance > 0.0), (plain, true), "a small hit is not worth a use");

    let (credited, plain, success, chance) = value(&state, "40d8");
    assert_eq!(chance, 0.0);
    // Three uses left: the credit is a quarter of what the failure odds are worth.
    assert!((credited - success - (plain - success) / 4.0).abs() < 1e-9, "{success} {credited} {plain}");
}
