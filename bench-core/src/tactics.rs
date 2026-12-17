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
use crate::effect::{Area, AttackFilter, Duration, Effect, ExtraActionUse, RiderFrom, ModifierBearer, ModifierChange, ModifierTarget, MultiattackStep, ReactionTrigger, RollDisposition, TeleportSubject, TimedModifier, Usage, ZoneEffect, ZoneMoment, ZoneOrigin, ZoneSpares};
use crate::encounter::{Combatant, EncounterState, EndState, RangeBand};
use crate::engine::{self, can_act, Within};
use crate::reaction::{ReactionAnswer, ReactionWindow, WindowTrigger};
use crate::spell::SpellBook;
use crate::stat_block::{AbilityEntry, Condition, StatBlock};

mod constants;
mod read;
#[cfg(test)]
mod tests;

pub use constants::*;
use read::*;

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

/// The chosen move-plus-action plan and why.
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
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
    /// The Disengage taken before the plan's move, so stepping out provokes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disengage: Option<DisengageBy>,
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
                .map(|m| format!("{} to {} ({} ft)", band_word(m.band), m.target_id, m.feet))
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
            .map(|m| format!("{} to {} ({} ft)", band_word(m.band), m.target_id, m.feet))
            .collect::<Vec<_>>();
        let movement = if movement.is_empty() { "none".to_string() } else { movement.join(", ") };
        format!("DECISION {} action: no legal plan, takes the defensive no-op | reason: {} | move: {movement}", self.actor_id, self.reason)
    }
}

/// Best plan for `actor_id` in `section`, or `None` when nothing legal scores above zero.
pub fn choose(state: &EncounterState, actor_id: &str, section: Section, constants: &PolicyConstants) -> Option<Plan> {
    let ctx = Ctx::new(state, constants, Some(section));
    let actor = ctx.combatant(actor_id)?;
    if !can_act(actor) || (section == Section::Bonus && actor.action_economy.bonus_action_used) {
        return None;
    }
    if actor.summon.as_ref().is_some_and(|l| l.command == crate::summon::SummonCommand::BonusAction && !l.commanded) {
        return None;
    }
    let block = ctx.block(actor)?;
    let extra_uses = match section {
        Section::Extra => Some(engine::extra_action_uses(state, actor_id)?),
        _ => None,
    };
    let abilities: &[AbilityEntry] = match section {
        Section::Action | Section::Extra => &block.actions,
        Section::Bonus => &block.bonus_actions,
        Section::Legendary => &block.legendary_actions,
    };
    let mut candidates: Vec<Plan> = Vec::new();
    for ability in abilities {
        if ability.effects.is_empty() || !engine::ability_ready(state, actor_id, ability) {
            continue;
        }
        if extra_uses.as_ref().is_some_and(|uses| !engine::extra_action_allows(uses, ability)) {
            continue;
        }
        if is_consumable(block, ability) && !ctx.consumable_allowed(actor, block) {
            continue;
        }
        if let Some(plan) = ctx.plan_for(actor, block, ability, section) {
            candidates.push(plan);
        }
    }
    if section == Section::Bonus {
        candidates.extend(ctx.command_plan(actor));
        candidates.extend(ctx.repeat_plan(actor, block));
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
        ability.effects.iter().any(|e| match e {
            Effect::Cast(c) => engine::bound_cast_effects(block, &ctx.book, c).is_some_and(|(fx, _)| {
                fx.iter().any(|e| matches!(e, Effect::TimedModifier(m) if matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. })))
            }),
            _ => false,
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
    pub condition: Condition,
    /// What the escape is worth: the condition factor times the value of the next-round plan
    /// once free, the chance the check succeeds and the chance of passing every zone save due.
    pub value: f64,
    pub reason: String,
}

impl EscapePlan {
    /// The decision line written into batch logs.
    pub fn log_line(&self) -> String {
        format!("DECISION {} action: escape {} | reason: {} | score {:.2}", self.actor_id, format!("{:?}", self.condition).to_lowercase(), self.reason, self.value)
    }
}

/// The chance a d20 plus `modifier` meets `dc` on an ability check: no natural 1 or 20 rule.
pub(crate) fn check_success(modifier: i32, dc: i32) -> f64 {
    f64::from((21 - dc + modifier).clamp(0, 20)) / 20.0
}

/// The chance the creature passes every zone save still due before its next turn. A creature in
/// a zone re-saves at the zone's `end_turn`, so an escape that the next save undoes wins less. No
/// zone is modeled yet, so none is due.
fn zone_pass_chance(_state: &EncounterState, _actor_id: &str) -> f64 {
    1.0
}

/// Whether `actor_id` spends its action escaping rather than on `best`, the best plan for the
/// action (`None` when nothing scored). It escapes only when the escape's value beats that plan's
/// score: the condition factor times the value of its plan for the next round once the condition
/// is gone (a one-round horizon), the chance the escape check succeeds, and the chance it passes
/// every zone save still due before then. Of several escapable conditions it takes the best.
pub fn choose_escape(state: &EncounterState, actor_id: &str, best: Option<&Plan>, constants: &PolicyConstants) -> Option<EscapePlan> {
    let actor = state.combatants.iter().find(|c| c.id == actor_id)?;
    if !can_act(actor) || actor.action_economy.action_used {
        return None;
    }
    if actor.summon.as_ref().is_some_and(|l| l.command == crate::summon::SummonCommand::BonusAction && !l.commanded) {
        return None;
    }
    let block = state.stat_blocks.iter().find(|s| s.id == actor.stat_block_id).map(|s| &s.stat_block)?;
    let kept = best.map_or(0.0, |p| p.score);
    let zone = zone_pass_chance(state, actor_id);
    let mut chosen: Option<EscapePlan> = None;
    let mut scratch: Option<EncounterState> = None;
    for (index, instance) in actor.conditions.iter().enumerate() {
        let Some(escape) = instance.escape else { continue };
        if actor.conditions[..index].iter().any(|c| c.condition == instance.condition && c.escape.is_some()) {
            continue;
        }
        let (modifier, dc) = (engine::escape_modifier(block, escape.check), engine::escape_dc(&escape));
        let success = check_success(modifier, dc);
        let freed = scratch.get_or_insert_with(|| state.clone());
        let i = freed.combatants.iter().position(|c| c.id == actor_id)?;
        let removed = freed.combatants[i].conditions.remove(index);
        let next = choose(freed, actor_id, Section::Action, constants).map_or(0.0, |p| p.score);
        freed.combatants[i].conditions.insert(index, removed);
        let factor = condition_factor(instance.condition);
        let value = factor * next * success * zone;
        if value > kept && chosen.as_ref().map_or(true, |c| value > c.value) {
            chosen = Some(EscapePlan {
                actor_id: actor_id.into(),
                condition: instance.condition,
                value,
                reason: format!(
                    "escape wins back {factor} x {next:.2} next-round plan x {success:.2} check (+{modifier} against DC {dc}) x {zone:.2} zone saves, over the best plan's {kept:.2}"
                ),
            });
        }
    }
    chosen
}

/// Defensive fallback for a turn where [`choose`] found no action plan.
pub fn fallback(state: &EncounterState, actor_id: &str, constants: &PolicyConstants) -> Fallback {
    let ctx = Ctx::new(state, constants, None);
    let mut out = Fallback { actor_id: actor_id.into(), movement: vec![], reason: "no ability is ready and in reach".into() };
    let Some(actor) = ctx.combatant(actor_id) else { return out };
    let Some(target) = ctx.ranked_opponents(actor, None).into_iter().next() else {
        out.reason = "no opponent is left".into();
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
    match &window.trigger {
        WindowTrigger::Hit { total, ac, critical, .. } => ctx.decide_hit(window, *total, *ac, *critical),
        WindowTrigger::Opportunity { mover_id } => ctx.decide_opportunity(window, mover_id),
        WindowTrigger::SpellCast { caster_id, spell_id, level, target_ids, origin } => ctx.decide_counter(window, caster_id, spell_id, *level, target_ids, origin.as_deref()),
    }
}

/// Highest score wins; ties keep stat-block order. A limited-use plan must beat
/// the best at-will plan, and healing a living ally must beat the best attack
/// or control plan. Revival is exempt and competes on score alone.
fn pick_best(block: &StatBlock, book: &SpellBook, abilities: &[AbilityEntry], candidates: Vec<Plan>) -> Option<Plan> {
    let limited = |id: &str| abilities.iter().find(|a| a.id == id).is_some_and(|a| is_limited(block, book, a));
    let heal = |p: &Plan| p.reason.starts_with("heals");
    let best_at_will = candidates.iter().filter(|p| !limited(&p.action_id)).map(|p| p.score).fold(f64::NEG_INFINITY, f64::max);
    let best_offense = candidates.iter().filter(|p| !heal(p) && !p.reason.starts_with("revives")).map(|p| p.score).fold(0.0, f64::max);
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

struct Ctx<'a> {
    state: &'a EncounterState,
    book: SpellBook<'a>,
    constants: &'a PolicyConstants,
    /// How many `threat` calls are open. A control effect values itself by the
    /// target's threat, so two combatants with control effects would recurse forever.
    threat_nesting: std::cell::Cell<u8>,
    /// The part of the turn being planned. Only an action plan may Disengage first.
    section: Option<Section>,
    disengages: std::cell::RefCell<std::collections::HashMap<String, Option<(DisengageBy, f64)>>>,
    /// `summon_round_damage` results, keyed by the summoner and the summon's definition.
    summon_damage: std::cell::RefCell<std::collections::HashMap<String, Option<(f64, usize)>>>,
    /// `commanded_damage_of` results, keyed by the summon's id.
    commanded: std::cell::RefCell<std::collections::HashMap<String, f64>>,
}

/// Open nesting levels past which a control effect, an Opportunity Attack, the
/// reaction reserve and the step-out penalty are valued at zero.
const MAX_THREAT_NESTING: u8 = 2;

const SHORT_DISPLACEMENT_SHARE: f64 = 0.25;

/// What a combatant's best ready action puts out: damage alone, and damage plus healing.
#[derive(Debug, Clone, Copy, Default)]
struct ThreatParts {
    damage: f64,
    total: f64,
}

#[derive(Debug, Clone, Copy, Default)]
struct Value {
    damage: f64,
    control: f64,
    heal: f64,
    /// Opportunity Attacks a teleport avoids.
    survival: f64,
}

impl Value {
    fn add(&mut self, other: Value) {
        self.damage += other.damage;
        self.control += other.control;
        self.heal += other.heal;
        self.survival += other.survival;
    }

    fn scaled(self, factor: f64) -> Value {
        Value { damage: self.damage * factor, control: self.control * factor, heal: self.heal * factor, survival: self.survival * factor }
    }

    /// What a Multiattack choice ranks its options by, and what a step-out must beat.
    fn worth(&self) -> f64 {
        self.damage + self.control + self.survival
    }
}

/// Where a plan leaves the actor when it acts: attack dispositions read who is within 5 feet of
/// the actor from it (the target's Prone and the engine's close-combat rule), and a teleport reads
/// which engagements it escapes.
#[derive(Debug, Clone, Copy, Default)]
struct Footing {
    moves: Moves,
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

impl Footing {
    const STEPPED_OUT: Footing = Footing { moves: Moves::Out };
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
    note: Option<String>,
}

/// What a buff's value reads from its caster alone, computed at most once per plan however many
/// bearers it is weighed on: the rounds the fight has left and the caster's keep chance.
struct BuffOutlook<'c> {
    actor: &'c Combatant,
    rounds_left: std::cell::OnceCell<f64>,
    keep: std::cell::OnceCell<f64>,
}

impl<'c> BuffOutlook<'c> {
    fn new(actor: &'c Combatant) -> Self {
        BuffOutlook { actor, rounds_left: std::cell::OnceCell::new(), keep: std::cell::OnceCell::new() }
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

/// The caster's standing side by what the target-borne `modifiers` are worth on each over the
/// buff horizon, best first; ties go to the caster, then to the lower id.
pub(crate) fn rank_buff_bearers(state: &EncounterState, constants: &PolicyConstants, caster_id: &str, modifiers: &[&TimedModifier]) -> Vec<String> {
    let ctx = Ctx::new(state, constants, None);
    let Some(caster) = state.combatants.iter().find(|c| c.id == caster_id) else { return vec![] };
    let mut allies: Vec<&Combatant> = ctx.allies(caster).filter(|c| c.id != caster.id && c.end_state == EndState::Active).collect();
    allies.sort_by(|a, b| a.id.cmp(&b.id));
    let outlook = BuffOutlook::new(caster);
    let mut scored: Vec<(f64, &str)> = std::iter::once(caster)
        .chain(allies)
        .map(|bearer| (ctx.buff_score(&ctx.bearer_value(&outlook, bearer, modifiers.iter().copied())), bearer.id.as_str()))
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, id)| id.to_string()).collect()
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
        Ctx { state, book, constants, threat_nesting: std::cell::Cell::new(0), section, disengages: Default::default(), summon_damage: Default::default(), commanded: Default::default() }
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
        let extra = engine::extra_action_uses(self.state, &actor.id)
            .filter(|uses| uses.is_empty() || uses.contains(&ExtraActionUse::Disengage))
            .map(|_| (DisengageBy::Extra, best(Section::Extra)));
        let bonus = self.block(actor).filter(|_| !actor.action_economy.bonus_action_used).and_then(|block| {
            let resource = |a: &AbilityEntry| if is_limited(block, &self.book, a) { self.constants.weights.resource_cost } else { 0.0 };
            let ability = block
                .bonus_actions
                .iter()
                .filter(|a| a.effects.iter().any(|e| matches!(e, Effect::Disengage)) && engine::ability_ready(self.state, &actor.id, a))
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

    /// The ability that granted the actor's extra action, such as `haste`.
    fn extra_action_source(&self, actor: &Combatant) -> Option<String> {
        self.state.modifiers_on(&actor.id).filter(|m| matches!(m.target, ModifierTarget::ExtraAction { .. })).find_map(|m| m.source_ability.clone())
    }

    fn combatant(&self, id: &str) -> Option<&'a Combatant> {
        self.state.combatants.iter().find(|c| c.id == id)
    }

    fn block(&self, c: &Combatant) -> Option<&'a StatBlock> {
        self.state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).map(|s| &s.stat_block)
    }

    fn opponents(&self, actor: &Combatant) -> impl Iterator<Item = &'a Combatant> + '_ {
        let side = actor.side_id.clone();
        self.state.combatants.iter().filter(move |c| c.side_id != side)
    }

    fn allies(&self, actor: &Combatant) -> impl Iterator<Item = &'a Combatant> + '_ {
        let side = actor.side_id.clone();
        self.state.combatants.iter().filter(move |c| c.side_id == side)
    }

    fn band(&self, a: &Combatant, b: &Combatant) -> RangeBand {
        if a.engagement.contains(&b.id) || b.engagement.contains(&a.id) {
            return RangeBand::Engaged;
        }
        match a.ranges.get(&b.id).or_else(|| b.ranges.get(&a.id)) {
            Some(RangeBand::Engaged) | None => RangeBand::Near,
            Some(band) => *band,
        }
    }

    fn movement_left(&self, c: &Combatant) -> u32 {
        engine::walk_speed(self.state, c).saturating_sub(c.action_economy.movement_used_feet)
    }

    /// Opponents in target-priority order: next-cycle threat, then the given
    /// immediate expected damage, then lowest HP fraction, then id.
    fn ranked_opponents(&self, actor: &Combatant, immediate: Option<&dyn Fn(&Combatant) -> f64>) -> Vec<&'a Combatant> {
        self.ranked_opponents_keeping(actor, immediate, &[])
    }

    /// [`Self::ranked_opponents`], with a tie in every ranking key going to the ids in `keep` before the id decides.
    fn ranked_opponents_keeping(&self, actor: &Combatant, immediate: Option<&dyn Fn(&Combatant) -> f64>, keep: &[String]) -> Vec<&'a Combatant> {
        let mut rows: Vec<(f64, f64, f64, &Combatant)> = self
            .opponents(actor)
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

    /// Expected damage plus healing the combatant can put out on its next
    /// action, against its living opponents on average.
    fn threat(&self, c: &Combatant) -> f64 {
        self.threat_parts(c).total
    }

    /// `threat` without healing, each foe's share capped at its hit points: what the combatant
    /// takes off its opponents on its next action.
    fn damage_threat(&self, c: &Combatant) -> f64 {
        self.threat_parts(c).damage
    }

    fn threat_parts(&self, c: &Combatant) -> ThreatParts {
        let open = self.threat_nesting.get();
        self.threat_nesting.set(open + 1);
        let value = self.threat_unnested(c);
        self.threat_nesting.set(open);
        value
    }

    fn threat_unnested(&self, c: &Combatant) -> ThreatParts {
        let mut best = ThreatParts::default();
        if !can_act(c) {
            return best;
        }
        let Some(block) = self.block(c) else { return best };
        let foes: Vec<&Combatant> = self.opponents(c).filter(|o| o.end_state == EndState::Active).collect();
        if foes.is_empty() {
            return best;
        }
        let n = foes.len() as f64;
        for a in block.actions.iter().filter(|a| !a.effects.is_empty() && engine::ability_ready(self.state, &c.id, a)) {
            let mut parts = ThreatParts::default();
            for f in &foes {
                let v = self.ability_value(c, block, a, f, 0, Footing::default()).0;
                parts.damage += v.damage.min(hit_points(f)) / n;
                parts.total += (v.damage + v.heal) / n;
            }
            best.damage = best.damage.max(parts.damage);
            best.total = best.total.max(parts.total);
        }
        best
    }

    /// Rounds the fight has left: the actor's active opponents' hit points over the damage its
    /// side's able combatants deal per round, or [`BUFF_HORIZON`] when the side deals none.
    fn rounds_left(&self, actor: &Combatant) -> f64 {
        let hp: f64 = self.opponents(actor).filter(|o| o.end_state == EndState::Active).map(hit_points).sum();
        let damage: f64 = self.allies(actor).filter(|a| can_act(a)).map(|a| self.damage_threat(a)).sum();
        if damage > 0.0 {
            hp / damage
        } else {
            f64::from(BUFF_HORIZON)
        }
    }

    /// Rounds `target` is expected to stand against the actor's side: its hit points over the
    /// damage the side's able combatants deal per round, or [`BUFF_HORIZON`] when the side deals none.
    fn rounds_to_drop(&self, actor: &Combatant, target: &Combatant) -> f64 {
        let damage: f64 = self.allies(actor).filter(|a| can_act(a)).map(|a| self.damage_threat(a)).sum();
        if damage > 0.0 {
            hit_points(target) / damage
        } else {
            f64::from(BUFF_HORIZON)
        }
    }

    /// Whether `bearer`'s next turn, walking the initiative order on from the actor's, comes
    /// before every able opponent's. Never for the actor itself or an actor outside the order.
    fn acts_before_opponents(&self, actor: &Combatant, bearer: &Combatant) -> bool {
        let order = &self.state.initiative_order;
        let Some(at) = order.iter().position(|id| *id == actor.id) else { return false };
        if bearer.id == actor.id {
            return false;
        }
        for id in order.iter().cycle().skip(at + 1).take(order.len() - 1) {
            if *id == bearer.id {
                return true;
            }
            if self.combatant(id).is_some_and(|c| c.side_id != actor.side_id && can_act(c)) {
                return false;
            }
        }
        false
    }

    /// The chance `caster` keeps concentration through one round of its opponents' turns (ADR
    /// 0012). An able opponent that ranks the caster first counts its attack-roll and save damage
    /// on it; any other counts only its area saves. Each uses the ready action with the most
    /// counted damage. Each expected hit, and each save effect, is one Constitution save at
    /// `max(10, damage / 2)`. 0 when the counted damage would drop the caster.
    fn concentration_keep(&self, caster: &Combatant) -> f64 {
        let save_at = |damage: f64| self.save_success(caster, crate::stat_block::Ability::Con, ((damage / 2.0).floor() as i32).max(10));
        let mut counted = 0.0;
        let mut keep = 1.0;
        for foe in self.opponents(caster).filter(|o| can_act(o)) {
            let Some(block) = self.block(foe) else { continue };
            let focused = self.ranked_opponents(foe, None).first().is_some_and(|t| t.id == caster.id);
            let mut best: Option<((f64, f64), f64)> = None;
            for a in block.actions.iter().filter(|a| !a.effects.is_empty() && engine::ability_ready(self.state, &foe.id, a)) {
                let attacks = if focused { self.roll_value(foe, block, &a.effects, caster, Rolls::Attacks(AttackFilter::Any), 0) } else { (0.0, 0.0) };
                let saves = self.roll_value(foe, block, &a.effects, caster, if focused { Rolls::Saves(None) } else { Rolls::AreaSaves }, 0).0;
                if best.map_or(true, |(b, s)| attacks.0 + saves > b.0 + s + 1e-9) {
                    best = Some((attacks, saves));
                }
            }
            let Some(((d, a), s)) = best else { continue };
            counted += d + s;
            if d > 0.0 && a > 0.0 {
                keep *= save_at(a).powf(d / a);
            }
            if s > 0.0 {
                keep *= save_at(s);
            }
        }
        if counted >= hit_points(caster) {
            0.0
        } else {
            keep
        }
    }

    /// Sum of every living opponent's threat: what could land before `c` acts again.
    fn incoming(&self, c: &Combatant) -> f64 {
        self.opponents(c).filter(|o| o.end_state == EndState::Active).map(|o| self.threat(o)).sum()
    }

    /// A healer heals others through spells; a bare `heal` effect, like Second Wind, heals only its user.
    fn is_healer(&self, block: &StatBlock) -> bool {
        block.actions.iter().chain(&block.bonus_actions).any(|a| self.heals_others(block, &a.effects))
    }

    fn heals_others(&self, block: &StatBlock, effects: &[Effect]) -> bool {
        effects.iter().any(|e| match e {
            Effect::Cast(cast) => engine::bound_cast_effects(block, &self.book, cast).is_some_and(|(fx, _)| self.heals(block, &fx)),
            Effect::Area(area) => self.heals(block, std::slice::from_ref(&*area.effect)),
            _ => false,
        })
    }

    /// Casting a concentration spell would end one whose conditions still hold an opponent,
    /// or whose concentration modifiers are still on a combatant (a Haste on an ally). An
    /// instance on a creature at 0 HP or gone from the encounter holds nothing, so the caster
    /// may recast (ADR 0031).
    fn breaks_own_concentration(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> bool {
        let concentration = ability.effects.iter().any(|e| match e {
            Effect::Cast(c) => engine::bound_cast_effects(block, &self.book, c).is_some_and(|(_, conc)| conc),
            _ => false,
        });
        let own = Some(actor.id.as_str());
        let standing = |id: Option<&str>| id.and_then(|id| self.combatant(id)).is_some_and(|c| c.hp > 0);
        let holds_modifier = self
            .state
            .active_modifiers
            .iter()
            .any(|m| m.source.as_deref() == own && m.remaining.held_by_concentration() && standing(m.bearer()));
        concentration
            && actor.concentration.is_some()
            && (holds_modifier || self.opponents(actor).any(|o| o.hp > 0 && o.conditions.iter().any(|c| c.source.as_deref() == own)))
    }

    /// Expected damage per round the best plan of a commanded summon deals, from `state`.
    fn commanded_damage(state: &EncounterState, id: &str, constants: &PolicyConstants) -> f64 {
        choose(state, id, Section::Action, constants).map_or(0.0, |p| p.expected_damage)
    }

    /// One summon of `summon` as a commanded combatant of the actor's side, Near to every
    /// opponent, and its expected damage per round. Soak, control and command costs are not valued.
    fn summon_round_damage(&self, actor: &Combatant, summon: &crate::summon::Summon) -> Option<(f64, usize)> {
        let key = format!("{}|{}|{:?}|{}|{}", actor.id, summon.spell_id, summon.command, summon.count, summon.stat_block);
        if let Some(known) = self.summon_damage.borrow().get(&key) {
            return *known;
        }
        let found = self.summon_round_damage_uncached(actor, summon);
        self.summon_damage.borrow_mut().insert(key, found);
        found
    }

    fn summon_round_damage_uncached(&self, actor: &Combatant, summon: &crate::summon::Summon) -> Option<(f64, usize)> {
        let count = usize::try_from(summon.count.as_u64()?).ok()?.min(10);
        let block: StatBlock = serde_json::from_value(summon.stat_block.clone()).ok()?;
        let mut state = self.state.clone();
        crate::encounter::add_snapshot(&mut state.stat_blocks, &block).ok()?;
        let id = "summon-preview".to_string();
        let mut c = crate::encounter::new_combatant(id.clone(), block.name.clone(), &block, &actor.side_id);
        c.summon = Some(crate::encounter::SummonLink { summoner: actor.id.clone(), spell_id: summon.spell_id.clone(), command: summon.command, commanded: true });
        for o in state.combatants.iter_mut().filter(|o| o.side_id != actor.side_id) {
            c.ranges.insert(o.id.clone(), RangeBand::Near);
            o.ranges.insert(id.clone(), RangeBand::Near);
        }
        let at = state.initiative_order.iter().position(|i| *i == actor.id).map_or(state.initiative_order.len(), |p| p + 1);
        state.initiative_order.insert(at, id.clone());
        state.combatants.push(c);
        Some((Self::commanded_damage(&state, &id, self.constants), count))
    }

    /// Rounds a summon's damage counts over: the buff horizon cut to the rounds the fight has
    /// left, weighted by the chance the caster keeps concentration. A summon acts right after its
    /// summoner, so its first round is safe.
    fn summon_rounds(&self, actor: &Combatant, concentration: bool) -> (f64, f64, f64) {
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        let k = if concentration { self.concentration_keep(actor) } else { 1.0 };
        (weighted_rounds(h, k, true), h, k)
    }

    /// Plan for a cast whose effects are all summons: valued as expected damage per round over
    /// the buff horizon, assuming each summon is commanded every round (ADR 0012, ticket 092).
    fn summon_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, summons: &(Vec<crate::summon::Summon>, bool)) -> Option<Plan> {
        let (found, concentration) = summons;
        let (rounds, h, k) = self.summon_rounds(actor, *concentration);
        let mut per_round = 0.0;
        let mut made = 0;
        for summon in found {
            let (damage, count) = self.summon_round_damage(actor, summon)?;
            per_round += damage * count as f64;
            made += count;
        }
        let damage = per_round * rounds;
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let w = &self.constants.weights;
        Some(Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets: Vec::new(),
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control: 0.0,
            survival: 0.0,
            score: w.expected_damage * damage - w.resource_cost * cost,
            reason: format!("summons {made}, {per_round:.1} expected damage per round over {rounds:.2} of {h:.2} rounds at keep {k:.2}"),
            resource,
            area: None,
            disengage: None,
        })
    }

    /// Plan for a cast whose top-level effect is a zone (ADR 0028): the `appear` value, the creatures the
    /// zone acts on at the cast, plus the net value of its other moments, one firing per member per round over
    /// the buff horizon, weighted by the chance concentration holds. A placed zone takes the cast's area pick
    /// for both. An aura reads its members from engagement once a melee has formed, from the size class with
    /// the horizon less one round of closing while the bearer stands `near`, and as nothing at `far`.
    fn zone_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, zone: &ZoneEffect, concentration: bool, spell_id: &str) -> Option<Plan> {
        let held = |z: &&crate::encounter::ZoneInstance| z.source == actor.id;
        if self.state.zones.iter().filter(held).any(|z| z.spell_id == spell_id || (concentration && z.concentration)) {
            return None;
        }
        let own = zone.on.iter().any(|m| matches!(m, ZoneMoment::StartTurn | ZoneMoment::EndTurn));
        let source = zone.on.iter().any(|m| m.is_source());
        let appear = zone.on.contains(&ZoneMoment::Appear);
        let enter = zone.on.contains(&ZoneMoment::Enter);
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        let k = if concentration { self.concentration_keep(actor) } else { 1.0 };
        let per_target = |t: &Combatant| {
            let mut v = self.effect_value(actor, block, &zone.effect, t, 0, Footing::default()).0;
            v.damage = v.damage.min(hit_points(t));
            v
        };
        let firings = |closing: bool| {
            let rounds_h = if closing { (h - 1.0).max(0.0) } else { h };
            let lag = if closing { k } else { 1.0 };
            let mut n = 0.0;
            if appear && !closing {
                n += 1.0;
            }
            if own {
                n += lag * weighted_rounds(rounds_h, k, false);
            }
            if source {
                n += lag * weighted_rounds(rounds_h, k, true);
            }
            if enter && closing {
                n += k;
            }
            n
        };
        let (once, harm, targets, closing, note) = match zone.origin {
            ZoneOrigin::TargetPoint => {
                let pick = self.area_plan(actor, block, ability, section, None, &zone.area, &zone.effect, false)?;
                let note = pick.area.clone().unwrap_or_default();
                (Value { damage: pick.expected_damage, control: pick.control, ..Default::default() }, -pick.survival, pick.targets, false, note)
            }
            ZoneOrigin::Self_ => {
                let (engaged, fill) = engine::aura_reading(self.state, &actor.id, zone);
                let read: Vec<&Combatant> = engaged.iter().chain(fill.iter()).filter_map(|id| self.combatant(id)).collect();
                let (mut foes, allies, closing, note): (Vec<&Combatant>, Vec<&Combatant>, bool, String) = if !read.is_empty() {
                    let (f, a) = read.into_iter().partition(|c| c.side_id != actor.side_id);
                    (f, a, false, "read from engagement".into())
                } else if self.opponents(actor).any(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Near) {
                    let class = area_class(&zone.area);
                    let count = match class {
                        AreaClass::Small => self.constants.area_counts.small,
                        AreaClass::Medium => self.constants.area_counts.medium,
                        AreaClass::Large => self.constants.area_counts.large,
                    } as usize;
                    let immediate = |t: &Combatant| per_target(t).damage;
                    let mut ranked = self.ranked_opponents(actor, Some(&immediate));
                    ranked.truncate(count);
                    (ranked, vec![], true, "projected: the size class closes in, one round of closing".into())
                } else {
                    (vec![], vec![], false, "bearer at far: no members".into())
                };
                if let Some(n) = zone.pick {
                    foes.sort_by_key(|c| self.state.initiative_order.iter().position(|i| *i == c.id).unwrap_or(usize::MAX));
                    foes.truncate(n as usize);
                }
                let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
                    acc.add(per_target(t));
                    acc
                });
                let (full, harm) = (sum(&foes), sum(&allies));
                let note = format!("{note}, {} opponents, {} allies", foes.len(), allies.len());
                (full, harm.damage + harm.control, Vec::new(), closing, note)
            }
        };
        let n = firings(closing);
        let w = &self.constants.weights;
        let (damage, control, survival) = (once.damage * n, once.control * n, -harm * n);
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        Some(Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control,
            survival,
            score: w.expected_damage * damage + w.control * control + w.survival * survival - w.resource_cost * cost,
            reason: format!(
                "zone, {note}; per firing {:.1} damage {:.1} control {harm:.1} ally harm; {n:.2} firings over {h:.2} rounds at keep {k:.2}",
                once.damage, once.control
            ),
            resource,
            area: None,
            disengage: None,
        })
    }

    /// What a new concentration cast would lose: the summons `actor` holds through its current
    /// concentration and the repeat it holds, as their expected damage per round over the buff
    /// horizon. The second value names what is lost, empty when nothing is.
    fn dismissal_cost(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> (f64, String) {
        let casts_concentration = ability.effects.iter().any(|e| match e {
            Effect::Cast(c) => engine::bound_cast_effects(block, &self.book, c).is_some_and(|(_, conc)| conc),
            _ => false,
        });
        let Some(spell) = actor.concentration.as_deref().filter(|_| casts_concentration) else { return (0.0, String::new()) };
        let held: Vec<&Combatant> = self
            .state
            .combatants
            .iter()
            .filter(|c| c.end_state == EndState::Active && c.summon.as_ref().is_some_and(|l| l.summoner == actor.id && l.spell_id == spell))
            .collect();
        let mut lost = 0.0;
        let mut named = Vec::new();
        if !held.is_empty() {
            let (rounds, _, _) = self.summon_rounds(actor, true);
            lost += held.iter().map(|c| self.commanded_damage_of(c)).sum::<f64>() * rounds;
            named.push(format!("{} summons", held.len()));
        }
        if let Some(per_round) = self.repeat_value(actor, block, engine::repeat_ability(self.state, &actor.id)) {
            lost += per_round * self.repeat_rounds(actor);
            named.push("its repeat".to_string());
        }
        (lost, named.join(" and "))
    }

    /// Rounds a repeat counts over: the buff horizon cut to the rounds the fight has left, weighted
    /// by the chance the caster keeps concentration. A repeat comes on a later turn, so each one
    /// has stood a round of opposition first.
    fn repeat_rounds(&self, actor: &Combatant) -> f64 {
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        weighted_rounds(h, self.concentration_keep(actor), false)
    }

    /// The best plan's score parts for one use of a repeat `ability`, with no engagement or move
    /// (the entity goes to its target). `None` with no ability or nothing worth doing.
    fn repeat_value(&self, actor: &Combatant, block: &StatBlock, ability: Option<AbilityEntry>) -> Option<f64> {
        let plan = self.plan_for_inner(actor, block, &ability?, Section::Bonus)?;
        let w = &self.constants.weights;
        Some(w.expected_damage * plan.expected_damage + w.control * plan.control + w.survival * plan.survival)
    }

    /// The Bonus Action a repeating spell grants, scored as any attack plan is and taken when it
    /// beats every other Bonus Action plan (ADR 0030). Not on the cast turn.
    fn repeat_plan(&self, actor: &Combatant, block: &StatBlock) -> Option<Plan> {
        let grant = actor.repeat.as_ref().filter(|g| g.armed)?;
        let ability = engine::repeat_ability(self.state, &actor.id)?;
        let mut plan = self.plan_for_inner(actor, block, &ability, Section::Bonus)?;
        plan.reason = format!("repeats {}: {}", grant.spell_id, plan.reason);
        Some(plan)
    }

    /// The value a cast of a repeating spell adds: its repeat's score per round over the buff horizon.
    fn repeat_gain(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> Option<(f64, String)> {
        let mut gain = 0.0;
        let mut spells = Vec::new();
        for effect in &ability.effects {
            let Effect::Cast(cast) = effect else { continue };
            let Some(spell) = self.book.get(&cast.spell_id).filter(|s| s.repeat) else { continue };
            let level = engine::cast_level(spell, cast).ok()?;
            let bound = engine::cast_effects(spell, level, Some(block)).ok()?.effects;
            let repeat = AbilityEntry {
                id: "repeat".into(),
                name: spell.name.clone(),
                desc: None,
                kind: crate::stat_block::AbilityKind::Modeled,
                effects: bound,
                agent_clauses: vec![],
                default_resolution: None,
                usage: None,
                trigger: None,
            };
            gain += self.repeat_value(actor, block, Some(repeat))? * self.repeat_rounds(actor);
            spells.push(spell.id.clone());
        }
        (gain > 0.0).then(|| (gain, spells.join(", ")))
    }

    /// `summon`'s expected damage per round if it were commanded now, on a fresh turn.
    fn commanded_damage_of(&self, summon: &Combatant) -> f64 {
        if let Some(known) = self.commanded.borrow().get(&summon.id) {
            return *known;
        }
        let damage = self.commanded_damage_uncached(summon);
        self.commanded.borrow_mut().insert(summon.id.clone(), damage);
        damage
    }

    fn commanded_damage_uncached(&self, summon: &Combatant) -> f64 {
        let mut state = self.state.clone();
        if let Some(c) = state.combatants.iter_mut().find(|c| c.id == summon.id) {
            if let Some(link) = c.summon.as_mut() {
                link.commanded = true;
            }
            c.action_economy = crate::encounter::ActionEconomy::default();
        }
        Self::commanded_damage(&state, &summon.id, self.constants)
    }

    /// The caster's built-in `command` Bonus Action: worth the expected damage its uncommanded
    /// summons would deal this round if commanded, against the Dodge they take if not, which the
    /// engine gives no effect (ADR 0012, ticket 092).
    fn command_plan(&self, actor: &Combatant) -> Option<Plan> {
        let held: Vec<&Combatant> = self
            .state
            .combatants
            .iter()
            .filter(|c| c.end_state == EndState::Active)
            .filter(|c| c.summon.as_ref().is_some_and(|l| l.summoner == actor.id && l.command == crate::summon::SummonCommand::BonusAction && !l.commanded))
            .collect();
        if held.is_empty() {
            return None;
        }
        let damage: f64 = held.iter().map(|c| self.commanded_damage_of(c)).sum();
        let w = &self.constants.weights;
        Some(Plan {
            actor_id: actor.id.clone(),
            section: Section::Bonus,
            action_id: "command".into(),
            targets: Vec::new(),
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control: 0.0,
            survival: 0.0,
            score: w.expected_damage * damage,
            reason: format!("commands {} summons, {damage:.1} expected damage against a Dodge worth 0.0", held.len()),
            resource: None,
            area: None,
            disengage: None,
        })
    }

    fn heals(&self, block: &StatBlock, effects: &[Effect]) -> bool {
        effects.iter().any(|e| match e {
            Effect::Heal(_) => true,
            Effect::Cast(cast) => engine::bound_cast_effects(block, &self.book, cast).is_some_and(|(fx, _)| self.heals(block, &fx)),
            Effect::Area(area) => self.heals(block, std::slice::from_ref(&*area.effect)),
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

    /// The plan for `ability`, less what a concentration cast would dismiss: the summons the
    /// actor holds through its current concentration are lost value (ADR 0012, ticket 092).
    fn plan_for(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let mut plan = self.plan_for_inner(actor, block, ability, section)?;
        let (lost, held) = self.dismissal_cost(actor, block, ability);
        if lost > 0.0 {
            plan.survival -= lost;
            plan.score -= self.constants.weights.survival * lost;
            plan.reason.push_str(&format!("; dismisses {held} (-{lost:.1})"));
        }
        if let Some((gain, spell)) = self.repeat_gain(actor, block, ability) {
            plan.score += gain;
            plan.reason.push_str(&format!("; {spell} repeats on later turns (+{gain:.1})"));
        }
        Some(plan)
    }

    fn plan_for_inner(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let resource = usage_word(block, &self.book, ability);
        if let Some(summons) = top_summons(block, &self.book, &ability.effects, 0) {
            return self.summon_plan(actor, block, ability, section, resource, &summons);
        }
        if self.breaks_own_concentration(actor, block, ability) || only_disengages(&ability.effects) {
            return None;
        }
        if let Some((zone, concentration, spell_id)) = top_zone(block, &self.book, &ability.effects) {
            return self.zone_plan(actor, block, ability, section, resource, &zone, concentration, &spell_id);
        }
        if self.heals(block, &ability.effects) {
            return self.heal_plan(actor, block, ability, section, resource);
        }
        let (modifiers, only_modifiers) = top_modifiers(block, &self.book, &ability.effects, 0);
        if !modifiers.is_empty() && only_modifiers {
            return self.modifier_plan(actor, block, ability, section, resource, &modifiers);
        }
        if only_self_teleports(block, &self.book, &ability.effects, 0) {
            return Some(self.teleport_plan(actor, block, ability, section, resource));
        }
        let own = self.bearer_value(&BuffOutlook::new(actor), actor, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Actor));
        if let Some((area, effect)) = area_of(block, &self.book, &ability.effects) {
            return self.area_plan(actor, block, ability, section, resource, &area, &effect, false);
        }
        if let Some((area, effect)) = prose_area(ability) {
            return self.area_plan(actor, block, ability, section, resource, &area, &effect, true);
        }
        let repeating = ability.id == "repeat";
        let melee = !repeating && needs_engaged(block, &self.book, &ability.effects, 0);
        let ranged = !repeating && has_ranged_attack(block, &self.book, &ability.effects, 0);
        let immediate = |t: &Combatant| self.ability_value(actor, block, ability, t, 0, Footing::default()).0.damage;
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        let barred = self.type_barred(block, ability);
        ranked.retain(|t| !barred(t));
        for &target in &ranked {
            let band = self.band(actor, target);
            let mut movement = Vec::new();
            let mut penalty = 0.0;
            let mut disengaged: Option<(DisengageBy, f64, f64)> = None;
            if melee && band != RangeBand::Engaged {
                let cost = band_cost(band, RangeBand::Engaged);
                if self.movement_left(actor) < cost || section == Section::Legendary {
                    continue;
                }
                movement.push(Movement { target_id: target.id.clone(), band: RangeBand::Engaged, feet: self.movement_left(actor) });
            }
            let engaged_foes: Vec<&Combatant> = self
                .opponents(actor)
                .filter(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Engaged)
                .collect();
            let footing = Footing { moves: if movement.is_empty() { Moves::Stays } else { Moves::In } };
            let (mut value, mut picks) = self.ability_value(actor, block, ability, target, 0, footing);
            if ranged && !melee && !engaged_foes.is_empty() && section != Section::Legendary {
                let cost = 5 * engaged_foes.len() as u32;
                if self.movement_left(actor) >= cost {
                    let (stepped, stepped_picks) = self.ability_value(actor, block, ability, target, 0, Footing::STEPPED_OUT);
                    let oa = self.step_out_penalty(actor, &engaged_foes);
                    let w = &self.constants.weights;
                    let disengage = if oa > 0.0 { self.disengage_option(actor).filter(|(_, cost)| *cost < w.survival * oa) } else { None };
                    let paid = disengage.as_ref().map_or(oa, |(_, cost)| cost / w.survival);
                    if stepped.worth() - paid > value.worth() {
                        value = stepped;
                        picks = stepped_picks;
                        match disengage {
                            Some((by, cost)) => disengaged = Some((by, oa, cost)),
                            None => penalty = oa,
                        }
                        let left = self.movement_left(actor);
                        movement = engaged_foes
                            .iter()
                            .map(|o| Movement { target_id: o.id.clone(), band: RangeBand::Near, feet: left })
                            .collect();
                    }
                }
            }
            value.damage = value.damage.min(hit_points(target));
            let kill = if value.damage >= hit_points(target) { self.threat(target) } else { 0.0 };
            let survival = kill - penalty + value.survival + own.survival;
            let w = &self.constants.weights;
            let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
            let disengage_cost = disengaged.as_ref().map_or(0.0, |d| d.2);
            let score = w.expected_damage * (value.damage + own.damage) + w.control * value.control + w.survival * survival - w.resource_cost * cost - disengage_cost;
            let mut reason = format!(
                "top-priority target {} (threat {:.1}), expected damage {:.1}",
                target.id,
                self.threat(target),
                value.damage
            );
            if value.control > 0.0 {
                reason.push_str(&format!(", control {:.1}", value.control));
            }
            if kill > 0.0 {
                reason.push_str(", likely drops it");
            }
            if penalty > 0.0 {
                reason.push_str(&format!(", steps out of melee despite {penalty:.1} opportunity damage"));
            }
            if let Some((by, avoided, _)) = &disengaged {
                let name = match by {
                    DisengageBy::Bonus(id) => id.clone(),
                    DisengageBy::Extra => self.extra_action_source(actor).map_or_else(|| "its extra action".into(), |source| format!("{source}'s extra action")),
                };
                reason.push_str(&format!(", steps out of melee, {name} avoids {avoided:.1} opportunity damage"));
            }
            if value.survival > 0.0 {
                reason.push_str(&format!(", teleports clear of {:.1} opportunity damage", value.survival));
            }
            let mut targets = vec![target.id.clone()];
            let cap = fill_cap(block, &self.book, ability);
            let (mut damage, mut control, mut survival, mut score) = (value.damage, value.control, survival, score);
            for extra in ranked.iter().filter(|o| o.id != target.id) {
                if targets.len() >= cap {
                    break;
                }
                let (v, _) = self.ability_value(actor, block, ability, extra, 0, Footing::default());
                let hit = v.damage.min(hit_points(extra));
                let kill = if hit >= hit_points(extra) { self.threat(extra) } else { 0.0 };
                if hit + v.control + v.survival <= 0.0 {
                    continue;
                }
                targets.push(extra.id.clone());
                damage += hit;
                control += v.control;
                survival += kill + v.survival;
                score += w.expected_damage * hit + w.control * v.control + w.survival * (kill + v.survival);
            }
            if cap > 1 {
                reason = format!("{}: {reason}", fill_note(&ability.id, &targets, cap));
            }
            return Some(Plan {
                actor_id: actor.id.clone(),
                section,
                action_id: ability.id.clone(),
                targets,
                movement,
                picks,
                expected_damage: damage,
                control,
                survival,
                score,
                reason,
                resource,
                area: None,
                disengage: disengaged.map(|d| d.0),
            });
        }
        None
    }

    /// The one filter every plan reads before it lists a target. It says whether a creature-type
    /// limit rules a target out of `ability`: it has effects, and every one is a saving throw (an
    /// area's own effect and a cast's effects counted) whose `creature_type_gate` or
    /// `creature_type_exclude` leaves out the target's type, so the engine would skip the cast on
    /// it. An ability with any other effect still reaches the target. A cast that does not resolve
    /// bars nobody. Today only an area or a bare save can carry a gate, so the modifier and heal
    /// plans read this filter ahead of the data that would need it.
    fn type_barred<'s>(&'s self, block: &StatBlock, ability: &AbilityEntry) -> impl Fn(&Combatant) -> bool + 's {
        let mut effects: Vec<Effect> = Vec::new();
        let mut resolved = true;
        flatten_save_effects(block, &self.book, &ability.effects, &mut effects, &mut resolved);
        move |target| resolved && self.block(target).is_some_and(|b| crate::cast_card::rules_out(&effects, &b.creature_type))
    }

    /// A plan for an ability whose effects are all teleports of the actor. It targets nobody and
    /// is worth the Opportunity Attacks the actor avoids.
    fn teleport_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>) -> Plan {
        let avoided = self.teleport_value(actor, Footing::default());
        let w = &self.constants.weights;
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let mut reason = "teleports".to_string();
        if avoided > 0.0 {
            reason.push_str(&format!(" clear of {avoided:.1} opportunity damage"));
        }
        Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets: Vec::new(),
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: 0.0,
            control: 0.0,
            survival: avoided,
            score: w.survival * avoided - w.resource_cost * cost,
            reason,
            resource,
            area: None,
            disengage: None,
        }
    }

    /// A plan for an ability whose effects are all timed modifiers. `self` modifiers are valued
    /// on the actor; `target` ones on the actor, a living ally, or a living opponent on which a
    /// harmful change scores, whichever scores best (ties to the actor, then allies, then
    /// opponents, each by lower id), and the plan targets that bearer.
    fn modifier_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, modifiers: &[TimedModifier]) -> Option<Plan> {
        let targeted = modifiers.iter().any(|m| m.bearer == ModifierBearer::Target);
        let barred = self.type_barred(block, ability);
        let living = |list: Vec<&'a Combatant>| {
            let mut list: Vec<&Combatant> = list.into_iter().filter(|c| c.id != actor.id && c.end_state == EndState::Active && !barred(c)).collect();
            list.sort_by(|a, b| a.id.cmp(&b.id));
            list
        };
        let (allies, opponents) = if targeted { (living(self.allies(actor).collect()), living(self.opponents(actor).collect())) } else { (vec![], vec![]) };
        let outlook = BuffOutlook::new(actor);
        let on = |bearer: &Combatant| self.bearer_value(&outlook, bearer, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Target));
        let mut candidates: Vec<(&Combatant, BearerValue)> = std::iter::once(actor).filter(|c| !targeted || !barred(c)).chain(allies).map(|c| (c, on(c))).collect();
        candidates.extend(opponents.into_iter().map(|c| (c, on(c))).filter(|(_, v)| v.damage + v.control > 0.0));
        let own = self.bearer_value(&outlook, actor, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Actor));
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let mut ranked: Vec<(f64, &Combatant, BearerValue)> = candidates.into_iter().map(|(c, v)| (self.buff_score(&v), c, v)).collect();
        let mut first: Option<usize> = None;
        for (i, (s, _, _)) in ranked.iter().enumerate() {
            if first.map_or(true, |n| *s > ranked[n].0 + 1e-9) {
                first = Some(i);
            }
        }
        let (_, bearer, mut value) = ranked.remove(first?);
        value.add(&own);
        let mut score = self.buff_score(&value) - self.constants.weights.resource_cost * cost;
        let mut targets = vec![bearer.id.clone()];
        let cap = if targeted { fill_cap(block, &self.book, ability) } else { 1 };
        while targets.len() < cap {
            let mut next: Option<usize> = None;
            for (i, (s, _, _)) in ranked.iter().enumerate() {
                if next.map_or(true, |n| *s > ranked[n].0 + 1e-9) {
                    next = Some(i);
                }
            }
            let Some(n) = next else { break };
            let (extra_score, extra, extra_value) = ranked.remove(n);
            if extra_score <= 1e-9 {
                break;
            }
            targets.push(extra.id.clone());
            score += extra_score;
            value.damage += extra_value.damage;
            value.control += extra_value.control;
            value.survival += extra_value.survival;
        }
        let mut notes = value.notes.clone();
        if value.extra_action > 0.0 {
            notes.push(format!("extra action {:.1}", value.extra_action));
        }
        if let Some((rounds, h, k)) = value.horizon {
            notes.push(format!("{rounds:.1} of {h:.1} rounds at keep {k:.2}"));
        }
        if value.lethargy > 0.0 {
            notes.push(format!("lethargy -{:.1}", value.lethargy));
        }
        Some(Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            movement: vec![],
            picks: vec![],
            expected_damage: value.damage,
            control: value.control,
            survival: value.survival,
            score,
            reason: if cap > 1 {
                format!("{} ({})", fill_note(&ability.id, &targets, cap), notes.join(", "))
            } else {
                format!("{} on {} ({})", ability.id, bearer.id, notes.join(", "))
            },
            targets: if targeted { targets } else { vec![] },
            resource,
            area: None,
            disengage: None,
        })
    }

    /// A modifier value weighed as a plan's score is, before any resource cost.
    fn buff_score(&self, value: &BearerValue) -> f64 {
        let w = &self.constants.weights;
        w.expected_damage * value.damage + w.control * value.control + w.survival * value.survival
    }

    /// What `actor`'s `modifiers` are worth on `bearer` over the buff horizon (ADR 0012), cut to
    /// the rounds the fight has left and, for concentration, weighted round by round by the
    /// chance the actor keeps concentration. A modifier on an opponent of the actor takes the
    /// mirrored debuff terms and never counts its first round as safe. A concentration modifier
    /// whose `on_end` stops an allied bearer acting costs its threat times the chance
    /// concentration breaks in the horizon. A modifier scores 0 on a bearer that already has one
    /// from the same `source_ability`.
    fn bearer_value<'m>(&self, outlook: &BuffOutlook, bearer: &Combatant, modifiers: impl Iterator<Item = &'m TimedModifier>) -> BearerValue {
        let actor = outlook.actor;
        let opposed = bearer.side_id != actor.side_id;
        let mut out = BearerValue::default();
        for m in modifiers {
            let held = m.source_ability.as_deref().is_some_and(|ability| {
                self.state.active_modifiers.iter().any(|a| a.bearer() == Some(bearer.id.as_str()) && a.source_ability.as_deref() == Some(ability))
            });
            let cap = f64::from(horizon(&m.duration));
            if held || cap == 0.0 {
                continue;
            }
            let concentration = m.duration.held_by_concentration();
            let lethargic = !opposed
                && concentration
                && can_act(bearer)
                && m.on_end.iter().any(|e| matches!(e, Effect::Condition(c) if engine::STOPS_ACTING.contains(&c.condition)));
            let term = self.modifier_term(actor, bearer, m, opposed);
            if term.is_none() && !lethargic {
                continue;
            }
            let mut h = cap.min(*outlook.rounds_left.get_or_init(|| self.rounds_left(actor)));
            if matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. }) {
                h = h.min(self.rounds_to_drop(actor, bearer));
            }
            let k = if concentration { *outlook.keep.get_or_init(|| self.concentration_keep(actor)) } else { 1.0 };
            let rounds = weighted_rounds(h, k, !opposed && self.acts_before_opponents(actor, bearer));
            if (k < 1.0 || h < cap) && out.horizon.is_none() {
                out.horizon = Some((rounds, h, k));
            }
            if lethargic {
                let cost = self.threat(bearer) * (1.0 - k.powf(h));
                out.damage -= cost;
                out.lethargy += cost;
            }
            let Some(term) = term else { continue };
            out.damage += term.value.damage * rounds;
            out.control += term.value.control * rounds;
            out.survival += term.value.survival * rounds;
            if term.extra_action {
                out.extra_action += term.value.damage;
            }
            out.notes.extend(term.note);
        }
        out
    }

    /// What one modifier is worth per round on `bearer` (ADR 0012), or `None` when it scores
    /// nothing there. A helpful change counts only on the actor's side and a harmful one only on
    /// an `opposed` bearer.
    fn modifier_term(&self, actor: &Combatant, bearer: &Combatant, m: &TimedModifier, opposed: bool) -> Option<Term> {
        let attacks = || self.incoming_rolls(bearer, Rolls::Attacks(AttackFilter::Any)).0;
        let saves = |ability: Option<crate::stat_block::Ability>| self.incoming_rolls(bearer, Rolls::Saves(ability)).0;
        let saves_note = |word: String, ability: &Option<crate::stat_block::Ability>, saves: f64| match ability {
            Some(a) => format!("{word} on {0} saves against {saves:.1} {0} save damage", ability_word(*a)),
            None => format!("{word} on saves against {saves:.1} save damage"),
        };
        let term = |value: Value, note: String| Some(Term { value, extra_action: false, note: Some(note) });
        let bonus = m.change.mean_bonus();
        match (&m.target, &m.change, opposed) {
            (ModifierTarget::ArmorClass, ModifierChange::Add(n), false) if *n > 0 => {
                let d = attacks();
                term(Value { survival: d * AC_POINT_VALUE * f64::from(*n), ..Default::default() }, format!("+{n} AC against {d:.1} attack damage"))
            }
            (ModifierTarget::ArmorClass, ModifierChange::Add(n), true) if *n < 0 => {
                let d = attacks();
                term(Value { damage: d * AC_POINT_VALUE * f64::from(-n), ..Default::default() }, format!("{n} AC against {d:.1} attack damage"))
            }
            (ModifierTarget::SavingThrows { ability }, ModifierChange::Advantage, false) => {
                let s = saves(*ability);
                term(Value { survival: s * SAVE_ADVANTAGE_VALUE, ..Default::default() }, saves_note("advantage".into(), ability, s))
            }
            (ModifierTarget::SavingThrows { ability }, ModifierChange::Disadvantage, true) => {
                let s = saves(*ability);
                term(Value { damage: s * SAVE_ADVANTAGE_VALUE, ..Default::default() }, saves_note("disadvantage".into(), ability, s))
            }
            (ModifierTarget::SavingThrows { ability }, change, false) if bonus > 0.0 => {
                let s = saves(*ability);
                term(Value { survival: s * SAVE_POINT_VALUE * bonus, ..Default::default() }, saves_note(bonus_word(change), ability, s))
            }
            (ModifierTarget::SavingThrows { ability }, change, true) if bonus < 0.0 => {
                let s = saves(*ability);
                term(Value { damage: s * SAVE_POINT_VALUE * -bonus, ..Default::default() }, saves_note(bonus_word(change), ability, s))
            }
            (ModifierTarget::AttackRolls, change, false) if bonus > 0.0 => {
                term(Value { damage: self.threat(bearer) * AC_POINT_VALUE * bonus, ..Default::default() }, format!("{} to attack rolls", bonus_word(change)))
            }
            (ModifierTarget::AttackRolls, change, true) if bonus < 0.0 => {
                let threat = self.threat(bearer);
                term(Value { control: threat * AC_POINT_VALUE * -bonus, ..Default::default() }, format!("{} to attack rolls against {threat:.1} threat", bonus_word(change)))
            }
            (ModifierTarget::AttackRolls, ModifierChange::Disadvantage, true) => {
                let threat = self.threat(bearer);
                term(Value { control: threat * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS, ..Default::default() }, format!("disadvantage on attack rolls against {threat:.1} threat"))
            }
            (ModifierTarget::AttacksAgainst, ModifierChange::Disadvantage, false) => {
                let d = attacks();
                term(Value { survival: d * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS, ..Default::default() }, format!("disadvantage on attacks against {d:.1} attack damage"))
            }
            (ModifierTarget::ExtraDamage { dice, damage_type, from: RiderFrom::Source, attack }, _, true) => {
                let (per_round, hits) = self.mark_per_round(actor, bearer, dice, *damage_type, *attack)?;
                term(Value { damage: per_round, ..Default::default() }, format!("mark of {dice} {damage_type:?} on {hits:.1} expected hits a round"))
            }
            (ModifierTarget::ExtraAction { only }, _, false) => {
                Some(Term { value: Value { damage: self.extra_action_value(bearer, only), ..Default::default() }, extra_action: true, note: None })
            }
            _ => None,
        }
    }

    /// The timed modifiers among an attack's `on_hit` or a save's `on_failure` that land on the
    /// target, valued there through `bearer_value` (ADR 0012). The caller scales them by the hit
    /// or failure chance. Nothing past the depth or threat-nesting limit conditions use.
    fn rider_value(&self, actor: &Combatant, riders: &[Effect], target: &Combatant, depth: u8) -> Value {
        let modifiers: Vec<&TimedModifier> = riders
            .iter()
            .filter_map(|e| match e {
                Effect::TimedModifier(m) if m.bearer == ModifierBearer::Target => Some(m),
                _ => None,
            })
            .collect();
        if modifiers.is_empty() || depth > 3 {
            return Value::default();
        }
        let value = self.nested(|| self.bearer_value(&BuffOutlook::new(actor), target, modifiers.into_iter()));
        Value { damage: value.damage, control: value.control, survival: value.survival, heal: 0.0 }
    }

    /// The bearer's best expected damage from one action its extra action allows, against its
    /// top-priority opponent, capped at that opponent's hit points; 0 when it can't act now,
    /// as in Haste's lethargy.
    fn extra_action_value(&self, bearer: &Combatant, only: &[ExtraActionUse]) -> f64 {
        if !can_act(bearer) {
            return 0.0;
        }
        let Some(block) = self.block(bearer) else { return 0.0 };
        let Some(target) = self.ranked_opponents(bearer, None).into_iter().next() else { return 0.0 };
        block
            .actions
            .iter()
            .filter(|a| !a.effects.is_empty() && engine::extra_action_allows(only, a) && engine::ability_ready(self.state, &bearer.id, a))
            .map(|a| self.ability_value(bearer, block, a, target, 0, Footing::default()).0.damage.min(hit_points(target)))
            .fold(0.0, f64::max)
    }

    /// What a mark of `dice` adds per round when `actor` attacks `target` with its best Action
    /// (ADR 0031): the rider's average after the target's resistance, crit-weighted, times the
    /// expected hits per round. `None` when `target` isn't the opponent that Action goes at, or
    /// the Action lands no matching hit. The second number is the expected matching hits.
    fn mark_per_round(&self, actor: &Combatant, target: &Combatant, dice: &str, damage_type: crate::stat_block::DamageType, filter: AttackFilter) -> Option<(f64, f64)> {
        let block = self.block(actor)?;
        let target_block = self.block(target)?;
        if self.ranked_opponents(actor, None).first().map(|t| t.id.as_str()) != Some(target.id.as_str()) {
            return None;
        }
        let best = block
            .actions
            .iter()
            .filter(|a| !a.effects.is_empty() && engine::ability_ready(self.state, &actor.id, a))
            .map(|a| (self.ability_value(actor, block, a, target, 0, Footing::default()).0.damage.min(hit_points(target)), a))
            .fold(None, |best: Option<(f64, &AbilityEntry)>, c| if best.map_or(true, |b| c.0 > b.0 + 1e-9) { Some(c) } else { best })?
            .1;
        let average = adjusted(target_block, damage_type, dice_average(dice));
        let kind = Rolls::Rider { filter, average, by_spell: false };
        let per_round = self.roll_value(actor, block, &best.effects, target, kind, 0).0;
        let hits = if average > 0.0 { per_round / average } else { 0.0 };
        (per_round > 0.0).then_some((per_round, hits))
    }

    fn heal_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>) -> Option<Plan> {
        let amount = self.heal_amount(block, &ability.effects);
        if amount <= 0.0 {
            return None;
        }
        let self_only = !self.heals_others(block, &ability.effects);
        let barred = self.type_barred(block, ability);
        let healer = !self_only && self.is_healer(block);
        let enemies_left = self.opponents(actor).any(|o| o.end_state == EndState::Active);
        if !enemies_left {
            return None;
        }
        let downed: Vec<&Combatant> = self
            .allies(actor)
            .filter(|a| (a.end_state == EndState::Unconscious || a.end_state == EndState::Stable) && !barred(a))
            .collect();
        let w = &self.constants.weights;
        let cap = fill_cap(block, &self.book, ability);
        let spill = |taken: &[String], room: usize| -> Vec<(f64, &'a Combatant)> {
            let mut rows: Vec<(f64, &'a Combatant)> = self
                .allies(actor)
                .filter(|a| a.end_state == EndState::Active && (!self_only || a.id == actor.id) && !taken.contains(&a.id) && !barred(a))
                .map(|a| (amount.min(f64::from(a.max_hp - a.hp)), a))
                .filter(|(restored, _)| *restored > 0.0)
                .collect();
            rows.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.id.cmp(&y.1.id)));
            rows.truncate(room);
            rows
        };
        if healer {
            let mut revivable: Vec<(f64, &Combatant)> = downed.iter().map(|a| (self.revived_threat(a), *a)).filter(|(t, _)| *t > 0.0).collect();
            revivable.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.id.cmp(&y.1.id)));
            revivable.truncate(cap);
            if let Some(&(contribution, ally)) = revivable.first() {
                let mut targets: Vec<String> = revivable.iter().map(|(_, a)| a.id.clone()).collect();
                let mut survival: f64 = revivable.iter().map(|(t, _)| 2.0 * t).sum();
                let revived = targets.len();
                for (restored, a) in spill(&targets, cap - revived) {
                    targets.push(a.id.clone());
                    survival += restored;
                }
                let mut reason = format!("revives downed {} (expected {:.1} per round over two rounds)", ally.id, contribution);
                if cap > 1 {
                    reason = format!("{}: {reason}, {revived} revived", fill_note(&ability.id, &targets, cap));
                }
                return Some(Plan {
                    actor_id: actor.id.clone(),
                    section,
                    action_id: ability.id.clone(),
                    targets,
                    movement: vec![],
                    picks: vec![],
                    expected_damage: 0.0,
                    control: 0.0,
                    survival,
                    score: w.survival * survival,
                    reason,
                    resource,
                    area: None,
                    disengage: None,
                });
            }
        }
        let mut best: Option<(f64, &Combatant)> = None;
        for ally in self.allies(actor).filter(|a| a.end_state == EndState::Active && (!self_only || a.id == actor.id) && !barred(a)) {
            if hp_fraction(ally) >= self.constants.heal_threshold {
                continue;
            }
            let likely_downed = self.incoming(ally) >= f64::from(ally.hp + ally.temp_hp);
            if !likely_downed {
                continue;
            }
            let restored = amount.min(f64::from(ally.max_hp - ally.hp));
            if best.map_or(true, |(b, c)| restored > b || (restored == b && ally.id < c.id)) {
                best = Some((restored, ally));
            }
        }
        let (restored, ally) = best?;
        let mut targets = vec![ally.id.clone()];
        let mut survival = restored;
        for (more, a) in spill(&targets, cap.saturating_sub(1)) {
            targets.push(a.id.clone());
            survival += more;
        }
        let mut reason = format!("heals {} below {:.0}% HP and likely downed before its next turn, restoring {restored:.1}", ally.id, self.constants.heal_threshold * 100.0);
        if cap > 1 {
            reason = format!("{}: {reason}", fill_note(&ability.id, &targets, cap));
        }
        Some(Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: vec![],
            picks: vec![],
            expected_damage: 0.0,
            control: 0.0,
            survival,
            score: w.survival * survival,
            reason,
            resource,
            area: None,
            disengage: None,
        })
    }

    /// Threat a downed ally would carry once back up, measured as if it could act.
    fn revived_threat(&self, ally: &Combatant) -> f64 {
        let mut up = ally.clone();
        up.end_state = EndState::Active;
        up.hp = up.hp.max(1);
        self.threat(&up)
    }

    fn heal_amount(&self, block: &StatBlock, effects: &[Effect]) -> f64 {
        effects
            .iter()
            .map(|e| match e {
                Effect::Heal(h) => h.dice.as_deref().map_or(0.0, dice_average) + f64::from(h.modifier),
                Effect::Cast(cast) => engine::bound_cast_effects(block, &self.book, cast).map_or(0.0, |(fx, _)| self.heal_amount(block, &fx)),
                Effect::Area(area) => self.heal_amount(block, std::slice::from_ref(&*area.effect)),
                _ => 0.0,
            })
            .sum()
    }

    #[allow(clippy::too_many_arguments)]
    fn area_plan(
        &self,
        actor: &Combatant,
        block: &StatBlock,
        ability: &AbilityEntry,
        section: Section,
        resource: Option<String>,
        area: &Area,
        effect: &Effect,
        from_prose: bool,
    ) -> Option<Plan> {
        let class = area_class(area);
        let counts = &self.constants.area_counts;
        let count = match class {
            AreaClass::Small => counts.small,
            AreaClass::Medium => counts.medium,
            AreaClass::Large => counts.large,
        } as usize;
        let per_target = |t: &Combatant| {
            let mut v = self.effect_value(actor, block, effect, t, 0, Footing::default()).0;
            for e in &ability.effects {
                if let Effect::Cast(c) = e {
                    v.add(self.delayed_value(actor, block, c, t, 0, Footing::default()));
                }
            }
            v.damage = v.damage.min(hit_points(t));
            v
        };
        let immediate = |t: &Combatant| per_target(t).damage;
        let barred = self.type_barred(block, ability);
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        ranked.retain(|t| !barred(t));
        if ranked.is_empty() {
            return None;
        }
        let enemies: Vec<&Combatant> = ranked.iter().take(count).copied().collect();
        let caught_allies: Vec<&Combatant> = if class == AreaClass::Small {
            vec![]
        } else {
            self.allies(actor)
                .filter(|a| a.id != actor.id && a.end_state == EndState::Active && !barred(a))
                .filter(|a| enemies.iter().any(|e| self.band(a, e) == RangeBand::Engaged))
                .take(count.saturating_sub(enemies.len()).max(if enemies.len() > 1 { 1 } else { 0 }))
                .collect()
        };
        let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
            acc.add(per_target(t));
            acc
        });
        let full = sum(&enemies);
        let harm = sum(&caught_allies);
        let full_net = full.damage + full.control - harm.damage - harm.control;
        let tight = per_target(ranked[0]);
        let tight_net = tight.damage + tight.control;
        let wasted = count.saturating_sub(enemies.len() + caught_allies.len());
        let (value, harm_damage, targets, area_note) = if tight_net > full_net && !caught_allies.is_empty() {
            (tight, 0.0, vec![ranked[0].id.clone()], format!("{} area placed on {} alone to spare allies (1 target assumed)", class_word(class), ranked[0].id))
        } else {
            let mut ids: Vec<String> = enemies.iter().map(|c| c.id.clone()).collect();
            ids.extend(caught_allies.iter().map(|c| c.id.clone()));
            let note = format!(
                "{} area, {count} targets assumed ({} opponents, {} allies, {wasted} wasted)",
                class_word(class),
                enemies.len(),
                caught_allies.len()
            );
            (full, harm.damage + harm.control, ids, note)
        };
        let area_note = if from_prose { format!("{area_note}; shape read from the ability text") } else { area_note };
        let w = &self.constants.weights;
        let survival = -harm_damage;
        let score = w.expected_damage * value.damage + w.control * value.control + w.survival * survival
            - w.resource_cost * if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        Some(Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: vec![],
            picks: vec![],
            expected_damage: value.damage,
            control: value.control,
            survival,
            score,
            reason: format!("area effect, expected damage {:.1}, control {:.1}, ally harm {harm_damage:.1}", value.damage, value.control),
            resource,
            area: Some(area_note),
            disengage: None,
        })
    }

    fn ability_value(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let mut total = Value::default();
        let mut picks = Vec::new();
        for effect in &ability.effects {
            let (v, p) = self.effect_value(actor, block, effect, target, depth, footing);
            total.add(v);
            picks.extend(p);
        }
        (total, picks)
    }

    fn action_value(&self, actor: &Combatant, block: &StatBlock, action_id: &str, target: &Combatant, depth: u8, footing: Footing) -> Value {
        if depth > 4 {
            return Value::default();
        }
        block
            .actions
            .iter()
            .find(|a| a.id == action_id)
            .map(|a| self.ability_value(actor, block, a, target, depth + 1, footing).0)
            .unwrap_or_default()
    }

    fn effect_value(&self, actor: &Combatant, block: &StatBlock, effect: &Effect, target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let Some(target_block) = self.block(target) else { return (Value::default(), vec![]) };
        let value = match effect {
            Effect::Attack(attack) => {
                let (p_hit, p_crit) = self.hit_chance(actor, target, target_block, attack, footing);
                let mut dmg = 0.0;
                let mut crit_dice = 0.0;
                for d in attack.damage.iter().filter(|d| damage_applies(target, &actor.id, d)) {
                    dmg += adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier));
                    crit_dice += adjusted(target_block, d.damage_type, dice_average(&d.dice));
                }
                let mut v = Value { damage: p_hit * dmg + p_crit * crit_dice, ..Default::default() };
                for on_hit in &attack.on_hit {
                    v.add(self.effect_value(actor, block, on_hit, target, depth + 1, footing).0.scaled(p_hit));
                }
                v.add(self.rider_value(actor, &attack.on_hit, target, depth + 1).scaled(p_hit));
                v
            }
            Effect::SavingThrow(save) if !save.reaches(&target_block.creature_type) => Value::default(),
            Effect::SavingThrow(save) => {
                let p_success = self.save_success(target, save.ability, save.dc);
                let p_fail = 1.0 - p_success;
                let dmg: f64 = save
                    .damage
                    .iter()
                    .filter(|d| damage_applies(target, &actor.id, d))
                    .map(|d| adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier)))
                    .sum();
                let on_success = if save.no_damage_on_success { 0.0 } else if save.half_on_success { 0.5 } else { 1.0 };
                let mut v = Value { damage: dmg * (p_fail + p_success * on_success), ..Default::default() };
                for fail in &save.on_failure {
                    v.add(self.effect_value(actor, block, fail, target, depth + 1, footing).0.scaled(p_fail));
                }
                v.add(self.rider_value(actor, &save.on_failure, target, depth + 1).scaled(p_fail));
                v.damage += self.repeat_damage_value(actor, target, target_block, save) * p_fail;
                v
            }
            Effect::Damage(d) => {
                let amount = if damage_applies(target, &actor.id, d) {
                    adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier))
                } else {
                    0.0
                };
                Value { damage: amount, ..Default::default() }
            }
            Effect::Condition(c) => {
                let immune = target_block.condition_immunities.contains(&c.condition);
                let has = target.conditions.iter().any(|x| x.condition == c.condition);
                let factor = if immune || has || depth > 3 { 0.0 } else { condition_factor(c.condition) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::Heal(h) => Value { heal: h.dice.as_deref().map_or(0.0, dice_average) + f64::from(h.modifier), ..Default::default() },
            Effect::MoveThenAttack(m) => self.action_value(actor, block, &m.attack_id, target, depth, footing),
            Effect::UseAction(u) => self.action_value(actor, block, &u.action_id, target, depth, footing),
            Effect::Cast(cast) => match engine::bound_cast_effects(block, &self.book, cast) {
                Some((effects, _)) if depth < 4 => {
                    let mut v = self.delayed_value(actor, block, cast, target, depth + 1, footing);
                    for e in &effects {
                        v.add(self.effect_value(actor, block, e, target, depth + 1, footing).0);
                    }
                    v
                }
                _ => Value::default(),
            },
            Effect::Area(area) => self.effect_value(actor, block, &area.effect, target, depth + 1, footing).0,
            // A zone cast is planned by `zone_plan`; read inside another effect it is no value.
            Effect::Zone(_) => Value::default(),
            Effect::Multiattack(multi) => return self.multiattack_value(actor, block, &multi.steps, target, depth, footing),
            Effect::ForcedMove(m) => {
                let factor = if depth > 3 { 0.0 } else { self.forced_move_factor(target, target_block, m) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::Teleport(teleport) if teleport.subject == TeleportSubject::Actor => Value { survival: self.teleport_value(actor, footing), ..Default::default() },
            Effect::Teleport(_) => {
                let factor = if depth > 3 { 0.0 } else { self.target_teleport_factor(target, target_block) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::TempHp(_) | Effect::TimedModifier(_) | Effect::RollModifier(_) | Effect::NoProvoke | Effect::SeeInvisible | Effect::Disengage | Effect::CounterSpell(_) | Effect::BreakConcentration | Effect::Summon(_) => Value::default(),
        };
        (value, vec![])
    }

    /// What a failed save's `repeat_damage` adds if the target fails: its average damage times
    /// `Σ_{k=1..H} p^k` over the buff horizon `H`, `p` being the chance a repeat save fails and, for a
    /// concentration-tied repeat save, the actor keeps concentration (ADR 0032). 0 without `repeat_saves`.
    fn repeat_damage_value(&self, actor: &Combatant, target: &Combatant, target_block: &StatBlock, save: &crate::effect::SavingThrow) -> f64 {
        if !self.state.settings.repeat_saves || save.repeat_damage.is_empty() {
            return 0.0;
        }
        let each: f64 = save
            .repeat_damage
            .iter()
            .filter(|d| damage_applies(target, &actor.id, d))
            .map(|d| adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier)))
            .sum();
        let ability = save.repeat_group().map_or(save.ability, |(ability, _)| ability);
        let tied = save.on_failure.iter().any(|e| {
            let duration = match e {
                Effect::Condition(c) => &c.duration,
                Effect::TimedModifier(m) => &m.duration,
                _ => return false,
            };
            matches!(duration, Duration::UntilSave { concentration: true, .. })
        });
        let keep = if tied { self.concentration_keep(actor) } else { 1.0 };
        let p = (1.0 - self.save_success(target, ability, save.dc)) * keep;
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        each * weighted_rounds(h, p, false)
    }

    /// The chances `attack` by `actor` hits `target` and crits it.
    fn hit_chance(&self, actor: &Combatant, target: &Combatant, target_block: &StatBlock, attack: &crate::effect::Attack, footing: Footing) -> (f64, f64) {
        let ac = target_block.armor_class.first().map_or(10, |a| a.value);
        let within = match footing.moves {
            Moves::Stays => Within::Held,
            Moves::In => Within::HeldAnd(&target.id),
            Moves::Out => Within::Nobody,
        };
        let disposition = engine::disposition_with(self.state, actor, target, attack, within);
        let bonus = engine::mean_attack_bonus(self.state, actor);
        let base = ((f64::from(21 - (ac - attack.modifier)) + bonus) / 20.0).clamp(0.05, 0.95);
        match disposition {
            RollDisposition::Advantage => (1.0 - (1.0 - base).powi(2), 1.0 - 0.95f64.powi(2)),
            RollDisposition::Disadvantage => (base * base, 0.0025),
            RollDisposition::Normal => (base, 0.05),
        }
    }

    /// What a cast's delayed effects add against `target`: each one's value times the chance its
    /// trigger is met. A delayed area counts everyone it would reach, the caster's own side against it.
    fn delayed_value(&self, actor: &Combatant, block: &StatBlock, cast: &crate::effect::Cast, target: &Combatant, depth: u8, footing: Footing) -> Value {
        let mut total = Value::default();
        if !self.state.settings.delayed_effects || depth > 4 {
            return total;
        }
        let delayed = engine::bound_cast_delayed(block, &self.book, cast);
        if delayed.is_empty() {
            return total;
        }
        let Some((effects, _)) = engine::bound_cast_effects(block, &self.book, cast) else { return total };
        for entry in &delayed {
            let source = effects.get(entry.effect_index).map(|e| match e {
                Effect::Area(area) => &*area.effect,
                other => other,
            });
            let chance = match (entry.trigger, source) {
                (Some(DelayTrigger::Always), _) => 1.0,
                (Some(DelayTrigger::Hit), Some(Effect::Attack(attack))) => {
                    self.block(target).map_or(0.0, |b| self.hit_chance(actor, target, b, attack, footing).0)
                }
                (Some(DelayTrigger::FailedSave), Some(Effect::SavingThrow(save))) => 1.0 - self.save_success(target, save.ability, save.dc),
                _ => 0.0,
            };
            let value = match &entry.effect {
                Effect::Area(area) => {
                    let mut sum = self.effect_value(actor, block, &area.effect, target, depth + 1, footing).0;
                    let near = self.state.combatants.iter().filter(|c| {
                        c.id != target.id && c.end_state == EndState::Active && (c.engagement.contains(&target.id) || target.engagement.contains(&c.id))
                    });
                    for other in near {
                        let sign = if other.side_id == actor.side_id { -1.0 } else { 1.0 };
                        sum.add(self.effect_value(actor, block, &area.effect, other, depth + 1, footing).0.scaled(sign));
                    }
                    sum
                }
                other => self.effect_value(actor, block, other, target, depth + 1, footing).0,
            };
            total.add(value.scaled(chance));
        }
        total
    }

    /// The chance `saver` succeeds on a save of `ability` against `dc`, from every source the engine
    /// reads: the stat block's save, timed save bonuses, Advantage and Disadvantage, and the
    /// automatic Strength and Dexterity failures. A save has no natural 1 or 20 rule.
    fn save_success(&self, saver: &Combatant, ability: crate::stat_block::Ability, dc: i32) -> f64 {
        if engine::automatic_save_failure(saver, ability).is_some() {
            return 0.0;
        }
        let Some(block) = self.block(saver) else { return 0.0 };
        let modifier = block.saving_throws.get(&ability).copied().unwrap_or_else(|| block.ability_scores.modifier(ability));
        let bonus = engine::mean_save_bonus(self.state, saver, ability);
        let p = ((f64::from(21 - (dc - modifier)) + bonus) / 20.0).clamp(0.0, 1.0);
        match engine::save_disposition(self.state, saver, ability) {
            RollDisposition::Advantage => 1.0 - (1.0 - p).powi(2),
            RollDisposition::Disadvantage => p * p,
            RollDisposition::Normal => p,
        }
    }

    /// A teleport's value (ADR 0012): the Opportunity Attacks the actor avoids by teleporting
    /// rather than walking out of the engagements the plan leaves it in, priced by the step-out
    /// penalty, and no more than a ready Disengage would cost. Nothing when the plan already
    /// stepped out or nothing is engaged.
    fn teleport_value(&self, actor: &Combatant, footing: Footing) -> f64 {
        if footing.moves == Moves::Out {
            return 0.0;
        }
        let engaged: Vec<&Combatant> = self
            .opponents(actor)
            .filter(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Engaged)
            .collect();
        if engaged.is_empty() {
            return 0.0;
        }
        let avoided = self.step_out_penalty(actor, &engaged);
        let w = &self.constants.weights;
        match self.disengage_option(actor) {
            Some((_, cost)) if w.survival > 0.0 => avoided.min(cost / w.survival),
            _ => avoided,
        }
    }

    /// Share of the target's threat a push denies (ADR 0012): 1.0 for a push of 35 feet or more
    /// to Far on a target slower than 35 feet, 0.25 for a push of 5 feet or more, and 0 for a
    /// pull or a target with any attack that doesn't need engagement.
    fn forced_move_factor(&self, target: &Combatant, target_block: &StatBlock, m: &crate::effect::ForcedMove) -> f64 {
        if m.direction.eq_ignore_ascii_case("pull") || m.feet < 5 || !melee_only(target_block, &self.book) {
            return 0.0;
        }
        if m.feet >= 35 && engine::walk_speed(self.state, target) < 35 {
            1.0
        } else {
            SHORT_DISPLACEMENT_SHARE
        }
    }

    fn target_teleport_factor(&self, target: &Combatant, target_block: &StatBlock) -> f64 {
        let engaged = !target.engagement.is_empty() || self.state.combatants.iter().any(|c| c.engagement.contains(&target.id));
        if engaged && melee_only(target_block, &self.book) {
            SHORT_DISPLACEMENT_SHARE
        } else {
            0.0
        }
    }

    /// Value of a multiattack and the picks that reach it: the best `pick`
    /// options of each `Choice` and the best set of each `Alternatives`.
    fn multiattack_value(&self, actor: &Combatant, block: &StatBlock, steps: &[MultiattackStep], target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let mut total = Value::default();
        let mut picks = Vec::new();
        let slot = |action_id: &str, cast: Option<&crate::effect::Cast>| match cast {
            Some(c) => self.effect_value(actor, block, &Effect::Cast(c.clone()), target, depth + 1, footing).0,
            None => self.action_value(actor, block, action_id, target, depth, footing),
        };
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, count, cast } => {
                    total.add(slot(action_id, cast.as_ref()).scaled(f64::from(*count)));
                }
                MultiattackStep::Choice { options, pick } => {
                    let mut scored: Vec<(f64, usize, Value)> = options
                        .iter()
                        .enumerate()
                        .map(|(i, o)| {
                            let v = slot(&o.action_id, o.cast.as_ref()).scaled(f64::from(o.count));
                            (v.worth(), i, v)
                        })
                        .collect();
                    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                    let mut chosen: Vec<usize> = Vec::new();
                    for (_, i, v) in scored.into_iter().take(*pick as usize) {
                        total.add(v);
                        chosen.push(i);
                    }
                    chosen.sort_unstable();
                    picks.push(chosen);
                }
                MultiattackStep::Alternatives { sets } => {
                    let mut best: Option<(f64, usize, Value, Vec<Vec<usize>>)> = None;
                    for (i, set) in sets.iter().enumerate() {
                        let (v, p) = self.multiattack_value(actor, block, set, target, depth, footing);
                        let s = v.worth();
                        if best.as_ref().map_or(true, |b| s > b.0 + 1e-9) {
                            best = Some((s, i, v, p));
                        }
                    }
                    if let Some((_, i, v, p)) = best {
                        total.add(v);
                        picks.push(vec![i]);
                        picks.extend(p);
                    }
                }
            }
        }
        (total, picks)
    }

    fn nested<T: Default>(&self, f: impl FnOnce() -> T) -> T {
        let open = self.threat_nesting.get();
        if open >= MAX_THREAT_NESTING {
            return T::default();
        }
        self.threat_nesting.set(open + 1);
        let value = f();
        self.threat_nesting.set(open);
        value
    }

    fn step_out_penalty(&self, mover: &Combatant, reactors: &[&Combatant]) -> f64 {
        self.nested(|| {
            reactors
                .iter()
                .filter(|r| engine::opportunity_eligible(self.state, &r.id, &mover.id))
                .filter_map(|r| self.opportunity_decision(r, mover).taken())
                .sum()
        })
    }

    fn opportunity_decision(&self, reactor: &Combatant, mover: &Combatant) -> OpportunityDecision {
        let pick = self.opportunity_value(reactor, mover);
        let reserve = self.reaction_reserve(reactor);
        OpportunityDecision { pick, reserve }
    }

    fn opportunity_value(&self, reactor: &Combatant, mover: &Combatant) -> Option<OpportunityPick> {
        self.nested(|| {
            let block = self.block(reactor)?;
            let mut best: Option<(f64, usize, &AbilityEntry)> = None;
            for attack in engine::opportunity_attack_candidates(block) {
                let damage = self.ability_value(reactor, block, attack, mover, 0, Footing::default()).0.damage;
                let order = block.actions.iter().position(|a| a.id == attack.id).unwrap_or(usize::MAX);
                let better = best.map_or(true, |(d, o, _)| damage > d + 1e-9 || ((damage - d).abs() <= 1e-9 && order < o));
                if better {
                    best = Some((damage, order, attack));
                }
            }
            let (damage, _, attack) = best?;
            let drops = damage >= hit_points(mover);
            let value = damage.min(hit_points(mover)) + if drops { self.threat(mover) } else { 0.0 };
            Some(OpportunityPick { attack_id: attack.id.clone(), value, drops })
        })
    }

    fn reaction_reserve(&self, reactor: &Combatant) -> f64 {
        self.nested(|| {
            let Some(block) = self.block(reactor) else { return 0.0 };
            block
                .reactions
                .iter()
                .filter_map(|r| match r.trigger {
                    Some(ReactionTrigger::HitByAttackRoll { attack }) => Some((r, attack)),
                    _ => None,
                })
                .filter(|(r, _)| engine::ability_ready(self.state, &reactor.id, r))
                .map(|(r, filter)| {
                    let n = ac_bonus(block, &self.book, r);
                    if n <= 0 {
                        return 0.0;
                    }
                    let (d, h) = self.incoming_rolls(reactor, Rolls::Attacks(filter));
                    (AC_POINT_VALUE * f64::from(n) * d).min(h)
                })
                .fold(0.0, f64::max)
        })
    }

    /// Expected damage `reactor`'s opponents deal it through the rolls `kind` selects, each
    /// opponent using its best ready action for them, and the largest average attack hit among them.
    fn incoming_rolls(&self, reactor: &Combatant, kind: Rolls) -> (f64, f64) {
        let mut expected = 0.0;
        let mut largest: f64 = 0.0;
        for foe in self.opponents(reactor).filter(|o| can_act(o)) {
            let Some(block) = self.block(foe) else { continue };
            let best = block
                .actions
                .iter()
                .filter(|a| !a.effects.is_empty() && engine::ability_ready(self.state, &foe.id, a))
                .map(|a| self.roll_value(foe, block, &a.effects, reactor, kind, 0))
                .fold((0.0, 0.0), |b, v| if v.0 > b.0 + 1e-9 { v } else { b });
            expected += best.0;
            largest = largest.max(best.1);
        }
        (expected, largest)
    }

    fn roll_value(&self, actor: &Combatant, block: &StatBlock, effects: &[Effect], target: &Combatant, kind: Rolls, depth: u8) -> (f64, f64) {
        if depth > 4 {
            return (0.0, 0.0);
        }
        let nested = |id: &str| {
            block
                .actions
                .iter()
                .find(|a| a.id == id)
                .map_or((0.0, 0.0), |a| self.roll_value(actor, block, &a.effects, target, kind, depth + 1))
        };
        let mut total = (0.0, 0.0f64);
        let mut add = |v: (f64, f64), count: f64| {
            total.0 += v.0 * count;
            total.1 = total.1.max(v.1);
        };
        for effect in effects {
            match effect {
                Effect::Attack(a) if matches!(kind, Rolls::Attacks(filter) if filter.matches(a)) => {
                    let expected = self.effect_value(actor, block, effect, target, depth, Footing::default()).0.damage;
                    add((expected, self.hit_average(actor, a, target)), 1.0);
                }
                Effect::Attack(a) if matches!(kind, Rolls::Rider { filter, by_spell, .. } if filter.matches_roll(a, by_spell, a.reach.is_some())) => {
                    let (Rolls::Rider { average, .. }, Some(target_block)) = (kind, self.block(target)) else { continue };
                    let (p_hit, p_crit) = self.hit_chance(actor, target, target_block, a, Footing::default());
                    add(((p_hit + p_crit) * average, 0.0), 1.0);
                }
                Effect::SavingThrow(save) if matches!(kind, Rolls::Saves(ability) if ability.map_or(true, |a| a == save.ability)) => {
                    add((self.effect_value(actor, block, effect, target, depth, Footing::default()).0.damage, 0.0), 1.0);
                }
                Effect::Area(area) if matches!(kind, Rolls::Saves(_) | Rolls::AreaSaves) => {
                    let inner = if matches!(kind, Rolls::AreaSaves) { Rolls::Saves(None) } else { kind };
                    add(self.roll_value(actor, block, std::slice::from_ref(&*area.effect), target, inner, depth + 1), 1.0);
                }
                Effect::UseAction(u) => add(nested(&u.action_id), 1.0),
                Effect::MoveThenAttack(m) => add(nested(&m.attack_id), 1.0),
                Effect::Cast(c) => {
                    if let Some((fx, _)) = engine::bound_cast_effects(block, &self.book, c) {
                        let inside = match kind {
                            Rolls::Rider { filter, average, .. } => Rolls::Rider { filter, average, by_spell: true },
                            other => other,
                        };
                        add(self.roll_value(actor, block, &fx, target, inside, depth + 1), 1.0);
                    }
                }
                Effect::Multiattack(m) => {
                    for step in &m.steps {
                        add(self.multiattack_step_rolls(actor, block, step, target, kind, depth + 1), 1.0);
                    }
                }
                _ => {}
            }
        }
        total
    }

    fn multiattack_step_rolls(&self, actor: &Combatant, block: &StatBlock, step: &MultiattackStep, target: &Combatant, kind: Rolls, depth: u8) -> (f64, f64) {
        let slot = |action_id: &str, cast: Option<&crate::effect::Cast>| match cast {
            Some(c) => self.roll_value(actor, block, &[Effect::Cast(c.clone())], target, kind, depth),
            None => self.roll_value(actor, block, &[Effect::UseAction(crate::effect::UseAction { action_id: action_id.into() })], target, kind, depth),
        };
        match step {
            MultiattackStep::Action { action_id, count, cast } => {
                let v = slot(action_id, cast.as_ref());
                (v.0 * f64::from(*count), v.1)
            }
            MultiattackStep::Choice { options, pick } => {
                let mut scored: Vec<(usize, (f64, f64))> = options
                    .iter()
                    .enumerate()
                    .map(|(i, o)| {
                        let v = slot(&o.action_id, o.cast.as_ref());
                        (i, (v.0 * f64::from(o.count), v.1))
                    })
                    .collect();
                scored.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0).then(a.0.cmp(&b.0)));
                scored.into_iter().take(*pick as usize).fold((0.0, 0.0), |acc, (_, v)| (acc.0 + v.0, acc.1.max(v.1)))
            }
            MultiattackStep::Alternatives { sets } => sets
                .iter()
                .map(|set| {
                    set.iter()
                        .map(|s| self.multiattack_step_rolls(actor, block, s, target, kind, depth + 1))
                        .fold((0.0, 0.0), |acc, v| (acc.0 + v.0, f64::max(acc.1, v.1)))
                })
                .fold((0.0, 0.0), |b, v| if v.0 > b.0 + 1e-9 { v } else { b }),
        }
    }

    fn hit_average(&self, actor: &Combatant, attack: &crate::effect::Attack, target: &Combatant) -> f64 {
        let Some(target_block) = self.block(target) else { return 0.0 };
        attack
            .damage
            .iter()
            .filter(|d| damage_applies(target, &actor.id, d))
            .map(|d| adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier)))
            .sum()
    }

    fn decide_hit(&self, window: &ReactionWindow, total: i32, ac: i32, critical: bool) -> (ReactionAnswer, String) {
        let reactor = &window.reactor_id;
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor}: holds its reaction ({why})"));
        let Some(block) = self.combatant(reactor).and_then(|c| self.block(c)) else { return hold("no stat block".into()) };
        let offered: Vec<(usize, &AbilityEntry, i32)> = window
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| block.reactions.iter().find(|r| r.id == o.id).map(|r| (i, r, ac_bonus(block, &self.book, r))))
            .collect();
        if critical {
            return hold(format!("{total} is a critical hit, which no reaction turns into a miss"));
        }
        let cheapest = offered
            .iter()
            .filter(|(_, _, n)| *n > 0 && total < ac + n)
            .min_by_key(|(i, r, _)| (u8::from(is_limited(block, &self.book, r)), slot_level(block, &self.book, r), *i));
        if let Some((_, r, n)) = cheapest {
            return (ReactionAnswer::Take(r.id.clone()), format!("{reactor}: {} ({total} vs AC {ac}+{n} turns the hit into a miss)", r.name));
        }
        match offered.iter().map(|(_, _, n)| *n).max().filter(|n| *n > 0) {
            Some(n) => hold(format!("{total} vs AC {ac}+{n} still hits")),
            None => hold("no reaction offered raises AC".into()),
        }
    }

    fn decide_opportunity(&self, window: &ReactionWindow, mover_id: &str) -> (ReactionAnswer, String) {
        let reactor_id = &window.reactor_id;
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor_id}: holds its reaction against {mover_id} ({why})"));
        let (Some(reactor), Some(mover)) = (self.combatant(reactor_id), self.combatant(mover_id)) else {
            return hold("no such combatant".into());
        };
        let decision = self.opportunity_decision(reactor, mover);
        let Some(pick) = decision.pick.as_ref().filter(|p| window.option(&p.attack_id).is_some()) else {
            return hold("no at-will melee attack".into());
        };
        let drops = if pick.drops { ", likely drops it" } else { "" };
        if decision.taken().is_some() {
            let line = format!(
                "{reactor_id}: Opportunity Attack on {mover_id} ({}, expected {:.1} > reserve {:.1}{drops})",
                pick.attack_id, pick.value, decision.reserve
            );
            return (ReactionAnswer::Take(pick.attack_id.clone()), line);
        }
        hold(format!("{}, expected {:.1} <= reserve {:.1}{drops}", pick.attack_id, pick.value, decision.reserve))
    }

    /// ADR 0019: counter when the chance the counter lands times the cast's value beats the
    /// reaction reserve plus the counter's resource cost, and never a cast worth nothing. The
    /// costs are not weighted: the reaction and the use are spent whether or not it lands. The
    /// cheapest offered reaction is used.
    fn decide_counter(&self, window: &ReactionWindow, caster_id: &str, spell_id: &str, level: u8, target_ids: &[String], origin: Option<&str>) -> (ReactionAnswer, String) {
        let reactor_id = &window.reactor_id;
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor_id}: holds its reaction against {caster_id}'s {spell_id} ({why})"));
        let (Some(reactor), Some(caster)) = (self.combatant(reactor_id), self.combatant(caster_id)) else {
            return hold("no such combatant".into());
        };
        let Some(block) = self.block(reactor) else { return hold("no stat block".into()) };
        let offered: Vec<(usize, &AbilityEntry)> = window
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| block.reactions.iter().find(|r| r.id == o.id).map(|r| (i, r)))
            .collect();
        if offered.is_empty() {
            return hold("no reaction offered".into());
        }
        let legal: Vec<(usize, &AbilityEntry)> =
            offered.into_iter().filter(|(_, r)| engine::reaction_refusal(self.state, reactor_id, r, std::slice::from_ref(&caster.id)).is_ok()).collect();
        if legal.is_empty() {
            return hold("no offered reaction the engine would resolve".into());
        }
        let (value, redo) = self.cast_value(caster, spell_id, level, target_ids, origin);
        let riders: Vec<(usize, &AbilityEntry, f64)> = legal.into_iter().map(|(i, r)| (i, r, self.reaction_effects_value(reactor, block, r, caster))).collect();
        if value <= 0.0 && riders.iter().all(|(_, _, e)| *e <= 0.0) {
            return hold("no damage, healing, control or buff to deny".into());
        }
        let spell_id = &format!("{spell_id}{}", if redo { " revive 1 round" } else { "" });
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor_id}: holds its reaction against {caster_id}'s {spell_id} ({why})"));
        let reserve = self.reaction_reserve(reactor);
        let priced = riders.into_iter().map(|(i, r, effects)| {
            let cost = if is_limited(block, &self.book, r) { self.constants.weights.resource_cost } else { 0.0 };
            let use_cost = if self.counter_spends_scarce_use(reactor, caster, block, r) { reserve } else { 0.0 };
            let chance = self.counter_chance(block, r, caster);
            let expected = chance * value.max(0.0) + effects;
            let key = (u8::from(is_limited(block, &self.book, r)), slot_level(block, &self.book, r), i);
            (r, expected, chance, effects, use_cost, cost, key)
        });
        let net = |(_, expected, _, _, use_cost, cost, _): &(&AbilityEntry, f64, f64, f64, f64, f64, (u8, u8, usize))| expected - (reserve + use_cost + cost);
        let best = priced.reduce(|a, b| match net(&b).total_cmp(&net(&a)) {
            std::cmp::Ordering::Greater => b,
            std::cmp::Ordering::Equal if b.6 < a.6 => b,
            _ => a,
        });
        let Some((pick, expected, chance, effects, use_cost, cost, _)) = best else { return hold("no reaction offered".into()) };
        let terms = format!("expected {expected:.1} = {value:.1} × {chance:.2} + effects {effects:.1}");
        if expected > reserve + use_cost + cost {
            let line = format!("{reactor_id}: {} on {caster_id}'s {spell_id} ({terms} > reserve {reserve:.1} + use {use_cost:.1} + cost {cost:.1})", pick.name);
            return (ReactionAnswer::Take(pick.id.clone()), line);
        }
        hold(format!("{terms} <= reserve {reserve:.1} + use {use_cost:.1} + cost {cost:.1}"))
    }

    /// Policy v10 (ADR 0019): what the effects of a spell-cast reaction other than its counter
    /// are worth, scored as the engine resolves them. `spell_cast_countered` hands the reaction
    /// the casting enemy as its one target, so damage, conditions, saves, forced moves and
    /// attacks land on the caster, a heal lands on the caster too and counts against the
    /// reactor, and a modifier lands on whoever its bearer names. A `cast` scores the bound
    /// spell's effects as `counter_chance` binds them. No new constant: the planner's own
    /// `effect_value` and weights.
    fn reaction_effects_value(&self, reactor: &Combatant, block: &StatBlock, reaction: &AbilityEntry, caster: &Combatant) -> f64 {
        let w = &self.constants.weights;
        let target_ids = std::slice::from_ref(&caster.id);
        let mut flat = Vec::new();
        let mut value = Value::default();
        for effect in &reaction.effects {
            match effect {
                Effect::CounterSpell(_) => {}
                Effect::Cast(cast) => {
                    value.add(self.delayed_value(reactor, block, cast, caster, 0, Footing::default()));
                    flat.extend(engine::bound_cast_effects(block, &self.book, cast).map(|(effects, _)| effects).unwrap_or_default().into_iter().filter(|e| !matches!(e, Effect::CounterSpell(_))));
                }
                other => flat.push(other.clone()),
            }
        }
        for effect in &flat {
            value.add(self.effect_value(reactor, block, effect, caster, 0, Footing::default()).0);
        }
        let healed = value.heal.min(f64::from(caster.max_hp - caster.hp).max(0.0));
        w.expected_damage * value.damage.min(hit_points(caster)) + w.control * value.control + w.survival * value.survival - w.survival * healed
            + self.cast_buff_value(reactor, block, &flat, target_ids)
    }

    /// Policy v9 (ADR 0019): whether taking `counter` spends a use from a per-day pool it shares
    /// with a reserve-priced reaction, such as Shield, while the pool would then hold fewer uses
    /// than the fight has rounds left. The shorter of the reactor's and the caster's rounds left
    /// counts, since the fight ends when either side falls. A counter-only pool, an unlimited
    /// counter and a pool that stays full enough are not charged.
    fn counter_spends_scarce_use(&self, reactor: &Combatant, caster: &Combatant, block: &StatBlock, counter: &AbilityEntry) -> bool {
        let Some((group, left)) = engine::per_day_group_left(self.state, &reactor.id, counter) else { return false };
        let shares_with_reserve = block.reactions.iter().filter(|r| r.id != counter.id).any(|r| {
            matches!(r.usage.as_ref(), Some(Usage::PerDay { group: Some(g), .. }) if *g == group)
                && matches!(r.trigger, Some(ReactionTrigger::HitByAttackRoll { .. }))
                && ac_bonus(block, &self.book, r) > 0
        });
        if !shares_with_reserve {
            return false;
        }
        let rounds = self.rounds_left(reactor).min(self.rounds_left(caster));
        f64::from(left - 1) < rounds
    }

    /// The chance `counter` stops `caster`'s spell: the caster fails the Constitution save at
    /// the DC the engine will roll, which a `counter_spell` effect with no DC of its own takes
    /// from the reactor's spell save DC. A reaction that counters nothing never lands.
    fn counter_chance(&self, block: &StatBlock, counter: &AbilityEntry, caster: &Combatant) -> f64 {
        let stays: f64 = counter
            .effects
            .iter()
            .flat_map(|effect| match effect {
                Effect::Cast(cast) => engine::bound_cast_effects(block, &self.book, cast).map(|(effects, _)| effects).unwrap_or_default(),
                other => vec![other.clone()],
            })
            .filter_map(|effect| match effect {
                Effect::CounterSpell(c) => Some(self.save_success(caster, crate::stat_block::Ability::Con, c.dc)),
                _ => None,
            })
            .product();
        1.0 - stays
    }

    /// The damage, healing, control and buffs a held cast would deliver, scored as the caster's
    /// own plans are: damage stops at a target's hit points, healing at its missing hit points,
    /// and a heal on a downed target is worth what reviving it is, except that a counter stops
    /// no more than one round of it when the caster can redo the cast (policy v9, ADR 0019): the
    /// ability that made the cast, `origin`, is still ready. The flag says that rule applied.
    fn cast_value(&self, caster: &Combatant, spell_id: &str, level: u8, target_ids: &[String], origin: Option<&str>) -> (f64, bool) {
        let Some(block) = self.block(caster) else { return (0.0, false) };
        let cast = crate::effect::Cast { spell_id: spell_id.to_string(), slot_level: Some(level), upcast: false };
        let Some((effects, _)) = engine::bound_cast_effects(block, &self.book, &cast) else { return (0.0, false) };
        let w = &self.constants.weights;
        let can_redo = origin
            .and_then(|id| block.actions.iter().chain(&block.bonus_actions).chain(&block.reactions).find(|a| a.id == id))
            .is_some_and(|ability| engine::ability_ready(self.state, &caster.id, ability));
        let mut redone = false;
        let delivered: f64 = target_ids
            .iter()
            .filter_map(|id| self.combatant(id))
            .map(|target| {
                let mut value = Value::default();
                for effect in &effects {
                    value.add(self.effect_value(caster, block, effect, target, 0, Footing::default()).0);
                }
                value.add(self.delayed_value(caster, block, &cast, target, 0, Footing::default()));
                let downed = matches!(target.end_state, EndState::Unconscious | EndState::Stable);
                let healing = match value.heal > 0.0 {
                    true if downed && can_redo => {
                        redone = true;
                        self.revived_threat(target)
                    }
                    true if downed => 2.0 * self.revived_threat(target),
                    true => value.heal.min(f64::from(target.max_hp - target.hp)),
                    false => 0.0,
                };
                w.expected_damage * value.damage.min(hit_points(target)) + w.control * value.control + w.survival * healing
            })
            .sum();
        (delivered + self.cast_buff_value(caster, block, &effects, target_ids), redone)
    }

    /// What a held cast's timed modifiers are worth as the caster's own planner values them (ADR
    /// 0019). A cast of nothing but modifiers counts the target-borne ones on each standing target
    /// and the caster-borne ones once; any other counts only the caster-borne ones. A cast the
    /// planner scores as a heal or an area counts none.
    fn cast_buff_value(&self, caster: &Combatant, block: &StatBlock, effects: &[Effect], target_ids: &[String]) -> f64 {
        if self.heals(block, effects) || area_of(block, &self.book, effects).is_some() {
            return 0.0;
        }
        let (modifiers, only_modifiers) = top_modifiers(block, &self.book, effects, 0);
        let outlook = BuffOutlook::new(caster);
        let borne_by = |bearer: ModifierBearer| modifiers.iter().filter(move |m| m.bearer == bearer);
        let mut value = self.bearer_value(&outlook, caster, borne_by(ModifierBearer::Actor));
        if only_modifiers {
            let targets = target_ids
                .iter()
                .enumerate()
                .filter(|(i, id)| !target_ids[..*i].contains(id))
                .filter_map(|(_, id)| self.combatant(id))
                .filter(|target| target.end_state == EndState::Active);
            for target in targets {
                value.add(&self.bearer_value(&outlook, target, borne_by(ModifierBearer::Target)));
            }
        }
        self.buff_score(&value)
    }
}


/// The roster a movable zone takes when the cast's area pick runs again at the start of its caster's turn (ADR 0025):
/// the same opponent-first pick an area cast makes (opponents by threat and the zone effect's expected damage, up to the
/// area's size-class count, then the allies in melee with them unless the zone spares the caster's side), with a tie in
/// the ranking keeping the creature already on the roster. `None` when the zone, its caster or its spell is gone.
pub fn zone_repick(state: &EncounterState, zone_id: &str, constants: &PolicyConstants) -> Option<Vec<String>> {
    let ctx = Ctx::new(state, constants, None);
    let zone = state.zones.iter().find(|z| z.id == zone_id)?;
    let actor = ctx.combatant(&zone.source)?;
    let block = ctx.block(actor)?;
    let effect = &*zone.zone.effect;
    let class = area_class(&zone.zone.area);
    let count = match class {
        AreaClass::Small => constants.area_counts.small,
        AreaClass::Medium => constants.area_counts.medium,
        AreaClass::Large => constants.area_counts.large,
    } as usize;
    let per_target = |t: &Combatant| {
        let mut v = ctx.effect_value(actor, block, effect, t, 0, Footing::default()).0;
        v.damage = v.damage.min(hit_points(t));
        v
    };
    let immediate = |t: &Combatant| per_target(t).damage;
    let current = &zone.members;
    if zone.zone.spares == Some(ZoneSpares::Opponents) {
        // An ally-only zone's roster is the caster's side; the planner for ally zones is a later ticket, so it keeps what stands.
        return Some(current.clone());
    }
    let ranked = ctx.ranked_opponents_keeping(actor, Some(&immediate), current);
    if ranked.is_empty() {
        return Some(vec![]);
    }
    let enemies: Vec<&Combatant> = ranked.iter().take(count).copied().collect();
    let caught: Vec<&Combatant> = if class == AreaClass::Small || zone.zone.spares.is_some() {
        vec![]
    } else {
        let mut allies: Vec<&Combatant> = ctx
            .allies(actor)
            .filter(|a| a.id != actor.id && a.end_state == EndState::Active)
            .filter(|a| enemies.iter().any(|e| ctx.band(a, e) == RangeBand::Engaged))
            .collect();
        allies.sort_by_key(|a| !current.contains(&a.id));
        allies.into_iter().take(count.saturating_sub(enemies.len()).max(usize::from(enemies.len() > 1))).collect()
    };
    let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
        acc.add(per_target(t));
        acc
    });
    let (full, harm) = (sum(&enemies), sum(&caught));
    let tight = per_target(ranked[0]);
    if tight.damage + tight.control > full.damage + full.control - harm.damage - harm.control && !caught.is_empty() {
        return Some(vec![ranked[0].id.clone()]);
    }
    Some(enemies.iter().chain(caught.iter()).map(|c| c.id.clone()).collect())
}


