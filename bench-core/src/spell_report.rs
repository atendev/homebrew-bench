//! Placement of a tested spell among the SRD spells of its level (ADR 0020).
//!
//! Each measured lift row is read against the spell baseline's rows for same-level SRD spells at the
//! same party level and cast level. Placement ranks the spell; it is never a pass or fail.

use serde::Serialize;

use crate::batch;
use crate::effect::Lighting;
use crate::spell::SpellEffect;
use crate::spell_lift::table::{SpellBaseline, SpellRowStatus};
use crate::spell_lift::row::{LeanOn, Neighbour, Placement, Range, ReadsLike, Relation};
use crate::spell_lift::{headline_party_level, Estimate, LiftReport, LiftSpec, Row, RowKind, RowPlan, RowStatus};
use crate::spell_panel::{Shape, BAND, PER_SHAPE};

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

impl BaselineUse {
    pub fn is_stale(&self) -> bool {
        !self.stale.is_empty()
    }
}

/// Whether the rows a run reads are current, plus the run settings that differ from the table's.
/// `read` judges the rows at the table's own fights and round cap.
pub fn baseline_use(table: &SpellBaseline, read: &SpellRowStatus, spec: &LiftSpec) -> BaselineUse {
    let mut stale: Vec<String> = read.summary("this run places against").into_iter().collect();
    if spec.fights != table.fights_per_member {
        stale.push(format!("this run's --fights is {} and the spell baseline used {}", spec.fights, table.fights_per_member));
    }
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

impl Relation {
    fn word(self) -> &'static str {
        match self {
            Relation::Above => "above",
            Relation::LevelWith => "level with",
            Relation::Below => "below",
        }
    }

    fn opposite(self) -> Relation {
        match self {
            Relation::Above => Relation::Below,
            Relation::LevelWith => Relation::LevelWith,
            Relation::Below => Relation::Above,
        }
    }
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

struct Measured<'a> {
    id: &'a str,
    name: &'a str,
    row: &'a Row,
    lift: Estimate,
}

fn measured<'a>(peers: &[Peer<'a>]) -> Vec<Measured<'a>> {
    peers.iter().filter(|p| p.row.status == RowStatus::Measured).filter_map(|p| Some(Measured { id: p.id, name: p.name, row: p.row, lift: p.row.win_lift? })).collect()
}

fn range_of(lifts: &[Estimate]) -> Option<Range> {
    if lifts.len() < THIN_PEERS {
        return None;
    }
    let low = lifts.iter().map(|e| e.mean).fold(f64::INFINITY, f64::min);
    let high = lifts.iter().map(|e| e.mean).fold(f64::NEG_INFINITY, f64::max);
    Some(Range { low, high })
}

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
        let party_level = headline_party_level(k);
        let lifts: Vec<Estimate> = measured(&peers(table, k, own_id, party_level, Some(k))).into_iter().map(|p| p.lift).collect();
        let range = range_of(&lifts)?;
        outside_of(&lifts, spell).is_none().then_some(ReadsLike { level: k, party_level, range, spells: lifts.len() as u32 })
    })
}

/// Place one measured row. A row with no lift has no placement.
pub fn place(table: &SpellBaseline, spell: &SpellEffect, row: &Row) -> Option<Placement> {
    let lift = row.win_lift.filter(|_| row.status == RowStatus::Measured)?;
    let all = peers(table, spell.level, &spell.id, row.plan.party_level, row.plan.cast_level);
    let found = measured(&all);
    let lifts: Vec<Estimate> = found.iter().map(|p| p.lift).collect();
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
    ordered.sort_by(|a, b| (a.lift.mean - lift.mean).abs().total_cmp(&(b.lift.mean - lift.mean).abs()).then_with(|| a.name.cmp(b.name)));
    let (over, under): (Vec<_>, Vec<_>) = ordered.into_iter().partition(|p| p.lift.mean >= lift.mean);
    let mut near: Vec<_> = over.into_iter().take(NEIGHBOURS_PER_SIDE).chain(under.into_iter().take(NEIGHBOURS_PER_SIDE)).collect();
    near.sort_by(|a, b| b.lift.mean.total_cmp(&a.lift.mean).then_with(|| a.name.cmp(b.name)));
    let neighbours = near
        .into_iter()
        .map(|p| Neighbour { id: p.id.into(), name: p.name.into(), relation: relation(&p.lift, &lift), win_lift: p.lift, single_lift: p.row.single_lift, group_lift: p.row.group_lift, leans_on: p.row.leans_on.clone() })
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

/// The lift report as plain text: what was run, then each row with its placement.
pub fn render_text(report: &LiftReport) -> String {
    let mut out = Vec::new();
    header(report, &mut out);
    for row in &report.rows {
        row_text(report, row, &mut out);
    }
    if !report.samples.is_empty() {
        out.push(String::new());
        out.push("Samples, fights the spell turned from a loss into a win:".into());
        for s in &report.samples {
            out.push(format!("- party level {}, {} {}, fight {}: {}", s.party_level, s.member, s.shape.word(), s.index, s.file));
            out.push(format!("  {}", s.replay));
        }
    }
    out.push(String::new());
    out.join("\n")
}

fn level_label(spell_level: u8) -> String {
    if spell_level == 0 { "cantrip".to_string() } else { format!("level {spell_level}") }
}

fn header(report: &LiftReport, out: &mut Vec<String>) {
    let level = level_label(report.spell_level);
    let homebrew = if report.homebrew { ", homebrew" } else { "" };
    out.push(format!("Spell lift: {} ({level}{homebrew})", report.spell_name));
    out.push(format!("{} party, {} fights per panel member, {}-round cap, engine {}, spell panel {}.", report.party, report.fights_per_member, report.max_rounds, report.engine_version, report.panel_fingerprint));
    out.push(String::new());
    out.push(report.scope.to_string());
    out.push("Lift is the change in win rate with the spell, in percentage points, paired fight for fight against the row's control. A fight at the round cap is not a win.".into());
    out.push(format!("Interval: {}; two spells are level with each other when their 95% intervals on the mean win-rate lift overlap.", report.interval));
    if let Some(used) = &report.spell_baseline {
        let state = if used.is_stale() { "stale for this run, see the warnings" } else { "current for this run" };
        out.push(format!("Spell baseline: SRD rows at {} fights per panel member and a {}-round cap, {state}.", used.fights_per_member, used.max_rounds));
    }
    section("", report.warnings.iter().map(|w| format!("Warning: {w}")), out);
    let entries = report.homebrew_spells.iter().flat_map(|s| {
        std::iter::once(format!("- {} ({}), level {}, fingerprint {}", s.name, s.id, s.level, s.fingerprint))
            .chain(s.intake_flags.iter().map(|f| format!("  Flag: {}: {}", f.path, f.note)))
    });
    section("Homebrew entries:", entries, out);
    section("Standing assumptions:", report.standing_assumptions.iter().map(|a| format!("- {} = {} ({})", a.path, a.value.as_str().map_or_else(|| a.value.to_string(), str::to_string), a.reason)), out);
    section("Clause resolutions:", report.findings.iter().map(|f| format!("- {}: {}", f.name, f.note)), out);
}

fn section(title: &str, lines: impl Iterator<Item = String>, out: &mut Vec<String>) {
    let lines: Vec<String> = lines.collect();
    if lines.is_empty() {
        return;
    }
    out.push(String::new());
    if !title.is_empty() {
        out.push(title.to_string());
    }
    out.extend(lines);
}

fn points(lift: f64) -> String {
    format!("{:+.1}", lift * 100.0 + 0.0)
}

fn estimate_text(e: Option<Estimate>) -> String {
    e.map_or_else(|| "no fights".into(), |e| format!("{} ({} to {})", points(e.mean), points(e.low), points(e.high)))
}

fn lean_text(lean: &LeanOn) -> String {
    format!("leans on {} {}: {} without it", lean.id, lean.shape.word(), points(lean.win_lift_without))
}

fn row_title(plan: &RowPlan) -> String {
    let kind = match plan.kind {
        RowKind::Headline => "Headline",
        RowKind::Upcast => "Upcast",
        RowKind::Cantrip => "Cantrip",
    };
    let cast = plan.cast_level.map_or_else(|| "at will".into(), |l| format!("cast at level {l}"));
    format!("{kind} row: party level {}, {cast}", plan.party_level)
}

fn row_text(report: &LiftReport, row: &Row, out: &mut Vec<String>) {
    out.push(String::new());
    out.push(row_title(&row.plan));
    match row.status {
        RowStatus::Measured => {
            out.push(format!("  Win lift: {}", estimate_text(row.win_lift)));
            out.push(format!("  Single-monster: {}", estimate_text(row.single_lift)));
            out.push(format!("  Group: {}", estimate_text(row.group_lift)));
            out.push(format!("  Casualty change: {}, below zero is fewer fights with a death", estimate_text(row.casualty_change)));
            out.extend(row.leans_on.iter().map(|l| format!("  Win lift {}", lean_text(l))));
        }
        RowStatus::NeverCast => out.push("  Never cast: the policy cast the spell in no fight of this row, so it has no lift.".into()),
        RowStatus::NotMeasured => out.push(format!("  Not measured: {}", row.reason.as_deref().unwrap_or("no reason recorded"))),
    }
    if !row.members.is_empty() {
        for shape in [Shape::Single, Shape::Group] {
            let count = row.members.iter().filter(|m| m.shape == shape).count();
            if count < PER_SHAPE {
                out.push(format!("  Short panel: {count} of {PER_SHAPE} {} members", shape.word()));
            }
        }
    }
    if let Some(rate) = row.control_win_rate {
        let band = if row.control_in_band == Some(true) { "in" } else { "outside" };
        out.push(format!("  Control win rate: {:.0}%, {band} the panel's {:.0} to {:.0}% band", rate * 100.0, BAND.0 * 100.0, BAND.1 * 100.0));
    }
    if let Some(casts) = row.casts {
        let countered = row.countered.map(|n| format!(", {n} countered")).unwrap_or_default();
        out.push(format!("  Casts: {casts}{countered}"));
    }
    if let (Some(damage), Some(healing)) = (row.damage_per_cast, row.healing_per_cast) {
        let ids = row.ids_per_cast.map(|n| format!(", {n:.2} target ids")).unwrap_or_default();
        out.push(format!("  Per cast, a diagnostic and ungraded: {damage:.1} damage, {healing:.1} healing{ids}"));
    }
    if let Some(p) = &row.placement {
        placement_text(report, row, p, out);
    }
    out.extend(row.pre_cast.iter().map(|label| format!("  Pre-cast: {label}")));
    out.extend(row.notes.iter().map(|n| format!("  Note: {n}")));
}

fn placement_text(report: &LiftReport, row: &Row, p: &Placement, out: &mut Vec<String>) {
    let plan = &row.plan;
    let level = if report.spell_level == 0 { "SRD cantrips".to_string() } else { format!("level {} SRD spells", report.spell_level) };
    let stale = if report.spell_baseline.as_ref().is_some_and(BaselineUse::is_stale) { " (stale spell baseline)" } else { "" };
    out.push(format!("  Among {level}{stale}: {} measured, {} never cast, {} not measured.", p.measured, p.never_cast, p.not_measured));
    if let Some(percentile) = p.percentile {
        out.push(format!("  Percentile by mean lift: {percentile}"));
        out.push(format!("  Of the measured spells, {} read above it, {} level with it, {} below it.", p.above, p.level_with, p.below));
    }
    if p.thin {
        out.push(format!("  Thin data: fewer than {THIN_PEERS} measured SRD spells, so no percentile."));
    }
    if let Some(range) = p.srd_range {
        out.push(format!("  SRD range of mean lift: {} to {}", points(range.low), points(range.high)));
        if p.outside.is_none() && row.win_lift.is_some_and(|l| l.mean < range.low || l.mean > range.high) {
            out.push("  Its mean is past that range, but its interval overlaps an SRD spell's, so it does not read outside it.".into());
        }
    }
    if let Some(side) = p.outside {
        out.push(format!("  Outside the {} SRD range: every measured SRD spell reads {} it.", level_label(report.spell_level), side.opposite().word()));
        match p.reads_like {
            Some(r) => {
                let basis = if r.party_level == plan.party_level {
                    "the same party level and panel, against a different control, so read it as a rough guide."
                } else {
                    "a different party level and panel, so read it as a rough guide. A \"reads like\" line usually compares different panels."
                };
                out.push(format!(
                    "  Reads like level {}: that level's range of mean lift is {} to {} over {} SRD spells, in headline rows at party level {}. That is {basis}",
                    r.level, points(r.range.low), points(r.range.high), r.spells, r.party_level
                ));
            }
            None if plan.kind != RowKind::Upcast => {
                let direction = if side == Relation::Above { "higher" } else { "lower" };
                out.push(format!("  No {direction} level with {THIN_PEERS} or more measured SRD spells holds it."));
            }
            None => {}
        }
    }
    if !p.neighbours.is_empty() {
        out.push("  Nearest neighbours, each read against the tested spell:".into());
    }
    for n in &p.neighbours {
        let lean = n.leans_on.as_ref().map(|l| format!(", {}", lean_text(l))).unwrap_or_default();
        out.push(format!("  - {}: {}, win lift {}, single-monster {}, group {}{lean}", n.name, n.relation.word(), estimate_text(Some(n.win_lift)), estimate_text(n.single_lift), estimate_text(n.group_lift)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spell::SpellBook;
    use crate::spell_lift::MemberLift;
    use crate::spell_lift::table::SpellRows;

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
            leans_on: None,
            casts: Some(1),
            countered: Some(0),
            damage_per_cast: None,
            healing_per_cast: None,
            ids_per_cast: None,
            members: vec![],
            notes: vec![],
            placement: None,
            pre_cast: None,
            fingerprint: None,
            provenance: None,
        }
    }

    fn table(levels: &[(u8, &[Option<f64>])]) -> SpellBaseline {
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
            spells,
            controls: vec![],
            left_out: vec![],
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

    fn report(rows: Vec<Row>) -> LiftReport {
        LiftReport {
            spell: "ember-lance".into(),
            spell_name: "Ember Lance".into(),
            spell_level: 3,
            homebrew: true,
            fingerprint: Some("abc123".into()),
            party: "standard".into(),
            engine_version: "9.9.9".into(),
            panel_fingerprint: "panel77".into(),
            fights_per_member: 100,
            max_rounds: 20,
            interval: crate::spell_lift::INTERVAL_METHOD,
            standing_assumptions: vec![crate::encounter::StandingAssumption { path: "spells.ember-lance.agent_clauses.0".into(), value: "ignored".into(), reason: "flavor".into() }],
            scope: SCOPE,
            homebrew_spells: vec![crate::batch::HomebrewSpellRow { id: "ember-lance".into(), name: "Ember Lance".into(), level: 3, fingerprint: "abc123".into(), intake_flags: vec![] }],
            findings: vec![crate::batch::Finding { ability_id: "spells.ember-lance.agent_clauses.0".into(), name: "Ember Lance".into(), kind: "ignored".into(), note: "Clause \"It glows.\" resolved by standing assumption: ignored.".into() }],
            spell_baseline: Some(BaselineUse { stale: vec![], fights_per_member: 100, max_rounds: 20 }),
            rows,
            warnings: vec!["Stale spell panel: the party changed.".into()],
            samples: vec![crate::spell_lift::Sample { party_level: 5, member: "ogre".into(), shape: crate::spell_panel::Shape::Single, index: 4, seed: 1, file: "logs/x.txt".into(), replay: "bench batch --test-spell ember-lance --row 5".into() }],
            logs: vec![],
        }
    }

    fn assert_has(text: &str, wanted: &[&str]) {
        for w in wanted {
            assert!(text.contains(w), "missing `{w}` in:\n{text}");
        }
    }

    #[test]
    fn the_text_report_states_scope_interval_warnings_homebrew_entries_and_clause_resolutions() {
        let text = render_text(&report(vec![]));
        assert_has(&text, &[
            "Spell lift: Ember Lance (level 3, homebrew)",
            "standard party, 100 fights per panel member, 20-round cap",
            "engine 9.9.9",
            "panel77",
            "Batch measures the spell as a party tool only.",
            "monster testing",
            "live mode",
            "two spells are level with each other when their 95% intervals on the mean win-rate lift overlap",
            "Warning: Stale spell panel: the party changed.",
            "Ember Lance (ember-lance), level 3, fingerprint abc123",
            "spells.ember-lance.agent_clauses.0 = ignored (flavor)",
            "Clause \"It glows.\" resolved by standing assumption: ignored.",
            "party level 5, ogre single, fight 4: logs/x.txt",
            "bench batch --test-spell ember-lance --row 5",
        ]);
    }

    #[test]
    fn the_text_report_lists_each_intake_flag_under_its_homebrew_entry() {
        let mut r = report(vec![]);
        r.homebrew_spells[0].intake_flags = [("level", "inferred from the dice"), ("scaling", "no upcast given")]
            .map(|(path, note)| crate::stat_block::IntakeFlag { path: path.into(), note: note.into() })
            .into();
        r.homebrew_spells.push(crate::batch::HomebrewSpellRow { id: "plain".into(), name: "Plain".into(), level: 1, fingerprint: "def456".into(), intake_flags: vec![] });
        assert_has(&render_text(&r), &[
            "fingerprint abc123\n  Flag: level: inferred from the dice\n  Flag: scaling: no upcast given\n- Plain (plain), level 1, fingerprint def456\n",
        ]);
    }

    #[test]
    fn a_row_prints_what_it_and_its_neighbours_lean_on_and_each_short_shape() {
        let mut t = table(&[(3, &[Some(0.1), Some(0.2), Some(0.3)])]);
        let lean = |id: &str, shape, without| Some(LeanOn { id: id.into(), shape, win_lift_without: without });
        t.spells[0].rows[0].leans_on = lean("ox", Shape::Single, 0.04);
        let mut r = row(RowKind::Headline, 3, Some(est(0.2, 0.01)));
        r.leans_on = lean("giant-ape", Shape::Group, 0.01);
        let member = |shape| MemberLift { id: "x".into(), shape, copies: 1, control_win_rate: 0.6, spell_win_rate: 0.6, win_lift: 0.0, control_casualty_rate: 0.0, spell_casualty_rate: 0.0, casualty_change: 0.0 };
        r.members = std::iter::repeat_n(Shape::Single, 2).chain(std::iter::repeat_n(Shape::Group, PER_SHAPE)).map(member).collect();
        r.placement = place(&t, &tested(3), &r);
        let text = render_text(&report(vec![r]));
        assert_has(&text, &["Win lift leans on giant-ape group: +1.0 without it", "Short panel: 2 of 6 single members", "group +10.0 (+9.0 to +11.0), leans on ox single: +4.0 without it"]);
        assert!(!text.contains("of 6 group members"), "{text}");
    }

    #[test]
    fn a_measured_row_shows_its_columns_percentile_and_neighbours_and_leaves_per_cast_ungraded() {
        let t = table(&[(3, &[Some(0.0), Some(0.1), Some(0.2), Some(0.3), Some(0.4), None])]);
        let mut r = row(RowKind::Headline, 3, Some(est(0.205, 0.01)));
        r.single_lift = Some(est(0.07, 0.02));
        r.group_lift = Some(est(0.34, 0.02));
        r.casualty_change = Some(est(-0.03, 0.01));
        r.casts = Some(40);
        r.countered = Some(3);
        r.damage_per_cast = Some(24.5);
        r.healing_per_cast = Some(0.0);
        r.notes = vec!["A row note.".into()];
        r.placement = place(&t, &tested(3), &r);
        let text = render_text(&report(vec![r]));
        assert_has(&text, &[
            "Headline row: party level 5, cast at level 3",
            "Win lift: +20.5 (+19.5 to +21.5)",
            "Single-monster: +7.0 (+5.0 to +9.0)",
            "Group: +34.0 (+32.0 to +36.0)",
            "Casualty change: -3.0 (-4.0 to -2.0), below zero is fewer fights with a death",
            "Control win rate: 60%, in the panel's 40 to 80% band",
            "Casts: 40, 3 countered",
            "Per cast, a diagnostic and ungraded: 24.5 damage, 0.0 healing",
            "Among level 3 SRD spells: 5 measured, 1 never cast, 0 not measured",
            "Percentile by mean lift: 60",
            "2 read above it, 1 level with it, 2 below it",
            "SRD range of mean lift: +0.0 to +40.0",
            "- Spell 3-4: above, win lift +40.0 (+39.0 to +41.0), single-monster +40.0 (+39.0 to +41.0), group +40.0 (+39.0 to +41.0)",
            "- Spell 3-2: level with, win lift +20.0",
            "- Spell 3-1: below, win lift +10.0",
            "A row note.",
        ]);
        assert!(!text.contains("Reads like"), "{text}");
        let lower = text.to_lowercase();
        assert!(["pass", "fail", "verdict"].iter().all(|w| !lower.contains(w)), "{text}");
    }

    #[test]
    fn rows_without_a_lift_say_why_and_thin_rows_get_no_percentile() {
        let t = table(&[(7, &[Some(0.0), Some(0.1), None])]);
        let mut thin = row(RowKind::Headline, 7, Some(est(0.5, 0.01)));
        thin.placement = place(&t, &tested(7), &thin);
        let never = row(RowKind::Upcast, 8, None);
        let mut skipped = row(RowKind::Upcast, 9, None);
        skipped.status = RowStatus::NotMeasured;
        skipped.reason = Some("it takes a minute or more to cast".into());
        skipped.control_win_rate = None;
        skipped.control_in_band = None;
        skipped.casts = None;
        let mut r = report(vec![thin, never, skipped]);
        r.spell_level = 7;
        r.spell_baseline = Some(BaselineUse { stale: vec!["the spell effects file changed".into()], fights_per_member: 100, max_rounds: 20 });
        let text = render_text(&r);
        assert_has(&text, &[
            "stale for this run",
            "Among level 7 SRD spells (stale spell baseline): 2 measured, 1 never cast, 0 not measured",
            "Thin data: fewer than 3 measured SRD spells, so no percentile",
            "- Spell 7-1: below, win lift +10.0",
            "Upcast row: party level 15, cast at level 8",
            "Never cast: the policy cast the spell in no fight of this row, so it has no lift",
            "Upcast row: party level 17, cast at level 9",
            "Not measured: it takes a minute or more to cast",
        ]);
        assert!(!text.contains("Percentile by mean lift"), "{text}");
    }

    #[test]
    fn a_spell_outside_its_level_reads_like_another_with_that_level_s_party_and_panel_named() {
        let t = table(&[
            (3, &[Some(0.1), Some(0.15), Some(0.2)]),
            (5, &[Some(0.4), Some(0.5), Some(0.6)]),
        ]);
        let mut headline = row(RowKind::Headline, 3, Some(est(0.5, 0.01)));
        headline.placement = place(&t, &tested(3), &headline);
        let text = render_text(&report(vec![headline]));
        assert_has(&text, &[
            "Outside the level 3 SRD range: every measured SRD spell reads below it",
            "Reads like level 5: that level's range of mean lift is +40.0 to +60.0 over 3 SRD spells, in headline rows at party level 9",
            "a different party level and panel",
        ]);
        let mut beyond = row(RowKind::Headline, 3, Some(est(0.9, 0.01)));
        beyond.placement = place(&t, &tested(3), &beyond);
        let mut upcast = row(RowKind::Upcast, 3, Some(est(0.5, 0.01)));
        upcast.placement = place(&t, &tested(3), &upcast);
        let mut weak = row(RowKind::Headline, 3, Some(est(-0.5, 0.01)));
        weak.placement = place(&t, &tested(3), &weak);
        let beyond = render_text(&report(vec![beyond]));
        assert_has(&beyond, &["every measured SRD spell reads below it", "No higher level with 3 or more measured SRD spells holds it"]);
        let upcast = render_text(&report(vec![upcast]));
        assert_has(&upcast, &["every measured SRD spell reads below it"]);
        assert!(!upcast.contains("level with 3 or more"), "{upcast}");
        assert_has(&render_text(&report(vec![weak])), &["every measured SRD spell reads above it", "No lower level with 3 or more measured SRD spells holds it"]);
    }

    #[test]
    fn a_mean_past_the_srd_range_with_an_overlapping_interval_says_why_it_is_not_outside() {
        let t = table(&[(3, &[Some(0.1), Some(0.15), Some(0.2)])]);
        let text = |mean: f64| {
            let mut r = row(RowKind::Headline, 3, Some(est(mean, 0.01)));
            r.placement = place(&t, &tested(3), &r);
            render_text(&report(vec![r]))
        };
        let overlap = "Its mean is past that range, but its interval overlaps an SRD spell's, so it does not read outside it.";
        assert_has(&text(0.215), &[overlap]);
        assert_has(&text(0.085), &[overlap]);
        assert!(!text(0.15).contains(overlap) && !text(0.5).contains(overlap));
    }

    #[test]
    fn a_reads_like_line_at_the_row_s_own_party_level_does_not_claim_a_different_panel() {
        let t = table(&[(0, &[Some(0.0), Some(0.05), Some(0.1)]), (1, &[Some(0.4), Some(0.5), Some(0.6)])]);
        let mut cantrip = row(RowKind::Cantrip, 0, Some(est(0.5, 0.01)));
        cantrip.placement = place(&t, &tested(0), &cantrip);
        let mut r = report(vec![cantrip]);
        r.spell_level = 0;
        let text = render_text(&r);
        assert_has(&text, &["Spell lift: Ember Lance (cantrip, homebrew)", "Among SRD cantrips", "Cantrip row: party level 1, at will", "Outside the cantrip SRD range", "Reads like level 1", "the same party level and panel, against a different control"]);
        assert!(!text.contains("different party level") && !text.contains("usually compares"), "{text}");
    }

    #[test]
    fn the_spell_baseline_is_current_only_for_a_run_with_its_rows_and_settings() {
        let t = table(&[(3, &[Some(0.0)])]);
        let party = crate::batch::standard_party().unwrap();
        let panel = crate::testing::committed_panel();
        let assume = |path: &str| crate::encounter::StandingAssumption { path: path.into(), value: "ignored".into(), reason: "t".into() };
        let mut spec = LiftSpec {
            spell_id: "tested".into(),
            fights: t.fights_per_member,
            max_rounds: t.max_rounds,
            assumptions: vec![assume("spells.tested.upcast_clause"), assume("policy.healing_threshold")],
            baseline: Some(&t),
            ..crate::testing::lift_spec("tested", &party, &panel, 0)
        };
        let read = SpellRowStatus::default();
        assert!(baseline_use(&t, &read, &spec).stale.is_empty(), "a spell's own clauses and policy constants are not stale by themselves");
        spec.fights += 1;
        spec.max_rounds += 1;
        spec.lighting = Lighting::Darkness;
        spec.assumptions.push(assume("abilities.bite.agent_clauses.0"));
        let stale = baseline_use(&t, &read, &spec).stale.join("; ");
        assert_has(&stale, &["--fights is 101", "caps a fight at 21 rounds", "lighting is", "`abilities.bite.agent_clauses.0`"]);
    }
}
