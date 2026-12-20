//! A batch fight where the monster casts a `move: with_caster` zone (ADR 0025, 0028).
use bench_core::batch::{fight_index, replay_fight, standard_party, BatchSpec, Party};
use bench_core::effect::Lighting;
use bench_core::spell::SpellEffect;
use bench_core::stat_block::{DamageType, SpeedValue, Spellcasting, StatBlock};

fn pack(cube: u32) -> SpellEffect {
    SpellEffect::parse(serde_json::json!({
        "id": "pack", "name": "Pack", "source": "homebrew", "pasted_source": "Pack.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"cube": {"size": cube}}, "origin": "target_point", "on": ["enter", "end_turn"], "move": "with_caster", "spares": "chosen",
            "effect": {"saving_throw": {"ability": "dex", "dc": 30, "half_on_success": false, "no_damage_on_success": true,
                "damage": [{"dice": "3d10", "type": "slashing"}]}},
        }}],
    }))
    .unwrap()
}

/// An ogre that does nothing but cast `pack`, with hit points and slots to hold the zone for the whole fight.
fn caster() -> StatBlock {
    let mut block: StatBlock = serde_json::from_str(bench_core::embedded::fixture_json("ogre").unwrap()).unwrap();
    block.hit_points.average = 2000;
    block.spell_slots = Some(vec![0, 0, 20]);
    block.spellcasting = Some(Spellcasting { ability: serde_json::from_str("\"wis\"").unwrap(), save_dc: 16, attack_bonus: 6 });
    block.actions = vec![serde_json::from_value(serde_json::json!({"id": "rite", "name": "rite", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "pack", "slot_level": 3, "upcast": false}}]}))
    .unwrap()];
    block
}

/// A party member that neither acts nor moves, so it never breaks the caster's concentration and never walks out of the zone.
fn dummy(id: &str, hit_points: i32, resists_slashing: bool) -> StatBlock {
    let mut block = standard_party().unwrap().remove(&1).unwrap().remove(0);
    block.id = id.into();
    block.name = id.into();
    block.actions.clear();
    block.bonus_actions.clear();
    block.traits.clear();
    block.spellcasting = None;
    block.speeds.insert("walk".into(), SpeedValue { feet: 0, hover: false });
    block.hit_points.average = hit_points;
    if resists_slashing {
        block.damage_resistances.push(DamageType::Slashing);
    }
    block
}

/// The caster fights a level 1 party of `dummies`, the first fight of the batch.
fn replay(cube: u32, dummies: Vec<StatBlock>, max_rounds: u32) -> String {
    let spec = BatchSpec {
        monster: caster(),
        monster_copies: 1,
        party_name: "dummies".into(),
        party: Party::from([(1, dummies)]),
        levels: vec![1],
        fights: 1,
        max_rounds,
        master_seed: 42,
        assumptions: vec![],
        lighting: Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![pack(cube)],
        pre_cast: None,
    };
    replay_fight(&spec, fight_index(1, 0, 1)).unwrap().log.expect("a replay keeps its log")
}

fn lines_with<'a>(log: &'a str, needle: &str) -> Vec<&'a str> {
    log.lines().filter(|l| l.contains(needle)).collect()
}

/// The round a log line falls in, counting the `ROUND n` headers above it.
fn round_of(log: &str, line: &str) -> u32 {
    let at = log.find(line).expect("the line is in the log");
    log[..at].lines().filter(|l| l.starts_with("ROUND ")).count() as u32
}

fn members(line: &str) -> Vec<&str> {
    let (_, roster) = line.rsplit_once("members ").expect("a roster follows `members`");
    roster.split(", ").map(str::trim).collect()
}

#[test]
fn a_stable_roster_logs_no_zone_move_on_any_re_pick() {
    bench_core::embedded::install_from_disk();
    // A small cube takes two of three equal opponents; the re-pick must not move a roster that has no reason to change.
    // The explicit keep-current tie-break is pinned by the unit test `a_tied_ranking_keeps_the_creature_already_in_the_movable_zone`.
    let dummies = vec![dummy("dummy-a", 500, false), dummy("dummy-b", 500, false), dummy("dummy-c", 500, false)];
    let log = replay(10, dummies, 6);
    let begun = lines_with(&log, "ZONE pack (zone-1) begins");
    assert_eq!(begun.len(), 1, "one cast; the held zone is not cast again\n{log}");
    let roster = members(begun[0]);
    assert_eq!(roster.len(), 2, "a small area picks two\n{log}");
    assert!(lines_with(&log, "ogre casts pack").len() == 1, "{log}");
    let cast_round = round_of(&log, begun[0]);
    let rounds = log.lines().filter(|l| l.starts_with("ROUND ")).count() as u32;
    assert!(rounds >= cast_round + 3, "the fight runs several caster turns after the cast\n{log}");
    assert!(lines_with(&log, "follows ogre").is_empty(), "a tie keeps its members, so no re-pick moves the zone\n{log}");
    for member in &roster {
        let fires = lines_with(&log, &format!("ZONE pack (zone-1): end_turn for {member}"));
        assert!(fires.len() as u32 >= rounds - 1, "{member} stays in the zone every round\n{log}");
    }
    let outsider = ["dummy-a", "dummy-b", "dummy-c"].into_iter().find(|d| !roster.contains(d)).unwrap();
    assert!(lines_with(&log, &format!("for {outsider}")).iter().all(|l| !l.contains("ZONE pack")), "{outsider} is never in the zone\n{log}");
}

#[test]
fn a_movable_zone_re_picks_at_the_casters_second_turn_and_logs_a_roster_change() {
    bench_core::embedded::install_from_disk();
    // Two frail opponents are the best pick at the cast. Once a zone save wounds one, its damage is capped at its hit points,
    // so the sturdy, slashing-resistant third opponent outranks it and the re-pick swaps them.
    let dummies = vec![dummy("dummy-a", 20, false), dummy("dummy-b", 20, false), dummy("dummy-c", 500, true)];
    let log = replay(10, dummies, 8);
    let begun = lines_with(&log, "ZONE pack (zone-1) begins");
    assert_eq!(begun.len(), 1, "{log}");
    let mut first = members(begun[0]);
    first.sort();
    assert_eq!(first, vec!["dummy-a", "dummy-b"], "the cast picks the two best targets\n{log}");
    let cast_round = round_of(&log, begun[0]);

    let moves = lines_with(&log, "follows ogre");
    assert!(!moves.is_empty(), "the roster changes once the frail pair drops\n{log}");
    assert!(round_of(&log, moves[0]) > cast_round, "no re-pick on the turn of the cast\n{log}");
    assert!(members(moves[0]).contains(&"dummy-c"), "{log}");
    assert!(lines_with(&log, "leaves the zone").iter().any(|l| l.contains("dummy-a") || l.contains("dummy-b")), "a dropped member leaves under the usual rule\n{log}");
    assert!(lines_with(&log, "ZONE pack (zone-1): dummy-c enters the zone").len() == 1, "the newcomer fires enter once\n{log}");

    for line in &moves {
        let after = &log[log.find(line).unwrap()..];
        let next = after.lines().find(|l| l.trim_start().starts_with("DECISION")).expect("a decision follows");
        assert!(next.contains("DECISION ogre "), "the re-pick runs at the start of the caster's turn, before its decision: {next}\n{log}");
    }
}
