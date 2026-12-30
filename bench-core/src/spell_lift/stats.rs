//! The paired-difference statistics of a lift row: shape weighting, intervals and the lean check.

use super::{Estimate, FightRecord, LeanOn, Paired, INTERVAL_Z, LEAN_PULL};
use crate::spell_panel::Shape;

pub(super) fn round4(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

/// A mean of per-fight values with the variance of that mean.
#[derive(Debug, Clone, Copy)]
pub(super) struct Moments {
    pub(super) mean: f64,
    variance: f64,
    fights: usize,
}

impl Moments {
    fn of(values: &[f64]) -> Option<Self> {
        let n = values.len();
        if n == 0 {
            return None;
        }
        let mean = values.iter().sum::<f64>() / n as f64;
        let spread = if n > 1 { values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64 } else { 0.0 };
        Some(Self { mean, variance: spread / n as f64, fights: n })
    }

    /// The single-monster and group shapes at equal weight, however many fights each has. With one
    /// shape empty the other stands alone (ADR 0020).
    fn equal_shapes(single: Option<Self>, group: Option<Self>) -> Option<Self> {
        match (single, group) {
            (Some(s), Some(g)) => Some(Self { mean: (s.mean + g.mean) / 2.0, variance: (s.variance + g.variance) / 4.0, fights: s.fights + g.fights }),
            (single, group) => single.or(group),
        }
    }

    pub(super) fn estimate(self) -> Estimate {
        let half = INTERVAL_Z * self.variance.sqrt();
        Estimate { mean: round4(self.mean), low: round4(self.mean - half), high: round4(self.mean + half), fights: self.fights as u32 }
    }
}

/// Mean of `diffs` and its 95% interval.
pub fn estimate(diffs: &[f64]) -> Option<Estimate> {
    Moments::of(diffs).map(Moments::estimate)
}

pub(super) fn as_number(flag: bool) -> f64 {
    f64::from(u8::from(flag))
}

/// One value per paired fight, over the pairs of `shape`.
pub(super) fn moments(pairs: &[&Paired], shape: Shape, value: impl Fn(&FightRecord, &FightRecord) -> f64) -> Option<Moments> {
    let values: Vec<f64> = pairs.iter().filter(|p| p.shape == shape).flat_map(|p| p.control.iter().zip(&p.spell).map(|(c, s)| value(c, s))).collect();
    Moments::of(&values)
}

pub(super) fn weighted(pairs: &[&Paired], value: impl Fn(&FightRecord, &FightRecord) -> f64) -> Option<Moments> {
    Moments::equal_shapes(moments(pairs, Shape::Single, &value), moments(pairs, Shape::Group, &value))
}

pub(super) fn win_diff(control: &FightRecord, spell: &FightRecord) -> f64 {
    as_number(spell.win) - as_number(control.win)
}

/// The member whose removal moves the row's win lift furthest, when that is more than `LEAN_PULL`.
pub(super) fn leans_on(pairs: &[&Paired]) -> Option<LeanOn> {
    let full = weighted(pairs, win_diff)?.mean;
    let pull = |without: f64| (without - full).abs();
    (0..pairs.len())
        .filter_map(|out| {
            let rest: Vec<&Paired> = pairs.iter().enumerate().filter(|(i, _)| *i != out).map(|(_, p)| *p).collect();
            Some((pairs[out], weighted(&rest, win_diff)?.mean))
        })
        .min_by(|a, b| pull(b.1).total_cmp(&pull(a.1)))
        .filter(|(_, without)| pull(*without) > LEAN_PULL + 1e-9)
        .map(|(p, without)| LeanOn { id: p.member.id.clone(), shape: p.shape, win_lift_without: round4(without) })
}
