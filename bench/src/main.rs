//! Thin `bench` CLI binary.
//!
//! Every command starts, does one thing, prints a JSON envelope to stdout, and
//! exits. The binary delegates all rules/state work to `bench-core`.

use std::path::PathBuf;
use std::process;

mod batch_cmd;
mod cli;
mod encounter_cmd;
mod generate;
mod reference;
mod reference_cmd;
mod schema_cmd;
mod verify;

use bench_core::{
    config::Config,
    error::{CodedError, ErrorCode}, paths,
    Envelope,
};
use clap::Parser;
use serde::Serialize;
use serde_json::Value;

use cli::{Cli, Commands};
use encounter_cmd::run;
use schema_cmd::{command_catalog, run_schema};

fn main() {
    let cli = Cli::parse();
    reference::install(&cli.command);
    let result = match cli.command {
        Some(Commands::Help { json: true }) => ok(command_catalog()),
        Some(Commands::Help { json: false }) => Err(CodedError::new(
            ErrorCode::InvalidArgument,
            "use --help for usage, or help --json for the command catalog",
        )),
        Some(Commands::Schema { action }) => run_schema(action),
        Some(command) => run(command),
        None => Err(CodedError::new(ErrorCode::InvalidArgument, "no command given; use --help or help --json")),
    };
    match result {
        Ok(output) => {
            println!("{output}");
            process::exit(0);
        }
        Err(err) => {
            let envelope: Envelope<Value> = err.envelope();
            println!("{}", serde_json::to_string_pretty(&envelope).unwrap());
            process::exit(err.code.exit_code());
        }
    }
}

fn ok<T: Serialize>(data: T) -> Result<String, CodedError> {
    serde_json::to_string_pretty(&Envelope::ok(data))
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to serialize envelope: {e}")))
}

fn cwd() -> Result<PathBuf, CodedError> {
    std::env::current_dir().map_err(|e| CodedError::new(ErrorCode::Internal, format!("no working directory: {e}")))
}

fn config() -> Result<Config, CodedError> {
    Ok(Config::load(paths::config_file()?)?)
}
