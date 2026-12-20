//! `bench batch`, `bench fixture` and `bench party`.

use std::path::PathBuf;

use bench_core::{
    baseline, batch::{self, BatchError, BatchSpec}, embedded,
    config::OutputTarget,
    encounter::StandingAssumption,
    error::{CodedError, ErrorCode},
    paths,
    spell_lift, spell_panel, spell_report,
};
use serde_json::Value;

use crate::{cli::*, config, cwd, encounter_cmd::read_stat_block, ok};

pub(crate) fn batch_error(err: BatchError) -> CodedError {
    match &err {
        BatchError::Unresolved(ids) => {
            let (clauses, abilities): (Vec<&String>, Vec<&String>) = ids.iter().partition(|id| id.starts_with(batch::SPELL_PATH));
            let mut details = serde_json::json!({ "abilities": abilities });
            if !clauses.is_empty() {
                details["spell_clauses"] = serde_json::json!(clauses);
            }
            CodedError::new(ErrorCode::UnmodeledAbilityRefused, err.to_string()).with_details(details)
        }
        BatchError::Invalid(_) => CodedError::new(ErrorCode::InvalidArgument, err.to_string()),
        BatchError::NotFound(_) => CodedError::new(ErrorCode::NotFound, err.to_string()),
        BatchError::Io(_) => CodedError::new(ErrorCode::Internal, err.to_string()),
    }
}

pub(crate) fn load_party(name: &Option<String>) -> Result<(String, batch::Party), CodedError> {
    match name {
        None => Ok(("standard".to_string(), batch::standard_party().map_err(batch_error)?)),
        Some(name) => {
            let dir = paths::party_dirs(name, &cwd()?)?.into_iter().find(|d| d.is_dir()).ok_or_else(|| {
                CodedError::new(ErrorCode::NotFound, format!("party `{name}` not found in ./.bench/parties/ or ~/.bench/parties/"))
            })?;
            Ok((name.clone(), batch::load_party_dir(&dir).map_err(batch_error)?))
        }
    }
}

pub(crate) fn load_assumptions(args: &BatchArgs) -> Result<Vec<StandingAssumption>, CodedError> {
    let mut assumptions: Vec<StandingAssumption> = Vec::new();
    if let Some(file) = &args.assumptions {
        let text = std::fs::read_to_string(file)
            .map_err(|e| CodedError::new(ErrorCode::NotFound, format!("failed to read {file}: {e}")))?;
        let list: Vec<StandingAssumption> = serde_json::from_str(&text)
            .map_err(|e| CodedError::new(ErrorCode::InvalidJson, format!("{file} is not a list of {{path, value, reason}}: {e}")))?;
        assumptions.extend(list);
    }
    for item in &args.assume {
        let (path, value) = item.split_once('=').ok_or_else(|| {
            CodedError::new(ErrorCode::InvalidArgument, format!("`{item}` is not `path=value`"))
        })?;
        let value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));
        assumptions.push(StandingAssumption { path: path.to_string(), value, reason: args.assume_reason.clone() });
    }
    Ok(assumptions)
}

pub(crate) fn report_folder(args: &BatchArgs, name: &str) -> Result<PathBuf, CodedError> {
    match &args.out {
        Some(dir) => Ok(dir.clone()),
        None => {
            let output = match args.output {
                Some(Output::Home) => OutputTarget::Home,
                Some(Output::Workspace) => OutputTarget::Workspace,
                None => config()?.output,
            };
            Ok(paths::reports_dir(output, &cwd()?)?.join(name))
        }
    }
}

pub(crate) fn write_text(path: &std::path::Path, text: &str) -> Result<(), CodedError> {
    std::fs::write(path, text).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot write {}: {e}", path.display())))
}

pub(crate) fn run_lift(args: BatchArgs) -> Result<String, CodedError> {
    let invalid = |m: String| CodedError::new(ErrorCode::InvalidArgument, m);
    if args.seed.is_some() {
        return Err(invalid("--seed has no effect with --test-spell: the panel's paired seeds are fixed (ADR 0007)".into()));
    }
    if args.levels != "1-20" {
        return Err(invalid("--levels has no effect with --test-spell: each row runs at its own party level".into()));
    }
    let spell_id = args.test_spell.clone().unwrap_or_default();
    let (party_name, party) = load_party(&args.party)?;
    let homebrew = bench_core::spell::load_homebrew(&args.spell).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
    let panel = match spell_panel::embedded() {
        Some(Ok(panel)) => panel,
        Some(Err(e)) => return Err(batch_error(e)),
        None => return Err(CodedError::new(ErrorCode::NotFound, "this build embeds no spell panel; generate one with `bench baseline panel`")),
    };
    let table = bench_core::spell_baseline::embedded().transpose().map_err(batch_error)?;
    let spec = spell_lift::LiftSpec {
        baseline: table.as_ref(),
        spell_id: spell_id.clone(),
        homebrew,
        party_name,
        party: &party,
        panel: &panel,
        fights: args.fights,
        max_rounds: args.max_rounds,
        assumptions: load_assumptions(&args)?,
        lighting: args.lighting.into(),
        threads: args.threads,
        invocation: Some(batch::Invocation {
            monster: String::new(),
            party: args.party.clone(),
            assumptions_file: args.assumptions.clone(),
            assume: args.assume.clone(),
            assume_reason: (args.assume_reason != DEFAULT_ASSUME_REASON).then(|| args.assume_reason.clone()),
            spells: args.spell.clone(),
        }),
        skip_levels: vec![],
    };
    if let Some(index) = args.fight {
        let (Some(row), Some(member)) = (args.row, &args.member) else {
            return Err(invalid("--fight with --test-spell needs --row <party level> and --member <fixture id>:single or :group".into()));
        };
        let (id, shape) = match member.rsplit_once(':') {
            Some((id, "single")) => (id, spell_panel::Shape::Single),
            Some((id, "group")) => (id, spell_panel::Shape::Group),
            _ => return Err(invalid(format!("`{member}` is not `<fixture id>:single` or `<fixture id>:group`"))),
        };
        let result = spell_lift::replay_fight(&spec, row, id, shape, index).map_err(batch_error)?;
        let mut out = serde_json::to_value(&result).unwrap_or_default();
        out["replay"] = spell_lift::replay_command(&spec, row, id, shape, index).into();
        out["log"] = result.log.unwrap_or_default().into();
        return ok(out);
    }
    let controls = match &table {
        Some(table) if !args.live_control => spell_lift::ControlCache::with_stored(&table.controls),
        _ => spell_lift::ControlCache::default(),
    };
    let report = spell_lift::run_shared(&spec, &controls, true, &|done, total, label| eprintln!("[{done}/{total}] {label}")).map_err(batch_error)?;
    if let Some(line) = controls.live_summary() {
        eprintln!("{line}");
    }
    let dir = report_folder(&args, &format!("{spell_id}-lift"))?;
    let logs_dir = dir.join("logs");
    std::fs::create_dir_all(&logs_dir)
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot create {}: {e}", logs_dir.display())))?;
    let mut log_paths = Vec::new();
    for (file, text) in &report.logs {
        let path = logs_dir.join(file);
        write_text(&path, text)?;
        log_paths.push(path.display().to_string());
    }
    let mut out = serde_json::to_value(&report).unwrap_or_default();
    let report_path = dir.join("lift.json");
    write_text(&report_path, &serde_json::to_string_pretty(&out).unwrap_or_default())?;
    let text = spell_report::render_text(&report);
    let text_path = dir.join("report.txt");
    write_text(&text_path, &text)?;
    out["text"] = text.into();
    out["text_path"] = text_path.display().to_string().into();
    out["report_path"] = report_path.display().to_string().into();
    out["log_paths"] = log_paths.into();
    ok(out)
}

pub(crate) fn run_batch(args: BatchArgs) -> Result<String, CodedError> {
    if args.test_spell.is_some() {
        return run_lift(args);
    }
    let monster_arg = args.monster.clone().unwrap_or_default();
    if args.fight.is_some() && args.seed.is_none() {
        return Err(CodedError::new(ErrorCode::InvalidArgument, "--fight needs --seed"));
    }
    let monster = if std::path::Path::new(&monster_arg).is_file() || embedded::stat_block_json(&monster_arg).is_some() {
        read_stat_block(&monster_arg)?
    } else {
        return Err(CodedError::new(ErrorCode::NotFound, format!("`{monster_arg}` is neither a stat block file nor an SRD fixture id")));
    };
    let (party_name, party) = load_party(&args.party)?;
    let assumptions = load_assumptions(&args)?;
    let homebrew_spells =
        bench_core::spell::load_homebrew(&args.spell).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
    let spec = BatchSpec {
        monster,
        monster_copies: 1,
        party_name,
        party,
        levels: batch::parse_levels(&args.levels).map_err(batch_error)?,
        fights: args.fights,
        max_rounds: args.max_rounds,
        master_seed: args.seed.unwrap_or_else(rand::random),
        assumptions,
        lighting: args.lighting.into(),
        baseline: match baseline::embedded() {
            Some(Ok(b)) => Some(b),
            Some(Err(e)) => return Err(batch_error(e)),
            None => None,
        },
        invocation: Some(batch::Invocation {
            monster: monster_arg.clone(),
            party: args.party.clone(),
            assumptions_file: args.assumptions.clone(),
            assume: args.assume.clone(),
            assume_reason: (args.assume_reason != DEFAULT_ASSUME_REASON).then(|| args.assume_reason.clone()),
            spells: args.spell.clone(),
        }),
        homebrew_spells,
        pre_cast: None,
    };
    if let Some(index) = args.fight {
        let result = batch::replay_fight(&spec, index).map_err(batch_error)?;
        let mut out = serde_json::to_value(&result).unwrap_or_default();
        out["master_seed"] = spec.master_seed.into();
        out["replay"] = batch::replay_command(&spec, index).into();
        out["log"] = result.log.unwrap_or_default().into();
        return ok(out);
    }
    let report = batch::run_with_threads(&spec, args.threads).map_err(batch_error)?;
    let dir = report_folder(&args, &format!("{}-seed-{}", spec.monster.id, spec.master_seed))?;
    let logs_dir = dir.join("logs");
    std::fs::create_dir_all(&logs_dir)
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot create {}: {e}", logs_dir.display())))?;
    let write = |path: &std::path::Path, text: &str| {
        std::fs::write(path, text).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot write {}: {e}", path.display())))
    };
    let report_path = dir.join("report.html");
    write(&report_path, &report.html)?;
    let mut log_paths = Vec::new();
    for (file, text) in &report.logs {
        let path = logs_dir.join(file);
        write(&path, text)?;
        log_paths.push(path.display().to_string());
    }
    let mut out = serde_json::to_value(&report.summary).unwrap_or_default();
    out["report_path"] = report_path.display().to_string().into();
    out["log_paths"] = log_paths.into();
    ok(out)
}

pub(crate) fn run_fixture(action: FixtureAction) -> Result<String, CodedError> {
    match action {
        FixtureAction::List => {
            let rows = baseline::embedded_fixtures()
                .map_err(batch_error)?
                .into_iter()
                .map(|b| serde_json::json!({ "id": b.id, "name": b.name, "challenge_rating": b.challenge_rating }))
                .collect::<Vec<_>>();
            ok(serde_json::json!({ "count": rows.len(), "fixtures": rows }))
        }
        FixtureAction::Show { id } => {
            let text = embedded::fixture_json(&id)
                .ok_or_else(|| CodedError::new(ErrorCode::NotFound, format!("`{id}` is not an embedded fixture; try `bench fixture list`")))?;
            ok(serde_json::from_str::<Value>(text)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("embedded fixture `{id}` is invalid: {e}")))?)
        }
    }
}

pub(crate) fn run_party(action: PartyAction) -> Result<String, CodedError> {
    let PartyAction::Show { level } = action;
    let party = batch::standard_party().map_err(batch_error)?;
    match level {
        Some(level) => {
            let members = party.get(&level).ok_or_else(|| CodedError::new(ErrorCode::NotFound, format!("no standard party members at level {level}")))?;
            ok(serde_json::json!({ "party": "standard", "level": level, "members": members }))
        }
        None => ok(serde_json::json!({ "party": "standard", "levels": party })),
    }
}
