//! The data a lift row and a stored control run are made of (ADR 0020, ADR 0033). The spell
//! baseline table holds them and `spell_lift` measures them, so neither needs the other to name them.

use serde::{Deserialize, Serialize};

use crate::baseline;
use crate::row_fingerprint::RowKey;
use crate::spell_panel::Shape;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowKind {
    /// The spell cast at its own level, at party level 2L-1.
    Headline,
    /// The spell cast at a level above its own, at party level 2N-1.
    Upcast,
    /// A cantrip at party level 1, 5, 11 or 17.
    Cantrip,
}

/// Where one row sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowPlan {
    pub kind: RowKind,
    pub party_level: u8,
    /// The slot level of the cast; `None` for a cantrip.
    pub cast_level: Option<u8>,
    /// The spell level the row's control party lacks.
    pub control_spell_level: u8,
}

/// A mean difference with its 95% interval.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Estimate {
    pub mean: f64,
    pub low: f64,
    pub high: f64,
    pub fights: u32,
}

/// One panel member's paired fights in one row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberLift {
    pub id: String,
    pub shape: Shape,
    pub copies: u32,
    pub control_win_rate: f64,
    pub spell_win_rate: f64,
    pub win_lift: f64,
    pub control_casualty_rate: f64,
    pub spell_casualty_rate: f64,
    /// Spell minus control; below zero is fewer fights with a death.
    pub casualty_change: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowStatus {
    Measured,
    /// The policy never cast the spell in any fight of the row.
    NeverCast,
    NotMeasured,
}

/// The panel member a row's win lift depends on most, and the lift without it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeanOn {
    pub id: String,
    pub shape: Shape,
    pub win_lift_without: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Row {
    #[serde(flatten)]
    pub plan: RowPlan,
    pub status: RowStatus,
    /// Why the row is not measured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The control party's win rate over the row's panel fights.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_win_rate: Option<f64>,
    /// The control's win rate sits in the panel's 40 to 80% band. Only the headline control is selected into it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_in_band: Option<bool>,
    /// Change in win rate with the spell, over every panel fight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_lift: Option<Estimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub single_lift: Option<Estimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_lift: Option<Estimate>,
    /// Change in the rate of fights with a party death; below zero is better.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casualty_change: Option<Estimate>,
    /// Set on a measured row whose win lift moves by more than 0.05 without one member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leans_on: Option<LeanOn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casts: Option<u32>,
    /// Diagnostic: how many of the casts a counter cancelled. The per-cast figures still divide by every cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub countered: Option<u32>,
    /// Diagnostic: damage dealt by the casts, per cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage_per_cast: Option<f64>,
    /// Diagnostic: hit points restored by the casts, per cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub healing_per_cast: Option<f64>,
    /// Diagnostic, for a capped spell: target ids per cast, which reads below the cap when no valid extra target was left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids_per_cast: Option<f64>,
    #[serde(default)]
    pub members: Vec<MemberLift>,
    #[serde(default)]
    pub notes: Vec<String>,
    /// Place among same-level SRD spells; only a measured row of a run with a spell baseline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<Placement>,
    /// Set on a measured row whose spell was cast before every fight (ADR 0024).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_cast: Option<String>,
    /// The row fingerprint of the inputs this row was fought from (ADR 0033). A committed row without
    /// one reads as stale; a report's row never carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<baseline::Provenance>,
}

/// One stored control run (ADR 0020, ADR 0033): a panel member's control fights at one party level,
/// as the two bits a lift row reads from each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlRow {
    pub party_level: u8,
    pub control_spell_level: u8,
    pub member: String,
    pub shape: Shape,
    pub fingerprint: String,
    /// One digit per fight, in fight order: 1 for a party win, plus 2 when a party member died.
    pub outcomes: String,
}

impl ControlRow {
    pub fn key(&self) -> RowKey {
        RowKey::Control { party_level: self.party_level, control_spell_level: self.control_spell_level, member: self.member.clone(), shape: self.shape }
    }
}

/// Where an SRD spell, or the tested spell, reads against another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Above,
    LevelWith,
    Below,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leans_on: Option<LeanOn>,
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
