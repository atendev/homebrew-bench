//! Placement of a tested spell among the SRD spells of its level (ADR 0020).
//!
//! Each measured lift row is read against the spell baseline's rows for same-level SRD spells at the
//! same party level and cast level. Placement ranks the spell; it is never a pass or fail.

use serde::{Deserialize, Serialize};

use crate::batch;
use crate::effect::Lighting;
use crate::spell::SpellEffect;
use crate::spell_baseline::{SpellBaseline, SpellFingerprints};
use crate::spell_lift::{Estimate, LiftSpec, Row, RowKind, RowStatus};

/// What a lift run measures, stated in every report.
pub const SCOPE: &str = "Batch measures the spell as a party tool only. A monster that casts it is measured by monster testing, and live mode covers both sides in play.";

/// The spell baseline a run's rows were placed against.
#[derive(Debug, Clone, Serialize)]
pub struct BaselineUse {
    /// Ways the run's inputs differ from the table's; empty when the table is current for the run.
    pub stale: Vec<String>,
    pub fights_per_member: u32,
    pub max_rounds: u32,
}

/// The table's fingerprints against the run's, plus the run settings the fingerprints don't cover.
pub fn baseline_use(table: &SpellBaseline, now: &SpellFingerprints, spec: &LiftSpec) -> BaselineUse {
    let mut stale = table.stale_reasons(now);
    if spec.max_rounds != table.max_rounds {
        stale.push(format!("this run caps a fight at {} rounds and the spell baseline used {}", spec.max_rounds, table.max_rounds));
    }
    if spec.lighting != Lighting::Unspecified {
        stale.push(format!("this run's lighting is {} and the spell baseline used unspecified", spec.lighting.as_str()));
    }
    for a in spec.assumptions.iter().filter(|a| !a.path.starts_with(batch::SPELL_PATH) && !a.path.starts_with("policy.")) {
        stale.push(format!("this run assumes `{}`, which the spell baseline did not", a.path));
    }
    BaselineUse { stale, fights_per_member: table.fights_per_member, max_rounds: table.max_rounds }
}

/// A row with fewer measured SRD spells than this is thin data.
pub const THIN_PEERS: usize = 3;
/// Neighbours named on each side of the tested spell's mean lift.
pub const NEIGHBOURS_PER_SIDE: usize = 2;

/// Where an SRD spell, or the tested spell, reads against another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Above,
    LevelWith,
    Below,
}

/// How `other` reads against `spell`: level with it when their intervals overlap.
pub fn relation(other: &Estimate, spell: &Estimate) -> Relation {
    if other.low <= spell.high && spell.low <= other.high {
        Relation::LevelWith
    } else if other.mean > spell.mean {
        Relation::Above
    } else {
        Relation::Below
    }
}

/// One SRD spell near the tested spell in a row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Neighbour {
    pub id: String,
    pub name: String,
    /// How this SRD spell reads against the tested spell.
    pub relation: Relation,
    pub win_lift: Estimate,
    pub single_lift: Option<Estimate>,
    pub group_lift: Option<Estimate>,
}

/// The lowest and highest mean lift among a set of SRD spells.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Range {
    pub low: f64,
    pub high: f64,
}

/// The nearest other level whose SRD range holds a spell that falls outside its own.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReadsLike {
    pub level: u8,
    /// The party level of that level's headline rows, which fight their own panel.
    pub party_level: u8,
    pub range: Range,
    pub spells: u32,
}

/// A measured row's place among the SRD spells of the tested spell's level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Placement {
    /// Same-level SRD spells with a lift in this row, the tested spell excluded.
    pub measured: u32,
    pub never_cast: u32,
    pub not_measured: u32,
    /// Fewer than `THIN_PEERS` measured SRD spells: no percentile and no range.
    pub thin: bool,
    /// Share of the measured SRD spells with a lower mean lift, an equal mean counting half.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentile: Option<u8>,
    /// Measured SRD spells reading above, level with and below the tested spell.
    pub above: u32,
    pub level_with: u32,
    pub below: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub srd_range: Option<Range>,
    /// `above` or `below` when every measured SRD spell of the level reads on the other side.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside: Option<Relation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reads_like: Option<ReadsLike>,
    /// Highest mean lift first.
    pub neighbours: Vec<Neighbour>,
}

struct Peer<'a> {
    id: &'a str,
    name: &'a str,
    row: &'a Row,
}

fn peers<'a>(table: &'a SpellBaseline, level: u8, own_id: &str, party_level: u8, cast_level: Option<u8>) -> Vec<Peer<'a>> {
    table
        .spells
        .iter()
        .filter(|s| s.level == level && s.id != own_id)
        .filter_map(|s| {
            let row = s.rows.iter().find(|r| r.plan.party_level == party_level && r.plan.cast_level == cast_level)?;
            Some(Peer { id: &s.id, name: &s.name, row })
        })
        .collect()
}

fn measured<'a>(peers: &[Peer<'a>]) -> Vec<(&'a str, &'a str, &'a Row, Estimate)> {
    peers.iter().filter(|p| p.row.status == RowStatus::Measured).filter_map(|p| Some((p.id, p.name, p.row, p.row.win_lift?))).collect()
}

fn range_of(lifts: &[Estimate]) -> Option<Range> {
    if lifts.len() < THIN_PEERS {
        return None;
    }
    let low = lifts.iter().map(|e| e.mean).fold(f64::INFINITY, f64::min);
    let high = lifts.iter().map(|e| e.mean).fold(f64::NEG_INFINITY, f64::max);
    Some(Range { low, high })
}

/// The side of `lifts` the spell falls outside, if every one of them reads on the other side.
fn outside_of(lifts: &[Estimate], spell: &Estimate) -> Option<Relation> {
    if lifts.len() < THIN_PEERS {
        return None;
    }
    if lifts.iter().all(|e| relation(e, spell) == Relation::Below) {
        Some(Relation::Above)
    } else if lifts.iter().all(|e| relation(e, spell) == Relation::Above) {
        Some(Relation::Below)
    } else {
        None
    }
}

fn reads_like(table: &SpellBaseline, level: u8, own_id: &str, spell: &Estimate, side: Relation) -> Option<ReadsLike> {
    let levels: Vec<u8> = match side {
        Relation::Above => (level + 1..=9).collect(),
        Relation::Below => (1..level).rev().collect(),
        Relation::LevelWith => vec![],
    };
    levels.into_iter().find_map(|k| {
        let party_level = 2 * k - 1;
        let lifts: Vec<Estimate> = measured(&peers(table, k, own_id, party_level, Some(k))).into_iter().map(|p| p.3).collect();
        let range = range_of(&lifts)?;
        outside_of(&lifts, spell).is_none().then_some(ReadsLike { level: k, party_level, range, spells: lifts.len() as u32 })
    })
}

/// Place one measured row. A row with no lift has no placement.
pub fn place(table: &SpellBaseline, spell: &SpellEffect, row: &Row) -> Option<Placement> {
    let lift = row.win_lift.filter(|_| row.status == RowStatus::Measured)?;
    let all = peers(table, spell.level, &spell.id, row.plan.party_level, row.plan.cast_level);
    let found = measured(&all);
    let lifts: Vec<Estimate> = found.iter().map(|p| p.3).collect();
    let count = |r: Relation| lifts.iter().filter(|e| relation(e, &lift) == r).count() as u32;
    let thin = found.len() < THIN_PEERS;
    let percentile = (!thin).then(|| {
        let under = lifts.iter().filter(|e| e.mean < lift.mean).count() as f64;
        let equal = lifts.iter().filter(|e| e.mean == lift.mean).count() as f64;
        (100.0 * (under + 0.5 * equal) / lifts.len() as f64).round() as u8
    });
    let outside = outside_of(&lifts, &lift);
    let reads = outside.filter(|_| row.plan.kind != RowKind::Upcast).and_then(|side| reads_like(table, spell.level, &spell.id, &lift, side));
    let mut ordered = found;
    ordered.sort_by(|a, b| (a.3.mean - lift.mean).abs().total_cmp(&(b.3.mean - lift.mean).abs()).then_with(|| a.1.cmp(b.1)));
    let (over, under): (Vec<_>, Vec<_>) = ordered.into_iter().partition(|p| p.3.mean >= lift.mean);
    let mut near: Vec<_> = over.into_iter().take(NEIGHBOURS_PER_SIDE).chain(under.into_iter().take(NEIGHBOURS_PER_SIDE)).collect();
    near.sort_by(|a, b| b.3.mean.total_cmp(&a.3.mean).then_with(|| a.1.cmp(b.1)));
    let neighbours = near
        .into_iter()
        .map(|(id, name, r, e)| Neighbour { id: id.into(), name: name.into(), relation: relation(&e, &lift), win_lift: e, single_lift: r.single_lift, group_lift: r.group_lift })
        .collect();
    let status = |s: RowStatus| all.iter().filter(|p| p.row.status == s).count() as u32;
    Some(Placement {
        measured: lifts.len() as u32,
        never_cast: status(RowStatus::NeverCast),
        not_measured: status(RowStatus::NotMeasured),
        thin,
        percentile,
        above: count(Relation::Above),
        level_with: count(Relation::LevelWith),
        below: count(Relation::Below),
        srd_range: range_of(&lifts),
        outside,
        reads_like: reads,
        neighbours,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell::SpellBook;
    use crate::spell_baseline::SpellRows;
    use crate::spell_lift::RowPlan;

    fn est(mean: f64, half: f64) -> Estimate {
        Estimate { mean, low: mean - half, high: mean + half, fights: 600 }
    }

    fn row(kind: RowKind, level: u8, lift: Option<Estimate>) -> Row {
        let cast = (level > 0).then_some(level);
        let party = if level == 0 { 1 } else { 2 * level - 1 };
        Row {
            plan: RowPlan { kind, party_level: party, cast_level: cast, control_spell_level: level },
            status: if lift.is_some() { RowStatus::Measured } else { RowStatus::NeverCast },
            reason: None,
            control_win_rate: Some(0.6),
            control_in_band: Some(true),
            win_lift: lift,
            single_lift: lift,
            group_lift: lift,
            casualty_change: lift,
            casts: Some(1),
            damage_per_cast: None,
            healing_per_cast: None,
            members: vec![],
            notes: vec![],
            placement: None,
        }
    }

    fn table(levels: &[(u8, &[Option<f64>])]) -> SpellBaseline {
        let party = crate::batch::standard_party().unwrap();
        let panel = crate::spell_panel::embedded().unwrap().unwrap();
        let spells = levels
            .iter()
            .flat_map(|&(level, means)| {
                means.iter().enumerate().map(move |(i, m)| SpellRows {
                    id: format!("s{level}-{i}"),
                    name: format!("Spell {level}-{i}"),
                    level,
                    rows: vec![row(RowKind::Headline, level, m.map(|m| est(m, 0.01)))],
                })
            })
            .collect();
        SpellBaseline {
            version: 1,
            fights_per_member: 100,
            max_rounds: 20,
            party: "standard".into(),
            interval: String::new(),
            fingerprints: crate::spell_baseline::fingerprints_for(&party, &Default::default(), &panel, 100),
            spells,
        }
    }

    fn tested(level: u8) -> SpellEffect {
        let mut s = SpellBook::srd().unwrap().get("fireball").unwrap().clone();
        s.id = "tested".into();
        s.level = level;
        s
    }

    fn placed(table: &SpellBaseline, level: u8, mean: f64) -> Placement {
        place(table, &tested(level), &row(RowKind::Headline, level, Some(est(mean, 0.01)))).unwrap()
    }

    #[test]
    fn overlapping_intervals_read_level_with() {
        assert_eq!(relation(&est(0.12, 0.01), &est(0.10, 0.01)), Relation::LevelWith, "touching ends overlap");
        assert_eq!(relation(&est(0.2, 0.01), &est(0.1, 0.01)), Relation::Above);
        assert_eq!(relation(&est(0.0, 0.01), &est(0.1, 0.01)), Relation::Below);
    }

    #[test]
    fn a_row_gets_a_percentile_and_the_nearest_neighbours_by_name() {
        let t = table(&[(3, &[Some(0.0), Some(0.1), Some(0.2), Some(0.3), Some(0.4), None])]);
        let p = placed(&t, 3, 0.205);
        assert_eq!((p.measured, p.never_cast, p.thin, p.percentile), (5, 1, false, Some(60)));
        assert_eq!((p.above, p.level_with, p.below), (2, 1, 2));
        assert_eq!(p.neighbours.iter().map(|n| (n.name.as_str(), n.relation)).collect::<Vec<_>>(), vec![("Spell 3-4", Relation::Above), ("Spell 3-3", Relation::Above), ("Spell 3-2", Relation::LevelWith), ("Spell 3-1", Relation::Below)]);
        assert_eq!(p.srd_range, Some(Range { low: 0.0, high: 0.4 }));
        assert!(p.outside.is_none() && p.reads_like.is_none());
    }

    #[test]
    fn fewer_than_three_measured_srd_spells_is_thin_data_with_no_percentile() {
        let t = table(&[(7, &[Some(0.0), Some(0.1), None, None])]);
        let p = placed(&t, 7, 0.5);
        assert!(p.thin && p.percentile.is_none() && p.srd_range.is_none() && p.outside.is_none() && p.reads_like.is_none());
        assert_eq!(p.neighbours.len(), 2);
    }

    #[test]
    fn the_tested_spell_is_not_its_own_peer_and_a_row_with_no_lift_is_not_placed() {
        let t = table(&[(3, &[Some(0.0), Some(0.1), Some(0.2)])]);
        let mut own = tested(3);
        own.id = "s3-0".into();
        let p = place(&t, &own, &row(RowKind::Headline, 3, Some(est(0.0, 0.01)))).unwrap();
        assert!(p.measured == 2 && p.thin);
        assert!(place(&t, &tested(3), &row(RowKind::Headline, 3, None)).is_none());
    }

    #[test]
    fn reads_like_appears_only_outside_the_own_range_and_names_the_nearest_level_that_holds_it() {
        let t = table(&[
            (2, &[Some(0.0), Some(0.05), Some(0.1)]),
            (3, &[Some(0.1), Some(0.15), Some(0.2)]),
            (4, &[Some(0.22), Some(0.23), Some(0.24)]),
            (5, &[Some(0.4), Some(0.5), Some(0.6)]),
            (6, &[Some(0.4), Some(0.6)]),
        ]);
        let level_with_top = placed(&t, 3, 0.215);
        assert!(level_with_top.outside.is_none() && level_with_top.reads_like.is_none(), "level with the strongest spell is not outside");
        let strong = placed(&t, 3, 0.5);
        assert_eq!(strong.outside, Some(Relation::Above));
        assert_eq!(strong.reads_like.map(|r| (r.level, r.party_level)), Some((5, 9)));
        let weak = placed(&t, 3, 0.05);
        assert_eq!((weak.outside, weak.reads_like.map(|r| r.level)), (Some(Relation::Below), Some(2)));
        let beyond = placed(&t, 3, 0.9);
        assert!(beyond.outside == Some(Relation::Above) && beyond.reads_like.is_none(), "no level holds it, and thin level 6 is not used");
        let upcast = place(&t, &tested(3), &row(RowKind::Upcast, 3, Some(est(0.5, 0.01)))).unwrap();
        assert!(upcast.outside.is_some() && upcast.reads_like.is_none(), "an upcast row is not the spell at its own level");
    }
}
