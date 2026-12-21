//! A summon inside a zone is refused at load (ticket 104, ADR 0026). Left in, the zone would fire it once per
//! member's own firing, so the count would follow the roster, not the cast (ticket 101).
use crate::spell::SpellEffect;

fn parse_zone_around(inner: serde_json::Value) -> Result<SpellEffect, String> {
    SpellEffect::parse(serde_json::json!({
        "id": "pack", "name": "Pack", "source": "homebrew", "pasted_source": "Pack.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["end_turn"], "spares": "chosen", "effect": inner}}],
    }))
}

fn wolf_summon() -> serde_json::Value {
    let wolf = serde_json::to_value(test_stat_block("wolf", "Wolf", 11, 13)).unwrap();
    serde_json::json!({"summon": {"count": 1, "command": "free", "stat_block": wolf}})
}

use super::test_stat_block;

#[test]
fn a_summon_inside_a_zone_is_refused_and_the_error_names_the_spell() {
    let err = parse_zone_around(wolf_summon()).unwrap_err();
    assert!(err.contains("spell pack") && err.contains("inside a zone"), "{err}");
}

#[test]
fn a_summon_nested_deeper_inside_a_zone_is_refused() {
    let nested = serde_json::json!({"area": {"area": {"sphere": {"radius": 10}}, "origin": "self_", "effect": wolf_summon()}});
    let err = parse_zone_around(nested).map(|_| ()).unwrap_err();
    assert!(err.contains("inside a zone"), "{err}");
}

#[test]
fn a_zone_without_a_summon_still_loads() {
    let damage = serde_json::json!({"damage": {"dice": "1d6", "type": "fire"}});
    parse_zone_around(damage).unwrap();
}
