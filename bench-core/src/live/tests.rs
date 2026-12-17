use super::history::fold;
use super::prompt::stored_request;
use super::*;
use crate::encounter;
use crate::encounter::{EndState, PARTY_SIDE};
use super::lines::event_line;
use crate::engine::{LegendaryUse, OpportunityAttack};
use crate::reaction::{ReactionWindow, WindowTrigger};

fn block(rel: &str) -> StatBlock {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data").join(rel);
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

fn spec(pc_dice: PcDice) -> StartSpec {
    StartSpec {
        id: "test-1".into(),
        origin_directory: "/tmp".into(),
        entrants: vec![
            Entrant { stat_block: block("party/standard/standard-striker-03.json"), side: PARTY_SIDE.into(), band: RangeBand::Near },
            Entrant { stat_block: block("fixtures/goblin-warrior.json"), side: "monsters".into(), band: RangeBand::Near },
        ],
        seed: 42,
        surprised: vec![],
        individual_initiative: true,
        pc_dice,
        lighting: Lighting::Unspecified,
        reaction_windows: true,
        spell_cast_windows: true,
        teleport_near: true,
        long_durations: true,
        round_durations: true,
        flat_save_bonuses: true,
        repeat_saves: true,
        end_of_turn_repeat_saves: true,
        delayed_effects: true,
        homebrew_spells: vec![],
        pre_casts: vec![],
    }
}

fn attack(state: &EncounterState) -> Command {
    let actor = state.active_turn.clone().expect("active turn");
    let (action, target) = if actor == "standard-striker-03" {
        ("longbow", "goblin-warrior")
    } else {
        ("shortbow", "standard-striker-03")
    };
    Command::Action {
        actor,
        action: action.into(),
        targets: vec![target.into()],
        slot: None,
        extra: false,
    }
}

fn lines(outcome: &Outcome) -> Vec<String> {
    outcome.events.iter().map(|e| e.line.clone()).collect()
}

fn caster_spec() -> StartSpec {
    let mut spec = spec(PcDice::Engine);
    spec.entrants.insert(
        0,
        Entrant {
            stat_block: block("party/standard/standard-caster-05.json"),
            side: PARTY_SIDE.into(),
            band: RangeBand::Near,
        },
    );
    spec
}

fn turn_of(state: &mut EncounterState, id: &str) {
    while state.active_turn.as_deref() != Some(id) {
        execute(state, Command::end_turn()).unwrap();
    }
}

fn cast_at(actor: &str, action: &str, slot: Option<u8>) -> Command {
    Command::Action {
        actor: actor.into(),
        action: action.into(),
        targets: vec!["goblin-warrior".into()],
        slot,
        extra: false,
    }
}

const CASTER: &str = "standard-caster-05";

const STRIKER: &str = "standard-striker-03";

const GOBLIN: &str = "goblin-warrior";

fn reaction_spec(entrants: &[(&str, &str)], seed: u64, pc_dice: PcDice) -> StartSpec {
    StartSpec {
        entrants: entrants
            .iter()
            .map(|(rel, side)| Entrant { stat_block: block(rel), side: side.to_string(), band: RangeBand::Near })
            .collect(),
        seed,
        ..spec(pc_dice)
    }
}

fn take(id: &str) -> Command {
    Command::Respond { values: vec![], decline: false, take: Some(id.into()) }
}

fn decline() -> Command {
    Command::Respond { values: vec![], decline: true, take: None }
}

fn swing(actor: &str, action: &str, target: &str) -> Command {
    Command::Action { actor: actor.into(), action: action.into(), targets: vec![target.into()], slot: None, extra: false }
}

const CASTER_FILE: &str = "party/standard/standard-caster-05.json";

fn lines_of(outcome: &Outcome) -> Vec<String> {
    lines(outcome)
}

fn old_state() -> (std::path::PathBuf, EncounterState) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/engine-0.1.4-state.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.4 state loads");
    (path, state)
}

mod casts;
mod summons;
mod replay;
mod initiative_assumptions;
mod movement_and_prompts;
mod overrides;
mod legendary;
mod lighting;
mod reactions;
mod saved_states;
mod spell_windows;
mod settings;
mod homebrew;
mod refolds;
