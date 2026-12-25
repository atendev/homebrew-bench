//! A batch fight where the monster casts a wall zone (ADR 0025, 0028).
use bench_core::batch::{fight_index, replay_fight, BatchSpec, Party};
use bench_core::spell::SpellEffect;
use bench_core::stat_block::{SpeedValue, Spellcasting, StatBlock};
use bench_core::testing;

fn blades() -> SpellEffect {
    SpellEffect::parse(serde_json::json!({
        "id": "blades", "name": "Blades", "source": "homebrew", "pasted_source": "Blades.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"cube": {"size": 20}}, "origin": "target_point", "on": ["appear", "enter", "end_turn"], "wall": true,
            "effect": {"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true,
                "damage": [{"dice": "1d6", "type": "slashing"}]}},
        }}],
    }))
    .unwrap()
}

fn caster() -> StatBlock {
    let mut block = testing::fixture("ogre");
    block.hit_points.average = 2000;
    block.spell_slots = Some(vec![0, 0, 20]);
    block.spellcasting = Some(Spellcasting { ability: serde_json::from_str("\"wis\"").unwrap(), save_dc: 16, attack_bonus: 6 });
    block.actions = vec![serde_json::from_value(serde_json::json!({"id": "rite", "name": "rite", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "blades", "slot_level": 3, "upcast": false}}]}))
    .unwrap()];
    block
}

fn dummy(id: &str, speed: u32) -> StatBlock {
    let mut block = testing::standard_party().remove(&1).unwrap().remove(0);
    block.id = id.into();
    block.name = id.into();
    block.actions.clear();
    block.bonus_actions.clear();
    block.traits.clear();
    block.spellcasting = None;
    block.speeds.insert("walk".into(), SpeedValue { feet: speed, hover: false });
    block.hit_points.average = 500;
    block
}

fn replay(dummies: Vec<StatBlock>) -> String {
    testing::data();
    let spec = BatchSpec {
        party_name: "dummies".into(),
        party: Party::from([(1, dummies)]),
        max_rounds: 4,
        homebrew_spells: vec![blades()],
        ..testing::batch_spec(caster(), vec![1], 1)
    };
    replay_fight(&spec, fight_index(1, 0, 1)).unwrap().log.expect("a replay keeps its log")
}

fn count(log: &str, needle: &str) -> usize {
    log.lines().filter(|l| l.contains(needle)).count()
}

#[test]
fn a_member_that_can_move_leaves_at_its_turn_and_takes_only_the_appear_save() {
    let log = replay(vec![dummy("mobile", 30), dummy("rooted", 0)]);
    assert_eq!(count(&log, "mobile leaves the zone"), 1, "{log}");
    assert_eq!(count(&log, "appear for mobile"), 1, "{log}");
    assert_eq!(count(&log, "end_turn for mobile"), 0, "{log}");
    assert_eq!(count(&log, "rooted leaves the zone"), 0, "{log}");
    assert!(count(&log, "end_turn for rooted") >= 2, "{log}");
}
