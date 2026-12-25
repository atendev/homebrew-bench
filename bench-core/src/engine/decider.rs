//! Reaction windows (ADR 0018): what opened one, what it offers, and who decides.
//!
//! The engine lists the windows a trigger opens and asks the encounter's
//! [`ReactionDecider`] about each one. Live mode answers from the user's or the
//! agent's `bench respond`, and batch plugs in a [`ReactionDecider`] that the
//! tactics side implements, so the engine imports nothing from `tactics`.

use serde::{Deserialize, Serialize};

use crate::effect::{ConditionEffect, Magic, SavingThrow};
use crate::encounter::EncounterState;
use crate::stat_block::Condition;

/// A held leveled cast, as a counter's save and the batch policy read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldCast {
    pub spell_id: String,
    pub level: u8,
    pub target_ids: Vec<String>,
    pub origin: Option<String>,
}

/// What a failed save would cost its saver, read by the batch spend rule (ADR 0037).
#[derive(Debug, Clone, Default)]
pub enum SaveStakes {
    /// A save an effect asks for, with the magic it was made under.
    Effect { save: Box<SavingThrow>, magic: Magic },
    /// A repeat save: the landed conditions it would keep, and what completing a save count lands.
    Repeat { held: Vec<Condition>, no_actions: bool, converts: Vec<ConditionEffect> },
    /// A counter's save against the saver's own cast.
    Counter(HeldCast),
    /// A concentration save, which batch never spends on.
    #[default]
    Concentration,
}

/// The stakes are never stored, so they do not tell two windows apart.
impl PartialEq for SaveStakes {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl SaveStakes {
    /// What a failure and a success give, for the resistance prompt.
    pub(super) fn describe(&self) -> String {
        match self {
            Self::Effect { save, .. } => {
                let damage: Vec<String> = save.damage.iter().map(|d| format!("{}{:+} {:?}", d.dice, d.modifier, d.damage_type)).collect();
                let listed = serde_json::to_value(&save.on_failure).unwrap_or_default();
                let success = match (save.damage.is_empty() || save.no_damage_on_success, save.half_on_success) {
                    (true, _) => "no effect",
                    (false, true) => "half damage",
                    (false, false) => "full damage",
                };
                format!("a failure deals [{}] and applies {listed}; a success gives {success}", damage.join(", "))
            }
            Self::Repeat { held, converts, .. } => {
                let converts: Vec<Condition> = converts.iter().map(|c| c.condition).collect();
                format!("a failure keeps {held:?} and converts to {converts:?}; a success ends it or counts one success")
            }
            Self::Counter(cast) => format!("a failure counters {}; a success lets it resolve", cast.spell_id),
            Self::Concentration => "a failure ends concentration; a success keeps it".into(),
        }
    }
}

/// What opened a reaction window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowTrigger {
    /// The mover is leaving the reactor's reach (an Opportunity Attack).
    Opportunity { mover_id: String },
    /// The reactor was hit by an attack roll. `ac` is its AC before any reaction.
    Hit { attacker_id: String, total: i32, ac: i32, critical: bool },
    /// The reactor failed a save and may use Legendary Resistance. `detail` is the prompt's
    /// text; `stakes` is read by the batch policy and never stored.
    FailedSave {
        source_id: String,
        detail: String,
        #[serde(skip)]
        stakes: SaveStakes,
    },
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

/// Who answers reaction windows while one request resolves. The engine owns this
/// interface and asks it at each window; the batch tactics policy and the live prompt
/// each implement it. It sits on the state beside the player dice and is never stored.
pub trait ReactionDecider: std::fmt::Debug + Send + Sync {
    /// Decide one window, given the state as the engine presents it there.
    fn decide(&mut self, state: &EncounterState, window: &ReactionWindow) -> Decision;
    fn boxed_clone(&self) -> Box<dyn ReactionDecider>;
}

impl Clone for Box<dyn ReactionDecider> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}

/// Pass every window without a reason.
#[derive(Debug, Clone)]
pub struct PassAll;

impl ReactionDecider for PassAll {
    fn decide(&mut self, _state: &EncounterState, _window: &ReactionWindow) -> Decision {
        Decision::Answer { answer: ReactionAnswer::Pass, reason: None }
    }

    fn boxed_clone(&self) -> Box<dyn ReactionDecider> {
        Box::new(self.clone())
    }
}

impl Default for Box<dyn ReactionDecider> {
    fn default() -> Self {
        Box::new(PassAll)
    }
}

/// Reaction state for the request being resolved. Never stored.
#[derive(Debug, Clone, Default)]
pub struct Reactions {
    pub decider: Box<dyn ReactionDecider>,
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
    /// The cast a taken counter is rolling against.
    pub held_cast: Option<HeldCast>,
    /// The targets a multi-target save has still to resolve after the current one.
    pub later_targets: Vec<String>,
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
