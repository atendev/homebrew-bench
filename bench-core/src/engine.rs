//! Deterministic encounter execution.
//!
//! The engine deliberately accepts structured requests rather than ability
//! prose.  This keeps the rules path shared by live and batch callers.

mod delayed;
mod zone;
pub(crate) use zone::aura_reading;

use crate::encounter::Rolled;
use crate::spell::DelayTrigger;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::effect::{
    recharge_minimum, Attack, RiderFrom, ConditionEffect, Duration, Effect, EscapeCheck, EscapeDc, ExtraActionUse, Lighting, ModifierBearer, ModifierChange, ModifierTarget, ReactionTrigger, SpellCaster, RollDisposition, TeleportSubject, Usage,
};
use crate::encounter::{
    ActionEconomy, ActiveModifier, Combatant, ConditionInstance, EndState, EncounterState,
    PcDice, PendingPrompt, RangeBand,
};
use crate::reaction::{ReactionAnswer, ReactionOption, ReactionWindow, WindowTrigger};
use crate::rng::Stream;
use crate::spell::SpellBook;
use crate::stat_block::{Ability, Condition, DamageType, DeathSaves, StatBlock};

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
    /// The Escape action: spends the action on the check a condition's `escape` names and, on
    /// a success, ends that one instance on the actor. With no `condition`, the actor's first
    /// escapable instance.
    Escape {
        actor_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<Condition>,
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

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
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
    pub pre_casts: Vec<crate::pre_cast::Declaration>,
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

/// Roll initiative and initialize the first turn. PC d20s go through the
/// player dice like every other PC roll, so `pc_dice = ask` prompts for them.
pub fn roll_initiative(
    state: &mut EncounterState,
    options: InitiativeOptions,
) -> Result<Vec<EngineEvent>, EngineError> {
    let mut stream = Stream::from_state(state.rng.clone());
    let mut rolls: HashMap<String, i32> = HashMap::new();
    let mut grouped_rolls: HashMap<String, (u32, bool)> = HashMap::new();
    let mut entered: HashMap<String, bool> = HashMap::new();
    let entrants = state
        .combatants
        .iter()
        .map(|c| Ok((c.id.clone(), c.stat_block_id.clone(), stat_block(state, c)?.initiative)))
        .collect::<Result<Vec<_>, EngineError>>()?;
    for (id, block_id, bonus) in entrants {
        let (d20, marked) = match grouped_rolls.get(&block_id) {
            Some(shared) if !options.individual => *shared,
            _ => {
                let first = stream.roll_die(20);
                let first = player_roll(state, &id, 20, first);
                let d20 = if options.surprised.contains(&id) {
                    let second = stream.roll_die(20);
                    first.min(player_roll_in(state, &id, 20, second, false))
                } else {
                    first
                };
                let shared = (d20, state.player_dice.all_entered_since(&id));
                grouped_rolls.insert(block_id, shared);
                shared
            }
        };
        entered.insert(id.clone(), marked);
        rolls.insert(id, d20 as i32 + bonus);
    }
    state.rng = stream.state();
    state.initiative_order = initiative_order(state, &rolls, !options.individual);
    state.initiative_rolls = rolls.clone();
    state.active_turn = state.initiative_order.first().cloned();
    if state.round == 0 {
        state.round = 1;
    }
    let events = state
        .initiative_order
        .iter()
        .map(|id| EngineEvent {
            kind: "initiative".into(),
            message: format!("{id} rolled {}", rolls[id]),
            actor_id: Some(id.clone()),
            target_id: None,
            roll: None,
            total: rolls.get(id).copied(),
            damage: None,
            player_dice: entered[id],
        })
        .collect();
    Ok(events)
}

fn initiative_order(state: &EncounterState, rolls: &HashMap<String, i32>, grouped: bool) -> Vec<String> {
    let mut ids = state.combatants.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    ids.sort_by_key(|id| {
        let c = state.combatants.iter().find(|c| &c.id == id).expect("id from combatants");
        let group = if grouped { c.stat_block_id.as_str() } else { id.as_str() };
        (-(rolls[id]), group.to_string(), id.clone())
    });
    ids
}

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
        StepRequest::Action { actor_id, action_id, target_ids, slot_level, extra } => {
            resolve_action(state, &actor_id, &action_id, &target_ids, slot_level, extra)?
        }
        StepRequest::Move { actor_id, target_id, band, feet, opportunity, declined } => {
            move_combatant(state, &actor_id, target_id.as_deref(), band, feet, &opportunity, &declined)?
        }
        StepRequest::Disengage { actor_id, extra } => disengage(state, &actor_id, extra)?,
        StepRequest::Zone { zone, creature_id, enter } => zone::command(state, &zone, &creature_id, enter)?,
        StepRequest::Escape { actor_id, condition } => escape(state, &actor_id, condition)?,
        StepRequest::EndTurn { legendary } => end_turn_events(state, &legendary)?,
        StepRequest::Respond { values, accept } => respond(state, values, accept)?,
        StepRequest::RollInitiative(options) => {
            let pre_casts = options.pre_casts.clone();
            let mut events = roll_initiative(state, options)?;
            events.extend(crate::pre_cast::at_start(state, &pre_casts)?);
            events
        }
    };
    Ok(events)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActionSection {
    Action,
    Bonus,
    Reaction,
}

/// The built-in `command` and `dodge` actions of summoned combatants (ADR 0026). `command` is the
/// summoner's bonus action and readies every summon of `bonus_action` command for its next turn.
/// An uncommanded summon may only Dodge, which spends its action and changes nothing else.
/// `None` means the action is an ordinary one for the stat block to resolve.
fn summon_action(state: &mut EncounterState, actor_id: &str, action_id: &str) -> Result<Option<Vec<EngineEvent>>, EngineError> {
    use crate::summon::SummonCommand;
    let i = index_of(state, actor_id)?;
    let reaction = state.combatants[i].summon.is_some() && stat_block(state, &state.combatants[i])?.reactions.iter().any(|a| a.id == action_id);
    if state.active_turn.as_deref().is_some_and(|a| a != actor_id) && (action_id == "command" || (state.combatants[i].summon.is_some() && !reaction)) {
        return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
    }
    if action_id == "command" {
        let held: Vec<usize> = (0..state.combatants.len())
            .filter(|&j| state.combatants[j].end_state == EndState::Active)
            .filter(|&j| state.combatants[j].summon.as_ref().is_some_and(|l| l.summoner == actor_id && l.command == SummonCommand::BonusAction))
            .collect();
        if held.is_empty() {
            if stat_block(state, &state.combatants[i])?.actions.iter().any(|a| a.id == "command") {
                return Ok(None);
            }
            return Err(EngineError::Illegal(format!("{actor_id} has no summons to command")));
        }
        if state.combatants[i].action_economy.bonus_action_used {
            return Err(EngineError::Illegal("bonus action already used".into()));
        }
        state.combatants[i].action_economy.bonus_action_used = true;
        let mut events = vec![];
        for j in held {
            if let Some(link) = state.combatants[j].summon.as_mut() {
                link.commanded = true;
            }
            events.push(event("command", format!("{actor_id} commands {}", state.combatants[j].id), actor_id, &state.combatants[j].id));
        }
        return Ok(Some(events));
    }
    let Some(link) = state.combatants[i].summon.clone() else { return Ok(None) };
    if reaction {
        return Ok(None);
    }
    if link.command == SummonCommand::BonusAction && !link.commanded {
        if action_id != "dodge" {
            return Err(EngineError::Illegal(format!("{actor_id} was not commanded: command first or Dodge")));
        }
        if state.combatants[i].action_economy.action_used {
            return Err(EngineError::Illegal("action already used".into()));
        }
        state.combatants[i].action_economy.action_used = true;
        return Ok(Some(vec![event("dodge", format!("{actor_id} takes the Dodge action"), actor_id, actor_id)]));
    }
    Ok(None)
}

fn resolve_action(
    state: &mut EncounterState,
    actor_id: &str,
    action_id: &str,
    target_ids: &[String],
    slot_level: Option<u8>,
    extra: bool,
) -> Result<Vec<EngineEvent>, EngineError> {
    let actor_index = index_of(state, actor_id)?;
    if !can_act(&state.combatants[actor_index]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    if let Some(events) = summon_action(state, actor_id, action_id)? {
        return Ok(events);
    }
    let repeat = if action_id == "repeat" { repeat_ability(state, actor_id) } else { None };
    let repeating = repeat.is_some();
    let (action, section) = if let Some(ability) = repeat {
        (ability, ActionSection::Bonus)
    } else {
        let block = stat_block(state, &state.combatants[actor_index])?;
        block.actions.iter().find(|a| a.id == action_id).map(|a| (a.clone(), ActionSection::Action))
            .or_else(|| block.bonus_actions.iter().find(|a| a.id == action_id).map(|a| (a.clone(), ActionSection::Bonus)))
            .or_else(|| block.reactions.iter().find(|a| a.id == action_id).map(|a| (a.clone(), ActionSection::Reaction)))
            .ok_or_else(|| EngineError::NotFound(format!("action {action_id} not found")))?
    };
    if section != ActionSection::Reaction {
        if let Some(active) = &state.active_turn {
            if active != actor_id {
                return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
            }
        }
    }
    let mut repeated = None;
    if repeating {
        let grant = state.combatants[actor_index].repeat.clone().ok_or_else(|| EngineError::NotFound(format!("action {action_id} not found")))?;
        if !grant.armed {
            return Err(EngineError::Illegal(format!("{actor_id}'s repeat starts on a later turn")));
        }
        let book = book_of(state)?;
        if let Some(spell) = book.get(&grant.spell_id) {
            check_target_cap(actor_id, spell, grant.level, target_ids.len())?;
        }
        repeated = Some(grant.spell_id);
    }
    if extra {
        if section != ActionSection::Action {
            return Err(EngineError::Illegal(format!("{actor_id}'s extra action can't take {action_id}, which is not an action")));
        }
        let uses = extra_action_left(state, actor_id)?;
        if !extra_action_allows(&uses, &action) {
            return Err(extra_action_refused(actor_id, &uses));
        }
    } else {
        let economy = &state.combatants[actor_index].action_economy;
        let (used, label) = match section {
            ActionSection::Action => (economy.action_used, "action"),
            ActionSection::Bonus => (economy.bonus_action_used, "bonus action"),
            ActionSection::Reaction => (economy.reaction_used, "reaction"),
        };
        if used {
            return Err(EngineError::Illegal(format!("{label} already used")));
        }
    }
    let effects = match slot_level {
        Some(level) if !repeating => with_slot(state, actor_index, &action, level)?,
        _ => action.effects.clone(),
    };
    action_refusal(state, actor_index, &effects, target_ids.len())?;
    if let Some(usage) = &action.usage {
        spend_usage(state, actor_index, action_id, usage)?;
    }
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = Vec::new();
    if let Some(spell_id) = &repeated {
        events.push(event("repeat", format!("{actor_id} repeats {spell_id}"), actor_id, actor_id));
    }
    if extra {
        events.push(event("extra_action", format!("{actor_id} uses its extra action"), actor_id, actor_id));
    }
    let was_reacting = state.reactions.reacting;
    let was_origin = state.reactions.origin.replace(action_id.to_string());
    let was_spell = std::mem::replace(&mut state.by_spell, repeated.is_some());
    state.reactions.reacting |= section == ActionSection::Reaction;
    for effect in effects {
        if matches!(effect, Effect::Disengage) {
            events.push(set_disengaged(state, actor_id, Some(&action.name))?);
            continue;
        }
        let resolved = resolve_effect(state, &mut stream, actor_id, effect, target_ids, &mut events);
        if resolved.is_err() {
            state.reactions.reacting = was_reacting;
            state.reactions.origin = was_origin.clone();
            state.by_spell = was_spell;
        }
        resolved?;
        if state.pending.is_some() {
            break;
        }
    }
    state.reactions.reacting = was_reacting;
    state.reactions.origin = was_origin;
    state.by_spell = was_spell;
    state.rng = stream.state();
    let economy = &mut state.combatants[actor_index].action_economy;
    match section {
        _ if extra => economy.extra_action_used = true,
        ActionSection::Action => economy.action_used = true,
        ActionSection::Bonus => economy.bonus_action_used = true,
        ActionSection::Reaction => economy.reaction_used = true,
    }
    Ok(events)
}

/// The action's effects with every leveled Cast set to the chosen slot level. Refused
/// for a monster, which casts at its stat block's slot level (ADR 0022), and unless the
/// caster has spell slots, the action casts a leveled spell no higher than the slot, and
/// a slot of that level is left. A homebrew spell takes a higher slot only on a cast
/// marked `upcast`.
fn with_slot(
    state: &EncounterState,
    actor_index: usize,
    action: &crate::stat_block::AbilityEntry,
    level: u8,
) -> Result<Vec<Effect>, EngineError> {
    let actor = &state.combatants[actor_index];
    let block = stat_block(state, actor)?;
    if block.class.is_none() {
        return Err(EngineError::Invalid(format!(
            "{} is a monster and casts at the slot level its stat block names, so --slot is for PCs only",
            actor.id
        )));
    }
    if block.spell_slots.is_none() {
        return Err(EngineError::Invalid(format!(
            "{} has no spell slots to choose from",
            actor.id
        )));
    }
    let spells = book_of(state)?;
    let mut effects = action.effects.clone();
    let mut leveled = false;
    for effect in &mut effects {
        let Effect::Cast(cast) = effect else { continue };
        let Some(spell) = spells.get(&cast.spell_id).filter(|s| s.level > 0) else {
            continue;
        };
        check_homebrew_upcast(&action.id, spell, cast, level)?;
        cast.slot_level = Some(level);
        cast_level(spell, cast)?;
        leveled = true;
    }
    if !leveled {
        return Err(EngineError::Invalid(format!(
            "{} casts no leveled spell, so a slot level does not apply",
            action.id
        )));
    }
    spend_slot(actor, block, level)?;
    Ok(effects)
}

/// A homebrew spell takes a slot above its own level only on a cast marked `upcast` (ADR 0022).
pub fn check_homebrew_upcast(action_id: &str, spell: &crate::spell::SpellEffect, cast: &crate::effect::Cast, level: u8) -> Result<(), EngineError> {
    if spell.is_undeclared_upcast(cast, level) {
        return Err(EngineError::Invalid(format!(
            "{action_id}'s cast of homebrew spell {} has upcast false, so a level {level} slot does nothing more than a level {} slot; pass --slot {} or set upcast true on the cast",
            spell.id, spell.level, spell.level
        )));
    }
    Ok(())
}

/// The Disengage action. The flag lasts until the actor's turn ends.
fn disengage(state: &mut EncounterState, actor_id: &str, extra: bool) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    if !can_act(&state.combatants[i]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    refuse_uncommanded(&state.combatants[i])?;
    if state.active_turn.as_deref().is_some_and(|active| active != actor_id) {
        return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
    }
    if extra {
        let uses = extra_action_left(state, actor_id)?;
        if !(uses.is_empty() || uses.contains(&ExtraActionUse::Disengage)) {
            return Err(extra_action_refused(actor_id, &uses));
        }
        let economy = &mut state.combatants[i].action_economy;
        economy.extra_action_used = true;
        economy.disengaged = true;
        return Ok(vec![
            event("extra_action", format!("{actor_id} uses its extra action"), actor_id, actor_id),
            event("disengage", format!("{actor_id} takes the Disengage action"), actor_id, actor_id),
        ]);
    }
    let economy = &mut state.combatants[i].action_economy;
    if economy.action_used {
        return Err(EngineError::Illegal("action already used".into()));
    }
    economy.action_used = true;
    economy.disengaged = true;
    Ok(vec![event("disengage", format!("{actor_id} takes the Disengage action"), actor_id, actor_id)])
}

/// The modifier of an escape check for `combatant`: the stat block's `skills` entry (`athletics`,
/// `acrobatics`, matched ignoring case) if it has one, else the raw ability modifier; `best` takes
/// the higher of the two.
pub(crate) fn escape_modifier(block: &StatBlock, check: EscapeCheck) -> i32 {
    let skill = |name: &str, ability: Ability| {
        block.skills.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map_or_else(|| block.ability_scores.modifier(ability), |(_, v)| *v)
    };
    let athletics = || skill("athletics", Ability::Str);
    let acrobatics = || skill("acrobatics", Ability::Dex);
    match check {
        EscapeCheck::StrengthAthletics => athletics(),
        EscapeCheck::DexterityAcrobatics => acrobatics(),
        EscapeCheck::Best => athletics().max(acrobatics()),
    }
}

/// The index of the condition an escape on `condition` would try: the first escapable instance
/// of that condition, or of any.
pub(crate) fn escapable_condition(combatant: &Combatant, condition: Option<Condition>) -> Option<usize> {
    combatant.conditions.iter().position(|c| c.escape.is_some() && condition.map_or(true, |wanted| c.condition == wanted))
}

/// The DC an instance's escape rolls against. An escape still holding `spell` never took a DC and
/// reads DC 10, as an unbound repeat save does.
pub(crate) fn escape_dc(escape: &crate::effect::Escape) -> i32 {
    match escape.dc {
        EscapeDc::Fixed(dc) => dc,
        EscapeDc::Spell => 10,
    }
}

/// An uncommanded `bonus_action` summon may only Dodge: Disengage and Escape are refused like any other action.
fn refuse_uncommanded(c: &Combatant) -> Result<(), EngineError> {
    match &c.summon {
        Some(l) if l.command == crate::summon::SummonCommand::BonusAction && !l.commanded => Err(EngineError::Illegal(format!("{} was not commanded: command first or Dodge", c.id))),
        _ => Ok(()),
    }
}

fn escape(state: &mut EncounterState, actor_id: &str, condition: Option<Condition>) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    refuse_uncommanded(&state.combatants[i])?;
    if !can_act(&state.combatants[i]) {
        return Err(EngineError::Illegal(format!("{actor_id} cannot act")));
    }
    if state.active_turn.as_deref().is_some_and(|active| active != actor_id) {
        return Err(EngineError::Illegal(format!("{actor_id} is not the active combatant")));
    }
    if state.combatants[i].action_economy.action_used {
        return Err(EngineError::Illegal("action already used".into()));
    }
    let Some(index) = escapable_condition(&state.combatants[i], condition) else {
        let what = condition.map_or("any condition".to_string(), |c| format!("{c:?}").to_lowercase());
        return Err(EngineError::Illegal(format!("{actor_id} has no {what} it can escape")));
    };
    let instance = state.combatants[i].conditions[index].clone();
    let escape = instance.escape.expect("escapable_condition picks an instance with an escape");
    let modifier = escape_modifier(stat_block(state, &state.combatants[i])?, escape.check);
    let dc = escape_dc(&escape);
    let mut stream = Stream::from_state(state.rng.clone());
    let drawn = stream.roll_die(20);
    let roll = player_roll(state, actor_id, 20, drawn);
    state.rng = stream.state();
    let total = roll as i32 + modifier;
    let success = total >= dc;
    state.combatants[i].action_economy.action_used = true;
    let name = format!("{:?}", instance.condition).to_lowercase();
    let marked = state.player_dice.all_entered_since(actor_id);
    let message = format!("{actor_id} {} to escape {name} (check {total} against DC {dc})", if success { "succeeds" } else { "fails" });
    let mut events = vec![EngineEvent { roll: Some(roll), total: Some(total), player_dice: marked, ..event("escape", message, actor_id, actor_id) }];
    if success {
        state.combatants[i].conditions.remove(index);
        events.push(event("condition_end", format!("{actor_id} is no longer {name}"), actor_id, actor_id));
    }
    Ok(events)
}

fn set_disengaged(state: &mut EncounterState, actor_id: &str, by: Option<&str>) -> Result<EngineEvent, EngineError> {
    let i = index_of(state, actor_id)?;
    state.combatants[i].action_economy.disengaged = true;
    let message = match by {
        Some(name) => format!("{actor_id} uses {name} to Disengage"),
        None => format!("{actor_id} disengages"),
    };
    Ok(event("disengage", message, actor_id, actor_id))
}

fn extra_action_grant(state: &EncounterState, actor_id: &str) -> Option<Vec<ExtraActionUse>> {
    let mut uses = Vec::new();
    let mut granted = false;
    let mut any = false;
    for m in state.modifiers_on(actor_id) {
        let ModifierTarget::ExtraAction { only } = &m.target else { continue };
        granted = true;
        any |= only.is_empty();
        for u in only {
            if !uses.contains(u) {
                uses.push(*u);
            }
        }
    }
    granted.then(|| if any { vec![] } else { uses })
}

fn extra_action_left(state: &EncounterState, actor_id: &str) -> Result<Vec<ExtraActionUse>, EngineError> {
    let uses = extra_action_grant(state, actor_id).ok_or_else(|| EngineError::Illegal(format!("{actor_id} has no extra action")))?;
    if state.combatants[index_of(state, actor_id)?].action_economy.extra_action_used {
        return Err(EngineError::Illegal("extra action already used".into()));
    }
    Ok(uses)
}

fn extra_action_refused(actor_id: &str, uses: &[ExtraActionUse]) -> EngineError {
    let uses: Vec<&str> = uses.iter().map(|u| u.as_str()).collect();
    EngineError::Illegal(format!("{actor_id}'s extra action allows only {}", uses.join(", ")))
}

/// The uses of the extra action `actor_id` can take now, or `None` when it has none: no
/// `extra_action` modifier applies to it, it spent the extra action this turn, or it can't act.
/// An empty list allows any action. Several applying modifiers give one extra action whose uses
/// join, and any empty list among them allows any action.
pub fn extra_action_uses(state: &EncounterState, actor_id: &str) -> Option<Vec<ExtraActionUse>> {
    let c = state.combatants.iter().find(|c| c.id == actor_id)?;
    if !can_act(c) || c.action_economy.extra_action_used {
        return None;
    }
    extra_action_grant(state, actor_id)
}

/// Whether an extra action limited to `uses` may take `action` from the stat block's actions.
/// `one_attack` allows an action whose effects are exactly one Attack with one target; an
/// empty list allows any action. Disengage is the `disengage` use and not an action entry.
pub fn extra_action_allows(uses: &[ExtraActionUse], action: &crate::stat_block::AbilityEntry) -> bool {
    uses.is_empty()
        || (uses.contains(&ExtraActionUse::OneAttack) && matches!(action.effects.as_slice(), [Effect::Attack(a)] if a.target_count == 1))
}

/// The resource a usage draws on: its group's pool when it names one, else the ability's own.
fn usage_key(actor_id: &str, ability_id: &str, usage: &Usage) -> String {
    match usage {
        Usage::Recharge { group: Some(group), .. } | Usage::PerDay { group: Some(group), .. } => format!("{actor_id}:{group}"),
        _ => format!("{actor_id}:{ability_id}"),
    }
}

fn can_spend(state: &EncounterState, actor_index: usize, action_id: &str, usage: &Usage) -> Result<(), EngineError> {
    let actor = &state.combatants[actor_index];
    let key = usage_key(&actor.id, action_id, usage);
    let resources = &actor.resources;
    match usage {
        Usage::AtWill => {}
        Usage::Recharge { .. } => {
            if resources.get(&key).copied().unwrap_or(1) <= 0 {
                return Err(EngineError::Illegal(format!("{action_id} is not recharged")));
            }
        }
        Usage::PerDay { uses, .. } | Usage::PerRest { uses, .. } => {
            if resources.get(&key).copied().unwrap_or(0) >= *uses as i32 {
                return Err(EngineError::Illegal(format!("{action_id} has no uses remaining")));
            }
        }
        Usage::CooldownUntilNextTurn => {
            if resources.get(&key).copied().unwrap_or(1) <= 0 {
                return Err(EngineError::Illegal(format!("{action_id} is on cooldown")));
            }
        }
    }
    Ok(())
}

fn spend_usage(state: &mut EncounterState, actor_index: usize, action_id: &str, usage: &Usage) -> Result<(), EngineError> {
    can_spend(state, actor_index, action_id, usage)?;
    let key = usage_key(&state.combatants[actor_index].id, action_id, usage);
    let resources = &mut state.combatants[actor_index].resources;
    match usage {
        Usage::AtWill => {}
        Usage::Recharge { .. } => {
            let remaining = resources.get(&key).copied().unwrap_or(1);
            resources.insert(key, remaining - 1);
        }
        Usage::PerDay { .. } | Usage::PerRest { .. } => {
            let used = resources.get(&key).copied().unwrap_or(0);
            resources.insert(key, used + 1);
        }
        Usage::CooldownUntilNextTurn => {
            resources.insert(key, 0);
        }
    }
    Ok(())
}

/// A damage rider that a hit carries: the dice, their type, and the ability that made it.
struct HitRider {
    dice: String,
    damage_type: DamageType,
    name: Option<String>,
}

/// The damage riders on a hit by `actor_id` on `target_id` (ADR 0031), in the order they roll:
/// marks the target carries from `actor_id`, then riders `actor_id` carries. Only an attack roll
/// the rider's filter matches carries one.
fn hit_riders(state: &EncounterState, actor_id: &str, target_id: &str, attack: &Attack, engaged: bool) -> Vec<HitRider> {
    let carried = |bearer: &str, wanted: RiderFrom, from_actor: bool| -> Vec<HitRider> {
        state
            .modifiers_on(bearer)
            .filter(|m| !from_actor || m.source.as_deref() == Some(actor_id))
            .filter_map(|m| match &m.target {
                ModifierTarget::ExtraDamage { dice, damage_type, from, attack: filter }
                    if *from == wanted && filter.matches_roll(attack, state.by_spell, engaged) =>
                {
                    Some(HitRider { dice: dice.clone(), damage_type: *damage_type, name: m.source_ability.clone() })
                }
                _ => None,
            })
            .collect()
    };
    let mut riders = carried(target_id, RiderFrom::Source, true);
    riders.extend(carried(actor_id, RiderFrom::Bearer, false));
    riders
}

/// Resolves one effect a spell makes outside its cast turn (a zone moment, a delayed effect), so
/// an attack roll inside it counts as a spell's (`weapon` riders skip it, ADR 0031).
fn resolve_spell_effect(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    effect: Effect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let was_spell = std::mem::replace(&mut state.by_spell, true);
    let resolved = resolve_effect(state, stream, actor_id, effect, target_ids, events);
    state.by_spell = was_spell;
    resolved
}

fn resolve_effect(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    effect: Effect,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    match effect {
        Effect::Attack(attack) => {
            for target_id in target_ids.iter().take(attack.target_count.max(1) as usize) {
                let retargeted = retarget_if_down(state, actor_id, target_id);
                let target_id = &retargeted;
                let target_index = index_of(state, target_id)?;
                let target = state.combatants[target_index].clone();
                let actor = state.combatants[index_of(state, actor_id)?].clone();
                let advantage = disposition(state, &actor, &target, &attack);
                let mut sources = lighting_sources(state, &actor, Roll::Attack);
                if in_close_combat(state, &actor, &target, &attack, Within::Held) {
                    sources.push((RollDisposition::Disadvantage, CLOSE_COMBAT.into()));
                }
                let note = disposition_note(advantage, sources);
                let d20a = stream.roll_die(20);
                let d20a = player_roll(state, actor_id, 20, d20a);
                let d20b = stream.roll_die(20);
                let d20b = if matches!(advantage, RollDisposition::Normal) { d20b } else { player_roll_in(state, actor_id, 20, d20b, false) };
                let natural = match advantage {
                    RollDisposition::Advantage => d20a.max(d20b),
                    RollDisposition::Disadvantage => d20a.min(d20b),
                    RollDisposition::Normal => d20a,
                };
                let (die, die_note) = bonus_dice(state, stream, actor_id, |t| *t == ModifierTarget::AttackRolls)?;
                let note = note + &die_note;
                let total = natural as i32 + attack.modifier + attack_modifier(state, &actor)? + die;
                let base_ac = stat_block(state, &target)?.armor_class.first().map(|a| a.value).unwrap_or(10);
                let ac = base_ac + ac_modifier(state, &target);
                let natural_20 = natural == 20;
                let mut hit = natural_20 || (natural != 1 && total >= ac);
                let automatic = automatic_critical(&actor, &target);
                let critical = natural_20 || automatic.is_some();
                let why_critical = match automatic {
                    Some(why) if hit && !natural_20 => format!(" (critical: {why}, within 5 feet)"),
                    _ => String::new(),
                };
                let marked = state.player_dice.all_entered_since(actor_id);
                events.push(EngineEvent {
                    kind: "attack".into(),
                    message: format!("{} attacks {}: {} vs AC {} ({}){why_critical}{note}", actor.name, target.name, total, ac, if hit { "hit" } else { "miss" }),
                    actor_id: Some(actor_id.into()),
                    target_id: Some(target_id.clone()),
                    roll: Some(natural),
                    total: Some(total),
                    damage: None,
                    player_dice: marked,
                });
                if hit && state.settings.reaction_windows {
                    let trigger = WindowTrigger::Hit { attacker_id: actor_id.into(), total, ac, critical };
                    if let Some(window) = hit_window(state, target_index, &attack, trigger) {
                        let answer = ask(state, window.clone(), events);
                        if let Some(ReactionAnswer::Take(id)) = answer {
                            let name = window.option(&id).ok_or_else(|| EngineError::Invalid(format!("{target_id} has no reaction {id} for this hit")))?.name.clone();
                            events.push(event("reaction", format!("REACTION {target_id}: {name} (hit by {actor_id})"), target_id, actor_id));
                            state.rng = stream.state();
                            let resolved = resolve_action(state, target_id, &id, &[actor_id.to_string()], None, false);
                            events.extend(blame_reaction(state, target_id, &id, resolved)?);
                            *stream = Stream::from_state(state.rng.clone());
                            let ac = base_ac + ac_modifier(state, &state.combatants[target_index]);
                            hit = natural_20 || (natural != 1 && total >= ac);
                            events.push(EngineEvent {
                                kind: "attack_rechecked".into(),
                                message: format!("{} attacks {}: {} vs AC {} ({}) after {name}", actor.name, target.name, total, ac, if hit { "hit" } else { "miss" }),
                                actor_id: Some(actor_id.into()),
                                target_id: Some(target_id.clone()),
                                roll: None,
                                total: Some(total),
                                damage: None,
                                player_dice: false,
                            });
                            let clauses = stat_block(state, &state.combatants[target_index])?.reactions.iter().find(|a| a.id == id).map(|a| a.agent_clauses.clone()).unwrap_or_default();
                            for clause in clauses {
                                events.push(event("agent_clause", format!("{target_id} {name}, agent clause: {clause}"), target_id, actor_id));
                            }
                        }
                    }
                }
                note_roll(state, actor_id, target_id, DelayTrigger::Hit, hit);
                if hit {
                    let mut damage = 0;
                    for die in attack.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
                        let mut amount = roll_dice(state, stream, actor_id, &die.dice)? as i32 + die.modifier;
                        if critical {
                            amount += roll_dice(state, stream, actor_id, &die.dice)? as i32;
                        }
                        damage += adjust_damage(state, &target, amount, die.damage_type);
                    }
                    let engaged = Within::Held.reaches(&actor, &target);
                    for rider in hit_riders(state, actor_id, &target.id, &attack, engaged) {
                        let mut amount = roll_dice(state, stream, actor_id, &rider.dice)? as i32;
                        if critical {
                            amount += roll_dice(state, stream, actor_id, &rider.dice)? as i32;
                        }
                        let amount = adjust_damage(state, &target, amount, rider.damage_type);
                        damage += amount;
                        let name = rider.name.as_deref().unwrap_or("a damage rider");
                        events.push(event("rider", format!("{name} adds {amount} {:?} damage to {}'s hit on {}", rider.damage_type, actor.name, target.name), actor_id, &target.id));
                    }
                    let marked = state.player_dice.all_entered_since(actor_id);
                    apply_damage(state, stream, &target.id, damage, Some(actor_id), marked, critical, events)?;
                    for effect in &attack.on_hit {
                        resolve_effect(state, stream, actor_id, effect.clone(), &[target_id.clone()], events)?;
                    }
                }
                end_triggering_attack(state, stream, target_id, events)?;
            }
        }
        Effect::Damage(damage) => {
            let amount = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let marked = state.player_dice.all_entered_since(actor_id);
            for target_id in target_ids {
                let target = state.combatants[index_of(state, target_id)?].clone();
                if !damage_applies(&target, actor_id, &damage) {
                    continue;
                }
                let amount = adjust_damage(state, &target, amount, damage.damage_type);
                apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
            }
        }
        Effect::SavingThrow(save) => {
            for target_id in target_ids {
                resolve_save(state, stream, actor_id, target_id, &save, events)?;
            }
        }
        Effect::Condition(condition) => {
            for target_id in target_ids {
                let index = index_of(state, target_id)?;
                let immune = stat_block(state, &state.combatants[index])?.condition_immunities.contains(&condition.condition);
                if !immune {
                    state.combatants[index].conditions.push(ConditionInstance {
                        condition: condition.condition,
                        duration: condition.duration.clone(),
                        source: Some(actor_id.into()),
                        ends_on_damage: condition.ends_on_damage,
                        started_round: state.round,
                        source_ability: condition.source_ability.clone().filter(|_| state.settings.repeat_saves),
                        zone: None,
                        escape: condition.escape,
                    });
                    events.push(event("condition",format!("{target_id} is {}", format!("{:?}", condition.condition).to_lowercase()), actor_id, target_id));
                    if incapacitates(condition.condition) {
                        break_concentration(state, stream, target_id, events)?;
                    }
                }
            }
        }
        Effect::TimedModifier(modifier) => {
            let on_actor = modifier.bearer == ModifierBearer::Actor || matches!(modifier.duration, Duration::TriggeringAttack);
            let bearers = if on_actor { vec![actor_id.to_string()] } else { target_ids.to_vec() };
            if bearers.is_empty() {
                let ability = modifier.source_ability.as_deref().unwrap_or("this ability");
                return Err(EngineError::Illegal(format!("{ability} needs a target for its modifier")));
            }
            let what = modifier.source_ability.as_deref().unwrap_or("a timed modifier");
            for bearer in bearers {
                index_of(state, &bearer)?;
                events.push(event("modifier", format!("{bearer} gains {what} from {actor_id}"), actor_id, &bearer));
                state.active_modifiers.push(ActiveModifier {
                    target: modifier.target.clone(),
                    change: modifier.change.clone(),
                    remaining: modifier.duration.clone(),
                    source: Some(actor_id.into()),
                    bearer: Some(bearer),
                    source_ability: modifier.source_ability.clone(),
                    ends_on_damage: modifier.ends_on_damage,
                    on_end: modifier.on_end.clone(),
                    started_round: state.round,
                });
            }
        }
        Effect::ForcedMove(movement) => {
            for target_id in target_ids {
                apply_forced_move(state, actor_id, target_id, movement.feet, &movement.direction, events)?;
                zone::after_change(state, stream, &[target_id.as_str()], &[target_id.as_str(), actor_id], events)?;
            }
        }
        Effect::Heal(heal) => {
            let rolled = match &heal.dice {
                Some(dice) => roll_dice(state, stream, actor_id, dice)? as i32,
                None => 0,
            };
            let amount = rolled + heal.modifier;
            let marked = state.player_dice.all_entered_since(actor_id);
            for target_id in target_ids {
                let i = index_of(state, target_id)?;
                state.combatants[i].hp = (state.combatants[i].hp.max(0) + amount).min(state.combatants[i].max_hp);
                // Restore from unconscious if healed above 0
                if state.combatants[i].hp > 0 && state.combatants[i].end_state == EndState::Unconscious {
                    state.combatants[i].end_state = EndState::Active;
                    state.combatants[i].death_saves = DeathSaves::default();
                    events.push(EngineEvent { player_dice: marked, ..event("revive", format!("{target_id} regains consciousness"), actor_id, target_id) });
                }
                events.push(EngineEvent { player_dice: marked, ..event("heal", format!("{target_id} regains {amount} HP"), actor_id, target_id) });
            }
        }
        Effect::TempHp(temp) => {
            let amount = roll_dice(state, stream, actor_id, &temp.dice)? as i32 + temp.modifier;
            let marked = state.player_dice.all_entered_since(actor_id);
            for target_id in if target_ids.is_empty() {
                vec![actor_id.to_string()]
            } else {
                target_ids.to_vec()
            } {
                let i = index_of(state, &target_id)?;
                state.combatants[i].temp_hp = state.combatants[i].temp_hp.max(amount);
                let message = format!("{target_id} gains {amount} temporary HP");
                events.push(EngineEvent { player_dice: marked, ..event("temp_hp", message, actor_id, &target_id) });
            }
        }
        Effect::Teleport(teleport) => {
            let subjects = match teleport.subject {
                TeleportSubject::Actor => vec![actor_id.to_string()],
                TeleportSubject::Target => target_ids.to_vec(),
            };
            if subjects.is_empty() {
                return Err(EngineError::Illegal("a teleport of its target needs a target".into()));
            }
            for subject in subjects {
                let i = index_of(state, &subject)?;
                if state.settings.teleport_near {
                    let mut freed = state.combatants[i].engagement.clone();
                    freed.extend(state.combatants.iter().filter(|c| c.engagement.contains(&subject)).map(|c| c.id.clone()));
                    for other in freed {
                        if let Some(band) = state.combatants[i].ranges.get_mut(&other) {
                            *band = RangeBand::Near;
                        }
                        if let Some(band) = state.combatants.iter_mut().find(|c| c.id == other).and_then(|c| c.ranges.get_mut(&subject)) {
                            *band = RangeBand::Near;
                        }
                    }
                }
                state.combatants[i].engagement.clear();
                for c in &mut state.combatants {
                    c.engagement.retain(|id| id != &subject);
                }
                events.push(event("teleport", format!("{subject} teleports up to {} feet", teleport.range), actor_id, &subject));
                zone::after_change(state, stream, &[subject.as_str()], &[subject.as_str()], events)?;
            }
        }
        Effect::MoveThenAttack(movement) => {
            let i = index_of(state, actor_id)?;
            if !movement_affordable(state, i, movement.move_feet) {
                return Err(EngineError::Illegal(MOVEMENT_UNAFFORDABLE.into()));
            }
            state.combatants[i].action_economy.movement_used_feet += movement.move_feet;
            resolve_nested_action(state, stream, actor_id, &movement.attack_id, target_ids, events)?;
        }
        Effect::Multiattack(multi) => {
            resolve_multiattack_steps(state, stream, actor_id, multi.steps, target_ids, events)?;
        }
        Effect::UseAction(use_action) => {
            resolve_nested_action(state, stream, actor_id, &use_action.action_id, target_ids, events)?;
        }
        Effect::Cast(cast) => {
            events.push(event("cast", format!("{} casts {}", actor_id, cast.spell_id), actor_id, actor_id));
            cast_spell(state, stream, actor_id, &cast, target_ids, events)?;
        }
        Effect::RollModifier(_) | Effect::NoProvoke | Effect::SeeInvisible => {}
        Effect::BreakConcentration => {
            for id in target_ids {
                break_concentration(state, stream, id, events)?;
            }
        }
        Effect::CounterSpell(counter) => {
            for target_id in target_ids {
                if !save_succeeds(state, stream, actor_id, target_id, Ability::Con, counter.dc, events)? {
                    let spell = state.reactions.casting.clone().unwrap_or_else(|| "the spell".into());
                    events.push(event("spell_countered", format!("{target_id}'s {spell} is countered by {actor_id} (slot not expended)"), actor_id, target_id));
                    state.reactions.countered = true;
                }
            }
        }
        Effect::Summon(summon) => resolve_summon(state, actor_id, &summon, events)?,
        Effect::Disengage => events.push(set_disengaged(state, actor_id, None)?),
        Effect::Area(area) => {
            events.push(event("area", format!("{} creates an area effect", actor_id), actor_id, actor_id));
            let count = area.target_count.map_or(target_ids.len(), |n| n.max(1) as usize);
            let hit: Vec<String> = target_ids.iter().take(count).cloned().collect();
            resolve_effect(state, stream, actor_id, *area.effect, &hit, events)?;
        }
        Effect::Zone(_) => return Err(EngineError::Invalid("a zone resolves only as a top-level effect of a spell".into())),
    }
    Ok(())
}

/// One saving throw by `target_id` against `dc`, logged as a `save` event.
fn save_succeeds(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    target_id: &str,
    ability: Ability,
    dc: i32,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let target = state.combatants[index_of(state, target_id)?].clone();
    let block = stat_block(state, &target)?;
    let modifier = block.saving_throws.get(&ability).copied()
        .unwrap_or_else(|| block.ability_scores.modifier(ability))
        + save_modifier(state, &target, ability);
    if let Some(message) = automatic_save_failure(&target, ability) {
        events.push(event("save", message, actor_id, target_id));
        return Ok(false);
    }
    let (roll, note) = save_d20(state, stream, target_id, ability)?;
    let (die, die_note) = save_dice(state, stream, target_id, ability)?;
    let modifier = modifier + die;
    let success = roll as i32 + modifier >= dc;
    let marked = state.player_dice.all_entered_since(target_id);
    events.push(EngineEvent {
        kind: "save".into(),
        message: format!("{target_id} {} the save{note}{die_note}", if success { "passes" } else { "fails" }),
        actor_id: Some(actor_id.into()),
        target_id: Some(target_id.into()),
        roll: Some(roll),
        total: Some(roll as i32 + modifier),
        damage: None,
        player_dice: marked,
    });
    Ok(success)
}

fn resolve_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    target_id: &str,
    save: &crate::effect::SavingThrow,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let target = state.combatants[index_of(state, target_id)?].clone();
    let creature_type = stat_block(state, &target)?.creature_type.clone();
    if !save.reaches(&creature_type) {
        events.push(event("no_effect", format!("{target_id} is {creature_type}, which this effect does not reach"), actor_id, target_id));
        return Ok(());
    }
    let success = save_succeeds(state, stream, actor_id, target_id, save.ability, save.dc, events)?;
    note_roll(state, actor_id, target_id, DelayTrigger::FailedSave, !success);
    if !success {
        for effect in &save.on_failure {
            let mut effect = effect.clone();
            if state.settings.repeat_saves {
                bind_repeat_dc(&mut effect, save.dc);
            }
            bind_escape_dc(&mut effect, save.dc);
            resolve_effect(state, stream, actor_id, effect, &[target_id.to_string()], events)?;
        }
        record_repeat_damage(state, actor_id, target_id, save);
        for damage in save.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
            let amount = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, amount, damage.damage_type);
            let marked = state.player_dice.all_entered_since(actor_id);
            apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
        }
    } else if save.no_damage_on_success {
        // no damage on success
    } else if save.half_on_success {
        for damage in save.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
            let rolled = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, rolled, damage.damage_type) / 2;
            let marked = state.player_dice.all_entered_since(actor_id);
            apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
        }
    } else {
        for damage in save.damage.iter().filter(|d| damage_applies(&target, actor_id, d)) {
            let amount = roll_dice(state, stream, actor_id, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, amount, damage.damage_type);
            let marked = state.player_dice.all_entered_since(actor_id);
            apply_damage(state, stream, target_id, amount, Some(actor_id), marked, false, events)?;
        }
    }
    Ok(())
}

/// Leaves the save's `repeat_damage` on `target_id` for its repeat-save group (ADR 0032), replacing an
/// earlier record of the same group. Nothing is left without `settings.repeat_saves` or when no instance
/// of the group landed.
fn record_repeat_damage(state: &mut EncounterState, actor_id: &str, target_id: &str, save: &crate::effect::SavingThrow) {
    if !state.settings.repeat_saves || save.repeat_damage.is_empty() {
        return;
    }
    let Ok((ability, name)) = save.repeat_group() else { return };
    let Ok(i) = index_of(state, target_id) else { return };
    let same = |duration: &Duration, source: &Option<String>, source_ability: &Option<String>| {
        matches!(duration, Duration::UntilSave { ability: a, dc: Some(dc), .. } if *a == ability && *dc == save.dc)
            && source.as_deref() == Some(actor_id)
            && source_ability.as_deref() == Some(name)
    };
    let landed = state.combatants[i].conditions.iter().any(|c| same(&c.duration, &c.source, &c.source_ability))
        || state.active_modifiers.iter().any(|m| m.bearer() == Some(target_id) && same(&m.remaining, &m.source, &m.source_ability));
    if !landed {
        return;
    }
    state.repeat_damage.retain(|r| !r.is_group(target_id, Some(actor_id), name, ability, Some(save.dc)));
    state.repeat_damage.push(crate::encounter::RepeatDamage {
        bearer: target_id.into(),
        source: actor_id.into(),
        source_ability: name.into(),
        ability,
        dc: save.dc,
        damage: save.repeat_damage.clone(),
    });
}

fn resolve_multiattack_steps(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    steps: Vec<crate::effect::MultiattackStep>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    use crate::effect::MultiattackStep;
    for step in steps {
        match step {
            MultiattackStep::Action { action_id, count, cast } => {
                for _ in 0..count {
                    resolve_multiattack_slot(state, stream, actor_id, &action_id, cast.as_ref(), target_ids, events)?;
                }
            }
            MultiattackStep::Choice { options, pick } => {
                // Phase 1 default: pick the first `pick` distinct options deterministically.
                // Live mode will later pause with a pending prompt for these picks; the batch
                // tactics policy will supply them as part of its plan. When that lands, the
                // engine will use those picks instead of this deterministic fallback.
                let pick = pick.min(options.len() as u32);
                let chosen: Vec<usize> = match state.player_dice.picks.pop_front() {
                    Some(indexes) => indexes.into_iter().filter(|i| *i < options.len()).take(pick as usize).collect(),
                    None => (0..pick as usize).collect(),
                };
                for opt in chosen.into_iter().map(|i| options[i].clone()) {
                    let label = opt.cast.as_ref().map_or(opt.action_id.as_str(), |c| c.spell_id.as_str());
                    events.push(multiattack_choice_event(actor_id, label));
                    for _ in 0..opt.count {
                        resolve_multiattack_slot(state, stream, actor_id, &opt.action_id, opt.cast.as_ref(), target_ids, events)?;
                    }
                }
            }
            MultiattackStep::Alternatives { sets } => {
                // Same deterministic fallback as `Choice`: the first set, until live prompts
                // and the batch tactics policy supply the pick.
                let index = state.player_dice.picks.pop_front().and_then(|v| v.first().copied()).unwrap_or(0);
                let Some(set) = sets.into_iter().nth(index) else { continue };
                events.push(multiattack_choice_event(actor_id, &format!("alternative {}", index + 1)));
                resolve_multiattack_steps(state, stream, actor_id, set, target_ids, events)?;
            }
        }
    }
    Ok(())
}

fn multiattack_choice_event(actor_id: &str, choice: &str) -> EngineEvent {
    EngineEvent {
        kind: "multiattack_choice".into(),
        message: format!("{actor_id} chooses {choice} for multiattack"),
        actor_id: Some(actor_id.into()),
        target_id: None,
        roll: None,
        total: None,
        damage: None,
        player_dice: false,
    }
}

fn resolve_multiattack_slot(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    action_id: &str,
    cast: Option<&crate::effect::Cast>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let Some(cast) = cast else {
        return resolve_nested_action(state, stream, actor_id, action_id, target_ids, events);
    };
    let i = index_of(state, actor_id)?;
    if !stat_block(state, &state.combatants[i])?.actions.iter().any(|a| a.id == action_id) {
        return Err(EngineError::NotFound(format!("action {action_id} not found")));
    }
    resolve_effect(state, stream, actor_id, Effect::Cast(cast.clone()), target_ids, events)
}

fn cast_spell(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    cast: &crate::effect::Cast,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let spell_id = cast.spell_id.as_str();
    // In phase 1, spell effects are resolved from the spell effects file.
    // If the spell is not found, the cast is treated as unmodeled and logged only.
    let spell_effects = match state.spell_book() {
        Ok(effects) => effects,
        Err(_) => {
            events.push(event("unmodeled_cast", format!("{} casts {} (spell effects file unavailable)", actor_id, spell_id), actor_id, actor_id));
            return Ok(());
        }
    };
    let spell = match spell_effects.get(spell_id) {
        Some(s) => s.clone(),
        None => {
            events.push(event("unmodeled_cast", format!("{} casts {} (not in effects file)", actor_id, spell_id), actor_id, actor_id));
            return Ok(());
        }
    };
    let level = cast_level(&spell, cast)?;
    check_target_cap(actor_id, &spell, level, target_ids.len())?;
    let i = index_of(state, actor_id)?;
    let effects = cast_effects(&spell, level, Some(stat_block(state, &state.combatants[i])?))?.effects;
    if spell.level > 0 && state.settings.spell_cast_windows && !state.reactions.reacting && spell_cast_countered(state, stream, i, spell_id, level, target_ids, events)? {
        return Ok(());
    }
    commit_cast(state, stream, actor_id, &spell, level, effects, target_ids, events)
}

/// Casts `spell` before the fight's first turn: the slot and concentration are taken as for any
/// cast, but no action is spent and no spell-cast window opens.
pub(crate) fn pre_cast_spell(
    state: &mut EncounterState,
    caster_id: &str,
    spell: &crate::spell::SpellEffect,
    level: u8,
    effects: Vec<Effect>,
    target_ids: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = vec![event("cast", format!("{caster_id} casts {}", spell.id), caster_id, caster_id)];
    let mut stream = Stream::from_state(state.rng.clone());
    commit_cast(state, &mut stream, caster_id, spell, level, effects, target_ids, &mut events)?;
    state.rng = stream.state();
    let i = index_of(state, caster_id)?;
    if let Some(grant) = state.combatants[i].repeat.as_mut() {
        grant.armed = true;
    }
    Ok(events)
}

/// The turn start the first in the initiative order gets when a pre-cast is already up, so a
/// `rounds: N` effect of its own ends at its Nth turn start.
pub(crate) fn open_first_turn(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    let Some(first) = state.active_turn.clone() else { return Ok(events) };
    if state.settings.round_durations {
        let ended = tick_source_rounds(state, &first, &mut events);
        zone::tick_source(state, &first, &mut events);
        if ended.iter().any(|m| !m.on_end.is_empty()) {
            let mut stream = Stream::from_state(state.rng.clone());
            fire_on_end(state, &mut stream, ended, &mut events)?;
            state.rng = stream.state();
        }
    }
    start_of_turn(state, &first);
    Ok(events)
}

#[allow(clippy::too_many_arguments)]
fn commit_cast(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    spell: &crate::spell::SpellEffect,
    level: u8,
    effects: Vec<Effect>,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let spell_id = spell.id.as_str();
    let i = index_of(state, actor_id)?;
    spend_slot(&state.combatants[i], stat_block(state, &state.combatants[i])?, level)?;
    if level > 0
        && stat_block(state, &state.combatants[i])?
            .spell_slots
            .is_some()
    {
        *state.combatants[i]
            .resources
            .entry(format!("{actor_id}:slot:{level}"))
            .or_insert(0) += 1;
    }
    if spell.concentration {
        if state.combatants[i].concentration.is_some() {
            break_concentration(state, stream, actor_id, events)?;
        }
        state.combatants[i].concentration = Some(spell_id.into());
        events.push(event("concentration", format!("{} begins concentrating on {}", actor_id, spell_id), actor_id, actor_id));
        if spell.repeat {
            let armed = state.active_turn.as_deref() != Some(actor_id);
            state.combatants[i].repeat = Some(crate::encounter::RepeatGrant { spell_id: spell_id.into(), level, armed });
        }
    }
    for clause in &spell.agent_clauses {
        events.push(event("agent_clause", format!("{actor_id} {spell_id}, agent clause: {clause}"), actor_id, actor_id));
    }
    if let Some(clause) = spell
        .upcast_clause
        .as_deref()
        .filter(|_| level > spell.level)
    {
        events.push(event(
            "upcast_clause",
            format!("{actor_id} casts {spell_id} at level {level}; agent clause: {clause}"),
            actor_id,
            actor_id,
        ));
    }
    let delayed = if state.settings.delayed_effects {
        cast_delayed(&spell, level, Some(stat_block(state, &state.combatants[i])?))?
    } else {
        Vec::new()
    };
    let reaches = target_ids.iter().map(|id| (id.clone(), delayed::reach(state, id))).collect();
    let mut rolled = Vec::new();
    let cast = zone::next_cast(state);
    let was_spell = std::mem::replace(&mut state.by_spell, true);
    for effect in effects {
        let mark = state.rolled.len();
        if let Effect::Zone(zone) = effect {
            let placed = zone::register(state, stream, actor_id, spell, level, cast, zone, target_ids, events);
            if placed.is_err() {
                state.by_spell = was_spell;
            }
            placed?;
            rolled.push(state.rolled.split_off(mark));
            continue;
        }
        let effect = tag_summon(effect, spell_id);
        let resolved = resolve_effect(state, stream, actor_id, effect, target_ids, events);
        if resolved.is_err() {
            state.by_spell = was_spell;
        }
        resolved?;
        rolled.push(state.rolled.split_off(mark));
    }
    state.by_spell = was_spell;
    delayed::queue(state, stream, actor_id, &spell, level, delayed, &rolled, target_ids, &reaches, events)
}

/// The movable zones `source` holds that are due a re-pick at the start of its turn (ADR 0025).
pub fn movable_zones(state: &EncounterState, source: &str) -> Vec<String> {
    zone::movable(state, source)
}

/// Replace a movable zone's roster with a fresh area pick, returning what the change did (ADR 0025).
pub fn repick_zone(state: &mut EncounterState, zone_id: &str, picked: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    zone::repick(state, zone_id, picked)
}

/// The Bonus Action a repeating spell gives its caster, bound at the cast level (ADR 0030).
/// `None` when the caster holds no grant. Whether it is usable this turn is the grant's `armed` flag.
pub fn repeat_ability(state: &EncounterState, actor_id: &str) -> Option<crate::stat_block::AbilityEntry> {
    let actor = &state.combatants[index_of(state, actor_id).ok()?];
    let grant = actor.repeat.as_ref()?;
    let book = book_of(state).ok()?;
    let spell = book.get(&grant.spell_id)?;
    let cast = cast_effects(spell, grant.level, Some(stat_block(state, actor).ok()?)).ok()?;
    Some(crate::stat_block::AbilityEntry {
        id: "repeat".into(),
        name: format!("Repeat {}", spell.name),
        desc: Some(format!("Repeat {} at level {}.", spell.name, grant.level)),
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: cast.effects,
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    })
}

/// Stamp the spell id on every `summon` in the effect, nested or not: the same places `Effect::check_summons` reads.
fn tag_summon(effect: Effect, spell_id: &str) -> Effect {
    let tag_all = |effects: Vec<Effect>| effects.into_iter().map(|e| tag_summon(e, spell_id)).collect::<Vec<_>>();
    match effect {
        Effect::Summon(mut summon) => {
            summon.spell_id = spell_id.into();
            Effect::Summon(summon)
        }
        Effect::Area(mut area) => {
            area.effect = Box::new(tag_summon(*area.effect, spell_id));
            Effect::Area(area)
        }
        Effect::Attack(mut attack) => {
            attack.on_hit = tag_all(attack.on_hit);
            Effect::Attack(attack)
        }
        Effect::SavingThrow(mut save) => {
            save.on_failure = tag_all(save.on_failure);
            Effect::SavingThrow(save)
        }
        Effect::TimedModifier(mut modifier) => {
            modifier.on_end = tag_all(modifier.on_end);
            Effect::TimedModifier(modifier)
        }
        other => other,
    }
}

fn note_roll(state: &mut EncounterState, actor_id: &str, target_id: &str, kind: DelayTrigger, met: bool) {
    if state.settings.delayed_effects {
        state.rolled.push(Rolled { actor: actor_id.into(), target: target_id.into(), kind, met });
    }
}

/// Hold a leveled cast by `caster` for each enemy's spell-cast window, in initiative order
/// (ADR 0019), and say whether a counter cancelled it. A taken counter that fails its save
/// leaves the cast live and the later reactors are still asked. A window that waits ends the
/// run, which the caller discards.
fn spell_cast_countered(
    state: &mut EncounterState,
    stream: &mut Stream,
    caster: usize,
    spell_id: &str,
    level: u8,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let caster_id = state.combatants[caster].id.clone();
    let origin = state.reactions.origin.clone();
    for window in spell_cast_windows(state, caster, spell_id, level, target_ids, origin) {
        let reactor_id = window.reactor_id.clone();
        let id = match ask(state, window.clone(), events) {
            Some(ReactionAnswer::Take(id)) => id,
            Some(ReactionAnswer::Pass) => continue,
            None => return Ok(true),
        };
        let name = window
            .option(&id)
            .ok_or_else(|| EngineError::Invalid(format!("{reactor_id} has no reaction {id} for this cast")))?
            .name
            .clone();
        events.push(event("reaction", format!("REACTION {reactor_id}: {name} (cast by {caster_id})"), &reactor_id, &caster_id));
        state.rng = stream.state();
        state.reactions.casting = Some(spell_id.to_string());
        state.reactions.countered = false;
        let resolved = resolve_action(state, &reactor_id, &id, std::slice::from_ref(&caster_id), None, false);
        state.reactions.casting = None;
        events.extend(blame_reaction(state, &reactor_id, &id, resolved)?);
        *stream = Stream::from_state(state.rng.clone());
        if !state.player_dice.missing.is_empty() {
            // The counter's save waits on a player's die: hold the cast like a waiting window.
            return Ok(true);
        }
        let countered = std::mem::take(&mut state.reactions.countered);
        let clauses = stat_block(state, &state.combatants[index_of(state, &reactor_id)?])?
            .reactions
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.agent_clauses.clone())
            .unwrap_or_default();
        for clause in clauses {
            events.push(event("agent_clause", format!("{reactor_id} {name}, agent clause: {clause}"), &reactor_id, &caster_id));
        }
        if countered {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a cast by `caster` meets a spell-cast trigger's `within_feet` for `reactor` (ADR 0017,
/// ADR 0019). Absent or longer than 5 feet reads as anywhere; 5 or less needs the two engaged.
fn spell_cast_in_range(caster: &Combatant, reactor: &Combatant, within_feet: Option<u32>) -> bool {
    within_feet.map_or(true, |n| n > 5 || within_5_feet(caster, reactor))
}

/// Whether a reaction makes a melee attack on a caster the reactor is not engaged with (ADR 0017,
/// ADR 0019). A melee attack is an `attack` effect with no range, among the entry's top-level
/// effects or those of a spell its `cast` binds. Any reach counts as engagement only, and a mixed
/// option is refused whole. Thrown attacks and `move_then_attack` are never refused, and riders
/// nested under `on_hit` are not read.
fn reaction_melee_cannot_reach(state: &EncounterState, caster: &Combatant, reactor: &Combatant, block: &StatBlock, entry: &crate::stat_block::AbilityEntry) -> bool {
    let melee = |e: &Effect| matches!(e, Effect::Attack(a) if a.range.is_none());
    let makes_melee = || {
        entry.effects.iter().any(|e| match e {
            Effect::Cast(c) => book_of(state).ok().and_then(|book| bound_cast_effects(block, &book, c)).is_some_and(|(fx, _)| fx.iter().any(melee)),
            e => melee(e),
        })
    };
    !within_5_feet(caster, reactor) && makes_melee()
}

/// The windows a leveled cast opens: one per enemy of the caster that can react and has a
/// ready reaction with a spell-cast trigger whose `within_feet` the caster meets and whose melee
/// attack, if any, can reach the caster, in initiative order. Distance and engagement are read
/// once, when the cast is held. Sight is not read.
fn spell_cast_windows(state: &EncounterState, caster: usize, spell_id: &str, level: u8, target_ids: &[String], origin: Option<String>) -> Vec<ReactionWindow> {
    let caster = &state.combatants[caster];
    let rank = |id: &str| state.initiative_order.iter().position(|x| x == id).unwrap_or(usize::MAX);
    let mut windows: Vec<ReactionWindow> = state
        .combatants
        .iter()
        .filter(|r| r.side_id != caster.side_id && can_react(state, r).is_ok())
        .filter_map(|r| {
            let block = stat_block(state, r).ok()?;
            let options: Vec<ReactionOption> = block
                .reactions
                .iter()
                .filter(|a| match a.trigger {
                    Some(ReactionTrigger::SpellCast { caster: SpellCaster::Enemy, within_feet }) => spell_cast_in_range(caster, r, within_feet),
                    _ => false,
                })
                .filter(|a| !reaction_melee_cannot_reach(state, caster, r, block, a))
                .filter(|a| ability_ready(state, &r.id, a))
                .map(|a| ReactionOption { id: a.id.clone(), name: a.name.clone() })
                .collect();
            (!options.is_empty()).then(|| ReactionWindow {
                reactor_id: r.id.clone(),
                trigger: WindowTrigger::SpellCast { caster_id: caster.id.clone(), spell_id: spell_id.to_string(), level, target_ids: target_ids.to_vec(), origin: origin.clone() },
                options,
            })
        })
        .collect();
    windows.sort_by_key(|w| rank(&w.reactor_id));
    windows
}

/// The level a cast resolves at: its slot level, or the spell's own level when it names none.
pub fn cast_level(
    spell: &crate::spell::SpellEffect,
    cast: &crate::effect::Cast,
) -> Result<u8, EngineError> {
    match cast.slot_level {
        None => Ok(spell.level),
        Some(_) if spell.level == 0 => Err(EngineError::Invalid(format!(
            "{} is a cantrip and takes no spell slot",
            spell.id
        ))),
        Some(slot) if slot < spell.level => Err(EngineError::Invalid(format!(
            "{} is a level {} spell and cannot be cast with a level {slot} slot",
            spell.id, spell.level
        ))),
        Some(slot) => Ok(slot),
    }
}

/// Cast level of a cast the effects file may not hold; an unknown spell keeps its slot level.
fn cast_level_of(book: &SpellBook, cast: &crate::effect::Cast) -> Result<u8, EngineError> {
    match book.get(&cast.spell_id) {
        Some(spell) => cast_level(spell, cast),
        None => Ok(cast.slot_level.unwrap_or(0)),
    }
}

/// The effects a spell resolves at `cast_level`, with each scaling rule applied once
/// per level above the spell's own (ADR 0014).
fn scaled_effects(
    spell: &crate::spell::SpellEffect,
    cast_level: u8,
) -> Result<Vec<Effect>, EngineError> {
    use crate::spell::Scaling;
    let steps = u32::from(cast_level.saturating_sub(spell.level));
    let mut effects = spell.effects.clone();
    if steps == 0 {
        return Ok(effects);
    }
    for rule in &spell.scaling {
        let Some(index) = rule.effect_index else { continue };
        let effect = effects.get_mut(index).ok_or_else(|| missing_effect(spell, index))?;
        scale(spell, effect, &rule.per_slot, steps)?;
    }
    for rule in &spell.scaling {
        if let (Scaling::ExtraEffects { count }, Some(index)) = (&rule.per_slot, rule.effect_index) {
            let copy = effects.get(index).cloned().ok_or_else(|| missing_effect(spell, index))?;
            effects.extend(std::iter::repeat(copy).take((count * steps) as usize));
        }
    }
    Ok(effects)
}

fn missing_effect(spell: &crate::spell::SpellEffect, index: usize) -> EngineError {
    EngineError::Invalid(format!("{} scaling names missing effect {index}", spell.id))
}

fn scale(
    spell: &crate::spell::SpellEffect,
    effect: &mut Effect,
    per_slot: &crate::spell::Scaling,
    steps: u32,
) -> Result<(), EngineError> {
    use crate::spell::Scaling;
    match per_slot {
        Scaling::ExtraDice { dice, damage_type } => add_dice(effect, dice, *damage_type, steps)
            .ok_or_else(|| EngineError::Invalid(format!("{} cannot add {dice} to an effect", spell.id)))?,
        Scaling::ExtraModifier { amount } => add_modifier(effect, amount * steps as i32),
        Scaling::ExtraTargets { count } => add_targets(effect, count * steps),
        Scaling::ExtraEffects { .. } => {}
    }
    Ok(())
}

/// The delayed effects of a cast at `level`, scaled by `delayed_index` rules and bound to the
/// caster as [`cast_effects`] binds the immediate ones.
pub fn cast_delayed(spell: &crate::spell::SpellEffect, level: u8, block: Option<&StatBlock>) -> Result<Vec<crate::spell::DelayedEffect>, EngineError> {
    let cantrip = spell.level == 0;
    let steps = u32::from(level.saturating_sub(spell.level));
    let mut delayed = spell.delayed.clone();
    if steps > 0 {
        for rule in &spell.scaling {
            let Some(index) = rule.delayed_index else { continue };
            let entry = delayed.get_mut(index).ok_or_else(|| missing_effect(spell, index))?;
            scale(spell, &mut entry.effect, &rule.per_slot, steps)?;
        }
    }
    if let Some(ctx) = block.and_then(|b| cast_context(b, cantrip, level)) {
        for entry in &mut delayed {
            entry.effect = bind_effect(entry.effect.clone(), &ctx, cantrip);
        }
    }
    Ok(delayed)
}

fn grow_dice(base: &str, extra: &str, times: u32) -> Option<String> {
    let (count, sides) = crate::effect::parse_dice(base)?;
    let (more, extra_sides) = crate::effect::parse_dice(extra)?;
    (sides == extra_sides).then(|| format!("{}d{sides}", count + more * times))
}

fn add_dice(
    effect: &mut Effect,
    dice: &str,
    damage_type: Option<DamageType>,
    times: u32,
) -> Option<()> {
    let pick = |damage: &mut Vec<crate::effect::Damage>| -> Option<()> {
        let index = damage
            .iter()
            .position(|d| Some(d.damage_type) == damage_type)
            .unwrap_or(0);
        let entry = damage.get_mut(index)?;
        entry.dice = grow_dice(&entry.dice, dice, times)?;
        Some(())
    };
    match effect {
        Effect::Attack(a) => pick(&mut a.damage),
        Effect::SavingThrow(s) => {
            let landing = pick(&mut s.damage);
            let repeat = pick(&mut s.repeat_damage);
            landing.or(repeat)
        }
        Effect::Damage(d) => {
            d.dice = grow_dice(&d.dice, dice, times)?;
            Some(())
        }
        Effect::Heal(h) => {
            h.dice = Some(match &h.dice {
                Some(base) => grow_dice(base, dice, times)?,
                None => grow_dice(dice, dice, times - 1)?,
            });
            Some(())
        }
        Effect::TempHp(t) => {
            t.dice = grow_dice(&t.dice, dice, times)?;
            Some(())
        }
        Effect::TimedModifier(m) => match &mut m.target {
            ModifierTarget::ExtraDamage { dice: rider, damage_type: kind, .. } if damage_type.map_or(true, |t| t == *kind) => {
                *rider = grow_dice(rider, dice, times)?;
                Some(())
            }
            _ => None,
        },
        Effect::Area(area) => add_dice(&mut area.effect, dice, damage_type, times),
        Effect::Zone(zone) => add_dice(&mut zone.effect, dice, damage_type, times),
        _ => None,
    }
}

fn add_modifier(effect: &mut Effect, amount: i32) {
    match effect {
        Effect::Heal(h) => h.modifier += amount,
        Effect::TempHp(t) => t.modifier += amount,
        Effect::Damage(d) => d.modifier += amount,
        Effect::Attack(crate::effect::Attack { damage, .. })
        | Effect::SavingThrow(crate::effect::SavingThrow { damage, .. }) => {
            if let Some(first) = damage.first_mut() {
                first.modifier += amount;
            }
        }
        Effect::Area(area) => add_modifier(&mut area.effect, amount),
        Effect::Zone(zone) => add_modifier(&mut zone.effect, amount),
        _ => {}
    }
}

fn add_targets(effect: &mut Effect, count: u32) {
    match effect {
        Effect::Attack(a) => a.target_count += count,
        Effect::Area(area) => {
            if let Some(n) = area.target_count.as_mut() {
                *n += count;
            }
        }
        _ => {}
    }
}

/// A PC with spell slots can cast a leveled spell only while a slot of that level is left.
fn spend_slot(actor: &Combatant, block: &StatBlock, level: u8) -> Result<(), EngineError> {
    let Some(slots) = block.spell_slots.as_ref().filter(|_| level > 0) else {
        return Ok(());
    };
    let max = slots.get(usize::from(level) - 1).copied().unwrap_or(0) as i32;
    let used = actor.resources.get(&format!("{}:slot:{level}", actor.id)).copied().unwrap_or(0);
    if used >= max {
        return Err(EngineError::Illegal(format!("{} has no level {level} spell slot left", actor.id)));
    }
    Ok(())
}

/// Name the reaction behind a failed resolution on `state.reactions.fault`; the innermost one wins.
fn blame_reaction<T>(state: &mut EncounterState, reactor_id: &str, ability_id: &str, result: Result<T, EngineError>) -> Result<T, EngineError> {
    if result.is_err() && state.reactions.fault.is_none() {
        state.reactions.fault = Some(crate::reaction::ReactionFault { reactor_id: reactor_id.into(), ability_id: ability_id.into() });
    }
    result
}

fn book_of(state: &EncounterState) -> Result<SpellBook<'_>, EngineError> {
    state.spell_book().map_err(|e| EngineError::Invalid(e.to_string()))
}

/// Batch fights let the remaining attacks of a multiattack move to a living opponent once the
/// chosen target is down. Live mode leaves the choice to the caller.
fn retarget_if_down(state: &EncounterState, actor_id: &str, target_id: &str) -> String {
    if !state.player_dice.retarget_downed {
        return target_id.to_string();
    }
    let down = |c: &Combatant| c.end_state != EndState::Active;
    let Ok(t) = index_of(state, target_id) else { return target_id.to_string() };
    if !down(&state.combatants[t]) {
        return target_id.to_string();
    }
    let Some(actor_side) = state.combatants.iter().find(|c| c.id == actor_id).map(|c| c.side_id.clone()) else {
        return target_id.to_string();
    };
    state
        .combatants
        .iter()
        .find(|c| c.side_id != actor_side && !down(c))
        .map_or_else(|| target_id.to_string(), |c| c.id.clone())
}

fn casts_in(block: &StatBlock) -> Vec<crate::effect::Cast> {
    serde_json::to_value(block).map(|v| crate::effect::casts_in(&v)).unwrap_or_default()
}

/// Spell ids a stat block casts that the spell effects file does not hold. A cast
/// of one is logged but does nothing, so a batch names each one.
pub fn missing_spells(block: &StatBlock, book: &SpellBook) -> Vec<String> {
    let missing: std::collections::BTreeSet<String> = casts_in(block)
        .into_iter()
        .map(|c| c.spell_id)
        .filter(|id| !book.contains(id))
        .collect();
    missing.into_iter().collect()
}

/// Upcasts in a stat block whose spell has an `upcast_clause` the engine does not
/// apply: spell id, cast level and clause, once each.
pub fn unapplied_upcasts(block: &StatBlock, book: &SpellBook) -> Vec<(String, u8, String)> {
    let found: std::collections::BTreeSet<(String, u8, String)> = casts_in(block)
        .into_iter()
        .filter_map(|cast| {
            let spell = book.get(&cast.spell_id)?;
            let level = cast_level(spell, &cast).ok()?;
            let clause = spell
                .upcast_clause
                .clone()
                .filter(|_| level > spell.level)?;
            Some((cast.spell_id, level, clause))
        })
        .collect();
    found.into_iter().collect()
}

/// The [`cast_delayed`] effects of a stat block's cast, empty when the spell has none or is unknown.
pub fn bound_cast_delayed(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast) -> Vec<crate::spell::DelayedEffect> {
    book.get(&cast.spell_id)
        .and_then(|spell| cast_delayed(spell, cast_level(spell, cast).ok()?, Some(block)).ok())
        .unwrap_or_default()
}

/// Effects of a cast with the caster's numbers bound in, and whether the spell needs concentration.
pub fn bound_cast_effects(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast) -> Option<(Vec<Effect>, bool)> {
    let spell = book.get(&cast.spell_id)?;
    let effects = cast_effects(spell, cast_level(spell, cast).ok()?, Some(block)).ok()?.effects;
    Some((effects, spell.concentration))
}

/// What a cast at one level resolves: its effects, and the most target ids it takes when the
/// entry has a `target_count`.
pub struct ResolvedCast {
    pub effects: Vec<Effect>,
    pub target_cap: Option<u32>,
}

/// The effects a spell resolves at `level`, as a cast runs them: scaled per level above its own,
/// then bound to the caster's save DC, attack bonus and cantrip dice when `block` has a
/// `spellcasting` block.
pub fn cast_effects(spell: &crate::spell::SpellEffect, level: u8, block: Option<&StatBlock>) -> Result<ResolvedCast, EngineError> {
    let cantrip = spell.level == 0;
    let effects = scaled_effects(spell, level)?;
    let effects = match block.and_then(|b| cast_context(b, cantrip, level)) {
        Some(ctx) => effects.into_iter().map(|e| bind_effect(e, &ctx, cantrip)).collect(),
        None => effects,
    };
    Ok(ResolvedCast { effects, target_cap: target_cap(spell, level) })
}

fn target_cap(spell: &crate::spell::SpellEffect, level: u8) -> Option<u32> {
    let steps = u32::from(level.saturating_sub(spell.level));
    let per_slot: u32 = spell
        .scaling
        .iter()
        .filter(|r| spell.raises_cap(r))
        .filter_map(|r| match r.per_slot {
            crate::spell::Scaling::ExtraTargets { count } => Some(count),
            _ => None,
        })
        .sum();
    spell.target_count.map(|cap| cap.saturating_add(per_slot.saturating_mul(steps)))
}

/// Holds every cast the action will run to its cap before anything resolves, following
/// multiattack steps and picks in the order `resolve_multiattack_steps` takes them.
fn check_action_caps(
    state: &EncounterState,
    actor_index: usize,
    effects: &[Effect],
    picks: &mut std::collections::VecDeque<Vec<usize>>,
    given: usize,
) -> Result<(), EngineError> {
    for effect in effects {
        match effect {
            Effect::Cast(cast) => {
                let book = book_of(state)?;
                let Some(spell) = book.get(&cast.spell_id) else { continue };
                check_target_cap(&state.combatants[actor_index].id, spell, cast_level(spell, cast)?, given)?;
            }
            Effect::Multiattack(multi) => check_step_caps(state, actor_index, &multi.steps, picks, given)?,
            _ => {}
        }
    }
    Ok(())
}

fn check_step_caps(
    state: &EncounterState,
    actor_index: usize,
    steps: &[crate::effect::MultiattackStep],
    picks: &mut std::collections::VecDeque<Vec<usize>>,
    given: usize,
) -> Result<(), EngineError> {
    use crate::effect::MultiattackStep;
    let slot = |action_id: &str, cast: Option<&crate::effect::Cast>, picks: &mut std::collections::VecDeque<Vec<usize>>| -> Result<(), EngineError> {
        if let Some(cast) = cast {
            return check_action_caps(state, actor_index, &[Effect::Cast(cast.clone())], picks, given);
        }
        let block = stat_block(state, &state.combatants[actor_index])?;
        let Some(action) = block.actions.iter().find(|a| a.id == action_id) else { return Ok(()) };
        check_action_caps(state, actor_index, &action.effects, picks, given)
    };
    for step in steps {
        match step {
            MultiattackStep::Action { action_id, count, cast } => {
                for _ in 0..*count {
                    slot(action_id, cast.as_ref(), picks)?;
                }
            }
            MultiattackStep::Choice { options, pick } => {
                let pick = (*pick).min(options.len() as u32) as usize;
                let chosen: Vec<usize> = match picks.pop_front() {
                    Some(indexes) => indexes.into_iter().filter(|i| *i < options.len()).take(pick).collect(),
                    None => (0..pick).collect(),
                };
                for opt in chosen.into_iter().map(|i| &options[i]) {
                    for _ in 0..opt.count {
                        slot(&opt.action_id, opt.cast.as_ref(), picks)?;
                    }
                }
            }
            MultiattackStep::Alternatives { sets } => {
                let index = picks.pop_front().and_then(|v| v.first().copied()).unwrap_or(0);
                if let Some(set) = sets.get(index) {
                    check_step_caps(state, actor_index, set, picks, given)?;
                }
            }
        }
    }
    Ok(())
}

/// A cast of a capped spell takes 1 to its cap of target ids (ADR 0023).
fn check_target_cap(actor_id: &str, spell: &crate::spell::SpellEffect, level: u8, given: usize) -> Result<(), EngineError> {
    if spell.target_count.is_none() {
        return Ok(());
    }
    let cast = cast_effects(spell, level, None)?;
    let count = crate::cast_card::TargetCount::of(&cast);
    if !count.accepts(given) {
        return Err(EngineError::Invalid(format!("{actor_id} casts {} at level {level}, which {count}; {given} given", spell.id)));
    }
    Ok(())
}

/// Whether the ability can be used right now: its usage allows it and any spell slot is left.
pub fn ability_ready(state: &EncounterState, actor_id: &str, ability: &crate::stat_block::AbilityEntry) -> bool {
    let Ok(i) = index_of(state, actor_id) else { return false };
    let actor = &state.combatants[i];
    let Ok(block) = stat_block(state, actor) else { return false };
    let left = |usage: &Usage, unspent: i32| actor.resources.get(&usage_key(actor_id, &ability.id, usage)).copied().unwrap_or(unspent);
    let ready = match &ability.usage {
        None | Some(Usage::AtWill) => true,
        Some(usage @ (Usage::Recharge { .. } | Usage::CooldownUntilNextTurn)) => left(usage, 1) > 0,
        Some(usage @ (Usage::PerDay { uses, .. } | Usage::PerRest { uses, .. })) => left(usage, 0) < *uses as i32,
    };
    ready
        && ability.effects.iter().all(|e| match e {
            Effect::Cast(c) => book_of(state)
                .and_then(|book| cast_level_of(&book, c))
                .and_then(|level| spend_slot(actor, block, level))
                .is_ok(),
            _ => true,
        })
}

const MOVEMENT_UNAFFORDABLE: &str = "movement is unaffordable";

fn movement_affordable(state: &EncounterState, actor_index: usize, feet: u32) -> bool {
    feet <= walk_speed(state, &state.combatants[actor_index]).saturating_sub(state.combatants[actor_index].action_economy.movement_used_feet)
}

/// What stops `actor_index` taking an action of `effects` on `given` targets before any effect
/// rolls: it cannot act, a cast's target cap rejects the count, or a move-then-attack costs more
/// movement than it has left. `resolve_action` raises this refusal, and the batch policy (v10,
/// ADR 0019) calls it too, so the policy never takes a reaction the engine would refuse.
fn action_refusal(state: &EncounterState, actor_index: usize, effects: &[Effect], given: usize) -> Result<(), EngineError> {
    let actor = &state.combatants[actor_index];
    if !can_act(actor) {
        return Err(EngineError::Illegal(format!("{} cannot act", actor.id)));
    }
    check_action_caps(state, actor_index, effects, &mut state.player_dice.picks.clone(), given)?;
    let (moves, feet) = effects.iter().fold((0, 0), |(n, sum), e| match e {
        Effect::MoveThenAttack(m) => (n + 1, sum + m.move_feet),
        _ => (n, sum),
    });
    if moves > 0 && !movement_affordable(state, actor_index, feet) {
        return Err(EngineError::Illegal(MOVEMENT_UNAFFORDABLE.into()));
    }
    Ok(())
}

/// Whether `reactor_id` can take the spell-cast reaction `ability` against `target_ids` (the
/// caster): the ability is ready and `action_refusal` finds nothing against it. A reaction the
/// engine refuses fails the whole command (`blame_reaction`), so the policy drops it unscored.
pub(crate) fn reaction_refusal(state: &EncounterState, reactor_id: &str, ability: &crate::stat_block::AbilityEntry, target_ids: &[String]) -> Result<(), EngineError> {
    let index = index_of(state, reactor_id)?;
    if !ability_ready(state, reactor_id, ability) {
        return Err(EngineError::Illegal(format!("{reactor_id}'s {} is not ready", ability.id)));
    }
    action_refusal(state, index, &ability.effects, target_ids.len())
}

/// The uses left in the per-day pool `ability` draws from, and that pool's group, when the
/// ability is a grouped `per_day` usage. `None` for any other usage.
pub(crate) fn per_day_group_left(state: &EncounterState, actor_id: &str, ability: &crate::stat_block::AbilityEntry) -> Option<(String, i32)> {
    let Some(usage @ Usage::PerDay { uses, group: Some(group) }) = &ability.usage else { return None };
    let i = index_of(state, actor_id).ok()?;
    let spent = state.combatants[i].resources.get(&usage_key(actor_id, &ability.id, usage)).copied().unwrap_or(0);
    Some((group.clone(), *uses as i32 - spent))
}

/// Spellcasting numbers a caster's stat block lends to the spells it casts.
struct CastContext {
    save_dc: i32,
    attack_bonus: i32,
    heal_bonus: i32,
    dice_multiplier: u32,
    level: u8,
    proficiency_bonus: i32,
}

fn cast_context(block: &StatBlock, cantrip: bool, level: u8) -> Option<CastContext> {
    let sc = block.spellcasting.as_ref()?;
    let dice_multiplier = match (cantrip, block.level) {
        (true, Some(l)) => 1 + u32::from(l >= 5) + u32::from(l >= 11) + u32::from(l >= 17),
        _ => 1,
    };
    Some(CastContext {
        save_dc: sc.save_dc,
        attack_bonus: sc.attack_bonus,
        heal_bonus: block.ability_scores.modifier(sc.ability),
        dice_multiplier,
        level,
        proficiency_bonus: block.proficiency_bonus,
    })
}

fn scale_dice(expr: &str, multiplier: u32) -> String {
    if multiplier <= 1 {
        return expr.to_string();
    }
    match expr.split_once('d').and_then(|(n, rest)| n.parse::<u32>().ok().map(|n| (n, rest))) {
        Some((n, rest)) => format!("{}d{rest}", n * multiplier),
        None => expr.to_string(),
    }
}

fn bind_effect(effect: Effect, ctx: &CastContext, cantrip_damage: bool) -> Effect {
    let scale = |damage: &mut Vec<crate::effect::Damage>| {
        if cantrip_damage {
            for d in damage.iter_mut() {
                d.dice = scale_dice(&d.dice, ctx.dice_multiplier);
            }
        }
    };
    match effect {
        Effect::Attack(mut a) => {
            a.modifier += ctx.attack_bonus;
            scale(&mut a.damage);
            Effect::Attack(a)
        }
        Effect::SavingThrow(mut st) => {
            if st.dc == 0 {
                st.dc = ctx.save_dc;
            }
            scale(&mut st.damage);
            Effect::SavingThrow(st)
        }
        Effect::CounterSpell(mut counter) => {
            if counter.dc == 0 {
                counter.dc = ctx.save_dc;
            }
            Effect::CounterSpell(counter)
        }
        Effect::Heal(mut h) => {
            if h.spellcasting_modifier {
                h.modifier += ctx.heal_bonus;
            }
            Effect::Heal(h)
        }
        Effect::Area(mut area) => {
            area.effect = Box::new(bind_effect(*area.effect, ctx, cantrip_damage));
            Effect::Area(area)
        }
        Effect::Zone(mut zone) => {
            zone.effect = Box::new(bind_effect(*zone.effect, ctx, cantrip_damage));
            Effect::Zone(zone)
        }
        Effect::Summon(mut summon) => {
            let inputs = crate::summon::Inputs {
                cast_level: i64::from(ctx.level),
                spell_attack_bonus: i64::from(ctx.attack_bonus),
                spell_save_dc: i64::from(ctx.save_dc),
                spellcasting_modifier: i64::from(ctx.heal_bonus),
                proficiency_bonus: i64::from(ctx.proficiency_bonus),
            };
            if let (Ok(count), Ok(block)) = (crate::summon::number(&summon.count, &inputs), crate::summon::resolve(&summon.stat_block, &inputs)) {
                summon.count = count.into();
                summon.stat_block = block;
            }
            Effect::Summon(summon)
        }
        other => other,
    }
}

/// Makes the combatants of a `summon` effect: the summoner's side, in initiative right after the
/// summoner and its earlier summons, with the summoner's roll. No RNG is drawn.
fn resolve_summon(
    state: &mut EncounterState,
    summoner_id: &str,
    summon: &crate::summon::Summon,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    use crate::summon::{has_calc, Inputs};
    if has_calc(&summon.count) || has_calc(&summon.stat_block) {
        return Err(EngineError::Illegal(format!("{summoner_id} needs spellcasting to cast a summon")));
    }
    let summoner = state.combatants[index_of(state, summoner_id)?].clone();
    let count = summon.count_at(&Inputs::LOW).map_err(EngineError::Invalid)?;
    let block = summon.stat_block_at(&Inputs::LOW).map_err(EngineError::Invalid)?;
    if block.hit_points.average < 1 {
        return Err(EngineError::Invalid(format!("summon {} has {} hit points; a summon needs at least 1", block.id, block.hit_points.average)));
    }
    for _ in 0..count {
        let mut block = block.clone();
        let mut n = 1;
        while state.stat_blocks.iter().any(|s| s.id == block.id && s.hash != crate::encounter::StatBlockSnapshot::from_stat_block(block.id.clone(), block.clone()).hash) {
            n += 1;
            block.id = format!("{}-{n}", block.id);
        }
        crate::encounter::add_snapshot(&mut state.stat_blocks, &block).map_err(EngineError::Invalid)?;
        let taken = |id: &str| state.combatants.iter().any(|c| c.id == id);
        let (id, name) = if !taken(&block.id) && !taken(&format!("{}-1", block.id)) {
            (block.id.clone(), block.name.clone())
        } else {
            let k = (2..).find(|k| !taken(&format!("{}-{k}", block.id))).expect("free id");
            (format!("{}-{k}", block.id), format!("{} {k}", block.name))
        };
        let mut combatant = crate::encounter::new_combatant(id.clone(), name.clone(), &block, &summoner.side_id);
        combatant.summon = Some(crate::encounter::SummonLink {
            summoner: summoner_id.into(),
            spell_id: summon.spell_id.clone(),
            command: summon.command,
            commanded: false,
        });
        for other in state.combatants.iter_mut().filter(|c| c.side_id != summoner.side_id) {
            combatant.ranges.insert(other.id.clone(), RangeBand::Near);
            other.ranges.insert(id.clone(), RangeBand::Near);
        }
        let slot = state
            .initiative_order
            .iter()
            .position(|c| c == summoner_id)
            .map_or(state.initiative_order.len(), |p| {
                let mut at = p + 1;
                while state.initiative_order.get(at).is_some_and(|c| {
                    state.combatants.iter().any(|x| &x.id == c && x.summon.as_ref().is_some_and(|l| l.summoner == summoner_id))
                }) {
                    at += 1;
                }
                at
            });
        state.initiative_order.insert(slot, id.clone());
        let roll = state.initiative_rolls.get(summoner_id).copied().unwrap_or(0);
        state.initiative_rolls.insert(id.clone(), roll);
        state.combatants.push(combatant);
        events.push(event("summon", format!("{summoner_id} summons {name} ({id})"), summoner_id, &id));
    }
    Ok(())
}

fn move_combatant(
    state: &mut EncounterState,
    actor_id: &str,
    target_id: Option<&str>,
    band: RangeBand,
    feet: u32,
    opportunity: &[OpportunityAttack],
    declined: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    // (combatant id, whether it prices the move)
    let others: Vec<(String, bool)> = match target_id {
        Some(id) => vec![(id.to_string(), true)],
        None if band == RangeBand::Engaged => {
            return Err(EngineError::Illegal("an untargeted move cannot engage; pass --target".into()));
        }
        None => state
            .combatants
            .iter()
            .filter(|c| c.id != actor_id)
            .map(|c| (c.id.clone(), c.end_state == EndState::Active))
            .collect(),
    };
    let cost = others
        .iter()
        .filter(|(_, counts)| *counts)
        .map(|(id, _)| band_change_cost(state.combatants[i].ranges.get(id).copied().unwrap_or(RangeBand::Engaged), band))
        .max()
        .unwrap_or(0);
    if feet < cost {
        return Err(EngineError::Illegal(format!("movement requires {cost} feet")));
    }
    let provoked: Vec<String> = if band == RangeBand::Engaged {
        vec![]
    } else {
        others
            .iter()
            .map(|(id, _)| id.clone())
            .filter(|id| state.combatants[i].engagement.contains(id))
            .collect()
    };
    let mut attacks = opportunity
        .iter()
        .enumerate()
        .map(|(n, oa)| {
            if opportunity[..n].iter().any(|earlier| earlier.reactor_id == oa.reactor_id) {
                return Err(EngineError::Invalid(format!("{} is named twice", oa.reactor_id)));
            }
            let r = index_of(state, &oa.reactor_id)?;
            if !provoked.contains(&oa.reactor_id) {
                return Err(EngineError::Illegal(format!(
                    "{} cannot make an Opportunity Attack: this move does not leave its reach",
                    oa.reactor_id
                )));
            }
            opportunity_eligibility(state, r, i).map_err(|why| {
                EngineError::Illegal(format!("{} cannot make an Opportunity Attack: {}", oa.reactor_id, why.reason()))
            })?;
            let attack = opportunity_attack_action(stat_block(state, &state.combatants[r])?, oa.attack_id.as_deref())
                .map_err(|why| EngineError::Illegal(format!("{} cannot make an Opportunity Attack: {why}", oa.reactor_id)))?;
            if let Some(usage) = &attack.usage {
                can_spend(state, r, &attack.id, usage)?;
            }
            Ok((r, attack))
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let mut attacking: Vec<String> = opportunity.iter().map(|oa| oa.reactor_id.clone()).collect();
    let mut reasons = Vec::new();
    let mut held: Vec<String> = Vec::new();
    if state.settings.reaction_windows {
        let open: Vec<String> = provoked.iter().filter(|id| !attacking.contains(id) && !declined.contains(id)).cloned().collect();
        for window in opportunity_windows(state, i, &open) {
            let logged = reasons.len();
            match ask(state, window.clone(), &mut reasons) {
                None => return Ok(vec![]),
                Some(ReactionAnswer::Pass) if reasons.len() > logged => held.push(window.reactor_id),
                Some(ReactionAnswer::Pass) => {}
                Some(ReactionAnswer::Take(id)) => {
                    let reactor_id = window.reactor_id;
                    if window.options.iter().all(|o| o.id != id) {
                        return Err(EngineError::Invalid(format!("{reactor_id} has no Opportunity Attack {id}")));
                    }
                    let r = index_of(state, &reactor_id)?;
                    let attack = opportunity_attack_action(stat_block(state, &state.combatants[r])?, Some(&id))
                        .map_err(|why| EngineError::Illegal(format!("{reactor_id} cannot make an Opportunity Attack: {why}")))?;
                    attacks.push((r, attack));
                    attacking.push(reactor_id);
                }
            }
        }
    }

    let mut events = reasons;
    let mut stream = Stream::from_state(state.rng.clone());
    for (r, attack) in attacks {
        let reactor_id = state.combatants[r].id.clone();
        if let Some(usage) = &attack.usage {
            let spent = spend_usage(state, r, &attack.id, usage);
            blame_reaction(state, &reactor_id, &attack.id, spent)?;
        }
        events.push(event("reaction", format!("OPPORTUNITY ATTACK {reactor_id} on {actor_id} (reaction)"), &reactor_id, actor_id));
        for effect in attack.effects {
            let resolved = resolve_effect(state, &mut stream, &reactor_id, effect, &[actor_id.to_string()], &mut events);
            blame_reaction(state, &reactor_id, &attack.id, resolved)?;
        }
        state.combatants[r].action_economy.reaction_used = true;
        if !can_act(&state.combatants[i]) {
            state.rng = stream.state();
            events.push(event("move_stopped", format!("{actor_id} does not finish its move"), actor_id, actor_id));
            return Ok(events);
        }
    }
    state.rng = stream.state();

    state.combatants[i].action_economy.movement_used_feet += cost;
    events.push(event("movement", format!("{actor_id} moves to {}", format!("{band:?}").to_lowercase()), actor_id, target_id.unwrap_or(actor_id)));
    for (other, _) in &others {
        set_band(state, i, actor_id, other, band)?;
    }
    let touched: Vec<&str> = std::iter::once(actor_id).chain(others.iter().map(|(id, _)| id.as_str())).collect();
    zone::after_change_own(state, &[actor_id], &touched, &mut events)?;
    for reactor_id in provoked.iter().filter(|id| !attacking.contains(id) && !declined.contains(id) && !held.contains(id)) {
        let r = index_of(state, reactor_id)?;
        match opportunity_eligibility(state, r, i) {
            Ok(()) => events.push(event(
                "opportunity_attack",
                format!("{reactor_id} may use an Opportunity Attack on {actor_id}"),
                reactor_id,
                actor_id,
            )),
            Err(Ineligible::Unseen(why)) => events.push(event(
                "assumption",
                format!("ASSUMPTION {why}, so it makes no Opportunity Attack on {actor_id}"),
                reactor_id,
                actor_id,
            )),
            Err(Ineligible::Rule(_)) => {}
        }
    }
    Ok(events)
}

/// Why a creature may not make an Opportunity Attack against a mover.
enum Ineligible {
    Rule(String),
    /// The rule needs a creature the reactor can see; the engine reads sight
    /// through ADR 0017's one rule, which assumes line of sight otherwise.
    Unseen(String),
}

impl Ineligible {
    fn reason(&self) -> String {
        match self {
            Ineligible::Rule(why) => why.clone(),
            Ineligible::Unseen(why) => format!("{why} (assumption)"),
        }
    }
}

/// The one eligibility rule behind both the `opportunity_attack` notice and
/// the resolver, so the notice never names a reactor the resolver would refuse.
/// A mover that took Disengage this turn, or has a no-provoke trait (Flyby,
/// Agile), provokes nothing. Flyby is not limited to flying out of reach.
fn opportunity_eligibility(state: &EncounterState, reactor: usize, mover: usize) -> Result<(), Ineligible> {
    let r = &state.combatants[reactor];
    let m = &state.combatants[mover];
    if r.side_id == m.side_id {
        return Err(Ineligible::Rule(format!("{} is on {}'s side", r.id, m.id)));
    }
    can_react(state, r).map_err(Ineligible::Rule)?;
    if m.action_economy.disengaged {
        return Err(Ineligible::Rule(format!("{} has disengaged", m.id)));
    }
    if let Some(block) = state.stat_blocks.iter().find(|s| s.id == m.stat_block_id) {
        if let Some(t) = block.stat_block.no_provoke_ability() {
            return Err(Ineligible::Rule(format!("{} does not provoke ({})", m.id, t.name)));
        }
    }
    match unseen_reason(state, r, m) {
        Some(why) => Err(Ineligible::Unseen(why)),
        None => Ok(()),
    }
}

/// Whether `reactor_id` may make an Opportunity Attack on `mover_id` under the
/// engine's one eligibility rule. The batch policy prices step-outs with it.
pub(crate) fn opportunity_eligible(state: &EncounterState, reactor_id: &str, mover_id: &str) -> bool {
    match (index_of(state, reactor_id), index_of(state, mover_id)) {
        (Ok(r), Ok(m)) => opportunity_eligibility(state, r, m).is_ok(),
        _ => false,
    }
}

/// The checks every reaction shares: the reactor can act, nothing forbids it
/// reactions, and its reaction is unspent.
fn can_react(state: &EncounterState, r: &Combatant) -> Result<(), String> {
    if !can_act(r) {
        return Err(format!("{} cannot act", r.id));
    }
    if state.modifiers_on(&r.id).any(|x| x.target == ModifierTarget::Reactions) {
        return Err(format!("{} cannot take reactions", r.id));
    }
    if r.action_economy.reaction_used {
        return Err(format!("{} has already used its reaction", r.id));
    }
    Ok(())
}

/// The Opportunity Attack windows a move opens: one per reactor in `reactors`
/// that passes [`opportunity_eligibility`] and has a melee attack to make, in
/// initiative order. The default attack is offered first, then every other
/// ready single melee attack in stat-block order.
fn opportunity_windows(state: &EncounterState, mover: usize, reactors: &[String]) -> Vec<ReactionWindow> {
    let mover_id = &state.combatants[mover].id;
    let mut windows: Vec<ReactionWindow> = reactors
        .iter()
        .filter_map(|reactor_id| {
            let r = index_of(state, reactor_id).ok()?;
            opportunity_eligibility(state, r, mover).ok()?;
            let block = stat_block(state, &state.combatants[r]).ok()?;
            let first = opportunity_attack_action(block, None).ok();
            let others = block.actions.iter().filter(|a| {
                is_melee_attack(a) && !matches!(&first, Some(f) if f.id == a.id) && ability_ready(state, reactor_id, a)
            });
            let options: Vec<ReactionOption> = first.iter().chain(others).map(|a| ReactionOption { id: a.id.clone(), name: a.name.clone() }).collect();
            (!options.is_empty()).then(|| ReactionWindow {
                reactor_id: reactor_id.clone(),
                trigger: WindowTrigger::Opportunity { mover_id: mover_id.clone() },
                options,
            })
        })
        .collect();
    let rank = |id: &str| state.initiative_order.iter().position(|x| x == id).unwrap_or(usize::MAX);
    windows.sort_by_key(|w| rank(&w.reactor_id));
    windows
}

/// The window a hit opens for the creature hit: its ready reactions whose hit
/// trigger matches the attack, if it can react at all. A critical hit opens it too.
fn hit_window(state: &EncounterState, target: usize, attack: &crate::effect::Attack, trigger: WindowTrigger) -> Option<ReactionWindow> {
    let reactor = &state.combatants[target];
    if matches!(&trigger, WindowTrigger::Hit { attacker_id, .. } if *attacker_id == reactor.id) {
        return None;
    }
    can_react(state, reactor).ok()?;
    let options: Vec<ReactionOption> = stat_block(state, reactor)
        .ok()?
        .reactions
        .iter()
        .filter(|a| matches!(a.trigger, Some(ReactionTrigger::HitByAttackRoll { attack: filter }) if filter.matches(attack)))
        .filter(|a| ability_ready(state, &reactor.id, a))
        .map(|a| ReactionOption { id: a.id.clone(), name: a.name.clone() })
        .collect();
    (!options.is_empty()).then(|| ReactionWindow { reactor_id: reactor.id.clone(), trigger, options })
}

/// Ask the encounter's decider about one window. `None` means the window waits
/// for an answer; the engine records it, and the caller throws the run away and
/// prompts. Once a prompt is owed, by an earlier window or a missing PC die,
/// every later window passes unasked. A decider's reason becomes a
/// `reaction_reason` event.
fn ask(state: &mut EncounterState, window: ReactionWindow, events: &mut Vec<EngineEvent>) -> Option<ReactionAnswer> {
    if state.reactions.waiting.is_some() {
        return None;
    }
    if !state.player_dice.missing.is_empty() {
        return Some(ReactionAnswer::Pass);
    }
    let mut decider = std::mem::take(&mut state.reactions.decider);
    let decision = decider.decide(state, &window);
    state.reactions.decider = decider;
    match decision {
        crate::reaction::Decision::Answer { answer, reason } => {
            if let Some(reason) = reason {
                events.push(event("reaction_reason", reason, &window.reactor_id, &window.reactor_id));
            }
            Some(answer)
        }
        crate::reaction::Decision::Wait => {
            state.reactions.waiting = Some(window);
            None
        }
    }
}

/// End what lasted only for the attack against `target_id` (Parry's AC).
fn end_triggering_attack(state: &mut EncounterState, stream: &mut Stream, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let ends = |d: &Duration, source: &Option<String>| matches!(d, Duration::TriggeringAttack) && source.as_deref() == Some(target_id);
    let ended = take_modifiers(state, |m| ends(&m.remaining, &m.source));
    for c in &mut state.combatants {
        c.conditions.retain(|x| !ends(&x.duration, &x.source));
    }
    fire_on_end(state, stream, ended, events)
}

fn take_modifiers(state: &mut EncounterState, ends: impl Fn(&ActiveModifier) -> bool) -> Vec<ActiveModifier> {
    let (ended, kept) = std::mem::take(&mut state.active_modifiers).into_iter().partition(|m| ends(m));
    state.active_modifiers = kept;
    ended
}

fn fire_on_end(state: &mut EncounterState, stream: &mut Stream, ended: Vec<ActiveModifier>, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    for m in ended {
        let Some(bearer) = m.bearer().map(str::to_string) else { continue };
        if m.on_end.is_empty() || index_of(state, &bearer).is_err() {
            continue;
        }
        let source = m.source.clone().unwrap_or_else(|| bearer.clone());
        let what = m.source_ability.as_deref().unwrap_or("a timed modifier");
        events.push(event("modifier_end", format!("{what} ends on {bearer}"), &source, &bearer));
        for effect in m.on_end {
            resolve_effect(state, stream, &source, effect, std::slice::from_ref(&bearer), events)?;
        }
    }
    Ok(())
}

/// One melee attack: an action whose only effect is an Attack with no range.
fn is_melee_attack(action: &crate::stat_block::AbilityEntry) -> bool {
    matches!(action.effects.as_slice(), [Effect::Attack(a)] if a.range.is_none())
}

/// The attack a reactor uses. A named action may be limited-use; the default is
/// the first at-will melee attack in stat-block order, reading Multiattack steps
/// in place (first Choice option first) and skipping steps that cast.
fn opportunity_attack_action(
    block: &StatBlock,
    attack_id: Option<&str>,
) -> Result<crate::stat_block::AbilityEntry, String> {
    if let Some(id) = attack_id {
        let action = block.actions.iter().find(|a| a.id == id).ok_or_else(|| format!("action {id} not found"))?;
        if !is_melee_attack(action) {
            return Err(format!("{id} is not a single melee attack"));
        }
        return Ok(action.clone());
    }
    opportunity_attack_candidates(block)
        .into_iter()
        .next()
        .cloned()
        .ok_or_else(|| "it has no at-will melee attack".to_string())
}

/// Every at-will single melee attack a reactor could make as its Opportunity
/// Attack, in the order [`opportunity_attack_action`] reads them: each action
/// in stat-block order, then the leaves of its Multiattack steps (first Choice
/// option first), skipping steps that cast. The first is the default attack.
pub(crate) fn opportunity_attack_candidates(block: &StatBlock) -> Vec<&crate::stat_block::AbilityEntry> {
    let at_will = |id: &str| {
        block
            .actions
            .iter()
            .find(|a| a.id == id && is_melee_attack(a) && matches!(a.usage, None | Some(Usage::AtWill)))
    };
    fn leaves<'a>(steps: &'a [crate::effect::MultiattackStep], out: &mut Vec<&'a str>) {
        use crate::effect::MultiattackStep;
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, cast: None, .. } => out.push(action_id),
                MultiattackStep::Action { .. } => {}
                MultiattackStep::Choice { options, .. } => {
                    out.extend(options.iter().filter(|o| o.cast.is_none()).map(|o| o.action_id.as_str()))
                }
                MultiattackStep::Alternatives { sets } => sets.iter().for_each(|set| leaves(set, out)),
            }
        }
    }
    let mut found: Vec<&crate::stat_block::AbilityEntry> = Vec::new();
    for action in &block.actions {
        let mut ids = vec![action.id.as_str()];
        for effect in &action.effects {
            if let Effect::Multiattack(multi) = effect {
                leaves(&multi.steps, &mut ids);
            }
        }
        for attack in ids.into_iter().filter_map(at_will) {
            if !found.iter().any(|f| f.id == attack.id) {
                found.push(attack);
            }
        }
    }
    found
}

fn band_change_cost(current: RangeBand, band: RangeBand) -> u32 {
    match (current, band) {
        (RangeBand::Engaged, RangeBand::Engaged)
        | (RangeBand::Near, RangeBand::Near)
        | (RangeBand::Far, RangeBand::Far) => 0,
        (RangeBand::Engaged, RangeBand::Near) | (RangeBand::Near, RangeBand::Engaged) => 5,
        (RangeBand::Near, RangeBand::Far) | (RangeBand::Far, RangeBand::Near) => 30,
        (RangeBand::Engaged, RangeBand::Far) | (RangeBand::Far, RangeBand::Engaged) => 35,
    }
}

fn set_band(
    state: &mut EncounterState,
    i: usize,
    actor_id: &str,
    target_id: &str,
    band: RangeBand,
) -> Result<(), EngineError> {
    state.combatants[i].ranges.insert(target_id.into(), band);
    if let Ok(j) = index_of(state, target_id) {
        state.combatants[j].ranges.insert(actor_id.into(), band);
    }
    if band == RangeBand::Engaged {
        if !state.combatants[i].engagement.contains(&target_id.to_string()) {
            state.combatants[i].engagement.push(target_id.into());
        }
        let j = index_of(state, target_id)?;
        if !state.combatants[j].engagement.contains(&actor_id.to_string()) {
            state.combatants[j].engagement.push(actor_id.into());
        }
    } else {
        state.combatants[i].engagement.retain(|id| id != target_id);
        if let Ok(j) = index_of(state, target_id) {
            state.combatants[j].engagement.retain(|id| id != actor_id);
        }
    }
    Ok(())
}

fn end_turn_events(state: &mut EncounterState, legendary: &[LegendaryUse]) -> Result<Vec<EngineEvent>, EngineError> {
    if legendary.is_empty() {
        let mut events = finish_turn(state)?;
        events.extend(start_next_turn(state)?);
        return Ok(events);
    }
    let mut work = state.clone();
    let mut events = finish_turn(&mut work)?;
    events.extend(legendary_window(&mut work, legendary)?);
    events.extend(start_next_turn(&mut work)?);
    *state = work;
    Ok(events)
}

/// The first half of an end-turn: end-of-turn effects for the active creature.
/// The active turn stays set, so the legendary window that follows knows whose
/// turn ended. Call [`start_next_turn`] after it.
pub fn finish_turn(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let current = state.active_turn.clone().ok_or_else(|| EngineError::Invalid("encounter has no active turn".into()))?;
    let mut events = vec![event("end_turn", format!("{current} ends its turn"), &current, &current)];
    if let Ok(i) = index_of(state, &current) {
        state.combatants[i].action_economy.disengaged = false;
        if let Some(link) = state.combatants[i].summon.as_mut() {
            link.commanded = false;
        }
        if let Some(grant) = state.combatants[i].repeat.as_mut() {
            grant.armed = true;
        }
    }
    zone::fire_turn(state, &current, crate::effect::ZoneMoment::EndTurn, &mut events)?;
    zone::fire_source_turn(state, &current, crate::effect::ZoneMoment::SourceEndTurn, &mut events)?;
    let mut ended = end_of_turn(state, &current, &mut events);
    ended.extend(decrement_durations(state, &mut events));
    let active = index_of(state, &current).is_ok_and(|i| state.combatants[i].end_state == EndState::Active);
    if state.settings.end_of_turn_repeat_saves && active {
        ended.extend(process_repeat_saves(state, &current, &mut events)?);
    }
    fire_ended(state, ended, &mut events)?;
    delayed::end_of_turn(state, &current, &mut events)?;
    state.rolled.clear();
    Ok(events)
}

/// [`fire_on_end`] on the encounter stream.
fn fire_ended(state: &mut EncounterState, ended: Vec<ActiveModifier>, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if ended.iter().any(|m| !m.on_end.is_empty()) {
        let mut stream = Stream::from_state(state.rng.clone());
        fire_on_end(state, &mut stream, ended, events)?;
        state.rng = stream.state();
    }
    Ok(())
}

fn end_of_turn(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let mut ended = take_modifiers(state, |m| matches!(m.remaining, Duration::UntilEndOfTurn) && m.bearer() == Some(bearer));
    for _ in &ended {
        events.push(event("modifier_expire", format!("a timed modifier on {bearer} expired"), bearer, bearer));
    }
    if let Ok(i) = index_of(state, bearer) {
        let combatant = &mut state.combatants[i];
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| matches!(c.duration, Duration::UntilEndOfTurn));
        combatant.conditions = kept;
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), bearer, bearer));
        }
    }
    ended.extend(end_source_turn(state, bearer, false, events));
    ended
}

/// Ends what is anchored to `source`'s turn: an `until_end_of_source_turn` modifier or
/// condition whose source is `source`. With `passing` (the slot of a downed source is
/// skipped), an `until_end_of_source_next_turn` one ends as well, since the source's next turn
/// is that slot.
fn end_source_turn(state: &mut EncounterState, source: &str, passing: bool, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let ends = |d: &Duration, s: Option<&str>| {
        s == Some(source) && (matches!(d, Duration::UntilEndOfSourceTurn) || passing && matches!(d, Duration::UntilEndOfSourceNextTurn))
    };
    let ended = take_modifiers(state, |m| ends(&m.remaining, m.source.as_deref()));
    for _ in &ended {
        events.push(event("modifier_expire", "a timed modifier expired".into(), source, source));
    }
    for combatant in &mut state.combatants {
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| ends(&c.duration, c.source.as_deref()));
        combatant.conditions = kept;
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended
}

fn start_of_turn(state: &mut EncounterState, bearer: &str) {
    delayed::start_of_turn(state, bearer);
    let next = |d: &mut Duration| {
        if matches!(d, Duration::UntilEndOfNextTurn) {
            *d = Duration::UntilEndOfTurn;
        }
    };
    for m in state.active_modifiers.iter_mut().filter(|m| m.bearer() == Some(bearer)) {
        next(&mut m.remaining);
    }
    if let Ok(i) = index_of(state, bearer) {
        state.combatants[i].conditions.iter_mut().for_each(|c| next(&mut c.duration));
    }
    let source_next = |d: &mut Duration| {
        if matches!(d, Duration::UntilEndOfSourceNextTurn) {
            *d = Duration::UntilEndOfSourceTurn;
        }
    };
    for m in state.active_modifiers.iter_mut().filter(|m| m.source.as_deref() == Some(bearer)) {
        source_next(&mut m.remaining);
    }
    for c in state.combatants.iter_mut().flat_map(|c| c.conditions.iter_mut()).filter(|c| c.source.as_deref() == Some(bearer)) {
        source_next(&mut c.duration);
    }
}

fn legendary_window(state: &mut EncounterState, uses: &[LegendaryUse]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut scratch = state.clone();
    for u in uses {
        for target in &u.target_ids {
            index_of(state, target)?;
        }
        spend_legendary(&mut scratch, &u.holder_id, &u.action_id)?;
    }
    let mut events = Vec::new();
    let mut lost: Vec<&str> = Vec::new();
    for u in uses {
        if lost.contains(&u.holder_id.as_str()) {
            continue;
        }
        if !can_act(&state.combatants[index_of(state, &u.holder_id)?]) {
            events.push(event(
                "legendary_lost",
                format!("{} can no longer act and loses its remaining legendary actions", u.holder_id),
                &u.holder_id,
                &u.holder_id,
            ));
            lost.push(&u.holder_id);
            continue;
        }
        events.extend(use_legendary_action(state, &u.holder_id, &u.action_id, &u.target_ids)?);
    }
    Ok(events)
}

/// The second half of an end-turn: pass over creatures that are down, advance
/// the round when the order wraps, and run start-of-turn effects for the next
/// creature.
pub fn start_next_turn(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let current = state.active_turn.clone().ok_or_else(|| EngineError::Invalid("encounter has no active turn".into()))?;
    let mut events = Vec::new();
    zone::new_turn(state);
    let current_index = state.initiative_order.iter().position(|id| id == &current).unwrap_or(0);
    let order_len = state.initiative_order.len().max(1);
    let mut next_index = (current_index + 1) % order_len;
    let mut wrapped = false;
    let mut passed: Vec<String> = Vec::new();
    let mut stopped = false;
    for _ in 0..order_len {
        if let Some(id) = state.initiative_order.get(next_index) {
            if let Ok(i) = index_of(state, id) {
                match state.combatants[i].end_state {
                    EndState::Dead | EndState::Unconscious | EndState::Stable | EndState::Vanished => {
                        events.push(event("forfeit", format!("{id} is skipped"), id, id));
                        passed.push(id.clone());
                        next_index = (next_index + 1) % order_len;
                        if next_index == 0 { wrapped = true; }
                        continue;
                    }
                    EndState::Active => {}
                }
            }
        }
        stopped = true;
        break;
    }
    let skipped = passed.len();
    if stopped {
        passed.extend(state.initiative_order.get(next_index).cloned());
    }
    let new_round = next_index <= current_index && (current_index != next_index || wrapped);
    if new_round {
        state.round += 1;
        zone::tick_round(state, &mut events);
        let ended = expire_long_durations(state, &mut events);
        fire_ended(state, ended, &mut events)?;
    }
    // The last slot is the creature about to act when the walk stopped; it only converts at its
    // turn start. The slots before it belong to creatures too hurt to act and pass whole.
    let mut ended = Vec::new();
    for (slot, id) in passed.iter().enumerate() {
        if state.settings.round_durations {
            ended.extend(tick_source_rounds(state, id, &mut events));
            zone::tick_source(state, id, &mut events);
        }
        if slot < skipped {
            ended.extend(end_source_turn(state, id, true, &mut events));
        }
    }
    fire_ended(state, ended, &mut events)?;
    let fired = delayed::pass_slots(state, &passed, new_round, &mut events)?;
    state.active_turn = state.initiative_order.get(next_index).cloned();
    if let Some(next) = state.active_turn.clone() {
        let felled = fired && index_of(state, &next).is_ok_and(|i| state.combatants[i].end_state != EndState::Active);
        if felled && state.combatants.iter().any(|c| c.end_state == EndState::Active) {
            events.push(event("forfeit", format!("{next} is skipped"), &next, &next));
            let ended = end_source_turn(state, &next, true, &mut events);
            fire_ended(state, ended, &mut events)?;
            delayed::skipped_turn(state, &next, &mut events)?;
            events.extend(start_next_turn(state)?);
            return Ok(events);
        }
        if let Ok(i) = index_of(state, &next) {
            state.combatants[i].action_economy = ActionEconomy::default();
            start_of_turn(state, &next);
            reset_cooldowns(state, &next);
            roll_recharge(state, &next, &mut events)?;
            roll_death_saves(state, &next, &mut events)?;
            if !state.settings.end_of_turn_repeat_saves {
                let ended = process_repeat_saves(state, &next, &mut events)?;
                fire_ended(state, ended, &mut events)?;
            }
            zone::fire_turn(state, &next, crate::effect::ZoneMoment::StartTurn, &mut events)?;
            zone::fire_source_turn(state, &next, crate::effect::ZoneMoment::SourceStartTurn, &mut events)?;
        }
        events.push(event("start_turn", format!("{next} starts its turn"), &next, &next));
    }
    Ok(events)
}

fn decrement_durations(state: &mut EncounterState, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let long = state.settings.long_durations;
    let by_source = state.settings.round_durations;
    let mut ended = Vec::new();
    state.active_modifiers.retain_mut(|modifier| {
        let keep = match &mut modifier.remaining {
            Duration::Rounds(_) if by_source => true,
            Duration::Rounds(n) => {
                *n = n.saturating_sub(1);
                *n > 0
            }
            Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_) if long => true,
            Duration::Minutes(n) => {
                *n = n.saturating_sub(1);
                *n > 0
            }
            Duration::Hours(n) => {
                *n = n.saturating_sub(1);
                *n > 0
            }
            Duration::Days(n) => {
                *n = n.saturating_sub(1);
                *n > 0
            }
            Duration::Concentration | Duration::Instant | Duration::Permanent | Duration::UntilSave { .. } | Duration::TriggeringAttack | Duration::UntilEndOfNextTurn | Duration::UntilEndOfTurn | Duration::UntilEndOfSourceNextTurn | Duration::UntilEndOfSourceTurn => true,
        };
        if !keep {
            events.push(event("modifier_expire", "a timed modifier expired".into(), "engine", "engine"));
            ended.push(modifier.clone());
        }
        keep
    });
    // Decrement condition durations on each combatant
    for combatant in &mut state.combatants {
        let mut expired = Vec::new();
        for (idx, condition) in combatant.conditions.iter_mut().enumerate() {
            let keep = match &mut condition.duration {
                Duration::Rounds(_) if by_source => true,
                Duration::Rounds(n) => {
                    *n = n.saturating_sub(1);
                    *n > 0
                }
                Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_) if long => true,
                Duration::Minutes(n) => {
                    *n = n.saturating_sub(1);
                    *n > 0
                }
                Duration::Hours(n) => {
                    *n = n.saturating_sub(1);
                    *n > 0
                }
                Duration::Days(n) => {
                    *n = n.saturating_sub(1);
                    *n > 0
                }
                Duration::Concentration | Duration::Instant | Duration::Permanent | Duration::UntilSave { .. } | Duration::TriggeringAttack | Duration::UntilEndOfNextTurn | Duration::UntilEndOfTurn | Duration::UntilEndOfSourceNextTurn | Duration::UntilEndOfSourceTurn => true,
            };
            if !keep {
                expired.push(idx);
            }
        }
        for idx in expired.into_iter().rev() {
            let condition = combatant.conditions.remove(idx);
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended.extend(expire_long_durations(state, events));
    ended
}

fn round_length(duration: &Duration) -> Option<u32> {
    match duration {
        Duration::Minutes(n) => Some(n.saturating_mul(10)),
        Duration::Hours(n) => Some(n.saturating_mul(600)),
        Duration::Days(n) => Some(n.saturating_mul(14_400)),
        _ => None,
    }
}

fn expire_long_durations(state: &mut EncounterState, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let mut ended = Vec::new();
    let long = state.settings.long_durations;
    let by_round = state.settings.round_durations;
    let round = state.round;
    let order = &state.initiative_order;
    // A `rounds` duration with a source in the initiative order counts that source's turns
    // instead (see `tick_source_rounds`); without one it runs on the round clock. The two
    // source-anchored turn durations do the same with no setting: a source in the order ends
    // them at its turn end (see `end_source_turn`), and any other runs one round.
    let lapsed = |duration: &Duration, started: u32, source: Option<&str>| {
        let sourceless = source.is_none_or(|s| !order.iter().any(|id| id == s));
        let length = match duration {
            Duration::UntilEndOfSourceNextTurn | Duration::UntilEndOfSourceTurn => sourceless.then_some(1),
            Duration::Rounds(n) if by_round => sourceless.then_some(*n),
            _ if long => round_length(duration),
            _ => None,
        };
        length.is_some_and(|len| round >= started.saturating_add(len))
    };
    state.active_modifiers.retain(|modifier| {
        let keep = !lapsed(&modifier.remaining, modifier.started_round, modifier.source.as_deref());
        if !keep {
            events.push(event("modifier_expire", "a timed modifier expired".into(), "engine", "engine"));
            ended.push(modifier.clone());
        }
        keep
    });
    for combatant in &mut state.combatants {
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| lapsed(&c.duration, c.started_round, c.source.as_deref()));
        combatant.conditions = kept;
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended
}

/// With `settings.round_durations`, a `rounds` modifier or condition loses one each time its
/// source's initiative slot comes up and ends at 0 (ADR 0005). Sourceless ones, and ones whose
/// source is not in the order, are left to `expire_long_durations`. Each tick also moves
/// `started_round` on by one, so `started_round + n` stays the round the effect was applied
/// plus its original length, and a source that leaves the order does not shorten it.
fn tick_source_rounds(state: &mut EncounterState, source: &str, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let mut ended = Vec::new();
    state.active_modifiers.retain_mut(|modifier| {
        let Duration::Rounds(n) = &mut modifier.remaining else { return true };
        if modifier.source.as_deref() != Some(source) {
            return true;
        }
        *n = n.saturating_sub(1);
        modifier.started_round = modifier.started_round.saturating_add(1);
        let keep = *n > 0;
        if !keep {
            events.push(event("modifier_expire", "a timed modifier expired".into(), "engine", "engine"));
            ended.push(modifier.clone());
        }
        keep
    });
    for combatant in &mut state.combatants {
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| {
            c.source.as_deref() == Some(source) && matches!(c.duration, Duration::Rounds(n) if n <= 1)
        });
        combatant.conditions = kept;
        for condition in &mut combatant.conditions {
            if let (Duration::Rounds(n), Some(s)) = (&mut condition.duration, condition.source.as_deref()) {
                if s == source {
                    *n -= 1;
                    condition.started_round = condition.started_round.saturating_add(1);
                }
            }
        }
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended
}

fn roll_recharge(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, combatant_id)?;
    let block = stat_block(state, &state.combatants[i])?;
    let abilities: Vec<(String, String, Option<Usage>)> = block.actions.iter()
        .chain(block.traits.iter())
        .chain(block.bonus_actions.iter())
        .chain(block.reactions.iter())
        .chain(block.legendary_actions.iter())
        .map(|a| (a.id.clone(), a.name.clone(), a.usage.clone()))
        .collect();
    let mut stream = Stream::from_state(state.rng.clone());
    let mut recharged_groups = HashMap::<String, bool>::new();
    for (id, name, usage) in abilities {
        if let Some(Usage::Recharge { dice, group }) = usage {
            let group_key = group.clone().unwrap_or_else(|| id.clone());
            if recharged_groups.contains_key(&group_key) {
                continue;
            }
            let minimum = recharge_minimum(&dice)
                .ok_or_else(|| EngineError::Illegal(format!("recharge dice '{dice}' on {name} is not 'N-6' or 'N'")))?;
            let recharged = stream.roll_die(6) >= minimum;
            recharged_groups.insert(group_key.clone(), recharged);
            if recharged {
                let key = format!("{combatant_id}:{group_key}");
                if let Some(count) = state.combatants[i].resources.get_mut(&key) {
                    *count = 1;
                }
                events.push(event("recharge", format!("{combatant_id} recharges {}", name), combatant_id, combatant_id));
            }
        }
    }
    state.rng = stream.state();
    Ok(())
}

fn roll_death_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, combatant_id)?;
    if state.combatants[i].end_state != EndState::Unconscious {
        return Ok(());
    }
    if !stat_block(state, &state.combatants[i])?.dying {
        return Ok(());
    }
    let mut stream = Stream::from_state(state.rng.clone());
    let roll = stream.roll_die(20);
    let roll = player_roll(state, combatant_id, 20, roll);
    // A death save is tied to no ability, so only no-ability save modifiers reach it. Dice
    // always do (ticket 093); flat bonuses only with `flat_save_bonuses`, so older saves
    // refold unchanged.
    let all_saves = |t: &ModifierTarget| matches!(t, ModifierTarget::SavingThrows { ability: None });
    let (die, die_note) = bonus_dice(state, &mut stream, combatant_id, all_saves)?;
    state.rng = stream.state();
    let marked = state.player_dice.all_entered_since(combatant_id);
    let flat = if state.settings.flat_save_bonuses { added(state, combatant_id, all_saves) } else { 0 };
    let total = roll as i32 + die + flat;
    let message = if roll == 20 {
        state.combatants[i].hp = 1;
        state.combatants[i].end_state = EndState::Active;
        state.combatants[i].death_saves = DeathSaves::default();
        format!("{combatant_id} rolls a natural 20 and regains consciousness{die_note}")
    } else if roll == 1 {
        state.combatants[i].death_saves.failures += 2;
        format!("{combatant_id} rolls a natural 1: two failures{die_note}")
    } else if total >= 10 {
        state.combatants[i].death_saves.successes += 1;
        format!("{combatant_id} succeeds a death save{die_note}")
    } else {
        state.combatants[i].death_saves.failures += 1;
        format!("{combatant_id} fails a death save{die_note}")
    };
    let total = (!die_note.is_empty() || flat != 0).then_some(total);
    events.push(EngineEvent { roll: Some(roll), total, player_dice: marked, ..event("death_save", message, combatant_id, combatant_id) });
    if state.combatants[i].death_saves.successes >= 3 {
        state.combatants[i].end_state = EndState::Stable;
        state.combatants[i].death_saves = DeathSaves::default();
        events.push(event("stabilize", format!("{combatant_id} stabilizes"), combatant_id, combatant_id));
    } else if state.combatants[i].death_saves.failures >= 3 {
        state.combatants[i].end_state = EndState::Dead;
        events.push(event("dies", format!("{combatant_id} dies"), combatant_id, combatant_id));
        vanish_summons(state, &mut stream, combatant_id, None, events)?;
        state.rng = stream.state();
    }
    Ok(())
}

/// Writes `dc` into a condition or timed modifier that ends on a save and names no DC of its own.
fn bind_repeat_dc(effect: &mut Effect, dc: i32) {
    let duration = match effect {
        Effect::Condition(c) => &mut c.duration,
        Effect::TimedModifier(m) => &mut m.duration,
        _ => return,
    };
    if let Duration::UntilSave { dc: stored @ None, .. } = duration {
        *stored = Some(dc);
    }
}

/// Writes `dc` into a condition's escape that takes the spell's DC.
fn bind_escape_dc(effect: &mut Effect, dc: i32) {
    if let Effect::Condition(ConditionEffect { escape: Some(escape), .. }) = effect {
        if escape.dc == EscapeDc::Spell {
            escape.dc = EscapeDc::Fixed(dc);
        }
    }
}

/// One repeat save and its event; true on a success. A `dc` of `None` rolls at DC 10.
fn roll_repeat_save(
    state: &mut EncounterState,
    stream: &mut Stream,
    combatant_id: &str,
    ability: Ability,
    dc: Option<i32>,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let i = index_of(state, combatant_id)?;
    if let Some(message) = automatic_save_failure(&state.combatants[i], ability) {
        events.push(event("repeat_save", message, combatant_id, combatant_id));
        return Ok(false);
    }
    let modifier = lasting_save_modifier(state, &state.combatants[i], ability)?;
    let (roll, note) = save_d20(state, stream, combatant_id, ability)?;
    let (die, die_note) = save_dice(state, stream, combatant_id, ability)?;
    let total = roll as i32 + modifier + die;
    let (dc, against) = match dc {
        Some(dc) => (dc, format!("DC {dc}")),
        None => (10, "(no DC recorded, DC 10)".to_string()),
    };
    let success = total >= dc;
    let marked = state.player_dice.all_entered_since(combatant_id);
    let message = format!("{combatant_id} {} repeat save {against}{note}{die_note}", if success { "passes" } else { "fails" });
    events.push(EngineEvent { roll: Some(roll), total: Some(total), player_dice: marked, ..event("repeat_save", message, combatant_id, combatant_id) });
    Ok(success)
}

/// The creature's repeat saves. Returns the modifiers they ended, whose `on_end` the caller fires.
fn process_repeat_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<Vec<ActiveModifier>, EngineError> {
    if state.settings.repeat_saves {
        return grouped_repeat_saves(state, combatant_id, events);
    }
    let i = index_of(state, combatant_id)?;
    let conditions_to_check: Vec<usize> = state.combatants[i].conditions.iter().enumerate()
        .filter(|(_, c)| matches!(c.duration, Duration::UntilSave { .. }))
        .map(|(idx, _)| idx)
        .collect();
    let mut stream = Stream::from_state(state.rng.clone());
    for idx in conditions_to_check.into_iter().rev() {
        if let Duration::UntilSave { ability, .. } = state.combatants[i].conditions[idx].duration {
            let saved = roll_repeat_save(state, &mut stream, combatant_id, ability, Some(10), events)?;
            if let Some(zone_id) = state.combatants[i].conditions[idx].zone.clone() {
                zone::note_repeat_save(state, combatant_id, &[zone_id]);
            }
            if saved {
                state.combatants[i].conditions.remove(idx);
            }
        }
    }
    state.rng = stream.state();
    Ok(Vec::new())
}

/// The save-ended instances on one creature that one repeat save decides.
struct RepeatGroup {
    ability: Ability,
    dc: Option<i32>,
    /// `source` and `source_ability`; `None` for an instance that names no ability and rolls alone.
    shared: Option<(Option<String>, String)>,
    conditions: Vec<usize>,
    modifiers: Vec<usize>,
}

/// Repeat saves with `settings.repeat_saves` (ADR 0005): every group rolls, in order of its
/// first member, before anything ends.
fn grouped_repeat_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<Vec<ActiveModifier>, EngineError> {
    let i = index_of(state, combatant_id)?;
    let conditions = state.combatants[i].conditions.iter().enumerate()
        .map(|(idx, c)| (false, idx, &c.duration, &c.source, &c.source_ability));
    let modifiers = state.active_modifiers.iter().enumerate()
        .filter(|(_, m)| m.bearer() == Some(combatant_id))
        .map(|(idx, m)| (true, idx, &m.remaining, &m.source, &m.source_ability));
    let mut groups: Vec<RepeatGroup> = Vec::new();
    for (is_modifier, idx, duration, source, source_ability) in conditions.chain(modifiers) {
        let &Duration::UntilSave { ability, dc, .. } = duration else { continue };
        let shared = source_ability.clone().map(|name| (source.clone(), name));
        let at = groups.iter().position(|g| shared.is_some() && g.shared == shared && g.ability == ability && g.dc == dc);
        let at = at.unwrap_or_else(|| {
            groups.push(RepeatGroup { ability, dc, shared, conditions: Vec::new(), modifiers: Vec::new() });
            groups.len() - 1
        });
        let members = if is_modifier { &mut groups[at].modifiers } else { &mut groups[at].conditions };
        members.push(idx);
    }

    let mut stream = Stream::from_state(state.rng.clone());
    let (mut conditions_over, mut modifiers_over) = (Vec::new(), Vec::new());
    let mut failed: Vec<(Option<String>, String, Ability, Option<i32>)> = Vec::new();
    for group in groups {
        let saved = roll_repeat_save(state, &mut stream, combatant_id, group.ability, group.dc, events)?;
        let zone_ids: Vec<String> = group.conditions.iter().filter_map(|&n| state.combatants[i].conditions[n].zone.clone()).collect();
        zone::note_repeat_save(state, combatant_id, &zone_ids);
        if saved {
            conditions_over.extend(group.conditions);
            modifiers_over.extend(group.modifiers);
        } else if let Some((source, name)) = group.shared {
            failed.push((source, name, group.ability, group.dc));
        }
    }
    let mut idx = 0;
    state.combatants[i].conditions.retain(|_| {
        let keep = !conditions_over.contains(&idx);
        idx += 1;
        keep
    });
    let (mut ended, mut kept) = (Vec::new(), Vec::new());
    for (idx, modifier) in std::mem::take(&mut state.active_modifiers).into_iter().enumerate() {
        if modifiers_over.contains(&idx) { ended.push(modifier) } else { kept.push(modifier) }
    }
    state.active_modifiers = kept;
    deal_repeat_damage(state, &mut stream, combatant_id, &failed, events)?;
    state.rng = stream.state();
    Ok(ended)
}

/// The repeat-save damage of each failed group, in group order (ADR 0032). Records of this bearer whose
/// group did not fail are dropped. A bearer that is down, or goes down on an earlier group, takes none.
fn deal_repeat_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    bearer: &str,
    failed: &[(Option<String>, String, Ability, Option<i32>)],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let held = |r: &crate::encounter::RepeatDamage| failed.iter().any(|(source, name, ability, dc)| r.is_group(bearer, source.as_deref(), name, *ability, *dc));
    state.repeat_damage.retain(|r| r.bearer != bearer || held(r));
    for (source, name, ability, dc) in failed {
        let Some(record) = state.repeat_damage.iter().find(|r| r.is_group(bearer, source.as_deref(), name, *ability, *dc)).cloned() else { continue };
        let i = index_of(state, bearer)?;
        if state.combatants[i].end_state != EndState::Active {
            return Ok(());
        }
        let target = state.combatants[i].clone();
        events.push(event("repeat_damage", format!("{bearer} takes repeat-save damage from {name}"), &record.source, bearer));
        for damage in record.damage.iter().filter(|d| damage_applies(&target, &record.source, d)) {
            let amount = roll_dice(state, stream, &record.source, &damage.dice)? as i32 + damage.modifier;
            let amount = adjust_damage(state, &target, amount, damage.damage_type);
            let marked = state.player_dice.all_entered_since(&record.source);
            apply_damage(state, stream, bearer, amount, Some(&record.source), marked, false, events)?;
        }
    }
    Ok(())
}

fn reset_cooldowns(state: &mut EncounterState, combatant_id: &str) {
    let i = match index_of(state, combatant_id) {
        Ok(i) => i,
        Err(_) => return,
    };
    let Ok(block) = stat_block(state, &state.combatants[i]) else { return };
    let keys: Vec<String> = block
        .actions
        .iter()
        .chain(&block.bonus_actions)
        .chain(&block.reactions)
        .chain(&block.legendary_actions)
        .filter(|a| matches!(a.usage, Some(Usage::CooldownUntilNextTurn)))
        .map(|a| format!("{combatant_id}:{}", a.id))
        .collect();
    for key in keys {
        state.combatants[i].resources.insert(key, 1);
    }
    state.combatants[i].resources.remove(&format!("{combatant_id}:legendary"));
}

/// The legendary uses `holder_id` has left for the window that follows the
/// active turn, or why it can take none. This is the one eligibility rule for
/// live declarations, the batch policy and `digest.legendary`. The creature
/// whose turn is ending is refused; the one whose turn comes next is not,
/// because its budget only resets when its turn starts.
pub fn legendary_uses_left(state: &EncounterState, holder_id: &str) -> Result<u32, String> {
    let c = state.combatants.iter().find(|c| c.id == holder_id).ok_or_else(|| format!("{holder_id} is not in the encounter"))?;
    let block = stat_block(state, c).map_err(|e| e.to_string())?;
    if block.legendary_uses_per_round == 0 || block.legendary_actions.is_empty() {
        return Err(format!("{holder_id} has no legendary actions"));
    }
    if state.active_turn.as_deref() == Some(holder_id) {
        return Err(format!("{holder_id} is the creature whose turn is ending"));
    }
    if !can_act(c) {
        return Err(format!("{holder_id} cannot act"));
    }
    let used = c.resources.get(&format!("{holder_id}:legendary")).copied().unwrap_or(0).max(0) as u32;
    if used >= block.legendary_uses_per_round {
        return Err(format!("{holder_id} has no legendary actions left this round"));
    }
    Ok(block.legendary_uses_per_round - used)
}

/// Every creature that may take a legendary action when the active turn ends,
/// in combatant order.
pub fn legendary_holders(state: &EncounterState) -> Vec<LegendaryHolder> {
    state
        .combatants
        .iter()
        .filter_map(|c| {
            let uses_left = legendary_uses_left(state, &c.id).ok()?;
            let block = stat_block(state, c).ok()?;
            let ready_actions = block
                .legendary_actions
                .iter()
                .filter(|a| ability_ready(state, &c.id, a))
                .map(|a| a.id.clone())
                .collect();
            Some(LegendaryHolder { id: c.id.clone(), uses_left, ready_actions })
        })
        .collect()
}

fn spend_legendary(
    state: &mut EncounterState,
    holder_id: &str,
    action_id: &str,
) -> Result<(crate::stat_block::AbilityEntry, u32, u32), EngineError> {
    let i = index_of(state, holder_id)?;
    let uses_left = legendary_uses_left(state, holder_id)
        .map_err(|why| EngineError::Illegal(format!("{holder_id} cannot take a legendary action: {why}")))?;
    let (action, budget) = {
        let block = stat_block(state, &state.combatants[i])?;
        let action = block.legendary_actions.iter().find(|a| a.id == action_id).cloned()
            .ok_or_else(|| EngineError::NotFound(format!("legendary action {action_id} not found")))?;
        (action, block.legendary_uses_per_round)
    };
    if let Some(usage) = &action.usage {
        spend_usage(state, i, action_id, usage)?;
    }
    let used = budget - uses_left + 1;
    state.combatants[i].resources.insert(format!("{holder_id}:legendary"), used as i32);
    Ok((action, used, budget))
}

/// Spend one legendary action in the window after the active turn ends. Every
/// legendary action costs one use, and its own usage (recharge, cooldown, uses
/// per day) is spent too.
pub fn use_legendary_action(
    state: &mut EncounterState,
    holder_id: &str,
    action_id: &str,
    target_ids: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let (action, used, budget) = spend_legendary(state, holder_id, action_id)?;
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = vec![event(
        "legendary",
        format!("LEGENDARY ACTION {holder_id}: {} ({used} of {budget})", action.name),
        holder_id,
        holder_id,
    )];
    for effect in action.effects {
        resolve_effect(state, &mut stream, holder_id, effect, target_ids, &mut events)?;
    }
    state.rng = stream.state();
    Ok(events)
}

fn respond(state: &mut EncounterState, values: Vec<u32>, accept: bool) -> Result<Vec<EngineEvent>, EngineError> {
    let prompt = state.pending.take().ok_or_else(|| EngineError::Invalid("no pending prompt".into()))?;
    if !accept {
        return Ok(vec![event("prompt_declined", prompt.message, &prompt.actor_id, &prompt.actor_id)]);
    }
    if let Some(sides) = prompt.sides {
        if values.iter().any(|v| *v == 0 || *v > sides) || values.len() < prompt.remaining as usize {
            state.pending = Some(prompt);
            return Err(EngineError::Invalid("prompt die face is outside its range".into()));
        }
    }
    Ok(vec![event("prompt_answered", format!("{} answered", prompt.id), &prompt.actor_id, &prompt.actor_id)])
}

pub(crate) fn apply_damage(
    state: &mut EncounterState,
    stream: &mut Stream,
    target_id: &str,
    amount: i32,
    source_id: Option<&str>,
    marked: bool,
    critical: bool,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    let down = matches!(state.combatants[i].end_state, EndState::Unconscious | EndState::Stable);
    if down && amount > 0 {
        if state.combatants[i].end_state == EndState::Stable {
            state.combatants[i].end_state = EndState::Unconscious;
            events.push(event("destabilize", format!("{target_id} is no longer stable"), source_id.unwrap_or(target_id), target_id));
        }
        let remaining = soak_temp_hp(&mut state.combatants[i], amount);
        events.push(EngineEvent {
            kind: "damage".into(),
            message: format!("{target_id} takes {amount} damage while down"),
            actor_id: source_id.map(|s| s.into()),
            target_id: Some(target_id.into()),
            roll: None,
            total: None,
            damage: Some(amount),
            player_dice: marked,
        });
        if remaining >= state.combatants[i].max_hp {
            return die_from_massive_damage(state, stream, target_id, events);
        }
        let failures = if critical { 2 } else { 1 };
        state.combatants[i].death_saves.failures += failures;
        events.push(event("death_save", format!("{target_id} suffers {failures} death save failure(s) from the hit"), source_id.unwrap_or(target_id), target_id));
        if state.combatants[i].death_saves.failures >= 3 {
            state.combatants[i].end_state = EndState::Dead;
            events.push(event("dies", format!("{target_id} dies"), target_id, target_id));
            vanish_summons(state, stream, target_id, None, events)?;
        }
        return Ok(());
    }
    if amount > 0 {
        let before = state.combatants[i].conditions.len();
        state.combatants[i].conditions.retain(|c| !c.ends_on_damage);
        let ended = take_modifiers(state, |m| m.ends_on_damage && m.bearer() == Some(target_id));
        if state.combatants[i].conditions.len() < before {
            events.push(event("condition_expire", format!("{target_id} is roused by the damage"), target_id, target_id));
        } else if !ended.is_empty() {
            events.push(event("modifier_expire", format!("the damage ends a timed modifier on {target_id}"), target_id, target_id));
        }
        fire_on_end(state, stream, ended, events)?;
    }
    let remaining = soak_temp_hp(&mut state.combatants[i], amount.max(0));
    state.combatants[i].hp -= remaining;
    let drops = state.combatants[i].hp <= 0 && state.combatants[i].end_state == EndState::Active;
    if amount > 0 {
        events.push(EngineEvent {
            kind: "damage".into(),
            message: format!("{target_id} takes {amount} damage"),
            actor_id: source_id.map(|s| s.into()),
            target_id: Some(target_id.into()),
            roll: None,
            total: None,
            damage: Some(amount),
            player_dice: marked,
        });
    }
    if remaining > 0 && !drops && is_concentrating(&state.combatants[i]) {
        // Constitution save DC = max(10, damage / 2) to maintain concentration
        let dc = (remaining / 2).max(10);
        let modifier = lasting_save_modifier(state, &state.combatants[i], Ability::Con)?;
        let (roll, note) = save_d20(state, stream, target_id, Ability::Con)?;
        let (die, die_note) = save_dice(state, stream, target_id, Ability::Con)?;
        let modifier = modifier + die;
        let success = roll as i32 + modifier >= dc;
        let marked = state.player_dice.all_entered_since(target_id);
        events.push(EngineEvent {
            kind: "concentration_save".into(),
            message: format!("{target_id} {} concentration save DC {dc}{note}{die_note}", if success { "passes" } else { "fails" }),
            actor_id: source_id.map(|s| s.into()),
            target_id: Some(target_id.into()),
            roll: Some(roll),
            total: Some(roll as i32 + modifier),
            damage: None,
            player_dice: marked,
        });
        if !success {
            break_concentration(state, stream, target_id, events)?;
        }
    }
    if drops && state.combatants[i].summon.is_some() {
        return vanish(state, stream, target_id, "it drops to 0 hit points", events);
    }
    if drops {
        let dying = stat_block(state, &state.combatants[i])?.dying;
        if dying && -state.combatants[i].hp >= state.combatants[i].max_hp {
            return die_from_massive_damage(state, stream, target_id, events);
        } else if dying {
            state.combatants[i].hp = 0;
            state.combatants[i].end_state = EndState::Unconscious;
            state.combatants[i].death_saves = DeathSaves::default();
            events.push(event("unconscious", format!("{target_id} falls unconscious"), target_id, target_id));
        } else {
            state.combatants[i].end_state = EndState::Dead;
            events.push(event("dies", format!("{target_id} dies"), target_id, target_id));
        }
        break_concentration(state, stream, target_id, events)?;
        if state.combatants[i].end_state == EndState::Dead {
            vanish_summons(state, stream, target_id, None, events)?;
        }
    }
    Ok(())
}

fn soak_temp_hp(c: &mut Combatant, amount: i32) -> i32 {
    let absorbed = amount.min(c.temp_hp);
    c.temp_hp -= absorbed;
    amount - absorbed
}

fn die_from_massive_damage(state: &mut EncounterState, stream: &mut Stream, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    state.combatants[i].end_state = EndState::Dead;
    events.push(event("dies", format!("{target_id} dies from massive damage"), target_id, target_id));
    break_concentration(state, stream, target_id, events)?;
    vanish_summons(state, stream, target_id, None, events)
}

fn apply_forced_move(
    state: &mut EncounterState,
    actor_id: &str,
    target_id: &str,
    feet: u32,
    direction: &str,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    if feet >= 5 {
        // Only clear engagement between the source and target
        state.combatants[i].engagement.retain(|id| id != actor_id);
        if let Ok(j) = index_of(state, actor_id) {
            state.combatants[j].engagement.retain(|id| id != target_id);
        }
    }
    let is_pull = direction.eq_ignore_ascii_case("pull");
    // Only modify the range band between source and target
    if let Some(band) = state.combatants[i].ranges.get_mut(actor_id) {
        if feet >= 35 {
            if is_pull && *band == RangeBand::Far {
                *band = RangeBand::Engaged;
            } else if !is_pull && *band == RangeBand::Engaged {
                *band = RangeBand::Far;
            }
        } else if !is_pull && *band == RangeBand::Engaged {
            *band = RangeBand::Near;
        }
    }
    // Mirror the range band on the source
    if let Ok(j) = index_of(state, actor_id) {
        if let Some(source_band) = state.combatants[j].ranges.get(target_id).copied() {
            let new_band = if is_pull && feet >= 35 {
                if source_band == RangeBand::Far { RangeBand::Engaged } else { source_band }
            } else if !is_pull && feet >= 35 {
                if source_band == RangeBand::Engaged { RangeBand::Far } else { source_band }
            } else if !is_pull && feet >= 5 {
                if source_band == RangeBand::Engaged { RangeBand::Near } else { source_band }
            } else {
                source_band
            };
            state.combatants[j].ranges.insert(target_id.into(), new_band);
        }
    }
    if is_pull && feet >= 35 {
        if let Some(band) = state.combatants[i].ranges.get(actor_id) {
            if *band == RangeBand::Engaged {
                if !state.combatants[i].engagement.contains(&actor_id.to_string()) {
                    state.combatants[i].engagement.push(actor_id.into());
                }
                if let Ok(j) = index_of(state, actor_id) {
                    if !state.combatants[j].engagement.contains(&target_id.to_string()) {
                        state.combatants[j].engagement.push(target_id.into());
                    }
                }
            }
        }
    }
    events.push(event("forced_move", format!("{target_id} is moved {feet} feet"), target_id, target_id));
    Ok(())
}

/// Whether a damage entry applies to this target: unconditional entries always do, gated entries need the
/// condition on the target (and, for `if_target_from_actor`, applied by the damaging creature).
fn damage_applies(target: &Combatant, actor_id: &str, damage: &crate::effect::Damage) -> bool {
    match damage.if_target {
        None => true,
        Some(condition) => target.conditions.iter().any(|c| {
            c.condition == condition && (!damage.if_target_from_actor || c.source.as_deref() == Some(actor_id))
        }),
    }
}

fn adjust_damage(state: &EncounterState, target: &Combatant, amount: i32, damage_type: DamageType) -> i32 {
    let block = stat_block(state, target).expect("combatant references a stat block");
    if block.damage_immunities.contains(&damage_type) { 0 }
    else if block.damage_vulnerabilities.contains(&damage_type) { amount * 2 }
    else if block.damage_resistances.contains(&damage_type) { amount / 2 }
    else { amount }
}

/// Roll disposition for an attack roll with `attack` from every source (PHB Appendix C and ch. 1,
/// read through ADR 0017): the actor's and target's conditions, Invisible on either side as sight
/// allows, a ranged attack in close combat, the actor's timed modifiers, and lighting roll
/// modifiers on its traits. "Within 5 feet" is the actor's engagement as the state holds it.
pub(crate) fn disposition(state: &EncounterState, actor: &Combatant, target: &Combatant, attack: &Attack) -> RollDisposition {
    disposition_with(state, actor, target, attack, Within::Held)
}

/// Who is within 5 feet of an attacker when it rolls (ADR 0017: engagement, never range bands).
/// The batch policy scores a plan from where the plan leaves the attacker.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Within<'a> {
    /// Engagement as the state holds it, recorded on either side.
    Held,
    /// Engagement as held, plus the combatant with this id (the attacker moves in to engage it).
    HeldAnd(&'a str),
    /// Nobody: the attacker steps out of every engagement first.
    Nobody,
}

impl Within<'_> {
    fn reaches(self, actor: &Combatant, other: &Combatant) -> bool {
        match self {
            Within::Held => within_5_feet(actor, other),
            Within::HeldAnd(id) => other.id == id || within_5_feet(actor, other),
            Within::Nobody => false,
        }
    }
}

/// `disposition` with "within 5 feet" read from `within` instead of the state's engagement, for
/// both the target's Prone and the close-combat rule.
pub(crate) fn disposition_with(state: &EncounterState, actor: &Combatant, target: &Combatant, attack: &Attack, within: Within) -> RollDisposition {
    use RollDisposition::{Advantage, Disadvantage};
    let has = |c: &Combatant, f: fn(Condition) -> bool| c.conditions.iter().any(|i| f(i.condition));
    let grappled_away = actor
        .conditions
        .iter()
        .any(|i| i.condition == Condition::Grappled && i.source.as_deref() != Some(target.id.as_str()));
    let frightened = actor.conditions.iter().any(|i| {
        i.condition == Condition::Frightened
            && match &i.source {
                None => true,
                Some(source) => state.combatants.iter().find(|c| &c.id == source).is_some_and(|c| sees(state, actor, c)),
            }
    });
    let conditions = [
        (has(actor, |c| matches!(c, Condition::Blinded | Condition::Poisoned | Condition::Prone | Condition::Restrained)), Disadvantage),
        (grappled_away || frightened, Disadvantage),
        (has(target, |c| matches!(c, Condition::Blinded | Condition::Paralyzed | Condition::Petrified | Condition::Restrained | Condition::Stunned)), Advantage),
        (counts_as_unconscious(target), Advantage),
        (counts_as_prone(target), if within.reaches(actor, target) { Advantage } else { Disadvantage }),
        (!sees(state, actor, target), Disadvantage),
        (!sees(state, target, actor), Advantage),
        (in_close_combat(state, actor, target, attack, within), Disadvantage),
    ];
    combined_disposition(
        conditions
            .into_iter()
            .filter_map(|(applies, d)| applies.then_some(d))
            .chain(modifier_dispositions(state, actor, ModifierTarget::AttackRolls))
            .chain(modifier_dispositions(state, target, ModifierTarget::AttacksAgainst))
            .chain(lighting_modifiers(state, actor, Roll::Attack).into_iter().map(|(d, _)| d)),
    )
}

const CLOSE_COMBAT: &str = "ranged attack in close combat";

/// "Ranged Attacks in Close Combat" (PHB ch. 1, p. 25): a ranged attack roll has Disadvantage while
/// an enemy within 5 feet of the attacker can see it and isn't Incapacitated. An enemy is a
/// combatant on another side; a dead or downed one can't act, so it never counts.
fn in_close_combat(state: &EncounterState, actor: &Combatant, target: &Combatant, attack: &Attack, within: Within) -> bool {
    attack.is_ranged(within.reaches(actor, target))
        && state
            .combatants
            .iter()
            .any(|e| e.side_id != actor.side_id && within.reaches(actor, e) && can_act(e) && sees(state, e, actor))
}

/// "Within 5 feet" (ADR 0017): either combatant holds the other in its engagement list.
/// Range bands are not read, because a missing band defaults to engaged.
fn within_5_feet(a: &Combatant, b: &Combatant) -> bool {
    a.engagement.contains(&b.id) || b.engagement.contains(&a.id)
}

/// The one sight rule (ADR 0017): `observer` sees `observed` unless `observed` is Invisible and
/// `observer` has no Blindsight, Truesight or See Invisible, `observer` is Blinded without Blindsight, or the
/// lighting is `darkness` and `observer` has no Darkvision, Blindsight or Truesight. Sense ranges are
/// ignored and Tremorsense doesn't see. Each refusal names one reason, in that order.
fn sees(state: &EncounterState, observer: &Combatant, observed: &Combatant) -> bool {
    unseen_reason(state, observer, observed).is_none()
}

fn unseen_reason(state: &EncounterState, observer: &Combatant, observed: &Combatant) -> Option<String> {
    let has = |c: &Combatant, condition: Condition| c.conditions.iter().any(|x| x.condition == condition);
    let block = stat_block(state, observer).ok();
    let senses = block.map(|b| &b.senses);
    let blindsight = senses.is_some_and(|s| s.blindsight.is_some());
    let truesight = senses.is_some_and(|s| s.truesight.is_some());
    let darkvision = senses.is_some_and(|s| s.darkvision.is_some());
    let see_invisible = || block.is_some_and(StatBlock::has_see_invisible) || state.modifiers_on(&observer.id).any(|m| m.target == ModifierTarget::SeeInvisible);
    if has(observed, Condition::Invisible) && !blindsight && !truesight && !see_invisible() {
        return Some(format!("{} cannot see {}, who is invisible", observer.id, observed.id));
    }
    if has(observer, Condition::Blinded) && !blindsight {
        return Some(format!("{} is blinded and cannot see {}", observer.id, observed.id));
    }
    if state.settings.lighting == Lighting::Darkness && !darkvision && !blindsight && !truesight {
        return Some(format!("{} cannot see {} in darkness", observer.id, observed.id));
    }
    None
}

/// A combatant counts as Unconscious for attacks when it has the condition or is down
/// (`end_state` Unconscious or Stable). Nothing is stored in `conditions` (ADR 0017).
pub(crate) fn counts_as_unconscious(c: &Combatant) -> bool {
    matches!(c.end_state, EndState::Unconscious | EndState::Stable) || c.conditions.iter().any(|i| i.condition == Condition::Unconscious)
}

/// Prone for attacks: the Prone condition, or anything that counts as Unconscious.
fn counts_as_prone(c: &Combatant) -> bool {
    counts_as_unconscious(c) || c.conditions.iter().any(|i| i.condition == Condition::Prone)
}

/// Why a hit on `target` is a Critical Hit whatever the roll: the target is Paralyzed or counts as
/// Unconscious and the attacker is within 5 feet of it.
fn automatic_critical(actor: &Combatant, target: &Combatant) -> Option<&'static str> {
    if !within_5_feet(actor, target) {
        return None;
    }
    if target.conditions.iter().any(|i| i.condition == Condition::Paralyzed) {
        Some("paralyzed")
    } else if counts_as_unconscious(target) {
        Some("unconscious")
    } else {
        None
    }
}

/// The event message when `saver` fails a save with `ability` without rolling: Paralyzed, Petrified,
/// Stunned and Unconscious (or downed, as for attacks) fail Strength and Dexterity saves.
pub(crate) fn automatic_save_failure(saver: &Combatant, ability: Ability) -> Option<String> {
    let word = match ability {
        Ability::Str => "Strength",
        Ability::Dex => "Dexterity",
        _ => return None,
    };
    let has = |condition: Condition| saver.conditions.iter().any(|i| i.condition == condition);
    let why = [(Condition::Paralyzed, "paralyzed"), (Condition::Petrified, "petrified"), (Condition::Stunned, "stunned")]
        .into_iter()
        .find(|(c, _)| has(*c))
        .map(|(_, why)| why)
        .or(counts_as_unconscious(saver).then_some("unconscious"))?;
    Some(format!("{} fails the save automatically ({why}, {word})", saver.id))
}

fn save_d20(state: &mut EncounterState, stream: &mut Stream, saver_id: &str, ability: Ability) -> Result<(u32, String), EngineError> {
    let saver = &state.combatants[index_of(state, saver_id)?];
    let sources = save_sources(state, saver, ability);
    let advantage = combined_disposition(sources.iter().map(|(d, _)| *d));
    let note = disposition_note(advantage, sources);
    let first = stream.roll_die(20);
    let first = player_roll(state, saver_id, 20, first);
    let roll = match advantage {
        RollDisposition::Normal => first,
        kept => {
            let second = stream.roll_die(20);
            let second = player_roll_in(state, saver_id, 20, second, false);
            if kept == RollDisposition::Advantage { first.max(second) } else { first.min(second) }
        }
    };
    Ok((roll, note))
}

pub(crate) fn save_disposition(state: &EncounterState, target: &Combatant, ability: Ability) -> RollDisposition {
    combined_disposition(save_sources(state, target, ability).into_iter().map(|(d, _)| d))
}

/// Every Advantage and Disadvantage source on a save, named for the event note: lighting traits,
/// Restrained on Dexterity, and the saver's timed modifiers. Legacy modifiers (saved before 0.1.6)
/// give none, as on 0.1.5.
fn save_sources(state: &EncounterState, target: &Combatant, ability: Ability) -> Vec<(RollDisposition, String)> {
    let mut sources = lighting_sources(state, target, Roll::Save(ability));
    if ability == Ability::Dex && target.conditions.iter().any(|i| i.condition == Condition::Restrained) {
        sources.push((RollDisposition::Disadvantage, "restrained".into()));
    }
    let timed = state.modifiers_on(&target.id).filter(|m| !m.is_legacy() && reaches(&m.target, Roll::Save(ability)));
    sources.extend(timed.filter_map(|m| {
        let name = m.source_ability.clone().unwrap_or_else(|| "timed modifier".into());
        match m.change {
            ModifierChange::Advantage => Some((RollDisposition::Advantage, name)),
            ModifierChange::Disadvantage => Some((RollDisposition::Disadvantage, name)),
            _ => None,
        }
    }));
    sources
}

#[derive(Debug, Clone, Copy)]
enum Roll {
    Attack,
    Save(Ability),
}

fn lighting_modifiers<'a>(state: &'a EncounterState, combatant: &Combatant, roll: Roll) -> Vec<(RollDisposition, &'a str)> {
    let lighting = state.settings.lighting;
    let Ok(block) = stat_block(state, combatant) else { return vec![] };
    if lighting == Lighting::Unspecified {
        return vec![];
    }
    block
        .traits
        .iter()
        .flat_map(|t| t.effects.iter().map(move |e| (t, e)))
        .filter_map(|(t, e)| match e {
            Effect::RollModifier(m) if lighting.meets(m.lighting) && reaches(&m.target, roll) => Some((m.disposition, t.name.as_str())),
            _ => None,
        })
        .collect()
}

fn reaches(target: &ModifierTarget, roll: Roll) -> bool {
    match (target, roll) {
        (ModifierTarget::AttackRolls, Roll::Attack) => true,
        (ModifierTarget::SavingThrows { ability }, Roll::Save(rolled)) => ability.map_or(true, |a| a == rolled),
        _ => false,
    }
}

fn lighting_sources(state: &EncounterState, combatant: &Combatant, roll: Roll) -> Vec<(RollDisposition, String)> {
    let light = state.settings.lighting.as_str().replace('_', " ");
    lighting_modifiers(state, combatant, roll).into_iter().map(|(d, name)| (d, format!("{name}, {light}"))).collect()
}

/// The event note for a roll made with `combined`: each distinct source that points the same way,
/// as ` (Advantage: Sun Glow, sunlight)`. A straight roll gets no note, even when sources cancelled.
fn disposition_note(combined: RollDisposition, sources: Vec<(RollDisposition, String)>) -> String {
    let word = match combined {
        RollDisposition::Advantage => "Advantage",
        RollDisposition::Disadvantage => "Disadvantage",
        RollDisposition::Normal => return String::new(),
    };
    let mut named: Vec<String> = vec![];
    for (_, name) in sources.into_iter().filter(|(d, _)| *d == combined) {
        if !named.contains(&name) {
            named.push(name);
        }
    }
    named.into_iter().map(|name| format!(" ({word}: {name})")).collect()
}

/// The PHB rule for Advantage and Disadvantage (glossary "Advantage", p. 359): a roll has at most one
/// of each however many sources grant them, and having both makes it a straight roll.
fn combined_disposition(sources: impl IntoIterator<Item = RollDisposition>) -> RollDisposition {
    let (mut advantage, mut disadvantage) = (false, false);
    for source in sources {
        match source {
            RollDisposition::Advantage => advantage = true,
            RollDisposition::Disadvantage => disadvantage = true,
            RollDisposition::Normal => {}
        }
    }
    match (advantage, disadvantage) {
        (true, false) => RollDisposition::Advantage,
        (false, true) => RollDisposition::Disadvantage,
        _ => RollDisposition::Normal,
    }
}

fn modifier_dispositions<'a>(
    state: &'a EncounterState,
    combatant: &'a Combatant,
    target: ModifierTarget,
) -> impl Iterator<Item = RollDisposition> + 'a {
    state
        .modifiers_on(&combatant.id)
        .filter(move |m| m.target == target)
        .filter_map(|m| match m.change {
            ModifierChange::Advantage => Some(RollDisposition::Advantage),
            ModifierChange::Disadvantage => Some(RollDisposition::Disadvantage),
            _ => None,
        })
}

/// Compute extra attack modifier from timed modifiers.
fn attack_modifier(state: &EncounterState, actor: &Combatant) -> Result<i32, EngineError> {
    Ok(added(state, &actor.id, |t| *t == ModifierTarget::AttackRolls))
}

/// Compute save modifier from timed modifiers.
pub(crate) fn save_modifier(state: &EncounterState, target: &Combatant, ability: Ability) -> i32 {
    added(state, &target.id, |t| reaches(t, Roll::Save(ability)))
}

/// The number added to a concentration or repeat save before its dice: the stat block's save
/// total or ability modifier, plus the flat timed bonuses a spell save reads, which join only
/// with `flat_save_bonuses`.
fn lasting_save_modifier(state: &EncounterState, saver: &Combatant, ability: Ability) -> Result<i32, EngineError> {
    let block = stat_block(state, saver)?;
    let base = block.saving_throws.get(&ability).copied().unwrap_or_else(|| block.ability_scores.modifier(ability));
    let flat = if state.settings.flat_save_bonuses { save_modifier(state, saver, ability) } else { 0 };
    Ok(base + flat)
}

/// Compute AC modifier from timed modifiers.
fn ac_modifier(state: &EncounterState, target: &Combatant) -> i32 {
    added(state, &target.id, |t| *t == ModifierTarget::ArmorClass)
}

/// Every flat and die bonus on `actor`'s attack rolls, with each die read as its mean, for the
/// policy's hit chance.
pub(crate) fn mean_attack_bonus(state: &EncounterState, actor: &Combatant) -> f64 {
    mean_added(state, &actor.id, |t| *t == ModifierTarget::AttackRolls)
}

/// Every flat and die bonus on `target`'s saves of `ability`, with each die read as its mean, for
/// the policy's save chance.
pub(crate) fn mean_save_bonus(state: &EncounterState, target: &Combatant, ability: Ability) -> f64 {
    mean_added(state, &target.id, |t| reaches(t, Roll::Save(ability)))
}

fn mean_added(state: &EncounterState, bearer: &str, on: impl Fn(&ModifierTarget) -> bool) -> f64 {
    state.modifiers_on(bearer).filter(|m| on(&m.target)).map(|m| m.change.mean_bonus()).sum()
}

/// Rolls each die modifier on `bearer` whose target `on` accepts, one per modifier in
/// `active_modifiers` order, for a roll whose d20s are already drawn. The bearer rolls, so a PC
/// bearer in ask mode is prompted. Returns the signed total and the event note, as
/// ` (+1d4 Bless: 3)`; nothing is drawn when no die applies.
fn bonus_dice(state: &mut EncounterState, stream: &mut Stream, bearer: &str, on: impl Fn(&ModifierTarget) -> bool) -> Result<(i32, String), EngineError> {
    let dice: Vec<(i32, String, String)> = state
        .modifiers_on(bearer)
        .filter(|m| !m.is_legacy() && on(&m.target))
        .filter_map(|m| {
            let (sign, dice) = m.change.die()?;
            Some((sign, dice.to_string(), m.source_ability.clone().unwrap_or_else(|| "timed modifier".into())))
        })
        .collect();
    let (mut total, mut note) = (0, String::new());
    for (sign, dice, name) in dice {
        let rolled = roll_dice(state, stream, bearer, &dice)? as i32;
        total += sign * rolled;
        note.push_str(&format!(" ({}{dice} {name}: {rolled})", if sign > 0 { '+' } else { '-' }));
    }
    Ok((total, note))
}

fn save_dice(state: &mut EncounterState, stream: &mut Stream, saver_id: &str, ability: Ability) -> Result<(i32, String), EngineError> {
    bonus_dice(state, stream, saver_id, |t| reaches(t, Roll::Save(ability)))
}

fn added(state: &EncounterState, bearer: &str, on: impl Fn(&ModifierTarget) -> bool) -> i32 {
    state
        .modifiers_on(bearer)
        .filter(|m| on(&m.target))
        .map(|m| match m.change {
            ModifierChange::Add(n) => n,
            _ => 0,
        })
        .sum()
}

/// Walk speed after the Speed modifiers on the combatant: the lowest `set` wins outright;
/// otherwise the stat block's walk speed plus every `add`, doubled once per `double` and then
/// halved once per `halve` (rounding down), never below 0. Grappled and Restrained give 0.
/// Legacy modifiers (saved before 0.1.6) change no Speed, as before.
pub(crate) fn walk_speed(state: &EncounterState, c: &Combatant) -> u32 {
    if c.conditions.iter().any(|x| matches!(x.condition, Condition::Grappled | Condition::Restrained)) {
        return 0;
    }
    let base = state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).and_then(|s| s.stat_block.speeds.get("walk")).map_or(0, |s| s.feet);
    let speed: Vec<&ModifierChange> = state.modifiers_on(&c.id).filter(|m| m.target == ModifierTarget::Speed && !m.is_legacy()).map(|m| &m.change).collect();
    if let Some(set) = speed.iter().filter_map(|m| match m { ModifierChange::Set(n) => Some(*n), _ => None }).min() {
        return set;
    }
    let mut feet = i64::from(base) + speed.iter().map(|m| match m { ModifierChange::Add(n) => i64::from(*n), _ => 0 }).sum::<i64>();
    for change in &speed {
        if matches!(change, ModifierChange::Double) {
            feet *= 2;
        }
    }
    for change in &speed {
        if matches!(change, ModifierChange::Halve) {
            feet = feet.div_euclid(2);
        }
    }
    feet.clamp(0, i64::from(u32::MAX)) as u32
}

/// True if the combatant is currently concentrating on a spell.
fn is_concentrating(c: &Combatant) -> bool {
    c.concentration.is_some()
}

/// Break concentration and log it.
fn break_concentration(
    state: &mut EncounterState,
    stream: &mut Stream,
    target_id: &str,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    state.combatants[i].repeat = None;
    if let Some(spell) = state.combatants[i].concentration.take() {
        events.push(event("concentration", format!("{target_id} loses concentration"), target_id, target_id));
        end_held(state, stream, target_id, events)?;
        vanish_summons(state, stream, target_id, Some(&spell), events)?;
    }
    Ok(())
}

/// Ends the summons `summoner_id` made, all of them or only those of one spell.
pub(crate) fn vanish_summons(
    state: &mut EncounterState,
    stream: &mut Stream,
    summoner_id: &str,
    spell: Option<&str>,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let ids: Vec<String> = state
        .combatants
        .iter()
        .filter(|c| c.end_state != EndState::Vanished)
        .filter(|c| c.summon.as_ref().is_some_and(|l| l.summoner == summoner_id && spell.is_none_or(|s| l.spell_id == s)))
        .map(|c| c.id.clone())
        .collect();
    for id in ids {
        vanish(state, stream, &id, "its spell ends", events)?;
    }
    Ok(())
}

/// A summoned combatant leaves the fight: neither dead nor unconscious, so it never counts as a casualty.
fn vanish(state: &mut EncounterState, stream: &mut Stream, id: &str, why: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    break_concentration(state, stream, id, events)?;
    let i = index_of(state, id)?;
    let c = &mut state.combatants[i];
    c.end_state = EndState::Vanished;
    c.hp = 0;
    c.temp_hp = 0;
    c.conditions.clear();
    c.engagement.clear();
    for other in &mut state.combatants {
        other.engagement.retain(|e| e != id);
    }
    events.push(event("vanish", format!("{id} vanishes ({why})"), id, id));
    Ok(())
}

fn end_held(state: &mut EncounterState, stream: &mut Stream, source_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let held = |d: &Duration, source: &Option<String>| d.held_by_concentration() && source.as_deref() == Some(source_id);
    for c in &mut state.combatants {
        c.conditions.retain(|x| !held(&x.duration, &x.source));
    }
    state.pending_delayed.retain(|p| !(p.concentration && p.source == source_id));
    zone::end_concentration(state, source_id, events);
    let ended = take_modifiers(state, |m| held(&m.remaining, &m.source));
    fire_on_end(state, stream, ended, events)
}

fn holds_by_concentration(state: &EncounterState, source_id: &str) -> bool {
    let held = |d: &Duration, source: &Option<String>| d.held_by_concentration() && source.as_deref() == Some(source_id);
    state.combatants.iter().any(|c| c.conditions.iter().any(|x| held(&x.duration, &x.source)))
        || state.active_modifiers.iter().any(|m| held(&m.remaining, &m.source))
        || state.pending_delayed.iter().any(|p| p.concentration && p.source == source_id)
        || zone::held_by(state, source_id)
}

/// End everything each listed combatant holds before it leaves the encounter:
/// its concentration, logged as `<id> loses concentration`, and any
/// concentration-duration condition or modifier it is still the source of,
/// logged as `<id> leaves; the effects it held by concentration end` when its
/// concentration was already cleared.
/// A DM engagement change: recompute every aura around `creatures`, firing `enter` on a new member, and drop
/// any `zone enter` or `zone leave` hold on them (ADR 0025).
pub fn zone_engagement_changed(state: &mut EncounterState, creatures: &[&str]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    zone::after_change_own(state, creatures, creatures, &mut events)?;
    Ok(events)
}

pub fn end_concentration_on_leaving(state: &mut EncounterState, ids: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = Vec::new();
    for id in ids {
        let i = index_of(state, id)?;
        if state.combatants[i].concentration.is_some() {
            break_concentration(state, &mut stream, id, &mut events)?;
        } else if holds_by_concentration(state, id) {
            events.push(event("concentration", format!("{id} leaves; the effects it held by concentration end"), id, id));
            end_held(state, &mut stream, id, &mut events)?;
        }
        vanish_summons(state, &mut stream, id, None, &mut events)?;
    }
    state.rng = stream.state();
    Ok(events)
}

/// True if the combatant holds a condition that incapacitates it.
fn is_incapacitated_by_condition(c: &Combatant) -> bool {
    c.conditions.iter().any(|x| incapacitates(x.condition))
}

/// True if the combatant can't hold concentration: it is down or dead, or an
/// incapacitating condition is on it.
pub(crate) fn cannot_concentrate(c: &Combatant) -> bool {
    c.end_state != EndState::Active || is_incapacitated_by_condition(c)
}

/// Break the concentration of each listed combatant that still concentrates.
/// `bench override` calls this after it leaves a concentrating creature unable
/// to concentrate, which skips the engine's own paths.
pub fn end_concentration(state: &mut EncounterState, ids: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut stream = Stream::from_state(state.rng.clone());
    let mut events = Vec::new();
    for id in ids {
        break_concentration(state, &mut stream, id, &mut events)?;
    }
    state.rng = stream.state();
    Ok(events)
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
pub(crate) fn event(kind: &str, message: String, actor_id: &str, target_id: &str) -> EngineEvent { EngineEvent { kind: kind.into(), message, actor_id: Some(actor_id.into()), target_id: Some(target_id.into()), roll: None, total: None, damage: None, player_dice: false } }
fn response(state: &EncounterState, events: Vec<EngineEvent>) -> StepResponse { StepResponse { events, digest: serde_json::to_value(state).unwrap_or(serde_json::Value::Null), pending: state.pending.clone() } }

fn resolve_nested_action(
    state: &mut EncounterState,
    stream: &mut Stream,
    actor_id: &str,
    action_id: &str,
    target_ids: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, actor_id)?;
    let action = stat_block(state, &state.combatants[i])?
        .actions
        .iter()
        .find(|a| a.id == action_id)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(format!("action {action_id} not found")))?;
    for effect in action.effects {
        resolve_effect(state, stream, actor_id, effect, target_ids, events)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
