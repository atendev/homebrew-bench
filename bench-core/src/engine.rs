//! Deterministic encounter execution.
//!
//! The engine deliberately accepts structured requests rather than ability
//! prose.  This keeps the rules path shared by live and batch callers.

mod action;
mod attack;
mod behavior;
mod cast;
mod checks;
mod charm;
mod concentration;
mod damage;
mod grapple;
pub(crate) use grapple::{refusal as grapple_refusal, release as release_grapples};
mod hooks;
mod delayed;
mod duration;
mod movement;
mod decider;
mod resist;
pub(crate) mod pre_cast;
mod reaction;
mod repeat;
mod repeat_save;
mod resolve;
mod rolls;
mod scaling;
mod sight;
mod summoned;
mod targets;
mod turn;
mod turn_start;
mod zone;
pub(crate) mod query;
pub(crate) use zone::{can_move, move_cost, move_granted, movable as movable_zones, rammed_by, repick as repick_zone, step_out_of_walls, ZoneRoster};

/// Put up the trait auras of creatures that have joined a fight already under way.
pub(crate) fn raise_auras(state: &mut EncounterState, ids: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    zone::raise_auras(state, ids, &mut events)?;
    Ok(events)
}
pub use action::*;
pub(crate) use behavior::must_leave;
pub use behavior::{is_single_melee_attack, turn_behavior};
pub(crate) use movement::{band_between, fear_bars};
use attack::*;
pub(crate) use cast::*;
pub(crate) use checks::*;
pub use concentration::*;
pub(crate) use damage::*;
use duration::*;
use hooks::*;
use movement::*;
pub(crate) use reaction::*;
pub use repeat::*;
pub use decider::*;
use resist::*;
use repeat_save::*;
use resolve::*;
use summoned::*;
pub use turn::*;
pub(crate) use rolls::*;
pub(crate) use sight::target_blind_reason;
pub use scaling::*;
pub use targets::*;
pub use pre_cast::{lasts, Declaration};
pub(crate) use action::moves_refused;
#[cfg(test)]
pub(crate) use query::{opportunity_eligible, reaction_refusal};
pub(crate) use charm::{charmers, harms as charm_harms, spared_by as aura_spared};

use crate::encounter::Rolled;
use crate::spell::DelayTrigger;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::effect::{
    Magic, MagicResistanceSaves, recharge_minimum, Attack, RiderFrom, ConditionEffect, Duration, Effect, EscapeCheck, EscapeDc, ExtraActionUse, Lighting, ModifierBearer, ModifierChange, ModifierTarget, ReactionTrigger, SpellCaster, RollDisposition, TeleportSubject, Usage,
};
use crate::encounter::{
    SaveImmunity,
    ActionEconomy, ActiveModifier, Combatant, ConditionInstance, EndState, EncounterState,
    PcDice, PendingPrompt, RangeBand,
};
use crate::rng::Stream;
use crate::rules_vintage::RulesVintage;
use crate::rules::{self, all_saves_skip, damage_applies, meets_requirement, save_advantage, save_skip, SaveSkip, SaveSource};
use crate::spell::SpellBook;
use crate::stat_block::{Ability, Condition, DamageType, DeathSaves, StatBlock};

/// What an escape is aimed at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EscapeTarget {
    Condition(Condition),
    /// The `source_ability` of the modifier to escape.
    Ability(String),
}

/// Reads the flattened `condition` or `ability` key of an escape. Serde's own flattened `Option`
/// would read a bad value, or both keys, as no target or either one.
pub(crate) fn escape_target<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<EscapeTarget>, D::Error> {
    #[derive(Deserialize)]
    struct Keys {
        condition: Option<Condition>,
        ability: Option<String>,
    }
    let keys = Keys::deserialize(deserializer)?;
    if keys.condition.is_some() && keys.ability.is_some() {
        return Err(serde::de::Error::custom("an escape names a condition or an ability, not both"));
    }
    Ok(keys.condition.map(EscapeTarget::Condition).or(keys.ability.map(EscapeTarget::Ability)))
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepRequest {
    Action {
        actor_id: String,
        action_id: String,
        target_ids: Vec<String>,
        /// Cast level for every leveled Cast in the action (`bench action --slot`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        slot_level: Option<u8>,
        /// Spend the extra action a modifier grants (Haste) instead of the action.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
        /// The option picked for the action's `choose_one` (`bench action --choose`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choice: Option<String>,
    },
    Move {
        actor_id: String,
        target_id: Option<String>,
        band: RangeBand,
        feet: u32,
        /// Opportunity Attacks taken on this move, resolved in this order
        /// right before the band changes (ADR 0015).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        opportunity: Vec<OpportunityAttack>,
        /// Reactors whose Opportunity Attack window was declined (ADR 0018).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        declined: Vec<String>,
    },
    /// The Disengage action: spends the action, or the extra action with `extra`, and sets
    /// the turn flag.
    Disengage {
        actor_id: String,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        extra: bool,
    },
    /// The live `zone` command: put a creature into a zone or take it out (ADR 0025).
    Zone {
        /// A zone id, or the id of the spell when only one of its zones is up.
        zone: String,
        creature_id: String,
        /// Put the creature in, which fires the zone's `enter`; false takes it out.
        enter: bool,
    },
    /// The live `zone move` command: the caster's granted action moves a cast's zones (ADR 0025).
    ZoneMove {
        /// A zone id, or the id of the spell when only one of its casts is up.
        zone: String,
        /// The new roster; the first is the creature a `moved_into` zone rams.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        creature_ids: Vec<String>,
    },
    /// The Escape action: spends the action on the check a condition's or modifier's `escape`
    /// names and, on a success, ends what it holds. With no `target`, the actor's first escapable
    /// condition, then its first escapable modifier.
    Escape {
        actor_id: String,
        #[serde(default, flatten, deserialize_with = "escape_target", skip_serializing_if = "Option::is_none")]
        target: Option<EscapeTarget>,
    },
    /// Ends the active turn. The legendary actions listed resolve in order
    /// after the turn ends and before the next one starts.
    EndTurn {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        legendary: Vec<LegendaryUse>,
    },
    Respond { values: Vec<u32>, accept: bool },
    RollInitiative(InitiativeOptions),
}

impl StepRequest {
    /// An end-turn with no legendary actions.
    pub fn end_turn() -> Self {
        StepRequest::EndTurn { legendary: vec![] }
    }
}

/// One legendary action taken in the window between two turns. Each costs one
/// of the holder's uses this round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LegendaryUse {
    pub holder_id: String,
    pub action_id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_ids: Vec<String>,
}

/// A creature that may take a legendary action when the active turn ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LegendaryHolder {
    pub id: String,
    pub uses_left: u32,
    /// Legendary actions whose usage allows them now, in stat-block order.
    pub ready_actions: Vec<String>,
}

/// A reactor that takes its Opportunity Attack on a move. Without `attack_id`
/// it uses its first at-will melee attack in stat-block order, looking inside
/// Multiattack steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OpportunityAttack {
    pub reactor_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EngineEvent {
    pub kind: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage: Option<i32>,
    /// Every die behind this event came from a face the user entered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub player_dice: bool,
    /// Hit points a `heal` event restores.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i32>,
    /// The spell a `cast`, `repeat` or `zone` event names, and the spell behind each event a zone's or a
    /// turn-start modifier's firing resolves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_spell: Option<String>,
    /// The cast a zone's firing belongs to (the id the cast's zones share, ADR 0025).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_id: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StepResponse {
    pub events: Vec<EngineEvent>,
    pub digest: serde_json::Value,
    pub pending: Option<PendingPrompt>,
}

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct InitiativeOptions {
    #[serde(default)]
    pub individual: bool,
    #[serde(default)]
    pub surprised: Vec<String>,
    /// Long spells cast once the order is rolled, so they are up at round 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pre_casts: Vec<Declaration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    NotFound(String),
    Invalid(String),
    Pending(String),
    Illegal(String),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(s) | Self::Invalid(s) | Self::Pending(s) | Self::Illegal(s) => f.write_str(s),
        }
    }
}

impl std::error::Error for EngineError {}

/// Resolve one whole action or lifecycle command.
pub fn step(state: &mut EncounterState, request: StepRequest) -> Result<StepResponse, EngineError> {
    let events = step_events(state, request)?;
    Ok(response(state, events))
}

/// Like [`step`] but skips the state digest. Batch runs call this thousands of times.
pub fn step_events(state: &mut EncounterState, request: StepRequest) -> Result<Vec<EngineEvent>, EngineError> {
    if state.pending.is_some() && !matches!(request, StepRequest::Respond { .. }) {
        return Err(EngineError::Pending("answer the pending prompt first".into()));
    }
    let events = match request {
        StepRequest::Action { actor_id, action_id, target_ids, slot_level, extra, choice } => {
            resolve_action(state, &actor_id, &action_id, &target_ids, slot_level, extra, choice.as_deref())?
        }
        StepRequest::Move { actor_id, target_id, band, feet, opportunity, declined } => {
            move_combatant(state, &actor_id, target_id.as_deref(), band, feet, &opportunity, &declined)?
        }
        StepRequest::Disengage { actor_id, extra } => disengage(state, &actor_id, extra)?,
        StepRequest::Zone { zone, creature_id, enter } => zone::command(state, &zone, &creature_id, enter)?,
        StepRequest::ZoneMove { zone, creature_ids } => zone::command_move(state, &zone, &creature_ids)?,
        StepRequest::Escape { actor_id, target } => escape(state, &actor_id, target)?,
        StepRequest::EndTurn { legendary } => end_turn_events(state, &legendary)?,
        StepRequest::Respond { values, accept } => respond(state, values, accept)?,
        StepRequest::RollInitiative(options) => {
            let pre_casts = options.pre_casts.clone();
            let surprised = options.surprised.clone();
            let mut events = roll_initiative(state, options)?;
            events.extend(pre_cast::at_start(state, &pre_casts, &surprised)?);
            events
        }
    };
    let mut events = events;
    settle(state, &mut events);
    Ok(events)
}

/// Ends what a step left unable to hold: a control whose condition is gone, and grapples.
fn settle(state: &mut EncounterState, events: &mut Vec<EngineEvent>) {
    release_control(state);
    grapple::release(state, events);
}

fn book_of(state: &EncounterState) -> Result<SpellBook<'_>, EngineError> {
    state.spell_book().map_err(|e| EngineError::Invalid(e.to_string()))
}

/// Draw a die for `owner`, then swap in a user-entered face when the owner is
/// a PC and the encounter asks for player dice. The draw always happens, so
/// the stream position never depends on the dice mode (ADR 0007).
fn player_roll(state: &mut EncounterState, owner: &str, sides: u32, drawn: u32) -> u32 {
    player_roll_in(state, owner, sides, drawn, true)
}

fn player_roll_in(state: &mut EncounterState, owner: &str, sides: u32, drawn: u32, group_start: bool) -> u32 {
    if state.settings.pc_dice != PcDice::Ask {
        return drawn;
    }
    let is_pc = index_of(state, owner).ok().is_some_and(|i| {
        let c = &state.combatants[i];
        let party_summon = c.summon.is_some() && c.side_id == crate::encounter::PARTY_SIDE;
        party_summon || stat_block(state, c).ok().is_some_and(|b| b.class.is_some())
    });
    if !is_pc {
        return drawn;
    }
    state.player_dice.take(owner, sides, drawn, group_start)
}

/// Run `f` on the encounter stream and keep the stream's position, even when `f` fails.
fn on_stream<T>(state: &mut EncounterState, f: impl FnOnce(&mut EncounterState, &mut Stream) -> Result<T, EngineError>) -> Result<T, EngineError> {
    let mut stream = Stream::from_state(state.rng.clone());
    let result = f(state, &mut stream);
    state.rng = stream.state();
    result
}

/// Run `f` on the encounter stream and keep the stream's position only when `f` succeeds, so a
/// failed step leaves the encounter's stream where it was.
fn on_stream_ok<T>(state: &mut EncounterState, f: impl FnOnce(&mut EncounterState, &mut Stream) -> Result<T, EngineError>) -> Result<T, EngineError> {
    let mut stream = Stream::from_state(state.rng.clone());
    let value = f(state, &mut stream)?;
    state.rng = stream.state();
    Ok(value)
}

fn roll_dice(state: &mut EncounterState, stream: &mut Stream, owner: &str, expression: &str) -> Result<u32, EngineError> {
    let (count, sides) = crate::effect::parse_dice(expression).ok_or_else(|| EngineError::Invalid(format!("invalid dice expression {expression}")))?;
    let mut total = 0;
    for i in 0..count {
        let drawn = stream.roll_die(sides);
        total += player_roll_in(state, owner, sides, drawn, i == 0);
    }
    Ok(total)
}

/// The combatant is neither dead nor down and has no condition in `STOPS_ACTING`.
pub(crate) fn can_act(c: &Combatant) -> bool {
    c.end_state == EndState::Active && !c.conditions.iter().any(|x| incapacitates(x.condition))
}

/// Conditions under which a creature takes no actions: Incapacitated and those that include it.
pub(crate) const STOPS_ACTING: [Condition; 5] = [Condition::Incapacitated, Condition::Paralyzed, Condition::Petrified, Condition::Stunned, Condition::Unconscious];

fn incapacitates(condition: Condition) -> bool {
    STOPS_ACTING.contains(&condition)
}
fn index_of(state: &EncounterState, id: &str) -> Result<usize, EngineError> { state.combatants.iter().position(|c| c.id == id).ok_or_else(|| EngineError::NotFound(format!("combatant {id} not found"))) }
fn stat_block<'a>(state: &'a EncounterState, c: &Combatant) -> Result<&'a StatBlock, EngineError> { state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).map(|s| &s.stat_block).ok_or_else(|| EngineError::NotFound(format!("stat block {} not found", c.stat_block_id))) }
pub(crate) fn event(kind: &str, message: String, actor_id: &str, target_id: &str) -> EngineEvent { EngineEvent { kind: kind.into(), message, actor_id: Some(actor_id.into()), target_id: Some(target_id.into()), roll: None, total: None, damage: None, ..Default::default() } }
fn response(state: &EncounterState, events: Vec<EngineEvent>) -> StepResponse { StepResponse { events, digest: serde_json::to_value(state).unwrap_or(serde_json::Value::Null), pending: state.pending.clone() } }

#[cfg(test)]
mod tests;
