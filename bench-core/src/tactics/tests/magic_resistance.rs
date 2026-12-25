//! The planner reads the same magic as the engine (ticket 216).
use super::*;
use crate::effect::Magic;

fn resisting(with: serde_json::Value) -> EncounterState {
    let mut state = claw_duel(["1d8", "2d12"], [40, 40]);
    let block = &mut state.stat_blocks[1].stat_block;
    block.traits.push(serde_json::from_value(serde_json::json!({"id": "magic-resistance", "name": "Magic Resistance",
        "effects": [{"magic_resistance": with}]}))
    .unwrap());
    state
}

#[test]
fn the_planner_prices_advantage_automatic_success_and_a_spell_attack_that_cannot_hit() {
    let constants = PolicyConstants::default();
    let attack: crate::effect::Attack = serde_json::from_value(serde_json::json!({"modifier": 5, "target_count": 1, "damage": []})).unwrap();
    let odds = |with: serde_json::Value, magic: Magic| {
        let state = resisting(with);
        let ctx = ctx(&state, &constants);
        let bearer = ctx.combatant(&state.stat_blocks[1].id).unwrap();
        let actor = ctx.combatant(&state.stat_blocks[0].id).unwrap();
        let block = ctx.block(bearer).unwrap();
        (ctx.save_success(bearer, crate::stat_block::Ability::Wis, 11, magic), ctx.hit_chance(actor, bearer, block, &attack, Footing { magic, ..Footing::default() }).0)
    };
    let advantage = serde_json::json!({"saves": "advantage"});
    assert!(odds(advantage.clone(), Magic::Spell).0 > odds(advantage.clone(), Magic::None).0);
    assert!(odds(advantage, Magic::Spell).1 > 0.0);
    let greater = serde_json::json!({"saves": "succeed", "spell_attacks_miss": true});
    assert_eq!(odds(greater.clone(), Magic::Spell), (1.0, 0.0));
    assert_eq!(odds(greater.clone(), Magic::Other).0, 1.0);
    assert!(odds(greater, Magic::Other).1 > 0.0);
}

#[test]
fn a_multiattacks_cast_step_is_a_spell() {
    let constants = PolicyConstants::default();
    let damage = |with: serde_json::Value| {
        let mut state = resisting(with);
        state.homebrew_spells = vec![crate::spell::SpellEffect::parse(serde_json::json!({"id": "sting", "name": "Sting", "source": "homebrew",
            "pasted_source": "Sting.", "level": 0, "casting_time": "action", "concentration": false,
            "effects": [{"saving_throw": {"ability": "wis", "dc": 11, "half_on_success": false, "no_damage_on_success": true,
                "damage": [{"dice": "2d8", "type": "psychic"}]}}]}))
        .unwrap()];
        state.stat_blocks[0].stat_block.actions.push(entry(serde_json::json!({"id": "volley", "name": "Volley",
            "effects": [{"multiattack": {"steps": [{"action": {"action_id": "cast-sting", "count": 1, "cast": {"spell_id": "sting", "upcast": false}}}]}}]})));
        let ctx = ctx(&state, &constants);
        let bearer = ctx.combatant(&state.stat_blocks[1].id).unwrap();
        let actor = ctx.combatant(&state.stat_blocks[0].id).unwrap();
        let block = ctx.block(actor).unwrap();
        let volley = block.actions.iter().find(|a| a.id == "volley").unwrap();
        ctx.roll_value(actor, block, &volley.effects, bearer, Rolls::Saves(None), 0, Footing::of(volley)).0
    };
    let resisted = damage(serde_json::json!({"saves": "advantage"}));
    assert_eq!(damage(serde_json::json!({"saves": "succeed"})), 0.0);
    assert!(resisted > 0.0);
}
