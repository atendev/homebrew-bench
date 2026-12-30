//! The committed CR baseline curve and the spellcasting honesty check (tickets 032, 023).

use bench_core::baseline::{self, Baseline};
use bench_core::batch::{self, Band, BatchSpec};
use bench_core::embedded;
use bench_core::engine;
use bench_core::testing::{self, fixture};
use bench_core::verify::{self, Tables};

fn committed() -> Baseline {
    testing::data();
    baseline::embedded().expect("data/baseline/curve.json is committed").expect("curve parses")
}

fn spec(id: &str, levels: Vec<u8>, fights: u32) -> BatchSpec {
    let monster = fixture(id);
    let (_, assumptions) = baseline::ignoring_unresolved(&monster);
    BatchSpec { party_name: "standard".into(), master_seed: 7, assumptions, ..testing::batch_spec(monster, levels, fights) }
}

#[test]
fn committed_curve_keeps_its_structure() {
    let curve = committed();
    assert_eq!(curve.fixtures.len() + curve.excluded.len(), embedded::fixtures().len());
    assert_eq!(serde_json::to_value(&curve.cells).unwrap(), serde_json::to_value(baseline::build_cells(&curve.fixtures)).unwrap());
    assert_eq!(curve.fights_per_cell, 100);
}

#[test]
fn committed_spell_panel_keeps_its_structure_and_holds_to_the_band() {
    use bench_core::spell_panel::{self, Shape};
    let panel = testing::committed_panel();
    assert_eq!(panel.levels.iter().map(|l| l.party_level).collect::<Vec<_>>(), spell_panel::PANEL_LEVELS);
    for level in &panel.levels {
        assert!(level.single.len() <= spell_panel::PER_SHAPE && level.group.len() <= spell_panel::PER_SHAPE);
        for (shape, members) in [(Shape::Single, &level.single), (Shape::Group, &level.group)] {
            for m in members {
                assert!((0.40..=0.80).contains(&m.win_rate), "level {} {}: {}", level.party_level, m.id, m.win_rate);
                assert_eq!((m.copies, m.seed, m.fights), (shape.copies(), spell_panel::member_seed(panel.base_seed, &m.id, shape), panel.fights));
            }
        }
        let lowest = level.single.iter().map(|m| m.cr).fold(f64::INFINITY, f64::min);
        assert!(level.group.iter().all(|m| m.cr < lowest), "level {}: a group fixture is not below the single shape's CR", level.party_level);
        let caster = level.single.iter().find(|m| m.spellcaster).map(|m| m.id.clone());
        assert_eq!(level.spellcasting_fixture, caster, "level {}", level.party_level);
    }
}

#[test]
fn committed_spell_baseline_covers_every_srd_spell_row() {
    use bench_core::spell::SpellBook;
    use bench_core::spell_lift::{self, table};
    testing::data();
    let table = table::embedded().expect("data/baseline/spell-lift.json is committed").expect("spell baseline parses");
    let book = SpellBook::srd().unwrap();
    let entries = book.srd_entries();
    assert_eq!(table.spells.len(), entries.len());
    for entry in entries {
        let rows = table.spell(&entry.id).unwrap_or_else(|| panic!("no rows for {}", entry.id));
        let plan: Vec<_> = spell_lift::plan_rows(entry).into_iter().map(|p| (p.party_level, p.cast_level)).collect();
        let have: Vec<_> = rows.rows.iter().map(|r| (r.plan.party_level, r.plan.cast_level)).collect();
        assert_eq!(have, plan, "{}", entry.id);
        assert!(rows.rows.iter().all(|r| r.members.is_empty()));
    }
}

/// The one drift check left in `cargo test`: the ogre's level 2 cell. Everything else lives in `bench baseline verify`.
#[test]
fn the_ogre_level_2_cell_reproduces_its_committed_numbers() {
    let curve = committed();
    let key = verify::parse_key("curve ogre level 2").unwrap();
    let now = curve.row_status(baseline::current_curve().unwrap(), Some(&[2]));
    if let Some(stale) = now.stale.iter().find(|r| r.key == key) {
        eprintln!("skipped the canary: {} is stale ({}); `bench baseline check` names it", stale.row, stale.reasons.join("; "));
        return;
    }
    let tables = Tables { curve: Some(&curve), panel: None, lift: None };
    let picks = verify::named(&tables, &[key]).unwrap();
    let outcome = verify::run(&tables, &picks, 1, &|_, _, _| {}).unwrap();
    assert!(outcome.moved.is_empty(), "the committed cell did not reproduce: {:?}", outcome.moved);
}

#[test]
fn control_effects_on_both_sides_do_not_recurse_forever() {
    let report = batch::run(&spec("dryad", (1..=20).collect(), 1)).unwrap();
    assert_eq!(report.summary.levels.len(), 20);
}

fn band_at(id: &str, level: u8) -> Band {
    batch::run(&spec(id, vec![level], 30)).unwrap().summary.levels[0].band
}

#[test]
#[ignore = "slow tier: cargo test -p bench-core --test calibration -- --ignored"]
fn spellcasting_fixtures_keep_their_difficulty_bands() {
    use Band::*;
    let expected: &[(&str, u8, &[Band])] = &[
        ("archmage", 1, &[High]),
        ("archmage", 20, &[Low, Moderate]),
        ("mage", 2, &[High]),
        ("mage", 12, &[Low]),
        ("priest", 1, &[High, Moderate]),
        ("priest", 10, &[Low]),
        ("couatl", 1, &[High]),
        ("couatl", 10, &[Low]),
        ("lich", 10, &[High]),
    ];
    let recorded: Vec<(String, Vec<Band>)> = expected.iter().map(|(id, level, allowed)| (format!("{id} at level {level}"), allowed.to_vec())).collect();
    let now: Vec<(String, Vec<Band>)> = expected.iter().map(|(id, level, _)| (format!("{id} at level {level}"), vec![band_at(id, *level)])).collect();
    testing::assert_unmoved_by("difficulty band (recorded: the bands allowed)", &recorded, &now, |allowed, read| read.iter().all(|b| allowed.contains(b)));
}

#[test]
fn modeled_spells_cast_and_missing_ones_are_named() {
    for id in ["archmage", "mage", "priest"] {
        let s = spec(id, vec![8], 6);
        for i in 0..6 {
            let log = batch::replay_fight(&s, batch::fight_index(8, i, 6)).unwrap().log.unwrap();
            assert!(!log.contains("not in effects file") && !log.contains("effects file unavailable"), "{id}: {log}");
        }
    }
    let curve = committed();
    let stale = curve.row_status(baseline::current_curve().unwrap(), None).stale;
    for block in baseline::embedded_fixtures().unwrap() {
        if let Some(cell) = stale.iter().find(|r| r.row.starts_with(&format!("curve {} level ", block.id))) {
            eprintln!("skipped missing_spells for {}: {} is stale", block.id, cell.row);
            continue;
        }
        let row = curve.fixtures.iter().find(|f| f.id == block.id).unwrap();
        assert_eq!(row.missing_spells, engine::missing_spells(&block, &bench_core::spell::SpellBook::srd().unwrap()), "{} missing spells drifted from the curve", block.id);
    }
    let giant = batch::run(&spec("cloud-giant", vec![5], 2)).unwrap();
    assert!(giant.summary.warnings.iter().any(|w| w.contains("fog-cloud") && w.contains("not in the spell effects file")));
    assert!(batch::run(&spec("archmage", vec![5], 2)).unwrap().summary.warnings.iter().all(|w| !w.contains("effects file")));
}

#[test]
fn a_batch_with_the_curve_states_a_verdict_and_flags_a_changed_party() {
    let mut s = spec("ogre", vec![2], 20);
    s.baseline = Some(committed());
    let report = batch::run(&s).unwrap();
    let comparison = report.summary.comparison.as_ref().unwrap();
    assert!(!comparison.verdict.is_empty() && comparison.basis.starts_with("Basis: "));
    assert!(report.html.contains("Claimed-CR verdict") && report.html.contains("Encounter budget at level 2"));
    assert!(report.html.contains("New dice can move this by a level."));
    s.party.get_mut(&2).unwrap().pop();
    let stale = batch::run(&s).unwrap();
    assert!(stale.summary.warnings.iter().any(|w| w.starts_with("Stale baseline") && w.contains("party differs")));
}

#[test]
fn a_thin_run_that_won_every_fight_carries_the_band_edge_note_into_json_and_html() {
    let mut s = spec("commoner", vec![5], 20);
    s.baseline = Some(committed());
    let report = batch::run(&s).unwrap();
    let note = serde_json::to_value(&report.summary).unwrap()["comparison"]["band_edge_note"].as_str().unwrap().to_string();
    assert!(note.starts_with("Close to a band edge: ") && note.contains("`--levels 5 --fights 1000`"), "{note}");
    assert!(report.html.contains("Close to a band edge: "));
}
