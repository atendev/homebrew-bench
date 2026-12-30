//! `bench baseline`: the reference-table status, stamp and generator commands.

use std::path::PathBuf;

use bench_core::{
    baseline, batch::{self, BatchError},
    error::{CodedError, ErrorCode},
    journal,
    spell::SpellEffect,
    spell_lift::table as spell_baseline, spell_panel,
    stat_block::StatBlock,
};
use serde::Serialize;
use serde_json::Value;

use crate::{batch_cmd::batch_error, cli::*, generate, ok, verify};

pub(crate) fn write_reference<T: Serialize>(out: &std::path::Path, value: &T, what: &str) -> Result<(), CodedError> {
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| batch_error(BatchError::Io(format!("cannot create {}: {e}", dir.display()))))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot serialize the {what}: {e}")))?;
    journal::write_atomic(out, (text + "\n").as_bytes()).map_err(batch_error)
}

/// Four workers, or every core on a smaller machine.
pub(crate) fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from).min(4)
}

pub(crate) fn run_baseline(action: BaselineAction) -> Result<String, CodedError> {
    let party = batch::standard_party().map_err(|e| batch_error(e.into()))?;
    let current = baseline::fingerprints_for(&party, &Default::default()).map_err(batch_error)?;
    let check = matches!(action, BaselineAction::Check(_));
    match action {
        BaselineAction::Status(StatusArgs { spells, tables }) | BaselineAction::Check(StatusArgs { spells, tables }) => {
            let tables = tables.as_deref();
            let spell_baseline = spells.then(|| spell_baseline_status(&party, tables)).transpose()?;
            let panel = match table_source("spell-panel.json", tables, spell_panel::embedded) {
                None => PanelStatus { reasons: vec!["no spell panel was embedded at build time".into()], ..PanelStatus::default() },
                Some(loaded) => {
                    let loaded = loaded.map_err(batch_error)?;
                    let mut reasons = loaded.stale_reasons(&current);
                    reasons.extend(spell_baseline::stale_panel_levels(&loaded, &party).map_err(batch_error)?.into_iter().map(|(level, why)| format!("party level {level}: {why}")));
                    PanelStatus {
                        embedded: true,
                        current: reasons.is_empty(),
                        reasons,
                        fingerprint: Some(loaded.fingerprint),
                        levels: Some(loaded.levels.iter().map(|l| l.party_level).collect()),
                    }
                }
            };
            let Some(loaded) = table_source("curve.json", tables, baseline::embedded) else {
                let status = CurveStatus { reasons: vec!["no baseline was embedded at build time".into()], spell_panel: panel, spell_baseline, ..CurveStatus::default() };
                return status_outcome(check, &status);
            };
            let loaded = loaded.map_err(batch_error)?;
            let now = baseline::current_curve().map_err(batch_error)?;
            let rows = loaded.row_status(now, None);
            let status = CurveStatus {
                embedded: true,
                current: rows.stale.is_empty(),
                reasons: rows.summary("committed").into_iter().collect(),
                fights_per_cell: Some(loaded.fights_per_cell),
                fixtures: Some(loaded.fixtures.len()),
                excluded: Some(&loaded.excluded),
                cells: Some(loaded.cells.len()),
                rows: Some(RowCounts { total: rows.total, stale: rows.stale.len() }),
                stale_rows: &rows.stale,
                committed: Some(&loaded.inputs),
                computed_now: Some(now.inputs()),
                spell_panel: panel,
                spell_baseline,
            };
            status_outcome(check, &status)
        }
        BaselineAction::Verify(args) => verify::run(args),
        BaselineAction::StampCurve { old_effects, curve, adopted_from, engine_version, rules_epoch } => stamp_curve(&party, &old_effects, &curve, &adopted_from, &engine_version, rules_epoch),
        BaselineAction::Panel { out, fights, seed, threads, repick, run } => generate::panel(out, fights, seed, threads, repick, run, &party),
        BaselineAction::Generate { out, spells: true, panel, fights, seed, threads, run } => generate::spells(out, panel, fights, seed, threads, run, &party),
        BaselineAction::Generate { out, spells: false, panel: None, fights, seed, threads, run } => generate::curve(out, fights, seed, threads, run, &party),
        BaselineAction::Generate { spells: false, panel: Some(_), .. } => {
            Err(CodedError::new(ErrorCode::InvalidArgument, "--panel has no effect without --spells: the curve does not read the spell panel"))
        }
        BaselineAction::StampSpells { panel, lift, because, panel_file, lift_file } => {
            let lines = spell_baseline::stamp_files(&panel_file, &lift_file, panel, &lift, &because, &party).map_err(batch_error)?;
            Ok(lines.join("\n"))
        }
    }
}

/// `given`, or `data/baseline/<file>` in the checkout the current directory is in. Outside a checkout it
/// is an error that names the path it looked for, so a generator never writes `data/baseline/` into an unrelated folder.
pub(crate) fn checkout_default(given: Option<PathBuf>, file: &str) -> Result<PathBuf, CodedError> {
    if let Some(path) = given {
        return Ok(path);
    }
    let cwd = std::env::current_dir().map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot read the current directory: {e}")))?;
    let found = cwd.ancestors().map(|dir| dir.join("data/baseline")).find(|dir| dir.is_dir());
    match found {
        Some(dir) => Ok(dir.join(file)),
        None => Err(CodedError::new(
            ErrorCode::NotFound,
            format!("not inside a homebrew-bench checkout: expected {}; pass an explicit path or run from the checkout", cwd.join("data/baseline").join(file).display()),
        )),
    }
}

pub(crate) fn read_panel(path: &std::path::Path) -> Result<spell_panel::SpellPanel, CodedError> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::NotFound { ErrorCode::NotFound } else { ErrorCode::Internal };
        CodedError::new(code, format!("cannot read the spell panel {}: {e}; generate one with `bench baseline panel`", path.display()))
    })?;
    serde_json::from_str(&text).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, format!("spell panel {} is invalid: {e}", path.display())))
}

/// One committed table: `file` in `tables` when given, otherwise the copy embedded in this binary.
pub(crate) fn table_source<T: serde::de::DeserializeOwned>(
    file: &str,
    tables: Option<&std::path::Path>,
    embedded: fn() -> Option<Result<T, BatchError>>,
) -> Option<Result<T, BatchError>> {
    let Some(dir) = tables else { return embedded() };
    let path = dir.join(file);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => return Some(Err(BatchError::Invalid(format!("cannot read {}: {e}", path.display())))),
    };
    Some(serde_json::from_str(&text).map_err(|e| BatchError::Invalid(format!("{} is invalid: {e}", path.display()))))
}

/// The spell lift table, row by row, against the inputs this binary would generate each row from now.
pub(crate) fn spell_baseline_status(party: &batch::Party, tables: Option<&std::path::Path>) -> Result<SpellStatus, CodedError> {
    let Some(panel) = table_source("spell-panel.json", tables, spell_panel::embedded) else {
        return Ok(SpellStatus {
            reasons: vec!["no spell panel was embedded at build time, so there is nothing to compute the spell baseline from".into()],
            ..SpellStatus::default()
        });
    };
    let panel = panel.map_err(batch_error)?;
    let Some(table) = table_source("spell-lift.json", tables, spell_baseline::embedded) else {
        return Ok(SpellStatus { reasons: vec!["no spell baseline was embedded at build time".into()], ..SpellStatus::default() });
    };
    let table = table.map_err(batch_error)?;
    let rows = spell_baseline::table_status(&table, party, &panel).map_err(batch_error)?;
    Ok(SpellStatus {
        embedded: true,
        current: rows.stale.is_empty(),
        reasons: rows.summary("committed").into_iter().collect(),
        fights_per_member: Some(table.fights_per_member),
        spells: Some(table.spells.len()),
        rows: Some(RowCounts { total: rows.total, stale: rows.stale.len() }),
        stale_rows: rows.stale,
    })
}

/// `status` prints the report. `check` prints it too while every table is current, and fails with it as the error details once one is not.
pub(crate) fn status_outcome(check: bool, status: &CurveStatus) -> Result<String, CodedError> {
    let report = to_value(status)?;
    let stale: Vec<&str> = [
        ("curve", status.current),
        ("spell panel", status.spell_panel.current),
        ("spell baseline", status.spell_baseline.as_ref().is_none_or(|s| s.current)),
    ]
    .into_iter()
    .filter_map(|(table, current)| (!current).then_some(table))
    .collect();
    if !check || stale.is_empty() {
        return ok(report);
    }
    let message = format!("stale rows in the {}: regenerate them with the incremental `bench baseline generate` (or `panel`), never by editing stamps", stale.join(", "));
    Err(CodedError::new(ErrorCode::StaleBaseline, message).with_details(report))
}

pub(crate) fn to_value(status: &impl Serialize) -> Result<Value, CodedError> {
    serde_json::to_value(status).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot serialize the status: {e}")))
}

#[derive(Default, Serialize)]
pub(crate) struct PanelStatus {
    embedded: bool,
    current: bool,
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    levels: Option<Vec<u8>>,
}

#[derive(Default, Serialize)]
pub(crate) struct SpellStatus {
    embedded: bool,
    current: bool,
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fights_per_member: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spells: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rows: Option<RowCounts>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stale_rows: Vec<spell_baseline::StaleSpellRow>,
}

#[derive(Serialize)]
pub(crate) struct RowCounts {
    total: usize,
    stale: usize,
}

/// `bench baseline status`: the curve row by row, the spell panel and spell table by file.
#[derive(Default, Serialize)]
pub(crate) struct CurveStatus<'a> {
    embedded: bool,
    current: bool,
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fights_per_cell: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fixtures: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    excluded: Option<&'a [baseline::Excluded]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cells: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rows: Option<RowCounts>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    stale_rows: &'a [baseline::StaleRow],
    #[serde(skip_serializing_if = "Option::is_none")]
    committed: Option<&'a baseline::CurveInputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    computed_now: Option<&'a baseline::CurveInputs>,
    spell_panel: PanelStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    spell_baseline: Option<SpellStatus>,
}

/// Adopt a legacy curve under the row fingerprints (ADR 0033, scope change). A row is adopted only when
/// the effects entries it can reach are the same under the old effects file and the current one.
pub(crate) fn stamp_curve(party: &batch::Party, old_effects: &std::path::Path, curve: &std::path::Path, adopted_from: &str, engine_version: &str, rules_epoch: u32) -> Result<String, CodedError> {
    let internal = |what: String| CodedError::new(ErrorCode::Internal, what);
    let read = |path: &std::path::Path| -> Result<Value, CodedError> {
        let text = std::fs::read_to_string(path).map_err(|e| internal(format!("cannot read {}: {e}", path.display())))?;
        serde_json::from_str(&text).map_err(|e| internal(format!("{} is not json: {e}", path.display())))
    };
    let old_spells: Vec<SpellEffect> = read(old_effects)?
        .as_object()
        .ok_or_else(|| internal("the old effects file is not an object".into()))?
        .iter()
        .map(|(id, entry)| SpellEffect::parse(entry.clone()).map_err(|e| internal(format!("old spell {id}: {e}"))))
        .collect::<Result<_, _>>()?;
    let mut legacy = read(curve)?;
    let fixtures = baseline::embedded_fixtures().map_err(batch_error)?;
    let constants = Default::default();
    let base_seed = legacy["base_seed"].as_u64().ok_or_else(|| internal("the curve has no base_seed".into()))?;
    let fights = legacy["fights_per_cell"].as_u64().ok_or_else(|| internal("the curve has no fights_per_cell".into()))? as u32;
    let max_rounds = legacy["max_rounds"].as_u64().ok_or_else(|| internal("the curve has no max_rounds".into()))? as u32;
    let current_spells = baseline::embedded_spells().map_err(batch_error)?;
    let now = baseline::CurveNow::new(&fixtures, party, &current_spells, &constants, base_seed, fights, max_rounds);
    let before = baseline::CurveNow::at_epoch(rules_epoch, &fixtures, party, &old_spells, &constants, base_seed, fights, max_rounds);
    let by_id: std::collections::BTreeMap<&str, &StatBlock> = fixtures.iter().map(|b| (b.id.as_str(), b)).collect();
    let mut exposed = Vec::new();
    for row in legacy["fixtures"].as_array_mut().ok_or_else(|| internal("the curve has no fixtures".into()))? {
        let id = row["id"].as_str().ok_or_else(|| internal("a curve row has no id".into()))?.to_string();
        let block = by_id.get(id.as_str()).ok_or_else(|| internal(format!("fixture `{id}` is no longer embedded; regenerate it")))?;
        row["fixture"] = Value::String(baseline::hash_json(block));
        for cell in row["cells"].as_array_mut().ok_or_else(|| internal(format!("row `{id}` has no cells")))? {
            let level = cell["level"].as_u64().ok_or_else(|| internal(format!("a cell of `{id}` has no level")))? as u8;
            let (then, current) = (before.fingerprint(&id, level).map_err(batch_error)?, now.fingerprint(&id, level).map_err(batch_error)?);
            if then != current {
                exposed.push(format!("{id} level {level}"));
            }
            cell["fingerprint"] = Value::String(current);
            cell["provenance"] = Value::String("adopted".into());
            cell["inputs"] = serde_json::to_value(now.cell_inputs(&id, level).map_err(batch_error)?).map_err(|e| internal(e.to_string()))?;
        }
    }
    if !exposed.is_empty() {
        return Err(internal(format!("{} rows are exposed to a change since the curve was fought and must be regenerated, not adopted: {}{}", exposed.len(), exposed.iter().take(10).cloned().collect::<Vec<_>>().join(", "), if exposed.len() > 10 { ", and others" } else { "" })));
    }
    let inputs = baseline::CurveInputs { engine_version: engine_version.into(), adopted_from: Some(adopted_from.into()), ..now.inputs().clone() };
    let fixtures: Vec<baseline::FixtureRow> = serde_json::from_value(legacy["fixtures"].take()).map_err(|e| internal(format!("the stamped rows do not parse: {e}")))?;
    let excluded = serde_json::from_value(legacy["excluded"].take()).map_err(|e| internal(format!("excluded does not parse: {e}")))?;
    let party_name = legacy["party"].as_str().unwrap_or("standard").to_string();
    let stamped = baseline::Baseline::assemble(base_seed, fights, max_rounds, party_name, inputs, excluded, fixtures);
    let unchanged = serde_json::to_value(&stamped.cells).ok() == Some(legacy["cells"].take());
    if !unchanged {
        return Err(internal("the pooled cells rebuilt from the rows differ from the legacy file's; nothing written".into()));
    }
    write_reference(curve, &stamped, "curve")?;
    ok(serde_json::json!({ "path": curve.display().to_string(), "rows": stamped.fixtures.iter().map(|f| f.cells.len()).sum::<usize>(), "adopted": stamped.fixtures.len() }))
}
