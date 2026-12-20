//! Thin `bench` CLI binary.
//!
//! Every command starts, does one thing, prints a JSON envelope to stdout, and
//! exits. The binary delegates all rules/state work to `bench-core`.

use std::path::PathBuf;
use std::process;

mod batch_cmd;
mod cli;
mod generate;
mod reference;
mod reference_cmd;
mod schema_cmd;
mod verify;

use bench_core::{
    embedded,
    config::{Config, OutputTarget},
    encounter::{EncounterState, PcDice, RangeBand, PARTY_SIDE},
    engine::{LegendaryUse, OpportunityAttack},
    error::{CodedError, ErrorCode},
    live::{self, Command, Entrant, LiveError, StartSpec},
    log, paths,
    schema::validate_value,
    stat_block::StatBlock,
    store::{self, Index, IndexEntry, VersionCheck},
    Envelope,
};
use clap::{CommandFactory, Parser};
use serde::Serialize;
use serde_json::Value;

use cli::*;
use reference_cmd::{checkout_default, default_threads, read_panel, run_baseline, write_reference};
use batch_cmd::{batch_error, run_batch, run_fixture, run_party};
use schema_cmd::{command_catalog, run_schema};


fn main() {
    reference::install();
    let cli = Cli::parse();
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

fn coded(err: LiveError, override_cmd: bool) -> CodedError {
    let code = match &err {
        LiveError::Invalid(_) if override_cmd => ErrorCode::InvalidOverride,
        LiveError::Invalid(_) => ErrorCode::InvalidArgument,
        LiveError::NotFound(_) => ErrorCode::NotFound,
        LiveError::Illegal(_) => ErrorCode::IllegalAction,
        LiveError::Pending(_) => ErrorCode::PendingPrompt,
        LiveError::Ended(_) => ErrorCode::EncounterEnded,
    };
    CodedError::new(code, err.to_string())
}

fn read_stat_block(path: &str) -> Result<StatBlock, CodedError> {
    if !std::path::Path::new(path).exists() {
        if let Some(text) = embedded::stat_block_json(path) {
            return serde_json::from_str(text)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("embedded stat block `{path}` is invalid: {e}")));
        }
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| CodedError::new(ErrorCode::NotFound, format!("failed to read {path}: {e}")))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| CodedError::new(ErrorCode::InvalidJson, format!("invalid json in {path}: {e}")))?;
    let errors = validate_value::<StatBlock>(&value)
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to validate {path}: {e}")))?;
    if !errors.is_empty() {
        let details = serde_json::to_value(errors).unwrap_or_default();
        return Err(CodedError::new(ErrorCode::SchemaValidationFailed, format!("{path} failed schema validation"))
            .with_details(details));
    }
    serde_json::from_value(value)
        .map_err(|e| CodedError::new(ErrorCode::SchemaValidationFailed, format!("{path} is not a stat block: {e}")))
}

fn parse_opportunity(spec: &str) -> Result<OpportunityAttack, String> {
    let (reactor, attack) = match spec.split_once(':') {
        Some((reactor, attack)) => (reactor, Some(attack)),
        None => (spec, None),
    };
    if reactor.is_empty() || attack.is_some_and(str::is_empty) {
        return Err(format!("`{spec}` is not REACTOR or REACTOR:ATTACK"));
    }
    Ok(OpportunityAttack { reactor_id: reactor.into(), attack_id: attack.map(Into::into) })
}

fn parse_legendary(spec: &str) -> Result<LegendaryUse, String> {
    let bad = || format!("`{spec}` is not HOLDER:ACTION or HOLDER:ACTION=TARGET,...");
    let (declared, targets) = match spec.split_once('=') {
        Some((declared, targets)) => (declared, Some(targets)),
        None => (spec, None),
    };
    let (holder, action) = declared.split_once(':').ok_or_else(bad)?;
    let target_ids: Vec<String> = targets.map(|t| t.split(',').map(str::to_string).collect()).unwrap_or_default();
    if holder.is_empty() || action.is_empty() || target_ids.iter().any(String::is_empty) {
        return Err(bad());
    }
    Ok(LegendaryUse { holder_id: holder.into(), action_id: action.into(), target_ids })
}

fn parse_entrant(spec: &str) -> Result<Entrant, CodedError> {
    let (side, rest) = match spec.split_once('=') {
        Some((side, rest)) => (Some(side.to_string()), rest),
        None => (None, spec),
    };
    let (path, band) = match rest.rsplit_once('@') {
        Some((path, "near")) => (path, RangeBand::Near),
        Some((path, "far")) => (path, RangeBand::Far),
        Some((_, other)) => {
            return Err(CodedError::new(
                ErrorCode::InvalidArgument,
                format!("`{other}` in `{spec}` is not a starting band; use near or far"),
            ))
        }
        None => (rest, RangeBand::Near),
    };
    let stat_block = read_stat_block(path)?;
    let side = side.unwrap_or_else(|| if stat_block.class.is_some() { PARTY_SIDE } else { "monsters" }.into());
    Ok(Entrant { stat_block, side, band })
}

fn run(command: Commands) -> Result<String, CodedError> {
    match command {
        Commands::Start { combatants, surprised, seed, pc_dice, lighting, output, group_initiative, id, spell, pre_cast } => {
            let entrants = combatants.iter().map(|c| parse_entrant(c)).collect::<Result<Vec<_>, _>>()?;
            let pre_casts = pre_cast
                .iter()
                .map(|d| d.parse())
                .collect::<Result<Vec<bench_core::pre_cast::Declaration>, _>>()
                .map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
            let homebrew_spells =
                bench_core::spell::load_homebrew(&spell).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
            let cwd = cwd()?;
            let config = config()?;
            let output = match output {
                Some(Output::Home) => OutputTarget::Home,
                Some(Output::Workspace) => OutputTarget::Workspace,
                None => config.output,
            };
            let dir = paths::encounters_dir(output, &cwd)?;
            let mut index = Index::load()?;
            if !config.keep_encounters {
                prune(&mut index, config.delete_logs)?;
            }
            let id = match id {
                Some(id) if index.find(&id).is_some() || store::files_for(&dir, &id).1.exists() => {
                    return Err(CodedError::new(ErrorCode::InvalidArgument, format!("encounter `{id}` already exists")))
                }
                Some(id) => id,
                None => {
                    let stem = entrants
                        .iter()
                        .find(|e| e.side != PARTY_SIDE)
                        .or(entrants.first())
                        .map(|e| e.stat_block.id.clone())
                        .unwrap_or_default();
                    index.next_id(&stem, &dir)
                }
            };
            let spec = StartSpec {
                id: id.clone(),
                origin_directory: cwd.display().to_string(),
                entrants,
                seed: seed.unwrap_or_else(rand::random),
                surprised,
                individual_initiative: !group_initiative,
                pc_dice: match pc_dice {
                    DiceMode::Engine => PcDice::Engine,
                    DiceMode::Ask => PcDice::Ask,
                },
                lighting: lighting.into(),
                reaction_windows: true,
                spell_cast_windows: true,
                teleport_near: true,
                long_durations: true,
                round_durations: true,
                flat_save_bonuses: true,
                repeat_saves: true,
                end_of_turn_repeat_saves: true,
                delayed_effects: true,
                homebrew_spells,
                pre_casts,
            };
            let (state, outcome) = live::start(spec).map_err(|e| coded(e, false))?;
            let (state_path, log_path) = store::files_for(&dir, &id);
            let entry = IndexEntry {
                id,
                state_path,
                log_path,
                origin_directory: state.origin_directory.clone(),
                started_unix: store::now_unix(),
                ended: false,
            };
            store::save(&state, &entry)?;
            index.upsert(entry);
            index.save()?;
            ok(outcome)
        }
        Commands::Action {
            actor,
            action,
            targets,
            slot,
            extra,
            at,
        } => step(
            &at,
            Command::Action {
                actor,
                action,
                targets,
                slot,
                extra,
            },
        ),
        Commands::Disengage { actor, extra, at } => step(&at, Command::Disengage { actor, extra }),
        Commands::Escape { actor, condition, at } => {
            let condition = condition
                .map(|name| {
                    serde_json::from_value(serde_json::Value::String(name.to_lowercase()))
                        .map_err(|_| CodedError::new(ErrorCode::InvalidArgument, format!("{name} is not a condition")))
                })
                .transpose()?;
            step(&at, Command::Escape { actor, condition })
        }
        Commands::Zone { action, zone, creature, at } => step(&at, Command::Zone { zone, creature, enter: matches!(action, ZoneAction::Enter) }),
        Commands::Move { actor, band, target, feet, opportunity, at } => {
            step(&at, Command::Move { actor, target, band: band.into(), feet, opportunity })
        }
        Commands::Respond { values, decline, take, at } => step(&at, Command::Respond { values, decline, take }),
        Commands::EndTurn { legendary, at } => step(&at, Command::EndTurn { legendary }),
        Commands::End { reason, at } => step(&at, Command::End { reason }),
        Commands::Override { path, value, clear: _, standing, why, at } => {
            check_rule(&why.rule)?;
            let value = value.map(|v| serde_json::from_str(&v).unwrap_or(Value::String(v)));
            step(&at, Command::Override { path, value, reason: why.reason, rule: why.rule, standing })
        }
        Commands::Roll { expression, why, at } => {
            check_rule(&why.rule)?;
            step(&at, Command::Roll { expression, reason: why.reason, rule: why.rule })
        }
        Commands::Add { stat_block, side, band, engaged_with, at } => {
            let stat_block = Box::new(read_stat_block(&stat_block)?);
            step(&at, Command::Add { stat_block, side, band: band.map(Into::into), engaged_with })
        }
        Commands::Remove { id, reason, at } => step(&at, Command::Remove { id, reason }),
        Commands::Undo { at } => step(&at, Command::Undo),
        Commands::Spell { spell_id, caster, slot, encounter, spell } => run_spell(&spell_id, caster, slot, encounter, spell),
        Commands::State { public, at } => {
            let (_, state) = open(&at, VersionCheck::Require)?;
            ok(serde_json::json!({
                "encounter": state.id,
                "digest": live::digest_of(&state, public),
                "pending": if public { None } else { state.pending.clone() },
            }))
        }
        Commands::Log { public, at } => {
            let (entry, state) = open(&at, VersionCheck::Require)?;
            let text = if public { log::render_public(&state.log) } else { log::render(&state.log) };
            let mut out = serde_json::json!({ "encounter": state.id, "public": public, "log": text });
            if !public {
                out["log_path"] = serde_json::to_value(&entry.log_path).unwrap_or_default();
            }
            ok(out)
        }
        Commands::Replay { at } => {
            let (_, state) = open(&at, VersionCheck::Ignore)?;
            ok(live::replay(&state))
        }
        Commands::List => {
            let index = Index::load()?;
            let rows: Vec<Value> = index
                .encounters
                .iter()
                .map(|e| {
                    serde_json::json!({
                        "id": e.id,
                        "origin_directory": e.origin_directory,
                        "started_unix": e.started_unix,
                        "ended": e.ended,
                        "state_path": e.state_path,
                        "log_path": e.log_path,
                        "state_exists": e.state_path.exists(),
                    })
                })
                .collect();
            ok(serde_json::json!({ "encounters": rows }))
        }
        Commands::Clean => {
            let config = config()?;
            let mut index = Index::load()?;
            let removed = prune(&mut index, config.delete_logs)?;
            ok(serde_json::json!({ "removed": removed, "logs_deleted": config.delete_logs }))
        }
        Commands::Batch { monster, test_spell, row, member, threads, levels, fights, max_rounds, party, seed, fight, assume, assume_reason, assumptions, lighting, spell, live_control, out, output } => {
            run_batch(BatchArgs { monster, test_spell, row, member, threads, levels, fights, max_rounds, party, seed, fight, assume, assume_reason, assumptions, lighting, spell, live_control, out, output })
        }
        Commands::Fixture { action } => run_fixture(action),
        Commands::Party { action } => run_party(action),
        Commands::Baseline { action } => run_baseline(action),
        Commands::Help { .. } | Commands::Schema { .. } => unreachable!("handled in main"),
    }
}

/// Delete ended encounters, and entries whose state file is gone.
fn prune(index: &mut Index, delete_logs: bool) -> Result<Vec<String>, CodedError> {
    let mut removed = Vec::new();
    for entry in &index.encounters {
        if entry.ended || !entry.state_path.exists() {
            store::delete(entry, delete_logs)?;
            removed.push(entry.id.clone());
        }
    }
    index.encounters.retain(|e| !removed.contains(&e.id));
    index.save()?;
    Ok(removed)
}

fn check_rule(rule: &Option<String>) -> Result<(), CodedError> {
    match rule {
        Some(slug) => store::validate_rule(slug, &cwd()?),
        None => Ok(()),
    }
}

fn open(at: &At, version: VersionCheck) -> Result<(IndexEntry, EncounterState), CodedError> {
    if !at.spell.is_empty() {
        return Err(CodedError::new(
            ErrorCode::InvalidArgument,
            "--spell only works on `bench start`: a running encounter's homebrew spells are fixed when it starts, so start a new encounter with --spell",
        ));
    }
    let index = Index::load()?;
    let entry = index.resolve(at.encounter.as_deref())?.clone();
    let state = store::load(&entry.state_path, version)?;
    Ok((entry, state))
}

/// The cast card. With --caster or --encounter it reads the encounter's spell book and the
/// caster's numbers; otherwise the SRD and any --spell files.
fn run_spell(spell_id: &str, caster: Option<String>, slot: Option<u8>, encounter: Option<String>, spell: Vec<String>) -> Result<String, CodedError> {
    let invalid = |e: String| CodedError::new(ErrorCode::InvalidArgument, e);
    if caster.is_none() && encounter.is_none() {
        let homebrew = bench_core::spell::load_homebrew(&spell).map_err(invalid)?;
        let book = bench_core::spell::SpellBook::new(&homebrew).map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
        let entry = book.get(spell_id).ok_or_else(|| {
            let files = if spell.is_empty() { "no --spell file was given".to_string() } else { format!("the --spell files read were {}", spell.join(", ")) };
            CodedError::new(
                ErrorCode::NotFound,
                format!("spell `{spell_id}` is in neither data/spells/effects.json nor a --spell file ({files}); pass the homebrew spell's file with --spell"),
            )
        })?;
        return ok(bench_core::cast_card::card(entry, None, slot).map_err(invalid)?);
    }
    let (_, state) = open(&At { encounter, spell }, VersionCheck::Require)?;
    let book = state.spell_book().map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
    let entry = book.get(spell_id).ok_or_else(|| {
        CodedError::new(
            ErrorCode::NotFound,
            format!(
                "spell `{spell_id}` is in neither data/spells/effects.json nor encounter {}'s homebrew spells, which come from the --spell files given to `bench start`",
                state.id
            ),
        )
    })?;
    let caster = match caster.as_deref() {
        Some(id) => Some(
            bench_core::cast_card::CardCaster::find(&state, id)
                .ok_or_else(|| CodedError::new(ErrorCode::NotFound, format!("combatant {id} is not in encounter {}", state.id)))?,
        ),
        None => None,
    };
    let mut card = bench_core::cast_card::card(entry, caster, slot).map_err(invalid)?;
    bench_core::cast_card::flag_gated_out(&mut card, &state);
    ok(card)
}

fn step(at: &At, cmd: Command) -> Result<String, CodedError> {
    let override_cmd = matches!(cmd, Command::Override { .. });
    let (mut entry, mut state) = open(at, VersionCheck::Require)?;
    let outcome = live::execute(&mut state, cmd).map_err(|e| coded(e, override_cmd))?;
    store::save(&state, &entry)?;
    if entry.ended != state.ended.is_some() {
        entry.ended = state.ended.is_some();
        let mut index = Index::load()?;
        index.upsert(entry);
        index.save()?;
    }
    ok(outcome)
}
