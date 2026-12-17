//! The committed CR baseline curve and the spellcasting honesty check (tickets 032, 023).

use bench_core::baseline::{self, Baseline, GenerateSpec};
use bench_core::batch::{self, Band, BatchSpec};
use bench_core::embedded;
use bench_core::regen::Regen;
use bench_core::engine;
use bench_core::stat_block::StatBlock;
use bench_core::tactics::PolicyConstants;

fn fixture(id: &str) -> StatBlock {
    serde_json::from_str(embedded::fixture_json(id).unwrap_or_else(|| panic!("no fixture {id}"))).unwrap()
}

fn committed() -> Baseline {
    baseline::embedded().expect("data/baseline/curve.json is committed").expect("curve parses")
}

fn spec(id: &str, levels: Vec<u8>, fights: u32) -> BatchSpec {
    let monster = fixture(id);
    let (_, assumptions) = baseline::ignoring_unresolved(&monster);
    BatchSpec {
        monster,
        monster_copies: 1,
        party_name: "standard".into(),
        party: batch::standard_party().unwrap(),
        levels,
        fights,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        master_seed: 7,
        assumptions,
        lighting: bench_core::effect::Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![],
        pre_cast: None,
    }
}

#[test]
fn committed_curve_matches_the_inputs_it_was_generated_from() {
    let curve = committed();
    let rows = curve.row_status(baseline::current_curve(), None);
    assert!(rows.stale.is_empty(), "regenerate the stale rows with `bench baseline generate`: {:?}", rows.summary("committed"));
    assert_eq!(curve.fixtures.len() + curve.excluded.len(), embedded::FIXTURES.len());
    assert_eq!(serde_json::to_value(&curve.cells).unwrap(), serde_json::to_value(baseline::build_cells(&curve.fixtures)).unwrap());
    assert_eq!(curve.fights_per_cell, 100);
}

#[test]
fn committed_spell_panel_matches_its_inputs_and_holds_to_the_band() {
    use bench_core::spell_panel::{self, Shape};
    let panel = spell_panel::embedded().expect("data/baseline/spell-panel.json is committed").expect("panel parses");
    let party = batch::standard_party().unwrap();
    let now = baseline::fingerprints_for(&party, &PolicyConstants::default());
    let stale = panel.stale_reasons(&now);
    assert!(stale.is_empty(), "regenerate with `bench baseline panel`: {stale:?}");
    let levels = bench_core::spell_baseline::stale_panel_levels(&panel, &party).unwrap();
    assert!(levels.is_empty(), "regenerate the stale levels with `bench baseline panel`: {levels:?}");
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
fn a_panel_member_regenerates_to_its_committed_numbers() {
    use bench_core::spell_panel::{self, GenerateSpec};
    let panel = spell_panel::embedded().unwrap().unwrap();
    let level = panel.level(5).unwrap();
    let committed = level.single.first().expect("the level 5 panel has a single-shape member");
    let party = batch::standard_party().unwrap();
    let again = spell_panel::generate(
        &GenerateSpec {
            fixtures: vec![fixture(&committed.id)],
            party_name: "standard".into(),
            party: &party,
            levels: vec![5],
            base_seed: panel.base_seed,
            fights: panel.fights,
            max_rounds: panel.max_rounds,
            threads: 1,
        },
        &Regen::full(),
        &|_, _, _| {},
        None,
    )
    .unwrap()
    .table;
    assert_eq!(again.levels[0].single.first(), Some(committed));
}

#[test]
fn committed_spell_baseline_is_current_and_covers_every_srd_spell_row() {
    use bench_core::spell::SpellBook;
    use bench_core::spell_baseline;
    use bench_core::spell_lift;
    use bench_core::spell_panel;
    let table = spell_baseline::embedded().expect("data/baseline/spell-lift.json is committed").expect("spell baseline parses");
    let panel = spell_panel::embedded().unwrap().unwrap();
    let party = batch::standard_party().unwrap();
    let rows = spell_baseline::table_status(&table, &party, &panel).unwrap();
    assert!(rows.stale.is_empty(), "regenerate the stale rows with `bench baseline generate --spells`: {:?}", rows.summary("committed"));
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

#[test]
fn a_spell_regenerates_to_its_committed_rows() {
    use bench_core::spell_baseline::{self, GenerateSpec};
    use bench_core::spell_panel;
    let table = spell_baseline::embedded().unwrap().unwrap();
    let panel = spell_panel::embedded().unwrap().unwrap();
    let party = batch::standard_party().unwrap();
    let again = spell_baseline::generate(
        &GenerateSpec {
            party_name: table.party.clone(),
            party: &party,
            panel: &panel,
            fights: table.fights_per_member,
            max_rounds: table.max_rounds,
            threads: 1,
            only: vec!["sleep".into()],
        },
        &Regen::full(),
        &|_, _, _| {},
        None,
    )
    .unwrap()
    .table;
    let committed = table.spell("sleep").expect("sleep is in the table");
    let numbers = |rows: &spell_baseline::SpellRows| {
        let mut value = serde_json::to_value(rows).unwrap();
        for row in value["rows"].as_array_mut().unwrap() {
            row.as_object_mut().unwrap().retain(|k, _| k != "fingerprint" && k != "provenance");
        }
        value
    };
    assert_eq!(numbers(&again.spells[0]), numbers(committed));
}

#[test]
fn a_fixture_regenerates_to_its_committed_row() {
    let curve = committed();
    let party = batch::standard_party().unwrap();
    let again = baseline::generate(
        &GenerateSpec {
            fixtures: vec![fixture("ogre")],
            party_name: "standard".into(),
            party: &party,
            base_seed: curve.base_seed,
            fights: curve.fights_per_cell,
            max_rounds: curve.max_rounds,
            threads: 1,
        },
        &Regen::full(),
        &|_, _, _| {},
        None,
    )
    .unwrap()
    .table;
    let committed_row = curve.fixtures.iter().find(|f| f.id == "ogre").unwrap();
    let without_provenance = |row: &baseline::FixtureRow| {
        let mut value = serde_json::to_value(row).unwrap();
        for cell in value["cells"].as_array_mut().unwrap() {
            cell.as_object_mut().unwrap().remove("provenance");
        }
        value
    };
    assert_eq!(without_provenance(&again.fixtures[0]), without_provenance(committed_row));
}

#[test]
fn control_effects_on_both_sides_do_not_recurse_forever() {
    let report = batch::run(&spec("dryad", (1..=20).collect(), 2)).unwrap();
    assert_eq!(report.summary.levels.len(), 20);
}

fn band_at(id: &str, level: u8) -> Band {
    batch::run(&spec(id, vec![level], 30)).unwrap().summary.levels[0].band
}

#[test]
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
    for (id, level, allowed) in expected {
        let band = band_at(id, *level);
        assert!(allowed.contains(&band), "{id} at level {level} reads {band:?}, expected one of {allowed:?}");
    }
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
    for block in baseline::embedded_fixtures().unwrap() {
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
    assert!(comparison.stale.is_empty(), "{:?}", comparison.stale);
    assert!(committed().row_status(baseline::current_curve(), Some(&[2])).stale.is_empty());
    assert!(report.html.contains("Claimed-CR verdict") && report.html.contains("Encounter budget at level 2"));
    s.party.get_mut(&2).unwrap().pop();
    let stale = batch::run(&s).unwrap();
    assert!(stale.summary.warnings.iter().any(|w| w.starts_with("Stale baseline") && w.contains("party differs")));
}
