//! `bench baseline generate` and `bench baseline panel`: the three reference-table generators.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use bench_core::{
    baseline, batch::{self, BatchError},
    error::{CodedError, ErrorCode},
    journal::{self, Journal},
    regen::{Generated, Plan, Regen, Selector},
    spell_lift::{self, generate as spell_generate, table as spell_baseline}, spell_panel,
};
use clap::Args;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{batch_cmd::batch_error, ok, reference_cmd::{checkout_default, write_reference}};

/// Fights at or below this count run in a debug build without `--allow-debug`.
const DEBUG_FIGHTS_LIMIT: u32 = 5;

/// What one generator run takes besides its output and fight settings.
#[derive(Args)]
pub struct Run {
    /// Run every row again instead of reusing the current rows already in `--out`. For a rules epoch or policy change. On the spell panel, a run of every level also picks the members afresh, as `--repick` does.
    #[arg(long)]
    full: bool,
    /// Ignore the row journal beside `--out` and start clean. Without it a rerun reuses the rows already journaled.
    #[arg(long)]
    discard_journal: bool,
    /// Run a debug build at more than 5 fights; it is about 9x slower than release. Tests use it.
    #[arg(long)]
    allow_debug: bool,
    /// Print the rows that would run and their fight count, and run nothing.
    #[arg(long)]
    dry_run: bool,
    /// Only these fixtures (the curve). The other rows in `--out` are kept.
    #[arg(long, num_args = 1.., value_name = "ID")]
    fixture: Vec<String>,
    /// Only these SRD spells (with `--spells`). The other rows in `--out` are kept.
    #[arg(long, num_args = 1.., value_name = "ID")]
    spell: Vec<String>,
    /// Only these party levels (the spell panel). The other levels in `--out` are kept.
    #[arg(long, num_args = 1.., value_name = "N")]
    level: Vec<u8>,
}

impl Run {
    /// The selector from the one flag that names this table's units; any other selector flag is an error.
    fn selector(&self, own: &str) -> Result<Selector, CodedError> {
        let flags = [("--fixture", self.fixture.clone()), ("--spell", self.spell.clone()), ("--level", self.level.iter().map(u8::to_string).collect())];
        if let Some((flag, _)) = flags.iter().find(|(flag, ids)| *flag != own && !ids.is_empty()) {
            return Err(CodedError::new(ErrorCode::InvalidArgument, format!("{flag} does not select anything here: this table takes {own}")));
        }
        let ids: BTreeSet<String> = flags.into_iter().find(|(flag, _)| *flag == own).map(|(_, ids)| ids.into_iter().collect()).unwrap_or_default();
        Ok(if ids.is_empty() { Selector::All } else { Selector::Only(ids) })
    }

    /// The table already at `out`, whose rows the run keeps or builds on. A plain `--full` run starts over.
    fn prior<T: DeserializeOwned>(&self, out: &Path, what: &str, selector: &Selector) -> Result<Option<T>, CodedError> {
        let starts_over = self.full && *selector == Selector::All;
        read_prior(out, what, starts_over)
    }

    fn regen<'a, T>(&self, selector: Selector, prior: Option<&'a T>) -> Regen<'a, T> {
        let regen = match (self.full, &selector) {
            (true, Selector::All) => return Regen::full(),
            (true, _) => Regen::full_over(prior),
            (false, _) => Regen::incremental(prior),
        };
        Regen { selector, ..regen }
    }
}

pub fn panel(out: Option<PathBuf>, fights: u32, seed: u64, threads: usize, repick: bool, run: Run, party: &batch::Party) -> Result<String, CodedError> {
    let out = checkout_default(out, "spell-panel.json")?;
    refuse_debug_build(run.allow_debug || run.dry_run, fights)?;
    let selector = run.selector("--level")?;
    let spec = spell_panel::GenerateSpec {
        fixtures: baseline::embedded_fixtures().map_err(batch_error)?,
        party_name: "standard".into(),
        party,
        levels: spell_panel::PANEL_LEVELS.to_vec(),
        base_seed: seed,
        fights,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        threads,
        repick,
    };
    let prior = run.prior::<spell_panel::SpellPanel>(&out, "spell panel", &selector)?;
    let regen = run.regen(selector, prior.as_ref());
    if run.dry_run {
        return dry_run(&out, &spell_panel::plan(&spec, &regen).map_err(batch_error)?);
    }
    let (panel, committed, journal) = journaled(&out, "spell panel", spec.journal_digest().map_err(batch_error)?, run.discard_journal, |journal| spell_panel::generate(&spec, &regen, &progress_line, Some(journal)))?;
    let count = |f: fn(&spell_panel::PanelLevel) -> usize| panel.levels.iter().map(f).collect::<Vec<_>>();
    ok(serde_json::json!({
        "path": out.display().to_string(),
        "fingerprint": panel.fingerprint,
        "levels": panel.levels.iter().map(|l| l.party_level).collect::<Vec<_>>(),
        "single": count(|l| l.single.len()),
        "group": count(|l| l.group.len()),
        "no_spellcasting_fixture": panel.levels.iter().filter(|l| l.spellcasting_fixture.is_none()).map(|l| l.party_level).collect::<Vec<_>>(),
        "excluded": panel.excluded,
        "inputs": panel.inputs,
        "journal": journal,
        "committed": committed,
    }))
}

pub fn spells(out: Option<PathBuf>, panel: Option<PathBuf>, fights: u32, seed: Option<u64>, threads: usize, run: Run, party: &batch::Party) -> Result<String, CodedError> {
    if seed.is_some() {
        return Err(CodedError::new(ErrorCode::InvalidArgument, "--seed has no effect with --spells: the panel's seeds are fixed"));
    }
    let out = checkout_default(out, "spell-lift.json")?;
    let panel = crate::reference_cmd::read_panel(&checkout_default(panel, "spell-panel.json")?)?;
    refuse_debug_build(run.allow_debug || run.dry_run, fights)?;
    let selector = run.selector("--spell")?;
    let spec = spell_generate::GenerateSpec {
        party_name: "standard".into(),
        party,
        panel: &panel,
        fights,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        threads,
        only: vec![],
    };
    let prior = run.prior::<spell_baseline::SpellBaseline>(&out, "spell baseline", &selector)?;
    let regen = run.regen(selector, prior.as_ref());
    if run.dry_run {
        return dry_run(&out, &spell_generate::plan(&spec, &regen).map_err(batch_error)?);
    }
    let digest = spec.journal_digest().map_err(batch_error)?;
    let (table, committed, journal) = journaled(&out, "spell baseline", digest, run.discard_journal, |journal| spell_generate::generate(&spec, &regen, &progress_line, Some(journal)))?;
    let rows = |status: spell_lift::RowStatus| table.spells.iter().flat_map(|s| &s.rows).filter(|r| r.status == status).count();
    ok(serde_json::json!({
        "path": out.display().to_string(),
        "spells": table.spells.len(),
        "rows": table.spells.iter().map(|s| s.rows.len()).sum::<usize>(),
        "measured": rows(spell_lift::RowStatus::Measured),
        "never_cast": rows(spell_lift::RowStatus::NeverCast),
        "not_measured": rows(spell_lift::RowStatus::NotMeasured),
        "left_out_panel_levels": table.left_out,
        "journal": journal,
        "committed": committed,
    }))
}

pub fn curve(out: Option<PathBuf>, fights: u32, seed: Option<u64>, threads: usize, run: Run, party: &batch::Party) -> Result<String, CodedError> {
    let out = checkout_default(out, "curve.json")?;
    refuse_debug_build(run.allow_debug || run.dry_run, fights)?;
    let selector = run.selector("--fixture")?;
    let spec = baseline::GenerateSpec {
        fixtures: baseline::embedded_fixtures().map_err(batch_error)?,
        party_name: "standard".into(),
        party,
        base_seed: seed.unwrap_or(baseline::DEFAULT_BASE_SEED),
        fights,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        threads,
    };
    let prior = run.prior::<baseline::Baseline>(&out, "curve", &selector)?;
    let regen = run.regen(selector, prior.as_ref());
    if run.dry_run {
        return dry_run(&out, &baseline::plan(&spec, &regen).map_err(batch_error)?);
    }
    let (curve, committed, journal) = journaled(&out, "curve", spec.journal_digest().map_err(batch_error)?, run.discard_journal, |journal| baseline::generate(&spec, &regen, &progress_line, Some(journal)))?;
    ok(serde_json::json!({
        "path": out.display().to_string(),
        "fixtures": curve.fixtures.len(),
        "excluded": curve.excluded,
        "cells": curve.cells.len(),
        "thin_cells": curve.cells.iter().filter(|c| c.thin).count(),
        "inputs": curve.inputs,
        "journal": journal,
        "committed": committed,
    }))
}

fn dry_run(out: &Path, plan: &Plan) -> Result<String, CodedError> {
    ok(serde_json::json!({
        "dry_run": true,
        "path": out.display().to_string(),
        "would_run": plan.units,
        "units": plan.units.len(),
        "reused": plan.reused,
        "fights": plan.fights,
        "note": plan.note,
    }))
}

/// The table already at `out`, whose current rows an incremental run keeps. `None` when `starts_over` or on a first run.
fn read_prior<T: DeserializeOwned>(out: &Path, what: &str, starts_over: bool) -> Result<Option<T>, CodedError> {
    if starts_over {
        return Ok(None);
    }
    let text = match std::fs::read_to_string(out) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(CodedError::new(ErrorCode::Internal, format!("cannot read the {what} {}: {e}; pass --full to ignore it", out.display()))),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| CodedError::new(ErrorCode::InvalidArgument, format!("cannot reuse rows from the {what} {}: {e}; pass --full to regenerate it from scratch", out.display())))
}

fn open_journal(out: &Path, digest: String, discard: bool) -> Result<Journal, CodedError> {
    let journal = Journal::open(out, digest, discard).map_err(batch_error)?;
    if journal.found() + journal.ignored() > 0 {
        eprintln!("journal {}: {} rows found, {} ignored", journal::journal_path(out).display(), journal.found(), journal.ignored());
    }
    Ok(journal)
}

/// Open the journal, run `generate` against it, write the table into place, then delete the journal.
/// Returns the table, the `committed` counts and the `journal` counts for the run's JSON.
fn journaled<T: Serialize>(out: &Path, what: &str, digest: String, discard: bool, generate: impl FnOnce(&Journal) -> Result<Generated<T>, BatchError>) -> Result<(T, Value, Value), CodedError> {
    let journal = open_journal(out, digest, discard)?;
    let generated = generate(&journal).map_err(batch_error)?;
    eprintln!("{}", generated.summary(what));
    let committed = serde_json::json!({ "reused": generated.reused, "ran": generated.ran });
    write_reference(out, &generated.table, what)?;
    let journal = finish_journal(journal)?;
    Ok((generated.table, committed, journal))
}

/// Delete the journal once the table is renamed into place, and report what it saved.
fn finish_journal(journal: Journal) -> Result<Value, CodedError> {
    let (reused, ran) = journal.counts();
    eprintln!("{reused} rows reused from the journal, {ran} ran");
    journal.finish().map_err(batch_error)?;
    Ok(serde_json::json!({ "reused": reused, "ran": ran }))
}

/// Refuses a generator run in a debug build that would take hours: more than [`DEBUG_FIGHTS_LIMIT`] fights without `allow_debug`.
/// Every generator calls this before it starts fighting.
pub(crate) fn refuse_debug_build(allow_debug: bool, fights: u32) -> Result<(), CodedError> {
    if !cfg!(debug_assertions) || allow_debug || fights <= DEBUG_FIGHTS_LIMIT {
        return Ok(());
    }
    Err(CodedError::new(
        ErrorCode::InvalidArgument,
        format!("this is a debug build, about 9x slower than release: start the run with scripts/regen.sh, or use target/release/bench; pass --allow-debug or --fights {DEBUG_FIGHTS_LIMIT} or fewer to run it anyway"),
    ))
}

/// One progress line on stderr, led by the UTC time so a log shows how long each step took.
pub(crate) fn progress_line(done: usize, total: usize, label: &str) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    eprintln!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z [{done}/{total}] {label}", rem / 3_600, rem % 3_600 / 60, rem % 60);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_debug_build_refuses_more_than_five_fights_unless_allowed() {
        assert!(refuse_debug_build(true, batch::DEFAULT_FIGHTS).is_ok());
        assert!(refuse_debug_build(false, DEBUG_FIGHTS_LIMIT).is_ok());
        assert_eq!(refuse_debug_build(false, DEBUG_FIGHTS_LIMIT + 1).is_err(), cfg!(debug_assertions));
    }
}
