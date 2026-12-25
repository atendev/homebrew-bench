use serde_json::Value;

use super::{apply, Applied, Command, EventOut, Held, LiveError, Outcome, ReplayReport};
use crate::digest;
use crate::encounter::{CommandRecord, EncounterState};
use crate::log::{LogEntry, LogLine};
use crate::ENGINE_VERSION;

/// Run one mutating command against a loaded encounter.
pub fn execute(state: &mut EncounterState, cmd: Command) -> Result<Outcome, LiveError> {
    if matches!(cmd, Command::Undo) {
        return undo(state);
    }
    if let Some(end) = &state.ended {
        return Err(LiveError::Ended(format!(
            "the encounter ended in round {} ({}); only undo and read-only commands work",
            end.round, end.reason
        )));
    }
    if let Some(prompt) = &state.pending {
        if !matches!(cmd, Command::Respond { .. } | Command::Override { .. }) {
            return Err(LiveError::Pending(format!(
                "answer the pending prompt `{}` with `bench respond` first: {}",
                prompt.id, prompt.message
            )));
        }
    }
    let cmd = with_sole_option(state, cmd);
    let round = state.round;
    let turn = state.active_turn.clone();
    let applied = apply(state, &cmd)?;
    Ok(write_entry(state, Some(&cmd), applied, round, turn))
}

/// `respond --take` with no id names the one reaction on offer, so the history
/// records which reaction was taken.
fn with_sole_option(state: &EncounterState, cmd: Command) -> Command {
    let Command::Respond { values, decline, take: Some(id) } = cmd else { return cmd };
    let sole = state
        .pending
        .as_ref()
        .filter(|p| matches!(p.kind.as_str(), "reaction" | "resistance") && id.is_empty())
        .and_then(|p| serde_json::from_value::<Held>(p.metadata.clone()).ok())
        .and_then(|held| held.window)
        .filter(|w| w.options.len() == 1)
        .map(|w| w.options[0].id.clone());
    Command::Respond { values, decline, take: Some(sole.unwrap_or(id)) }
}

/// Re-execute the command history and check each command's state hash.
pub fn replay(state: &EncounterState) -> ReplayReport {
    let version_warning = (state.engine_version != ENGINE_VERSION).then(|| {
        format!(
            "recorded with engine {} and replayed with {ENGINE_VERSION}; rules changes can make the replay diverge",
            state.engine_version
        )
    });
    let mut report = ReplayReport {
        commands: state.command_history.len(),
        matches: false,
        first_divergence: None,
        first_divergence_log_entry: None,
        divergence_error: None,
        recorded_engine_version: state.engine_version.clone(),
        running_engine_version: ENGINE_VERSION.into(),
        version_warning,
    };
    let Some(initial) = state.initial_snapshot.as_deref() else {
        report.first_divergence = Some(0);
        report.divergence_error = Some("the encounter has no initial snapshot".into());
        return report;
    };
    match fold(initial, &state.command_history) {
        Ok(folded) => {
            report.first_divergence = folded
                .hashes
                .iter()
                .zip(&state.command_history)
                .position(|(hash, record)| *hash != record.state_hash);
            if report.first_divergence.is_none() && folded.state.game_hash() != state.game_hash() {
                report.first_divergence = Some(state.command_history.len().saturating_sub(1));
            }
        }
        Err((index, err)) => {
            report.first_divergence = Some(index);
            report.divergence_error = Some(err.to_string());
        }
    }
    report.matches = report.first_divergence.is_none();
    report.first_divergence_log_entry = report.first_divergence.map(|i| i + 1);
    report
}

fn undo(state: &mut EncounterState) -> Result<Outcome, LiveError> {
    let initial = state
        .initial_snapshot
        .as_deref()
        .ok_or_else(|| LiveError::Invalid("the encounter has no initial snapshot to undo from".into()))?;
    let mut history = state.command_history.clone();
    history.push(record_for(&Command::Undo, String::new()));
    let folded = fold(initial, &history).map_err(|(_, err)| err)?;
    let reverted = folded.reverted.ok_or_else(|| LiveError::Invalid("there is no command to undo".into()))?;
    let reverted_name = state.command_history[reverted].name.clone();

    let round = state.round;
    let turn = state.active_turn.clone();
    let mut next = folded.state;
    next.initial_snapshot = state.initial_snapshot.take();
    next.log = std::mem::take(&mut state.log);
    next.command_history = std::mem::take(&mut state.command_history);
    *state = next;
    let applied = Applied::line(
        "undo",
        None,
        LogLine::same(format!("UNDO reverts entry [{}] ({reverted_name})", reverted + 1)),
    );
    Ok(write_entry(state, Some(&Command::Undo), applied, round, turn))
}

pub(super) struct Folded {
    pub(super) state: EncounterState,
    pub(super) hashes: Vec<String>,
    reverted: Option<usize>,
}

pub(super) fn fold(initial: &EncounterState, history: &[CommandRecord]) -> Result<Folded, (usize, LiveError)> {
    let mut state = initial.bare();
    let mut stack: Vec<(EncounterState, usize)> = Vec::new();
    let mut hashes = Vec::with_capacity(history.len());
    let mut reverted = None;
    for (index, record) in history.iter().enumerate() {
        let mut cmd: Command = serde_json::from_value(record.args.clone())
            .map_err(|e| (index, LiveError::Invalid(format!("history entry {index} is unreadable: {e}"))))?;
        if matches!(cmd, Command::Undo) {
            let (previous, undone) = stack
                .pop()
                .ok_or((index, LiveError::Invalid("there is no command to undo".into())))?;
            state = previous;
            reverted = Some(undone);
        } else {
            if let Command::Action { actor, action, choose: choose @ None, .. } = &mut cmd {
                *choose = crate::choice::first_option(&state, actor, action);
            }
            stack.push((state.clone(), index));
            apply(&mut state, &cmd).map_err(|e| (index, e))?;
        }
        hashes.push(state.game_hash());
    }
    Ok(Folded { state, hashes, reverted })
}

fn record_for(cmd: &Command, state_hash: String) -> CommandRecord {
    CommandRecord {
        name: cmd.name().into(),
        args: serde_json::to_value(cmd).unwrap_or(Value::Null),
        user_dice: cmd.user_dice(),
        reason: cmd.reason(),
        state_hash,
    }
}

pub(super) fn write_entry(
    state: &mut EncounterState,
    cmd: Option<&Command>,
    applied: Applied,
    round: u32,
    turn: Option<String>,
) -> Outcome {
    let state_hash = state.game_hash();
    if let Some(cmd) = cmd {
        state.command_history.push(record_for(cmd, state_hash.clone()));
    }
    let index = state.log.len();
    state.log.push(LogEntry {
        index,
        command: cmd.map_or("start", Command::name).into(),
        round,
        turn,
        lines: applied.items.iter().map(|(_, line)| line.clone()).collect(),
        state_hash,
    });
    state.update_tamper_hash();
    Outcome {
        encounter: state.id.clone(),
        events: applied
            .items
            .into_iter()
            .map(|(event, line)| EventOut { event, line: line.text })
            .collect(),
        digest: digest::digest(state, false),
        pending: state.pending.clone(),
        log_entry: index,
        warnings: vec![],
    }
}

