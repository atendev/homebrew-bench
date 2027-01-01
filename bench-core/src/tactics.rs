//! Deterministic batch tactics policy (ADR 0012).
//!
//! One policy plays both sides of a batch fight. It enumerates legal
//! move-plus-action plans for the acting combatant, scores each by expected
//! damage, control and survival, and returns the best one with a log line
//! that states its reason, target, resource use, movement and area
//! assumptions. Scoring walks stat-block and combatant order only, so the
//! same state always yields the same plan.

use serde::Serialize;

use crate::spell::DelayTrigger;
use crate::FastMap;
use crate::effect::{dice_mean, Magic, Area, AreaEffect, AttackFilter, Duration, Effect, ExtraActionUse, RiderFrom, ModifierBearer, ModifierChange, ModifierTarget, MultiattackStep, ReactionTrigger, RollDisposition, TeleportSubject, TimedModifier, Usage, ZoneEffect, ZoneMoment, ZoneOrigin, ZoneSpares};
use crate::encounter::{Combatant, EncounterState, EndState, RangeBand, SummonLink};
use crate::engine::query::{self, can_act, ReactionAnswer, ReactionWindow, WindowTrigger, Within};
use crate::engine::{concentration_dc, EscapeTarget};
use crate::rules::{adjust_damage_mean, all_saves_skip, damage_applies, save_advantage, save_skips, SaveSource};
use crate::spell::SpellBook;
use crate::stat_block::{AbilityEntry, Condition, StatBlock};

mod area;
mod behavior;
mod buff;
mod cast;
mod charm;
mod constants;
mod heal;
mod hold;
mod plan;
mod read;
mod reaction;
mod resist;
mod summon;
mod threat;
mod turn_start;
mod value;
mod wake;
mod zone;

pub use behavior::choose_behavior_attack;
#[cfg(test)]
mod tests;

pub use constants::*;
use cast::*;
use read::*;
use hold::{removal_value, stops_acting};
pub use area::zone_repick;
pub(crate) use buff::rank_buff_bearers;

/// Which part of the turn a plan spends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Action,
    Bonus,
    Legendary,
    /// The extra action a modifier grants, such as Haste's; only actions the engine allows for it.
    Extra,
}

/// One band change relative to one combatant, priced by the step engine.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Movement {
    pub target_id: String,
    pub band: RangeBand,
    pub feet: u32,
}

/// What a plan does, for the rules that treat a kind of plan apart (`pick_best`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanKind {
    /// Attacks, saves and controls aimed at opponents, and any plan with no kind of its own.
    Strike,
    Heal,
    Revive,
    Zone,
    Summon,
    /// The Bonus Action that commands held summons.
    Command,
    Modifier,
    Teleport,
    /// The Bonus Action a repeating spell grants.
    Repeat,
    /// The action or Bonus Action that moves a spell's zones (ADR 0025).
    ZoneMove,
}

/// The chosen move-plus-action plan and why.
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub kind: PlanKind,
    pub actor_id: String,
    pub section: Section,
    pub action_id: String,
    pub targets: Vec<String>,
    pub movement: Vec<Movement>,
    /// Multiattack picks in resolution order, handed to the engine.
    pub picks: Vec<Vec<usize>>,
    pub expected_damage: f64,
    pub control: f64,
    pub survival: f64,
    pub score: f64,
    pub reason: String,
    pub resource: Option<String>,
    pub area: Option<String>,
    /// The option picked for the ability's `choose_one`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
    /// The Disengage taken before the plan's move, so stepping out provokes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disengage: Option<DisengageBy>,
    /// The roster each zone takes when a granted move is spent: zone id and members.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub zone_moves: Vec<(String, Vec<String>)>,
}

/// What spends a Disengage before an action plan steps out of engagement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DisengageBy {
    /// A bonus action whose effects include `disengage` (Nimble Escape, Cunning Action).
    Bonus(String),
    /// An extra action that allows Disengage (Haste).
    Extra,
}

impl Plan {
    /// The decision line written into batch logs.
    pub fn log_line(&self) -> String {
        let targets = if self.targets.is_empty() { "none".to_string() } else { self.targets.join(", ") };
        let movement = if self.movement.is_empty() {
            "none".to_string()
        } else {
            self.movement
                .iter()
                .map(|m| format!("{} to {} ({} ft)", m.band.word(), m.target_id, m.feet))
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "DECISION {} {}: {} -> {} | reason: {} | resource: {} | move: {} | area: {} | score {:.2}",
            self.actor_id,
            section_word(self.section),
            self.action_id,
            targets,
            self.reason,
            self.resource.as_deref().unwrap_or("none"),
            movement,
            self.area.as_deref().unwrap_or("none"),
            self.score,
        )
    }
}

/// Fallback when nothing is legal: an approach step toward the top-priority
/// opponent when one is affordable, otherwise a logged no-op.
#[derive(Debug, Clone, Serialize)]
pub struct Fallback {
    pub actor_id: String,
    pub movement: Vec<Movement>,
    pub reason: String,
}

impl Fallback {
    pub fn log_line(&self) -> String {
        let movement = self
            .movement
            .iter()
            .map(|m| format!("{} to {} ({} ft)", m.band.word(), m.target_id, m.feet))
            .collect::<Vec<_>>();
        let movement = if movement.is_empty() { "none".to_string() } else { movement.join(", ") };
        format!("DECISION {} action: no legal plan, takes the defensive no-op | reason: {} | move: {movement}", self.actor_id, self.reason)
    }
}

/// Best plan for `actor_id` in `section`, or `None` when nothing legal scores above zero.
pub fn choose(state: &EncounterState, actor_id: &str, section: Section, constants: &PolicyConstants) -> Option<Plan> {
    chosen(&Ctx::new(state, constants, Some(section)), actor_id, section)
}

fn chosen(ctx: &Ctx, actor_id: &str, section: Section) -> Option<Plan> {
    let state = ctx.state;
    let actor = ctx.combatant(actor_id)?;
    if !can_act(actor) || (section == Section::Bonus && actor.action_economy.bonus_action_used) {
        return None;
    }
    if section == Section::Bonus && query::no_bonus_actions(state, actor_id) {
        return None;
    }
    if section != Section::Legendary && query::no_actions(state, actor_id) {
        return None;
    }
    if Ctx::held_back(actor) {
        return None;
    }
    let controlled = ctx.controlled(actor);
    if controlled && (section == Section::Legendary || !ctx.opponents(actor).any(|o| o.end_state == EndState::Active)) {
        return None;
    }
    let block = ctx.block(actor)?;
    let extra_uses = match section {
        Section::Extra => Some(query::extra_action_uses(state, actor_id)?),
        _ => None,
    };
    let abilities: &[AbilityEntry] = match section {
        Section::Action | Section::Extra => &block.actions,
        Section::Bonus => &block.bonus_actions,
        Section::Legendary => &block.legendary_actions,
    };
    let mut candidates: Vec<Plan> = Vec::new();
    for ability in abilities {
        if ability.effects.is_empty() || !query::ability_ready(state, actor_id, ability) {
            continue;
        }
        if extra_uses.as_ref().is_some_and(|uses| !query::extra_action_allows(uses, ability)) {
            continue;
        }
        if is_consumable(block, ability) && !ctx.consumable_allowed(actor, block) {
            continue;
        }
        if controlled && ctx.casts_concentration(block, ability) {
            continue;
        }
        if let Some(plan) = ctx.plan_for(actor, block, ability, section) {
            candidates.push(plan);
        }
    }
    match section {
        // A controlled creature only attacks: no heal, buff or summon, and its zones and summons stay put.
        _ if controlled => candidates.retain(|p| match p.kind {
            PlanKind::Strike | PlanKind::Zone => true,
            PlanKind::Modifier => p.targets.iter().all(|id| ctx.combatant(id).is_some_and(|t| !ctx.with(actor, t))),
            _ => false,
        }),
        Section::Action => candidates.extend(ctx.repeat_plan(actor, block, section).into_iter().chain(ctx.zone_move_plan(actor, block, section))),
        Section::Bonus => candidates.extend(ctx.summon_bonus_plans(actor, block).into_iter().chain(ctx.zone_move_plan(actor, block, section))),
        Section::Extra | Section::Legendary => {}
    }
    pick_best(block, &ctx.book, abilities, candidates)
}

/// Whether the actor's best Bonus plan casts a mark (Hex, Hunter's Mark), which the turn takes
/// before its Action so the Action's hits carry the rider (ADR 0031). Every other turn keeps
/// the order Action, Bonus, Extra.
pub fn bonus_marks_first(state: &EncounterState, actor_id: &str, constants: &PolicyConstants) -> bool {
    let ctx = Ctx::new(state, constants, Some(Section::Bonus));
    let Some(block) = ctx.combatant(actor_id).and_then(|a| ctx.block(a)) else { return false };
    let casts_mark = |ability: &AbilityEntry| {
        through_casts(block, &ctx.book, &ability.effects, 1).any(|r| {
            r.depth == 1 && matches!(r.look, Look::Effect(e) if matches!(&*e, Effect::TimedModifier(m) if matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. })))
        })
    };
    if !block.bonus_actions.iter().any(casts_mark) {
        return false;
    }
    choose(state, actor_id, Section::Bonus, constants).is_some_and(|plan| block.bonus_actions.iter().any(|a| a.id == plan.action_id && casts_mark(a)))
}

/// An escape chosen over the best plan for the action.
#[derive(Debug, Clone)]
pub struct EscapePlan {
    pub actor_id: String,
    pub target: EscapeTarget,
    /// What the escape is worth. For a condition: the condition factor times the value of the
    /// next-round plan once free, the chance the check succeeds and the chance of passing every
    /// zone save due. For a modifier: the chance the check succeeds times what it stops.
    pub value: f64,
    pub reason: String,
}

impl EscapePlan {
    /// The decision line written into batch logs.
    pub fn log_line(&self) -> String {
        let what = match &self.target {
            EscapeTarget::Condition(c) => format!("{c:?}").to_lowercase(),
            EscapeTarget::Ability(ability) => ability.clone(),
        };
        format!("DECISION {} action: escape {what} | reason: {} | score {:.2}", self.actor_id, self.reason, self.value)
    }
}

/// Whether `actor_id` spends its action escaping rather than on `best`, the best plan for the
/// action (`None` when nothing scored). It escapes only when the escape's value beats that plan's
/// score: the condition factor times the value of its plan for the next round once the condition
/// is gone (a one-round horizon), the chance the escape check succeeds, and the chance it passes
/// every zone save that could land the condition again before then. A modifier's escape is worth
/// the chance the check succeeds times the damage and control its turn-start effects would still do
/// over the next two rounds. Of several escapes it takes the best.
pub fn choose_escape(state: &EncounterState, actor_id: &str, best: Option<&Plan>, constants: &PolicyConstants) -> Option<EscapePlan> {
    let actor = state.combatants.iter().find(|c| c.id == actor_id)?;
    if !can_act(actor) || actor.action_economy.action_used || query::no_actions(state, actor_id) {
        return None;
    }
    if Ctx::held_back(actor) {
        return None;
    }
    let block = state.stat_blocks.iter().find(|s| s.id == actor.stat_block_id).map(|s| &s.stat_block)?;
    let kept = best.map_or(0.0, |p| p.score);
    let mut chosen: Option<EscapePlan> = None;
    let mut scratch: Option<EncounterState> = None;
    let ctx = Ctx::new(state, constants, None);
    for (index, instance) in actor.conditions.iter().enumerate() {
        let Some(escape) = instance.escape else { continue };
        if actor.conditions[..index].iter().any(|c| c.condition == instance.condition && c.escape.is_some()) {
            continue;
        }
        let (modifier, dc, success) = escape_odds(state, actor, block, &escape);
        let freed = scratch.get_or_insert_with(|| state.clone());
        let i = freed.combatants.iter().position(|c| c.id == actor_id)?;
        let held = freed.combatants[i].conditions.clone();
        // A grapple ends as one unit, so the escape wins back the most any of it takes.
        let factor = match &instance.grapple {
            Some(mark) => {
                freed.combatants[i].conditions.retain(|c| c.grapple.as_ref() != Some(mark));
                held.iter().filter(|c| c.grapple.as_ref() == Some(mark)).map(|c| ctx.escape_factor(actor, c)).fold(0.0, f64::max)
            }
            None => {
                freed.combatants[i].conditions.remove(index);
                ctx.escape_factor(actor, instance)
            }
        };
        let next = choose(freed, actor_id, Section::Action, constants).map_or(0.0, |p| p.score);
        let zone = Ctx::new(freed, constants, None).zone_pass_chance(&freed.combatants[i], instance.condition);
        freed.combatants[i].conditions = held;
        let stops = instance.grapple.as_ref().map_or(0.0, |mark| ctx.ticks_stopped_by_escape(actor, mark));
        let value = factor * next * success * zone + stops * success;
        if value > kept && chosen.as_ref().map_or(true, |c| value > c.value) {
            let stopping = if stops > 0.0 { format!(", plus {stops:.2} of damage each turn stopped x {success:.2}") } else { String::new() };
            chosen = Some(EscapePlan {
                actor_id: actor_id.into(),
                target: EscapeTarget::Condition(instance.condition),
                value,
                reason: format!(
                    "escape wins back {factor} x {next:.2} next-round plan x {success:.2} check (+{modifier} against DC {dc}) x {zone:.2} zone saves{stopping}, over the best plan's {kept:.2}"
                ),
            });
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    for held in state.modifiers_on(actor_id) {
        let Some(escape) = held.escape else { continue };
        let Some(ability) = held.source_ability.as_deref() else { continue };
        if seen.contains(&ability) {
            continue;
        }
        seen.push(ability);
        let (modifier, dc, success) = escape_odds(state, actor, block, &escape);
        let stops = ctx.stopped_by_escape(actor, held);
        let value = success * stops;
        if value > kept && chosen.as_ref().map_or(true, |c| value > c.value) {
            chosen = Some(EscapePlan {
                actor_id: actor_id.into(),
                target: EscapeTarget::Ability(ability.into()),
                value,
                reason: format!("escape stops {stops:.2} of turn-start effects x {success:.2} check (+{modifier} against DC {dc}), over the best plan's {kept:.2}"),
            });
        }
    }
    chosen
}

/// An escape check's modifier, its DC and the chance it succeeds.
fn escape_odds(state: &EncounterState, bearer: &Combatant, block: &StatBlock, escape: &crate::effect::Escape) -> (i32, i32, f64) {
    let roll = query::escape_roll(state, bearer, block, escape);
    (roll.modifier, roll.dc, roll.chance())
}

/// Defensive fallback for a turn where [`choose`] found no action plan.
pub fn fallback(state: &EncounterState, actor_id: &str, constants: &PolicyConstants) -> Fallback {
    let ctx = Ctx::new(state, constants, None);
    let mut out = Fallback { actor_id: actor_id.into(), movement: vec![], reason: "no ability is ready and in reach".into() };
    let Some(actor) = ctx.combatant(actor_id) else { return out };
    let mut opponents = ctx.ranked_opponents(actor, None);
    // A controlled creature closes on the nearest former ally that stands.
    if ctx.controlled(actor) {
        opponents.retain(|o| o.end_state == EndState::Active);
        opponents.sort_by_key(|o| ctx.band(actor, o));
    }
    let approachable = opponents.iter().find(|t| !crate::engine::fear_bars(state, actor, &t.id, RangeBand::Engaged));
    let Some(&target) = approachable else {
        let charmers = crate::engine::charmers(state, actor);
        out.reason = if !opponents.is_empty() {
            "it can't approach any opponent it fears"
        } else if ctx.opponents(actor).any(|o| charmers.contains(&o.id.as_str())) {
            "only its charmer is left"
        } else {
            "no opponent is left"
        }
        .into();
        return out;
    };
    let band = ctx.band(actor, target);
    let left = ctx.movement_left(actor);
    let step = match band {
        RangeBand::Far if left >= 30 => Some(RangeBand::Near),
        RangeBand::Near if left >= 5 => Some(RangeBand::Engaged),
        _ => None,
    };
    if let Some(next) = step {
        out.movement.push(Movement { target_id: target.id.clone(), band: next, feet: left });
        out.reason = format!("closes on {} to act next turn", target.id);
    }
    out
}

/// Decide one reaction window for batch, on the state as the engine presents
/// it. Returns the answer and the reason line the engine logs. A hit reaction
/// is taken only when it turns the hit into a miss; an Opportunity Attack only
/// when its value beats the reactor's reaction reserve; a counter only when the
/// chance it lands times the cast's value beats that reserve plus the
/// counter's resource cost.
pub fn decide_reaction(state: &EncounterState, window: &ReactionWindow, constants: &PolicyConstants) -> (ReactionAnswer, String) {
    let ctx = Ctx::new(state, constants, None);
    let reactor = &window.reactor_id;
    // A policy rule, not a modifier: live still allows the Reaction the controller pays for (ADR 0038).
    if state.control_of(reactor).is_some() && state.active_turn.as_ref() != Some(reactor) {
        return (ReactionAnswer::Pass, format!("{reactor}: takes no reaction while controlled"));
    }
    match &window.trigger {
        WindowTrigger::Hit { total, ac, critical, .. } => ctx.decide_hit(window, *total, *ac, *critical),
        WindowTrigger::Opportunity { mover_id } => ctx.decide_opportunity(window, mover_id),
        WindowTrigger::FailedSave { .. } => unreachable!("a resistance window is decided through ReactionDecider::decide_resistance"),
        WindowTrigger::SpellCast { caster_id, spell_id, level, target_ids, origin } => ctx.decide_counter(window, caster_id, spell_id, *level, target_ids, origin.as_deref()),
    }
}

/// Highest score wins; ties keep stat-block order. A limited-use plan must beat
/// the best at-will plan, and healing a living ally must beat the best attack
/// or control plan. Revival is exempt and competes on score alone.
fn pick_best(block: &StatBlock, book: &SpellBook, abilities: &[AbilityEntry], candidates: Vec<Plan>) -> Option<Plan> {
    let limited = |id: &str| abilities.iter().find(|a| a.id == id).is_some_and(|a| is_limited(block, book, a));
    let heal = |p: &Plan| p.kind == PlanKind::Heal;
    let best_at_will = candidates.iter().filter(|p| !limited(&p.action_id)).map(|p| p.score).fold(f64::NEG_INFINITY, f64::max);
    let best_offense = candidates.iter().filter(|p| !heal(p) && p.kind != PlanKind::Revive).map(|p| p.score).fold(0.0, f64::max);
    let mut best: Option<Plan> = None;
    for plan in candidates {
        let barred = plan.score <= 0.0
            || (limited(&plan.action_id) && plan.score <= best_at_will)
            || (heal(&plan) && plan.score <= best_offense);
        if !barred && best.as_ref().map_or(true, |b| plan.score > b.score + 1e-9) {
            best = Some(plan);
        }
    }
    best
}

/// The turns of a landed condition a read counts (ADR 0012).
#[derive(Clone, Copy, Default, PartialEq)]
enum Turns {
    #[default]
    All,
    /// For a landing its caller already multiplies by rounds.
    First,
    /// Only what the second turn adds, without the chance the condition is still concentrated
    /// on or not saved against: [`Ctx::save_count_value`] walks those itself.
    Second,
}

struct Ctx<'a> {
    state: &'a EncounterState,
    book: SpellBook<'a>,
    constants: &'a PolicyConstants,
    /// How many `threat` calls are open. A control effect values itself by the
    /// target's threat, so two combatants with control effects would recurse forever.
    threat_nesting: std::cell::Cell<u8>,
    /// Set while `foe_rolls` reads a foe's actions, so a condition they land adds no damage of
    /// its own there: that read would otherwise re-enter itself.
    reading_rolls: std::cell::Cell<bool>,
    /// Which of its turns a landed condition is read for.
    turns: std::cell::Cell<Turns>,
    /// The part of the turn being planned. Only an action plan may Disengage first.
    section: Option<Section>,
    disengages: std::cell::RefCell<FastMap<String, Option<(DisengageBy, f64)>>>,
    slot_free: std::cell::RefCell<FastMap<String, f64>>,
    /// `action_targets` results, keyed by the actor. Holds `None` while it is being found.
    action_targets: std::cell::RefCell<FastMap<String, Option<ActionTargets>>>,
    /// `summon_round_damage` results, keyed by the summoner and the summon's definition.
    summon_damage: std::cell::RefCell<FastMap<String, Option<(f64, usize)>>>,
    /// `commanded_damage_of` results, keyed by the summon's id.
    commanded: std::cell::RefCell<FastMap<String, f64>>,
    /// `threat_parts` results by threat-nesting level, then combatant id. A `Ctx` reads one
    /// immutable state for one decision, so it holds nothing across an engine step. A combatant
    /// valued as other than the state holds it (`revived_threat`) bypasses the cache.
    threats: [std::cell::RefCell<FastMap<String, ThreatParts>>; MAX_THREAT_NESTING as usize + 1],
}

/// The ability an actor's Action plan uses and the ids of the creatures it goes at.
type ActionTargets = (String, Vec<String>);

/// Open nesting levels past which a control effect, an Opportunity Attack, the
/// reaction reserve and the step-out penalty are valued at zero.
const MAX_THREAT_NESTING: u8 = 2;

const SHORT_DISPLACEMENT_SHARE: f64 = 0.25;

/// What a combatant's best ready action puts out: damage alone, and damage plus healing.
#[derive(Debug, Clone, Copy, Default)]
struct ThreatParts {
    damage: f64,
    total: f64,
    /// Index into the block's actions of the one `damage` came from.
    likely: Option<usize>,
}

#[derive(Debug, Clone, Copy, Default)]
struct Value {
    /// What the action deals now, the only part that can earn the kill bonus.
    damage: f64,
    /// What lands after it: the Advantage it opens, rider modifiers, delayed and repeat damage.
    later: f64,
    control: f64,
    heal: f64,
    /// Opportunity Attacks a teleport avoids.
    survival: f64,
    /// A kill band the target's Hit Points fit is among the effects counted here.
    band_kill: bool,
    /// The part of `control` and of `later` that only a grapple adds. A Multiattack counts it once.
    grip_control: f64,
    grip_later: f64,
}

impl Value {
    fn add(&mut self, other: Value) {
        self.damage += other.damage;
        self.later += other.later;
        self.control += other.control;
        self.heal += other.heal;
        self.survival += other.survival;
        self.band_kill |= other.band_kill;
        self.grip_control += other.grip_control;
        self.grip_later += other.grip_later;
    }

    /// Adds `times` uses of `step` against the same target, whose grapple lands at most once
    /// among them and what `self` already holds.
    fn add_uses(&mut self, step: Value, times: u32) {
        if times == 0 {
            return;
        }
        let (control, later) = (self.grip_control.max(step.grip_control), self.grip_later.max(step.grip_later));
        let held = (self.grip_control, self.grip_later);
        self.add(step.scaled(f64::from(times)));
        self.control -= held.0 + f64::from(times) * step.grip_control - control;
        self.later -= held.1 + f64::from(times) * step.grip_later - later;
        (self.grip_control, self.grip_later) = (control, later);
    }

    fn scaled(self, factor: f64) -> Value {
        Value { damage: self.damage * factor, later: self.later * factor, control: self.control * factor, heal: self.heal * factor, survival: self.survival * factor, band_kill: self.band_kill && factor > 0.0, grip_control: self.grip_control * factor, grip_later: self.grip_later * factor }
    }

    /// What a Multiattack choice ranks its options by, and what a step-out must beat.
    fn worth(&self) -> f64 {
        self.total_damage() + self.control + self.survival
    }

    fn total_damage(&self) -> f64 {
        self.damage + self.later
    }

    /// The whole damage cut to the Hit Points it can still take, once the kill test has read `damage`.
    fn capped(self, hit_points: f64) -> Value {
        Value { damage: self.total_damage().min(hit_points), later: 0.0, ..self }
    }
}

/// Where a plan leaves the actor when it acts: attack dispositions read who is within 5 feet of
/// the actor from it (the target's Prone and the engine's close-combat rule), and a teleport reads
/// which engagements it escapes.
#[derive(Debug, Clone, Copy, Default)]
struct Footing<'f> {
    /// The id of the ability being scored, so a save reads that ability's immunity records.
    ability: Option<&'f str>,
    moves: Moves,
    /// A spell cast that takes the actor's Action is being planned.
    action_cast: bool,
    /// The effects being scored land on an attack roll's hit.
    through_hit: bool,
    /// Attack rolls are read with one more Advantage source, the one a modifier would grant.
    granted_advantage: bool,
    /// The magic of the effects being scored, read by their saves and attack rolls.
    magic: Magic,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Moves {
    /// Engagement as the state holds it.
    #[default]
    Stays,
    /// The plan moves the actor to engage the target first.
    In,
    /// The plan steps the actor out of every engagement first.
    Out,
}

/// Who is acting and the magic of the effects being scored.
#[derive(Debug, Clone, Copy)]
struct Scored<'c> {
    actor: &'c Combatant,
    magic: Magic,
}

impl<'f> Footing<'f> {
    fn by<'c>(&self, actor: &'c Combatant) -> Scored<'c> {
        Scored { actor, magic: self.magic }
    }

    fn of(ability: &'f AbilityEntry) -> Self {
        Footing { ability: Some(&ability.id), magic: Magic::of(ability), ..Footing::default() }
    }

    fn for_plan(ability: &'f AbilityEntry, section: Section) -> Self {
        let casts = ability.effects.iter().any(|e| matches!(e, Effect::Cast(_)));
        Footing { action_cast: section == Section::Action && casts, ..Footing::of(ability) }
    }
}

/// Which rolls an incoming-damage sum counts: attack rolls through a filter, saving throws
/// of one ability (any ability when `None`), or saving throws inside areas only.
#[derive(Debug, Clone, Copy)]
enum Rolls {
    Attacks(AttackFilter),
    Saves(Option<crate::stat_block::Ability>),
    AreaSaves,
    /// The damage a rider of `average` (already after the target's resistance) adds on each
    /// attack roll `filter` matches, crit-weighted; `by_spell` once the roll sits inside a cast.
    Rider { filter: AttackFilter, average: f64, by_spell: bool },
    /// What a `spell_damage` mark of `average` adds on each cast that deals damage without an
    /// attack roll.
    SpellDamage { average: f64 },
}

#[derive(Debug, Clone, Default)]
struct BearerValue {
    damage: f64,
    control: f64,
    survival: f64,
    /// Per-round value of an extra action, already counted in `damage`.
    extra_action: f64,
    /// The weighted rounds, horizon and keep chance of the first modifier whose rounds were cut
    /// short or weighted.
    horizon: Option<(f64, f64, f64)>,
    /// Lethargy cost, already taken off `damage`.
    lethargy: f64,
    notes: Vec<String>,
}

/// One modifier's value per round on a bearer, before the horizon and keep.
struct Term {
    value: Value,
    /// The value is an extra action's.
    extra_action: bool,
    /// Counted one time, beside `value`'s per-round worth.
    once: Value,
    /// The most damage the whole term is worth.
    damage_cap: f64,
    /// The share of `value`'s damage a round that the caster's own attack rolls deal.
    caster_part: f64,
    note: Option<String>,
}

/// What a buff's value reads from its caster alone, computed at most once per plan however many
/// bearers it is weighed on: the rounds the fight has left and the caster's keep chance.
struct BuffOutlook<'c> {
    by: Scored<'c>,
    rounds_left: std::cell::OnceCell<f64>,
    keep: std::cell::OnceCell<f64>,
    /// The modifiers come from a cast that takes the actor's Action.
    action_cast: bool,
    /// They land on an attack roll's hit.
    through_hit: bool,
    /// Whether the value is read inside a threat read or a read of a foe's damage, when the
    /// caller nests the read itself; `None` asks the context.
    in_read: Option<bool>,
}

impl<'c> BuffOutlook<'c> {
    fn new(by: Scored<'c>) -> Self {
        BuffOutlook { by, rounds_left: std::cell::OnceCell::new(), keep: std::cell::OnceCell::new(), action_cast: false, through_hit: false, in_read: None }
    }
}

impl BearerValue {
    fn add(&mut self, other: &BearerValue) {
        self.damage += other.damage;
        self.control += other.control;
        self.survival += other.survival;
        self.extra_action += other.extra_action;
        self.horizon = self.horizon.or(other.horizon);
        self.lethargy += other.lethargy;
        self.notes.extend(other.notes.iter().cloned());
    }
}

#[derive(Debug, Clone, PartialEq)]
struct OpportunityPick {
    attack_id: String,
    value: f64,
    drops: bool,
}

struct OpportunityDecision {
    pick: Option<OpportunityPick>,
    reserve: f64,
}

impl OpportunityDecision {
    fn taken(&self) -> Option<f64> {
        self.pick.as_ref().map(|p| p.value).filter(|v| *v > self.reserve)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AreaClass {
    Small,
    Medium,
    Large,
}

impl<'a> Ctx<'a> {
    fn new(state: &'a EncounterState, constants: &'a PolicyConstants, section: Option<Section>) -> Self {
        let book = state.spell_book().unwrap_or_else(|_| SpellBook::homebrew_only(&state.homebrew_spells));
        Ctx { state, book, constants, threat_nesting: std::cell::Cell::new(0), reading_rolls: Default::default(), turns: Default::default(), section, disengages: Default::default(), summon_damage: Default::default(), commanded: Default::default(), slot_free: Default::default(), action_targets: Default::default(), threats: Default::default() }
    }

    /// The cheapest ready Disengage an action plan could take before stepping out, and its cost
    /// in score units: the best other bonus plan plus a limited bonus Disengage's resource cost,
    /// or the best extra-action plan. Both plans are scored on the state before the action.
    /// At equal cost the extra action goes first.
    fn disengage_option(&self, actor: &Combatant) -> Option<(DisengageBy, f64)> {
        if self.section != Some(Section::Action) {
            return None;
        }
        if let Some(known) = self.disengages.borrow().get(&actor.id) {
            return known.clone();
        }
        let best = |section| choose(self.state, &actor.id, section, self.constants).map_or(0.0, |p| p.score.max(0.0));
        let extra = query::extra_action_uses(self.state, &actor.id)
            .filter(|uses| uses.is_empty() || uses.contains(&ExtraActionUse::Disengage))
            .map(|_| (DisengageBy::Extra, best(Section::Extra)));
        let bonus = self.block(actor).filter(|_| !actor.action_economy.bonus_action_used && !query::no_bonus_actions(self.state, &actor.id)).and_then(|block| {
            let resource = |a: &AbilityEntry| if is_limited(block, &self.book, a) { self.constants.weights.resource_cost } else { 0.0 };
            let ability = block
                .bonus_actions
                .iter()
                .filter(|a| a.effects.iter().any(|e| matches!(e, Effect::Disengage)) && query::ability_ready(self.state, &actor.id, a))
                .fold(None::<&AbilityEntry>, |cheapest, a| match cheapest {
                    Some(c) if resource(c) <= resource(a) => Some(c),
                    _ => Some(a),
                })?;
            Some((DisengageBy::Bonus(ability.id.clone()), best(Section::Bonus) + resource(ability)))
        });
        let option = match (extra, bonus) {
            (Some(e), Some(b)) => Some(if b.1 < e.1 { b } else { e }),
            (e, b) => e.or(b),
        };
        self.disengages.borrow_mut().insert(actor.id.clone(), option.clone());
        option
    }

    fn combatant(&self, id: &str) -> Option<&'a Combatant> {
        self.state.combatants.iter().find(|c| c.id == id)
    }

    fn block(&self, c: &Combatant) -> Option<&'a StatBlock> {
        self.state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).map(|s| &s.stat_block)
    }

    /// Whether `other` is `actor` or on the side it acts for (ADR 0038).
    fn with(&self, actor: &Combatant, other: &Combatant) -> bool {
        other.id == actor.id || other.side_id == self.state.acting_side(actor)
    }

    fn controlled(&self, c: &Combatant) -> bool {
        self.state.control_of(&c.id).is_some()
    }

    fn opponents(&self, actor: &Combatant) -> impl Iterator<Item = &'a Combatant> + '_ {
        let (id, side) = (actor.id.clone(), self.state.acting_side(actor).to_string());
        self.state.combatants.iter().filter(move |c| c.id != id && c.side_id != side)
    }

    fn allies(&self, actor: &Combatant) -> impl Iterator<Item = &'a Combatant> + '_ {
        let (id, side) = (actor.id.clone(), self.state.acting_side(actor).to_string());
        self.state.combatants.iter().filter(move |c| c.id == id || c.side_id == side)
    }

    fn band(&self, a: &Combatant, b: &Combatant) -> RangeBand {
        crate::engine::band_between(a, b)
    }

    fn movement_left(&self, c: &Combatant) -> u32 {
        query::walk_speed(self.state, c).saturating_sub(c.action_economy.movement_used_feet)
    }

    /// Opponents in target-priority order: next-cycle threat, then the given
    /// immediate expected damage, then lowest HP fraction, then id.
    fn ranked_opponents(&self, actor: &Combatant, immediate: Option<&dyn Fn(&Combatant) -> f64>) -> Vec<&'a Combatant> {
        self.ranked_opponents_keeping(actor, immediate, &[])
    }

    /// [`Self::ranked_opponents`], with a tie in every ranking key going to the ids in `keep` before the id decides.
    fn ranked_opponents_keeping(&self, actor: &Combatant, immediate: Option<&dyn Fn(&Combatant) -> f64>, keep: &[String]) -> Vec<&'a Combatant> {
        let charmers = crate::engine::charmers(self.state, actor);
        let mut rows: Vec<(f64, f64, f64, &Combatant)> = self
            .opponents(actor)
            .filter(|c| !charmers.contains(&c.id.as_str()) || keep.contains(&c.id))
            .filter(|c| c.end_state == EndState::Active || (self.constants.target_downed && !c.end_state.is_gone()))
            .map(|c| (self.threat(c), immediate.map_or(0.0, |f| f(c)), hp_fraction(c), c))
            .collect();
        rows.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then(b.1.total_cmp(&a.1))
                .then(a.2.total_cmp(&b.2))
                .then(keep.contains(&b.3.id).cmp(&keep.contains(&a.3.id)))
                .then(a.3.id.cmp(&b.3.id))
        });
        rows.into_iter().map(|r| r.3).collect()
    }

    fn heals(&self, block: &StatBlock, effects: &[Effect]) -> bool {
        self.reaches_heal(block, effects, 0)
    }

    /// Whether a heal sits in `effects`, at least `min_depth` casts down. A bare heal at depth 0 is
    /// the user's own, so a healer's check starts at 1.
    pub(super) fn reaches_heal(&self, block: &StatBlock, effects: &[Effect], min_depth: usize) -> bool {
        through_casts(block, &self.book, effects, usize::MAX).any(|r| match r.look {
            Look::Effect(e) => match &*e {
                Effect::Heal(_) => r.depth >= min_depth,
                Effect::Area(area) => self.heals(block, std::slice::from_ref(&*area.effect)),
                _ => false,
            },
            _ => false,
        })
    }

    fn consumable_allowed(&self, actor: &Combatant, block: &StatBlock) -> bool {
        if self.is_healer(block) {
            return true;
        }
        let low = hp_fraction(actor) < self.constants.consumable_threshold;
        let lethal = self.incoming(actor) >= f64::from(actor.hp + actor.temp_hp);
        let ally_out = self
            .allies(actor)
            .any(|a| a.id != actor.id && a.end_state == EndState::Active && !can_act(a));
        low || lethal || ally_out
    }

    /// The one filter every plan reads before it lists a target. It says whether `ability` cannot
    /// touch a target: it has effects, and every one is a saving throw (an area's own effect and a
    /// cast's effects counted) that [`crate::rules::save_skips`] the target, so the engine would not roll. An
    /// ability with any other effect still reaches it. A cast that does not resolve bars nobody.
    fn target_barred<'s>(&'s self, actor: &'s Combatant, block: &StatBlock, ability: &AbilityEntry) -> impl Fn(&Combatant) -> bool + 's {
        let mut effects: Vec<Effect> = Vec::new();
        let mut resolved = true;
        flatten_save_effects(block, &self.book, &ability.effects, &mut effects, &mut resolved);
        let id = ability.id.clone();
        let charmers = crate::engine::charmers(self.state, actor);
        let charmed: Vec<&str> = if !charmers.is_empty() && crate::engine::charm_harms(self.state.settings.rules_vintage, block, &self.book, &ability.effects) {
            charmers
        } else {
            Vec::new()
        };
        let unseen: Vec<String> = self
            .state
            .combatants
            .iter()
            .filter(|t| self.unseen(actor, block, ability, [t.id.as_str()]))
            .map(|t| t.id.clone())
            .collect();
        move |target| {
            let source = SaveSource::new(self.state, &actor.id, Some(&id));
            charmed.contains(&target.id.as_str()) || unseen.contains(&target.id) || resolved && self.block(target).is_some_and(|b| all_saves_skip(&effects, Some(source), target, &b.creature_type))
        }
    }

    /// Whether the engine would skip this Multiattack slot on `target` for sight.
    fn step_unseen(&self, actor: &Combatant, block: &StatBlock, action_id: &str, cast: Option<&crate::effect::Cast>, target: &Combatant) -> bool {
        query::step_refusal(self.state, actor, block, &self.book, action_id, cast, None, [target.id.as_str()]).is_some()
    }

    /// The `Alternatives` sets the engine will take on `target`: those with every step seen, else
    /// those with any, else all.
    fn pickable_sets(&self, actor: &Combatant, block: &StatBlock, sets: &[Vec<MultiattackStep>], target: &Combatant) -> Vec<usize> {
        let targets = [target.id.as_str()];
        let steps = query::Steps { state: self.state, actor, block, book: &self.book, choice: None, target_ids: targets.to_vec() };
        let all = |keep: &dyn Fn(&[MultiattackStep]) -> bool| (0..sets.len()).filter(|&i| keep(&sets[i])).collect::<Vec<_>>();
        [all(&|set| set.iter().all(|s| steps.clear(s))), all(&|set| set.iter().any(|s| steps.usable(s)))]
            .into_iter()
            .find(|found| !found.is_empty())
            .unwrap_or_else(|| all(&|_| true))
    }

    /// The engine's own must-see rule, so no plan is one it would refuse.
    fn unseen<'t>(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, targets: impl IntoIterator<Item = &'t str> + Clone) -> bool {
        query::sight_refusal(self.state, actor, block, &self.book, ability, &ability.effects, None, targets).is_some()
    }
}
