//! Lift rows and control runs carry row fingerprints (ADR 0033, ticket 014).

use bench_core::baseline;
use bench_core::batch::{self, Party};
use bench_core::row_fingerprint::{RowKey, Rows};
use bench_core::spell::SpellEffect;
use bench_core::spell_baseline;
use bench_core::spell_lift::{self, ControlCache, LiftSpec};
use bench_core::spell_panel::{self, SpellPanel};
use bench_core::stat_block::StatBlock;
use bench_core::tactics::PolicyConstants;

struct Inputs {
    fixtures: Vec<StatBlock>,
    party: Party,
    spells: Vec<SpellEffect>,
    constants: PolicyConstants,
    panel: SpellPanel,
}

fn inputs() -> Inputs {
    bench_core::embedded::install_from_disk();
    Inputs {
        fixtures: baseline::embedded_fixtures().unwrap(),
        party: batch::standard_party().unwrap(),
        spells: baseline::embedded_spells(),
        constants: PolicyConstants::default(),
        panel: spell_panel::embedded().unwrap().unwrap(),
    }
}

fn rows(i: &Inputs) -> Rows<'_> {
    spell_baseline::rows(&i.fixtures, &i.party, &i.spells, &i.constants, &i.panel, 100, batch::DEFAULT_MAX_ROUNDS)
}

fn lifts(rows: &Rows) -> Vec<(RowKey, String)> {
    rows.keys().into_iter().filter(|k| matches!(k, RowKey::Lift { .. })).map(|k| (k.clone(), rows.fingerprint(&k).unwrap())).collect()
}

fn changed(before: &[(RowKey, String)], after: &[(RowKey, String)]) -> Vec<RowKey> {
    before.iter().zip(after).filter(|(b, a)| b.1 != a.1).map(|(b, _)| b.0.clone()).collect()
}

fn spell_of(key: &RowKey) -> &str {
    match key {
        RowKey::Lift { spell, .. } => spell,
        other => panic!("not a lift row: {other}"),
    }
}

#[test]
fn editing_a_spell_entry_stales_only_the_rows_that_reach_it_the_spell_itself_or_a_panel_member_that_casts_it() {
    let mut i = inputs();
    let before = lifts(&rows(&i));
    i.spells.iter_mut().find(|s| s.id == "meteor-swarm").unwrap().name.push_str(" (edited)");
    let after = lifts(&rows(&i));
    let moved = changed(&before, &after);
    assert!(!moved.is_empty());
    let reached = |k: &RowKey| spell_of(k) == "meteor-swarm" || matches!(k, RowKey::Lift { party_level: 17, .. });
    assert!(moved.iter().all(reached), "an edit moved a row that cannot reach the spell: {moved:?}");
    assert_eq!(moved.iter().filter(|k| spell_of(k) == "meteor-swarm").count(), before.iter().filter(|(k, _)| spell_of(k) == "meteor-swarm").count(), "every row of the edited spell moves");
}

#[test]
fn changing_a_panel_member_stales_the_rows_at_that_party_level_only() {
    let mut i = inputs();
    let before = lifts(&rows(&i));
    let level = i.panel.levels.iter_mut().find(|l| l.party_level == 5).unwrap();
    level.single.pop().expect("level 5 has a single member");
    let after = lifts(&rows(&i));
    let moved = changed(&before, &after);
    assert!(!moved.is_empty());
    assert!(moved.iter().all(|k| matches!(k, RowKey::Lift { party_level: 5, .. })), "{moved:?}");
}

#[test]
fn a_panel_regen_that_picks_the_same_members_stales_no_lift_row() {
    let mut i = inputs();
    let before = lifts(&rows(&i));
    for level in &mut i.panel.levels {
        for member in level.single.iter_mut().chain(&mut level.group) {
            member.win_rate = (member.win_rate + 0.01).min(0.8);
        }
        for cell in level.cells.iter_mut().filter(|c| c.member.win_rate < 0.79) {
            cell.member.win_rate += 0.001;
        }
    }
    assert_eq!(before, lifts(&rows(&i)));
    let side = spell_panel::panel_rows(&i.fixtures, &i.party, &i.spells, &i.constants, i.panel.base_seed, i.panel.fights, i.panel.max_rounds);
    assert_eq!(i.panel.stale_levels(&side), vec![], "measurements are not inputs of the level's cells");
}

#[test]
fn the_order_of_an_entry_s_keys_does_not_change_its_effects_hash() {
    let mut i = inputs();
    let before = lifts(&rows(&i));
    let entry = i.spells.iter_mut().find(|s| s.id == "fireball").unwrap();
    let serde_json::Value::Object(map) = serde_json::to_value(&*entry).unwrap() else { panic!("an entry is an object") };
    let reversed: Vec<String> = map.iter().rev().map(|(k, v)| format!("{}:{}", serde_json::to_string(k).unwrap(), v)).collect();
    *entry = serde_json::from_str(&format!("{{{}}}", reversed.join(","))).unwrap();
    assert_eq!(before, lifts(&rows(&i)));
}

#[test]
fn control_runs_are_keyed_rows_the_cache_hands_out_once() {
    let i = inputs();
    let controls = ControlCache::default();
    let lift = LiftSpec {
        spell_id: "sleep".into(),
        homebrew: vec![],
        party_name: "standard".into(),
        party: &i.party,
        panel: &i.panel,
        fights: 1,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        assumptions: vec![],
        lighting: bench_core::effect::Lighting::Unspecified,
        threads: 1,
        invocation: None,
        baseline: None,
        skip_levels: vec![],
    };
    spell_lift::run_shared(&lift, &controls, false, &|_, _, _| {}).unwrap();
    let keys = controls.keys();
    assert!(!keys.is_empty() && keys.iter().all(|k| matches!(k, RowKey::Control { party_level: 1, .. })), "{keys:?}");
    let known = rows(&i).keys();
    assert!(keys.iter().all(|k| known.contains(k)), "the cache asks for a control the tables do not know");
    let again = controls.keys();
    spell_lift::run_shared(&lift, &controls, false, &|_, _, _| {}).unwrap();
    assert_eq!(again, controls.keys(), "a second run asks for no new control");
}
