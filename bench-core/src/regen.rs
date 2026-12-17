//! One regeneration plan for the three reference tables (ADR 0033).
//!
//! A generator splits its table into units (a curve fixture, a panel level, an SRD spell), asks
//! [`Regen::fate`] whether each unit runs or is taken from the table already on disk, runs the ones
//! that must, and assembles the table from reused and fresh units in id order. Aggregates are always
//! rebuilt from the assembled units, never merged.

use std::collections::BTreeSet;

/// Whether current rows on disk are reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Run only the units whose committed rows are missing or stale.
    Incremental,
    /// Run every unit the selector admits, for a rules epoch or policy bump.
    Full,
}

/// Which units a run may touch. A unit outside the selector keeps its committed rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    All,
    /// Unit ids: a fixture id for the curve, a party level (`5`) for the panel, a spell id for the lift table.
    Only(BTreeSet<String>),
}

impl Selector {
    pub fn admits(&self, id: &str) -> bool {
        match self {
            Selector::All => true,
            Selector::Only(ids) => ids.contains(id),
        }
    }

    /// The first selected id that names no unit in `known`.
    pub fn unknown<'a>(&self, known: impl IntoIterator<Item = &'a str>) -> Option<&str> {
        let Selector::Only(ids) = self else { return None };
        let known: BTreeSet<&str> = known.into_iter().collect();
        ids.iter().map(String::as_str).find(|id| !known.contains(id))
    }
}

/// What a run does with each unit, over the table `prior` already on disk.
pub struct Regen<'a, T> {
    pub mode: Mode,
    pub selector: Selector,
    pub prior: Option<&'a T>,
}

/// What happens to one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Reuse,
    Run,
}

impl<'a, T> Regen<'a, T> {
    /// Run every unit from scratch.
    pub fn full() -> Self {
        Self { mode: Mode::Full, selector: Selector::All, prior: None }
    }

    pub fn incremental(prior: Option<&'a T>) -> Self {
        Self { mode: Mode::Incremental, selector: Selector::All, prior }
    }

    /// `--full` over a table on disk: units outside the selector still keep their rows.
    pub fn full_over(prior: Option<&'a T>) -> Self {
        Self { mode: Mode::Full, selector: Selector::All, prior }
    }

    /// The fate of unit `id`, given whether the table on disk holds it and whether that row is current.
    /// A unit with no committed row always runs, so the table stays whole.
    pub fn fate(&self, id: &str, committed: Committed) -> Fate {
        match (committed, self.selector.admits(id), self.mode) {
            (Committed::Absent, _, _) => Fate::Run,
            (_, false, _) => Fate::Reuse,
            (_, true, Mode::Full) => Fate::Run,
            (Committed::Stale, true, Mode::Incremental) => Fate::Run,
            (Committed::Current, true, Mode::Incremental) => Fate::Reuse,
        }
    }
}

/// How the table on disk stands on one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Committed {
    Absent,
    Stale,
    Current,
}

impl Committed {
    pub fn of(row: Option<bool>) -> Self {
        match row {
            None => Committed::Absent,
            Some(false) => Committed::Stale,
            Some(true) => Committed::Current,
        }
    }
}

/// What a run would do, without fighting: the units that would run and the fights they cost.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// One label per unit that would run, in run order.
    pub units: Vec<String>,
    /// Units taken from the table on disk.
    pub reused: usize,
    /// Fights the units that run would fight.
    pub fights: u64,
    /// What the count leaves out, if anything.
    pub note: Option<String>,
}

/// A table with the count of rows taken from disk and the count run.
#[derive(Debug)]
pub struct Generated<T> {
    pub table: T,
    pub reused: usize,
    pub ran: usize,
}

impl<T> Generated<T> {
    /// The line a generator prints before it writes: how many rows came from the table on disk and how many ran.
    pub fn summary(&self, what: &str) -> String {
        format!("{what}: {} rows reused from the committed table, {} ran", self.reused, self.ran)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(ids: &[&str]) -> Selector {
        Selector::Only(ids.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn incremental_runs_only_what_is_missing_or_stale() {
        let regen = Regen::<()>::incremental(None);
        assert_eq!(regen.fate("a", Committed::Current), Fate::Reuse);
        assert_eq!(regen.fate("a", Committed::Stale), Fate::Run);
        assert_eq!(regen.fate("a", Committed::Absent), Fate::Run);
    }

    #[test]
    fn full_runs_every_admitted_unit() {
        let mut regen = Regen::<()>::full_over(None);
        assert_eq!(regen.fate("a", Committed::Current), Fate::Run);
        regen.selector = only(&["b"]);
        assert_eq!(regen.fate("a", Committed::Current), Fate::Reuse);
        assert_eq!(regen.fate("b", Committed::Current), Fate::Run);
    }

    #[test]
    fn a_unit_outside_the_selector_keeps_its_rows_even_when_stale_but_a_missing_one_still_runs() {
        let mut regen = Regen::<()>::incremental(None);
        regen.selector = only(&["b"]);
        assert_eq!(regen.fate("a", Committed::Stale), Fate::Reuse);
        assert_eq!(regen.fate("a", Committed::Absent), Fate::Run);
    }
}
