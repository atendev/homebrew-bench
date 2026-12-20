//! The canary: re-simulate committed rows at their stored fight count and demand bit equality.
//!
//! Seeds are deterministic (ADR 0007), so a row an honest engine wrote reproduces exactly. A row
//! that does not reproduce means the behavior moved without a rules epoch bump, the row's
//! fingerprint misses an input, or the engine is nondeterministic. Nothing here reads a
//! fingerprint or writes a table.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::baseline::{self, Baseline};
use crate::batch::{self, BatchError, BatchSpec, Party};
use crate::effect::Lighting;
use crate::rng::Stream;
use crate::row_fingerprint::RowKey;
use crate::spell::SpellBook;
use crate::spell_lift::table::SpellBaseline;
use crate::spell_lift::{self, ControlCache, LiftSpec};
use crate::spell_panel::{self, Shape, SpellPanel};
use crate::stat_block::StatBlock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Table {
    Curve,
    Panel,
    Spells,
}

impl Table {
    pub const ALL: [Table; 3] = [Table::Curve, Table::Panel, Table::Spells];

    pub fn of(key: &RowKey) -> Option<Table> {
        match key {
            RowKey::Curve { .. } => Some(Table::Curve),
            RowKey::Panel { .. } => Some(Table::Panel),
            RowKey::Lift { .. } => Some(Table::Spells),
            RowKey::Control { .. } => None,
        }
    }
}

/// The committed tables a verify run reads; a table left `None` has no rows to pick.
#[derive(Clone, Copy)]
pub struct Tables<'a> {
    pub curve: Option<&'a Baseline>,
    pub panel: Option<&'a SpellPanel>,
    pub lift: Option<&'a SpellBaseline>,
}

/// One committed row picked for re-simulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    pub key: RowKey,
    /// The fight count the row was stored at: per cell, per panel member, or per member of a lift row's panel.
    pub fights: u32,
    /// Fights the re-simulation runs. A lift row fights every panel member with the spell and again as a control.
    pub simulated: u64,
}

/// Every committed row of `which`, in table order.
pub fn rows(tables: &Tables, which: &[Table]) -> Vec<Pick> {
    let mut picks = Vec::new();
    if let (true, Some(curve)) = (which.contains(&Table::Curve), tables.curve) {
        for fixture in &curve.fixtures {
            for cell in &fixture.cells {
                picks.push(Pick { key: RowKey::Curve { fixture: fixture.id.clone(), party_level: cell.level }, fights: cell.fights, simulated: u64::from(cell.fights) });
            }
        }
    }
    if let (true, Some(panel)) = (which.contains(&Table::Panel), tables.panel) {
        for level in &panel.levels {
            for cell in &level.cells {
                let fights = cell.member.fights;
                picks.push(Pick { key: RowKey::Panel { fixture: cell.member.id.clone(), party_level: level.party_level, shape: cell.shape }, fights, simulated: u64::from(fights) });
            }
        }
    }
    if let (true, Some(lift), Some(panel)) = (which.contains(&Table::Spells), tables.lift, tables.panel) {
        for spell in &lift.spells {
            for row in &spell.rows {
                let members = panel.level(row.plan.party_level).map_or(0, |l| l.single.len() + l.group.len()) as u64;
                let key = RowKey::Lift { spell: spell.id.clone(), party_level: row.plan.party_level, cast_level: row.plan.cast_level };
                picks.push(Pick { key, fights: lift.fights_per_member, simulated: 2 * members * u64::from(lift.fights_per_member) });
            }
        }
    }
    picks
}

/// `n` rows of each table in `which`, picked by `seed`: the same seed and tables pick the same rows.
pub fn sample(tables: &Tables, which: &[Table], n: usize, seed: u64) -> Vec<Pick> {
    let mut chosen = Vec::new();
    for &table in which {
        let mut pool: Vec<Pick> = rows(tables, &[table]);
        let mut stream = Stream::from_seed(seed ^ (table as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let take = n.min(pool.len());
        for i in 0..take {
            let j = i + (stream.draw_u64() % (pool.len() - i) as u64) as usize;
            pool.swap(i, j);
        }
        pool.truncate(take);
        pool.sort_by(|a, b| a.key.cmp(&b.key));
        chosen.extend(pool);
    }
    chosen
}

/// The committed rows named by `keys`, in the order given. A key no table holds is an error.
pub fn named(tables: &Tables, keys: &[RowKey]) -> Result<Vec<Pick>, BatchError> {
    let all: BTreeMap<RowKey, Pick> = rows(tables, &Table::ALL).into_iter().map(|p| (p.key.clone(), p)).collect();
    keys.iter().map(|k| all.get(k).cloned().ok_or_else(|| BatchError::NotFound(format!("no committed row `{k}`")))).collect()
}

/// A row key as `RowKey`'s `Display` writes it, such as `curve ogre level 3`.
pub fn parse_key(text: &str) -> Result<RowKey, BatchError> {
    let bad = || BatchError::Invalid(format!("`{text}` is not a row key; write one as a status line names it, such as `curve ogre level 3`, `panel ogre single level 3` or `lift fireball at level 5 for party level 9`"));
    let words: Vec<&str> = text.split_whitespace().collect();
    let level = |w: &str| w.parse::<u8>().map_err(|_| bad());
    match words.as_slice() {
        ["curve", fixture, "level", l] => Ok(RowKey::Curve { fixture: fixture.to_string(), party_level: level(l)? }),
        ["panel", fixture, shape, "level", l] => {
            let shape = match *shape {
                "single" => Shape::Single,
                "group" => Shape::Group,
                _ => return Err(bad()),
            };
            Ok(RowKey::Panel { fixture: fixture.to_string(), party_level: level(l)?, shape })
        }
        ["lift", spell, "at", "level", cast, "for", "party", "level", l] => Ok(RowKey::Lift { spell: spell.to_string(), party_level: level(l)?, cast_level: Some(level(cast)?) }),
        ["lift", spell, "for", "party", "level", l] => Ok(RowKey::Lift { spell: spell.to_string(), party_level: level(l)?, cast_level: None }),
        _ => Err(bad()),
    }
}

/// A row that did not reproduce, with each field that moved.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Moved {
    pub row: String,
    pub moved: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Outcome {
    pub checked: usize,
    pub moved: Vec<Moved>,
}

/// The fields of `committed` and `fresh` that differ, each as `field: committed -> fresh`.
fn differences(committed: &Value, fresh: &Value) -> Vec<String> {
    let (Some(a), Some(b)) = (committed.as_object(), fresh.as_object()) else { return vec![format!("{committed} -> {fresh}")] };
    let shown = |v: Option<&Value>| match v {
        None => "absent".to_string(),
        Some(v) => v.to_string().chars().take(80).collect(),
    };
    let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).map(|k| format!("{k}: {} -> {}", shown(a.get(k)), shown(b.get(k)))).collect()
}

fn invalid(what: String) -> BatchError {
    BatchError::Invalid(what)
}

fn curve_row(curve: &Baseline, party: &Party, fixtures: &[StatBlock], fixture: &str, level: u8) -> Result<Vec<String>, BatchError> {
    let row = curve.fixtures.iter().find(|f| f.id == fixture).ok_or_else(|| BatchError::NotFound(format!("no curve row for `{fixture}`")))?;
    let cell = row.cells.iter().find(|c| c.level == level).ok_or_else(|| BatchError::NotFound(format!("`{fixture}` has no curve cell at level {level}")))?;
    let block = fixtures.iter().find(|b| b.id == fixture).ok_or_else(|| invalid(format!("fixture `{fixture}` is no longer embedded")))?;
    let (_, assumptions) = baseline::ignoring_unresolved(block);
    let run = BatchSpec {
        monster: block.clone(),
        monster_copies: 1,
        party_name: curve.party.clone(),
        party: party.clone(),
        levels: vec![level],
        fights: cell.fights,
        max_rounds: cell.inputs.max_rounds,
        master_seed: baseline::fixture_seed(cell.inputs.base_seed, fixture),
        assumptions,
        lighting: Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![],
        pre_cast: None,
    };
    let results = batch::run_fights(&run)?;
    let fresh = batch::cell(level, &results.iter().collect::<Vec<_>>());
    let fields = |fights: u32, wins: u32, deaths: u32, stalemates: u32, rounds: f64, dpr: f64| {
        json!({ "fights": fights, "wins": wins, "deaths": deaths, "stalemates": stalemates, "rounds_median": rounds, "dpr_median": dpr })
    };
    let committed = fields(cell.fights, cell.wins, cell.deaths, cell.stalemates, cell.rounds_median, cell.dpr_median);
    let fresh = fields(fresh.fights, fresh.wins, fresh.deaths, fresh.stalemates, fresh.rounds.median, fresh.monster_dpr.median);
    Ok(differences(&committed, &fresh))
}

fn panel_row(panel: &SpellPanel, party: &Party, fixtures: &[StatBlock], fixture: &str, level: u8, shape: Shape) -> Result<Vec<String>, BatchError> {
    let at = panel.level(level).ok_or_else(|| BatchError::NotFound(format!("the panel has no party level {level}")))?;
    let member = &at.cell(fixture, shape).ok_or_else(|| BatchError::NotFound(format!("the panel has no {} `{fixture}` at party level {level}", shape.word())))?.member;
    let block = fixtures.iter().find(|b| b.id == fixture).ok_or_else(|| invalid(format!("fixture `{fixture}` is no longer embedded")))?;
    let book = SpellBook::srd().map_err(|e| invalid(e.into()))?;
    let members = party.get(&level).ok_or_else(|| BatchError::NotFound(format!("the standard party has no level {level}")))?;
    let controls = BTreeMap::from([(level, spell_panel::control_party(&Party::from([(level, members.clone())]), spell_panel::control_spell_level(level), &book))]);
    let spec = spell_panel::GenerateSpec {
        fixtures: vec![],
        party_name: panel.party.clone(),
        party,
        levels: vec![level],
        base_seed: panel.base_seed,
        fights: panel.fights,
        max_rounds: panel.max_rounds,
        threads: 1,
    };
    let (_, fresh) = spell_panel::measure(&spec, &controls, &spell_panel::Job::new(level, block, shape), &book)?;
    let value = |m: &spell_panel::Member| serde_json::to_value(m).map_err(|e| invalid(e.to_string()));
    Ok(differences(&value(member)?, &value(&fresh)?))
}

fn lift_row(table: &SpellBaseline, panel: &SpellPanel, party: &Party, spell: &str, level: u8, cast: Option<u8>) -> Result<Vec<String>, BatchError> {
    let committed = table.row(spell, level, cast).ok_or_else(|| BatchError::NotFound(format!("no committed lift row for `{spell}`")))?;
    let lift = LiftSpec {
        spell_id: spell.to_string(),
        homebrew: vec![],
        party_name: table.party.clone(),
        party,
        panel,
        fights: table.fights_per_member,
        max_rounds: table.max_rounds,
        assumptions: vec![],
        lighting: Lighting::Unspecified,
        threads: 1,
        invocation: None,
        baseline: None,
        skip_levels: (1..=20).filter(|l| *l != level).collect(),
    };
    let report = spell_lift::run_shared(&lift, &ControlCache::default(), false, &|_, _, _| {})?;
    let fresh = report.rows.into_iter().find(|r| r.plan.party_level == level && r.plan.cast_level == cast).ok_or_else(|| BatchError::NotFound(format!("the lift run produced no row for `{spell}` at party level {level}")))?;
    let normal = |row: &spell_lift::Row| {
        let mut value = serde_json::to_value(row).map_err(|e| invalid(e.to_string()))?;
        if let Some(object) = value.as_object_mut() {
            for stamp in ["members", "fingerprint", "provenance", "placement"] {
                object.remove(stamp);
            }
        }
        Ok::<_, BatchError>(value)
    };
    Ok(differences(&normal(committed)?, &normal(&fresh)?))
}

/// Re-simulate `picks` across `threads` workers and name every row that did not reproduce.
/// `progress` gets `(done, total, row)` as each row finishes.
pub fn run(tables: &Tables, picks: &[Pick], threads: usize, progress: &(dyn Fn(usize, usize, &str) + Sync)) -> Result<Outcome, BatchError> {
    let party = batch::standard_party()?;
    let fixtures = baseline::embedded_fixtures()?;
    let missing = |what: &str| BatchError::Invalid(format!("the {what} table is not loaded"));
    let labels: Vec<String> = picks.iter().map(|p| p.key.to_string()).collect();
    let jobs: Vec<(&Pick, &str)> = picks.iter().zip(&labels).map(|(p, l)| (p, l.as_str())).collect();
    let results = baseline::run_parallel(
        &jobs,
        threads,
        |(_, label)| label,
        |(pick, _)| match &pick.key {
            RowKey::Curve { fixture, party_level } => curve_row(tables.curve.ok_or_else(|| missing("curve"))?, &party, &fixtures, fixture, *party_level),
            RowKey::Panel { fixture, party_level, shape } => panel_row(tables.panel.ok_or_else(|| missing("spell panel"))?, &party, &fixtures, fixture, *party_level, *shape),
            RowKey::Lift { spell, party_level, cast_level } => {
                lift_row(tables.lift.ok_or_else(|| missing("spell lift"))?, tables.panel.ok_or_else(|| missing("spell panel"))?, &party, spell, *party_level, *cast_level)
            }
            RowKey::Control { .. } => Err(invalid("control runs are not stored rows and cannot be verified on their own".into())),
        },
        progress,
    )?;
    let moved = picks.iter().zip(results).filter(|(_, d)| !d.is_empty()).map(|(p, moved)| Moved { row: p.key.to_string(), moved }).collect();
    Ok(Outcome { checked: picks.len(), moved })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_parses_back_from_its_display() {
        for key in [
            RowKey::Curve { fixture: "ogre".into(), party_level: 3 },
            RowKey::Panel { fixture: "ogre".into(), party_level: 3, shape: Shape::Group },
            RowKey::Lift { spell: "fireball".into(), party_level: 9, cast_level: Some(5) },
            RowKey::Lift { spell: "fire-bolt".into(), party_level: 3, cast_level: None },
        ] {
            assert_eq!(parse_key(&key.to_string()).unwrap(), key);
        }
        assert!(parse_key("curve ogre").is_err());
    }

    #[test]
    fn the_same_seed_picks_the_same_rows_and_another_seed_picks_others() {
        let curve = baseline::embedded().expect("embedded curve").expect("curve parses");
        let tables = Tables { curve: Some(&curve), panel: None, lift: None };
        let a = sample(&tables, &Table::ALL, 5, 7);
        assert_eq!(a, sample(&tables, &Table::ALL, 5, 7));
        assert_eq!(a.len(), 5);
        assert_ne!(a, sample(&tables, &Table::ALL, 5, 8));
    }

    #[test]
    fn the_canary_replays_a_stopped_cell_and_refuses_one_that_the_rule_would_not_stop_there() {
        let party = batch::standard_party().unwrap();
        let fixtures: Vec<StatBlock> = vec![serde_json::from_str(crate::embedded::fixture_json("aboleth").unwrap()).unwrap()];
        let spec = spell_panel::GenerateSpec { fixtures: fixtures.clone(), party_name: "standard".into(), party: &party, levels: vec![3], base_seed: 3, fights: 100, max_rounds: batch::DEFAULT_MAX_ROUNDS, threads: 1 };
        let mut panel = spell_panel::generate(&spec, &crate::regen::Regen::full(), &|_, _, _| {}, None).unwrap().table;
        assert_eq!(panel.levels[0].cells[0].member.fights, 20);
        let picks = rows(&Tables { curve: None, panel: Some(&panel), lift: None }, &[Table::Panel]);
        assert_eq!(picks.iter().map(|p| (p.key.to_string(), p.simulated)).collect::<Vec<_>>(), vec![("panel aboleth single level 3".to_string(), 20)]);
        assert_eq!(panel_row(&panel, &party, &fixtures, "aboleth", 3, Shape::Single).unwrap(), Vec::<String>::new());
        for cut in [10, 30, 100] {
            panel.levels[0].cells[0].member.fights = cut;
            assert!(panel_row(&panel, &party, &fixtures, "aboleth", 3, Shape::Single).unwrap().iter().any(|d| d.starts_with("fights:")), "stopped at {cut}");
        }
    }
}
