//! Reaction windows (ADR 0018): what opened one, what it offers, and who decides.
//!
//! The engine lists the windows a trigger opens and asks the encounter's
//! [`ReactionDecider`] about each one. Live mode answers from the user's or the
//! agent's `bench respond`, and batch plugs in a [`ReactionPolicy`] that the
//! tactics side implements, so the engine imports nothing from `tactics`.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::encounter::EncounterState;

/// What opened a reaction window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowTrigger {
    /// The mover is leaving the reactor's reach (an Opportunity Attack).
    Opportunity { mover_id: String },
    /// The reactor was hit by an attack roll. `ac` is its AC before any reaction.
    Hit { attacker_id: String, total: i32, ac: i32, critical: bool },
    /// An enemy of the reactor is casting a leveled spell, held before its slot is spent.
    /// `target_ids` is empty on a prompt saved before the policy read it.
    SpellCast {
        caster_id: String,
        spell_id: String,
        level: u8,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        target_ids: Vec<String>,
        /// The caster's ability whose `cast` effect is resolving, when one is known. A counter
        /// reads whether the caster can redo it. Never stored: a held window is rebuilt on replay,
        /// and storing it would change the state hash of every saved prompt.
        #[serde(skip)]
        origin: Option<String>,
    },
}

/// One reaction a window offers: a reaction entry for a hit, or an attack
/// action for an Opportunity Attack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReactionOption {
    pub id: String,
    pub name: String,
}

/// An offer of reactions to one combatant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReactionWindow {
    pub reactor_id: String,
    pub trigger: WindowTrigger,
    pub options: Vec<ReactionOption>,
}

impl ReactionWindow {
    /// The option with this id.
    pub fn option(&self, id: &str) -> Option<&ReactionOption> {
        self.options.iter().find(|o| o.id == id)
    }
}

/// An answer to one window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReactionAnswer {
    /// Take the option with this id.
    Take(String),
    Pass,
}

/// What the decider says about a window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// An answer, with an optional one-line reason the engine logs as a
    /// `reaction_reason` event. Live mode and `PassAll` give none.
    Answer { answer: ReactionAnswer, reason: Option<String> },
    /// No answer yet: the engine records the window and the caller prompts for it.
    Wait,
}

/// What the rules side asks of a policy that decides reaction windows. The engine owns
/// this interface; the batch tactics policy implements it.
pub trait ReactionPolicy: std::fmt::Debug + Send + Sync {
    /// Answer one window, with the reason the engine logs.
    fn decide(&self, state: &EncounterState, window: &ReactionWindow) -> (ReactionAnswer, String);
    fn boxed_clone(&self) -> Box<dyn ReactionPolicy>;
}

impl Clone for Box<dyn ReactionPolicy> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}

/// Who answers reaction windows while one request resolves. It sits on the
/// state beside the player dice and is never stored.
#[derive(Debug, Clone, Default)]
pub enum ReactionDecider {
    /// Pass every window without a reason.
    #[default]
    PassAll,
    /// Batch: a policy decides each window.
    Policy(Box<dyn ReactionPolicy>),
    /// Live: hit-window answers queued from earlier prompts, in window order.
    /// Opportunity Attack answers live in the held move's `opportunity` and
    /// `declined` lists, so an Opportunity Attack window always waits.
    Queued(VecDeque<ReactionAnswer>),
}

impl ReactionDecider {
    /// Decide one window, given the state as the engine presents it there.
    pub fn decide(&mut self, state: &EncounterState, window: &ReactionWindow) -> Decision {
        match self {
            ReactionDecider::PassAll => Decision::Answer { answer: ReactionAnswer::Pass, reason: None },
            ReactionDecider::Policy(policy) => {
                let (answer, reason) = policy.decide(state, window);
                Decision::Answer { answer, reason: Some(reason) }
            }
            ReactionDecider::Queued(_) if matches!(window.trigger, WindowTrigger::Opportunity { .. }) => Decision::Wait,
            ReactionDecider::Queued(answers) => answers.pop_front().map_or(Decision::Wait, |answer| Decision::Answer { answer, reason: None }),
        }
    }
}

/// Reaction state for the request being resolved. Never stored.
#[derive(Debug, Clone, Default)]
pub struct Reactions {
    pub decider: ReactionDecider,
    /// The first window the decider could not answer. Once set, the engine
    /// passes every later window, and the caller discards the run and prompts.
    pub waiting: Option<ReactionWindow>,
    /// The reaction whose resolution raised the request's error, when one did. The
    /// error text is unchanged; this says whose ability it came from.
    pub fault: Option<ReactionFault>,
    /// A reaction is resolving, so a cast it makes opens no spell-cast window (ADR 0019).
    pub reacting: bool,
    /// The spell a spell-cast window is holding, named in the `spell_countered` event.
    pub casting: Option<String>,
    /// The ability whose effects are resolving, carried to the spell-cast window it opens.
    pub origin: Option<String>,
    /// A `counter_spell` effect cancelled the held cast.
    pub countered: bool,
}

/// A reaction that failed while another creature's request resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReactionFault {
    pub reactor_id: String,
    pub ability_id: String,
}
