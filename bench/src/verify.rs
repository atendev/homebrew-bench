//! `bench baseline verify`: re-simulate committed rows and demand bit equality (ticket 015).

use std::path::PathBuf;

use bench_core::{
    baseline,
    error::{CodedError, ErrorCode},
    spell_lift::table as spell_baseline, spell_panel,
    verify::{self, Pick, Table, Tables},
};
use clap::{Args, ValueEnum};
use serde_json::{json, Value};

use crate::{batch_cmd::batch_error, ok, reference_cmd::{checkout_default, default_threads}};
use crate::generate::{progress_line, refuse_debug_build};

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum TableArg {
    Curve,
    Panel,
    Spells,
}

#[derive(Args)]
pub(crate) struct VerifyArgs {
    /// Re-simulate this many random rows of each table.
    #[arg(long, required_unless_present = "rows", conflicts_with = "rows")]
    sample: Option<usize>,
    /// Re-simulate these rows, written as a status line names them: `curve ogre level 3`, `panel ogre single level 3`, `lift fireball at level 5 for party level 9`. Comma separated or repeated.
    #[arg(long, value_delimiter = ',')]
    rows: Vec<String>,
    /// Picks the same sample every time; defaults to the clock and is printed so a failing run can be repeated.
    #[arg(long)]
    seed: Option<u64>,
    /// Sample one table only.
    #[arg(long, value_enum)]
    table: Option<TableArg>,
    /// Read `curve.json`, `spell-panel.json` and `spell-lift.json` from this folder; defaults to `data/baseline` in the checkout the current directory is in.
    #[arg(long)]
    tables: Option<PathBuf>,
    /// Print the rows and the fights they would run, then stop.
    #[arg(long)]
    dry_run: bool,
    /// Worker threads; defaults to 4, or the core count if lower.
    #[arg(long, default_value_t = default_threads())]
    threads: usize,
    /// Run a debug build at more than 5 fights per row; it is about 9x slower than release.
    #[arg(long)]
    allow_debug: bool,
}

fn read<T: serde::de::DeserializeOwned>(dir: &Option<PathBuf>, file: &str) -> Result<T, CodedError> {
    let path = checkout_default(dir.as_ref().map(|d| d.join(file)), file)?;
    let text = std::fs::read_to_string(&path).map_err(|e| CodedError::new(ErrorCode::NotFound, format!("cannot read {}: {e}", path.display())))?;
    serde_json::from_str(&text).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, format!("{} is invalid: {e}", path.display())))
}

fn listing(picks: &[Pick]) -> Vec<Value> {
    picks.iter().map(|p| json!({ "row": p.key.to_string(), "fights": p.fights, "simulated": p.simulated })).collect()
}

pub(crate) fn run(args: VerifyArgs) -> Result<String, CodedError> {
    let keys = args.rows.iter().map(|r| verify::parse_key(r)).collect::<Result<Vec<_>, _>>().map_err(batch_error)?;
    let which: Vec<Table> = match args.table {
        None if args.sample.is_none() => Table::ALL.into_iter().filter(|t| keys.iter().any(|k| Table::of(k) == Some(*t))).collect(),
        None => Table::ALL.to_vec(),
        Some(TableArg::Curve) => vec![Table::Curve],
        Some(TableArg::Panel) => vec![Table::Panel],
        Some(TableArg::Spells) => vec![Table::Spells],
    };
    let curve: Option<baseline::Baseline> = which.contains(&Table::Curve).then(|| read(&args.tables, "curve.json")).transpose()?;
    let panel: Option<spell_panel::SpellPanel> = which.iter().any(|t| *t != Table::Curve).then(|| read(&args.tables, "spell-panel.json")).transpose()?;
    let lift: Option<spell_baseline::SpellBaseline> = which.contains(&Table::Spells).then(|| read(&args.tables, "spell-lift.json")).transpose()?;
    let tables = Tables { curve: curve.as_ref(), panel: panel.as_ref(), lift: lift.as_ref() };
    let seed = args.seed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
    let picks = match args.sample {
        Some(n) => verify::sample(&tables, &which, n, seed),
        None => verify::named(&tables, &keys).map_err(batch_error)?,
    };
    let simulated: u64 = picks.iter().map(|p| p.simulated).sum();
    if args.dry_run {
        return ok(json!({ "dry_run": true, "seed": seed, "rows": listing(&picks), "total_rows": picks.len(), "total_fights": simulated }));
    }
    refuse_debug_build(args.allow_debug, picks.iter().map(|p| p.fights).max().unwrap_or(0))?;
    let outcome = verify::run(&tables, &picks, args.threads, &progress_line).map_err(batch_error)?;
    if outcome.moved.is_empty() {
        return ok(json!({ "verified": outcome.checked, "seed": seed, "total_fights": simulated }));
    }
    let names: Vec<String> = outcome.moved.iter().map(|m| format!("{} ({})", m.row, m.moved.join("; "))).collect();
    let message = format!(
        "{} of {} rows did not reproduce: {}. A moved row means the engine's behavior changed without a rules epoch bump, a fingerprint misses an input the row depends on, or the engine is nondeterministic. Do not edit the table by hand: bump the epoch or regenerate the row, and keep this run as evidence if it is nondeterminism.",
        outcome.moved.len(),
        outcome.checked,
        names.join(", ")
    );
    Err(CodedError::new(ErrorCode::Internal, message).with_details(json!({ "seed": seed, "checked": outcome.checked, "moved": outcome.moved })))
}
