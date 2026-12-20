//! `bench schema` and `bench help --json`.

use bench_core::{
    embedded,
    error::{CodedError, ErrorCode},
    schema::schema_json,
    stat_block::StatBlock,
    spell::SpellEffect,
    ENGINE_VERSION,
};
use clap::CommandFactory;
use serde_json::Value;

use crate::{cli::*, encounter_cmd::read_stat_block, ok};

pub(crate) fn run_schema(action: SchemaAction) -> Result<String, CodedError> {
    let data: Value = match action {
        SchemaAction::Monster => {
            let schema = schema_json::<StatBlock>()
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to generate monster schema: {e:#}")))?;
            serde_json::from_str(&schema)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("generated schema is not valid json: {e}")))?
        }
        SchemaAction::Spell => {
            let schema = schema_json::<SpellEffect>()
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to generate spell schema: {e:#}")))?;
            serde_json::from_str(&schema)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("generated schema is not valid json: {e}")))?
        }
        SchemaAction::Validate { path, spell } => {
            let block = read_stat_block(&path)?;
            let homebrew = bench_core::spell::load_homebrew(&spell)
                .map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
            let book = bench_core::spell::SpellBook::new(&homebrew)
                .map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
            bench_core::stat_block::check_block_casts(&block, &book)
                .map_err(|e| CodedError::new(ErrorCode::SchemaValidationFailed, format!("{path}: {e}")))?;
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => Some(text),
                Err(_) => embedded::stat_block_json(&path).map(str::to_string),
            };
            let value: Value = text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let mut warnings = bench_core::stat_block::bearer_warnings(&value);
            warnings.extend(bench_core::engine::missing_spells(&block, &book).into_iter().map(|id| {
                format!("Spell `{id}` is in neither the SRD nor a --spell file, so a cast of it is an unmodeled ability.")
            }));
            if warnings.is_empty() {
                serde_json::json!({"valid": true, "path": path})
            } else {
                serde_json::json!({"valid": true, "path": path, "warnings": warnings})
            }
        }
    };
    ok(data)
}

/// Machine-readable catalog built from the clap definitions, so it cannot
/// drift from the commands the binary accepts.
pub(crate) fn command_catalog() -> Value {
    fn describe(cmd: &clap::Command) -> Value {
        let args: Vec<Value> = cmd
            .get_arguments()
            .filter(|a| !a.is_hide_set() && !matches!(a.get_id().as_str(), "help" | "version"))
            .map(|a| {
                serde_json::json!({
                    "name": a.get_long().map(|l| format!("--{l}")).unwrap_or_else(|| a.get_id().to_string()),
                    "positional": a.is_positional(),
                    "required": a.is_required_set(),
                    "multiple": a.get_num_args().is_some_and(|n| n.max_values() > 1),
                    "flag": !a.get_action().takes_values(),
                    "values": if a.get_action().takes_values() {
                        a.get_possible_values().iter().map(|v| v.get_name().to_string()).collect::<Vec<_>>()
                    } else {
                        vec![]
                    },
                    "description": a.get_help().map(|h| h.to_string()),
                })
            })
            .collect();
        let mut out = serde_json::json!({
            "name": cmd.get_name(),
            "description": cmd.get_about().map(|h| h.to_string()),
            "args": args,
        });
        let subs: Vec<Value> = cmd.get_subcommands().map(describe).collect();
        if !subs.is_empty() {
            out["subcommands"] = Value::Array(subs);
        }
        out
    }
    let cli = Cli::command();
    serde_json::json!({
        "engine_version": ENGINE_VERSION,
        "commands": cli.get_subcommands().map(describe).collect::<Vec<_>>(),
    })
}
