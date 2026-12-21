use super::{band_word, run_engine, write_entry, Applied, Held, LiveError, Outcome, StartSpec};
use crate::encounter::{self, EncounterState, PcDice, Setup};
use crate::engine::{InitiativeOptions, StepRequest};
use crate::log::LogLine;
use crate::ENGINE_VERSION;

/// Build a new encounter, roll initiative, and write log entry 0.
pub fn start(spec: StartSpec) -> Result<(EncounterState, Outcome), LiveError> {
    let Setup { mut state, surprised, warnings } = encounter::setup(&spec)?;
    let mut applied = Applied::none();
    let pc_dice = match spec.settings.pc_dice {
        PcDice::Engine => "engine",
        PcDice::Ask => "ask",
    };
    let lighting = spec.settings.lighting.as_str();
    applied.push(
        "start",
        None,
        LogLine::replaced(
            format!("START encounter {} (seed {}, pc dice {pc_dice}, lighting {lighting}, engine {ENGINE_VERSION})", spec.id, spec.seed),
            format!("START encounter {} (pc dice {pc_dice}, lighting {lighting}, engine {ENGINE_VERSION})", spec.id),
        ),
    );
    for spell in &state.homebrew_spells {
        applied.push(
            "homebrew_spell",
            None,
            LogLine::hidden(format!(
                "SPELL {} ({}, homebrew level {}, casting time {}, {})",
                spell.id,
                spell.name,
                spell.level,
                spell.casting_time.as_str(),
                spell.log_stamp()
            )),
        );
    }
    for c in &state.combatants {
        let band = state.combatants.iter().find_map(|o| c.ranges.get(&o.id)).copied().unwrap_or_default();
        let text = format!("{} ({}) on {}, {}", c.id, c.name, c.side_id, band_word(band));
        let line = if state.is_party(&c.id) {
            LogLine::same(format!("{text}, {}/{} HP", c.hp, c.max_hp))
        } else {
            LogLine::same(text)
        };
        applied.push("combatant", Some(&c.id), line);
    }
    if !surprised.is_empty() {
        applied.push("surprise", None, LogLine::same(format!("surprised: {}", surprised.join(", "))));
    }
    let initiative = run_engine(
        &mut state,
        Held::new(StepRequest::RollInitiative(InitiativeOptions {
            individual: spec.individual_initiative,
            surprised: surprised.clone(),
            pre_casts: spec.pre_casts.clone(),
        })),
    )?;
    applied.items.extend(initiative.items);
    state.initial_snapshot = Some(Box::new(state.bare()));
    let mut outcome = write_entry(&mut state, None, applied, 0, None);
    outcome.warnings = warnings;
    Ok((state, outcome))
}
