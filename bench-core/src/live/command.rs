use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::encounter::RangeBand;
use crate::engine::{EngineError, EscapeTarget, LegendaryUse, OpportunityAttack};
use crate::stat_block::StatBlock;

/// One mutating live command, as stored in the command history.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Command {
    Action {
        actor: String,
        action: String,
        #[serde(default)]
        targets: Vec<String>,
        /// Spell slot level for every leveled Cast in the action.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        slot: Option<u8>,
        /// Spend the extra action a modifier grants (Haste) instead of the action.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
        /// The option of the action's `choose_one`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choose: Option<String>,
    },
    Move {
        actor: String,
        #[serde(default)]
        target: Option<String>,
        band: RangeBand,
        #[serde(default)]
        feet: Option<u32>,
        /// Reactors that take an Opportunity Attack on this move, in order.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        opportunity: Vec<OpportunityAttack>,
    },
    Respond {
        #[serde(default)]
        values: Vec<u32>,
        #[serde(default)]
        decline: bool,
        /// Take the offered reaction with this id; empty when only one is offered.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        take: Option<String>,
    },
    Disengage {
        actor: String,
        /// Spend the extra action a modifier grants (Haste) instead of the action.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
    },
    /// Spend the action on the escape check a condition names, to end that condition on the actor.
    /// With neither `condition` nor `ability`, the actor's first escapable condition, then its
    /// first escapable modifier. `ability` names a modifier's escape by its `source_ability`.
    Escape {
        actor: String,
        #[serde(default, flatten, deserialize_with = "crate::engine::escape_target", skip_serializing_if = "Option::is_none")]
        target: Option<EscapeTarget>,
    },
    /// Put a creature into a zone or take it out (ADR 0025). `enter` fires the zone's `enter` moment. On an
    /// aura the change holds until the creature or the bearer next changes band or engagement.
    Zone {
        /// A zone id, or the spell's id when only one of its zones is up.
        zone: String,
        creature: String,
        enter: bool,
    },
    /// Spend the caster's granted action to move a cast's zones (ADR 0025). The creatures named are the new roster,
    /// and the first is the one a `moved_into` zone rams.
    ZoneMove {
        /// A zone id, or the spell's id when only one of its casts is up.
        zone: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        creatures: Vec<String>,
    },
    /// End the active turn. Legendary actions listed here resolve in order
    /// between the end of this turn and the start of the next.
    EndTurn {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        legendary: Vec<LegendaryUse>,
    },
    End {
        reason: String,
    },
    Override {
        path: String,
        /// New value, or `None` to clear the field.
        #[serde(default)]
        value: Option<Value>,
        reason: String,
        #[serde(default)]
        rule: Option<String>,
        /// Record the override as a standing assumption and tag the lines it affects.
        #[serde(default)]
        standing: bool,
    },
    Roll {
        expression: String,
        reason: String,
        #[serde(default)]
        rule: Option<String>,
    },
    Add {
        stat_block: Box<StatBlock>,
        side: String,
        #[serde(default)]
        band: Option<RangeBand>,
        #[serde(default)]
        engaged_with: Option<String>,
    },
    Remove {
        id: String,
        reason: String,
    },
    Undo,
}

impl Command {
    /// An end-turn with no legendary actions.
    pub fn end_turn() -> Self {
        Command::EndTurn { legendary: vec![] }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Command::Action { .. } => "action",
            Command::Move { .. } => "move",
            Command::Disengage { .. } => "disengage",
            Command::Escape { .. } => "escape",
            Command::Zone { .. } => "zone",
            Command::ZoneMove { .. } => "zone",
            Command::Respond { .. } => "respond",
            Command::EndTurn { .. } => "end-turn",
            Command::End { .. } => "end",
            Command::Override { .. } => "override",
            Command::Roll { .. } => "roll",
            Command::Add { .. } => "add",
            Command::Remove { .. } => "remove",
            Command::Undo => "undo",
        }
    }

    pub(super) fn reason(&self) -> Option<String> {
        match self {
            Command::End { reason }
            | Command::Override { reason, .. }
            | Command::Roll { reason, .. }
            | Command::Remove { reason, .. } => Some(reason.clone()),
            _ => None,
        }
    }

    pub(super) fn user_dice(&self) -> Vec<u32> {
        match self {
            Command::Respond { values, .. } => values.clone(),
            _ => vec![],
        }
    }
}

/// Why a live command was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveError {
    /// Bad input: unknown dice expression, bad override value, and so on.
    Invalid(String),
    /// A combatant, action or stat block does not exist.
    NotFound(String),
    /// The rules forbid the command right now.
    Illegal(String),
    /// A pending prompt must be answered first.
    Pending(String),
    /// The encounter has ended.
    Ended(String),
}

impl std::fmt::Display for LiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) | Self::NotFound(s) | Self::Illegal(s) | Self::Pending(s) | Self::Ended(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for LiveError {}

impl From<EngineError> for LiveError {
    fn from(err: EngineError) -> Self {
        match err {
            EngineError::NotFound(s) => Self::NotFound(s),
            EngineError::Invalid(s) => Self::Invalid(s),
            EngineError::Pending(s) => Self::Pending(s),
            EngineError::Illegal(s) => Self::Illegal(s),
        }
    }
}
