//! Deterministic batch tactics policy (ADR 0012).
//!
//! One policy plays both sides of a batch fight. It enumerates legal
//! move-plus-action plans for the acting combatant, scores each by expected
//! damage, control and survival, and returns the best one with a log line
//! that states its reason, target, resource use, movement and area
//! assumptions. Scoring walks stat-block and combatant order only, so the
//! same state always yields the same plan.

use serde::{Deserialize, Serialize};

use crate::spell::DelayTrigger;
use crate::effect::{Area, AttackFilter, Duration, Effect, ExtraActionUse, RiderFrom, ModifierBearer, ModifierChange, ModifierTarget, MultiattackStep, ReactionTrigger, RollDisposition, TeleportSubject, TimedModifier, Usage, ZoneEffect, ZoneMoment, ZoneOrigin, ZoneSpares};
use crate::encounter::{Combatant, EncounterState, EndState, RangeBand};
use crate::engine::{self, can_act, Within};
use crate::reaction::{ReactionAnswer, ReactionWindow, WindowTrigger};
use crate::spell::SpellBook;
use crate::stat_block::{AbilityEntry, Condition, StatBlock};

/// Stable policy identifier written into logs, reports and fingerprints.
pub const POLICY_ID: &str = "homebrew-bench.tactics";
/// Policy version. Bump it whenever scoring changes, so baselines go stale.
pub const POLICY_VERSION: u32 = 18;

/// Value of one AC point against one round of incoming attack-roll damage. A
/// d20 lands in an n-point band 5n% of the time, near 0.1n of the expected
/// damage (ADR 0012). The reaction reserve prices Shield and Parry with it.
pub const AC_POINT_VALUE: f64 = 0.1;

/// Rounds a timed modifier is valued over at most (ADR 0012). A concentration or longer duration
/// counts as the whole horizon, cut to the rounds the fight is expected to last and, for
/// concentration, weighted round by round by the chance the caster keeps it.
pub const BUFF_HORIZON: u32 = 2;

/// Share of a bearer's incoming damage that Advantage on saving throws is worth per round
/// (ADR 0012).
pub const SAVE_ADVANTAGE_VALUE: f64 = 0.3;

/// Value of one point of save bonus against one round of incoming save damage: half of
/// `AC_POINT_VALUE`, since a successful save usually still takes half damage (ADR 0012).
pub const SAVE_POINT_VALUE: f64 = 0.05;

/// Attack-roll points that Disadvantage on an opponent's attack rolls is worth (ADR 0012).
pub const ATTACK_DISADVANTAGE_POINTS: f64 = 5.0;

/// Score weights. Resource cost is 0.0 because a batch fight is one encounter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Weights {
    pub expected_damage: f64,
    pub control: f64,
    pub survival: f64,
    pub resource_cost: f64,
}

/// Assumed creatures caught by an area of each size class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AreaCounts {
    pub single: u32,
    pub small: u32,
    pub medium: u32,
    pub large: u32,
}

/// Every policy input a standing assumption may override.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PolicyConstants {
    pub weights: Weights,
    /// Living allies are healed only below this fraction of their maximum HP.
    pub heal_threshold: f64,
    /// Non-healers use consumables below this fraction of their maximum HP.
    pub consumable_threshold: f64,
    pub area_counts: AreaCounts,
    /// Downed opponents are legal targets.
    pub target_downed: bool,
}

impl Default for PolicyConstants {
    fn default() -> Self {
        Self {
            weights: Weights { expected_damage: 1.0, control: 1.0, survival: 1.0, resource_cost: 0.0 },
            heal_threshold: 0.5,
            consumable_threshold: 0.25,
            area_counts: AreaCounts { single: 1, small: 2, medium: 3, large: 4 },
            target_downed: false,
        }
    }
}

impl PolicyConstants {
    /// Apply one standing assumption. Returns `Ok(false)` when the path is not
    /// under `policy.`, so callers can route it elsewhere.
    pub fn apply(&mut self, path: &str, value: &serde_json::Value) -> Result<bool, String> {
        let Some(rest) = path.strip_prefix("policy.") else { return Ok(false) };
        let number = || value.as_f64().ok_or_else(|| format!("{path} needs a number"));
        let count = || {
            value.as_u64().filter(|n| *n >= 1).map(|n| n as u32).ok_or_else(|| format!("{path} needs a whole number of at least 1"))
        };
        match rest {
            "weights.expected_damage" => self.weights.expected_damage = number()?,
            "weights.control" => self.weights.control = number()?,
            "weights.survival" => self.weights.survival = number()?,
            "weights.resource_cost" => self.weights.resource_cost = number()?,
            "heal_threshold" => self.heal_threshold = number()?,
            "consumable_threshold" => self.consumable_threshold = number()?,
            "area_counts.single" => self.area_counts.single = count()?,
            "area_counts.small" => self.area_counts.small = count()?,
            "area_counts.medium" => self.area_counts.medium = count()?,
            "area_counts.large" => self.area_counts.large = count()?,
            "target_downed" => self.target_downed = value.as_bool().ok_or_else(|| format!("{path} needs true or false"))?,
            _ => return Err(format!("{path} is not a policy constant")),
        }
        Ok(true)
    }
}

/// Hash of the policy id, version and constants, for baseline fingerprints.
pub fn fingerprint(constants: &PolicyConstants) -> String {
    let value = serde_json::json!({ "id": POLICY_ID, "version": POLICY_VERSION, "constants": constants });
    crate::encounter::tamper_hash(&value)
}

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

/// Rounds of benefit over a horizon of `h` rounds when each round holds with chance `keep`:
/// `Σ_{i=1..ceil(h)} keep^(i - f) × clamp(h - (i - 1), 0, 1)`, with `f` 1 when the first
/// round's benefit lands before any opponent acts.
fn weighted_rounds(h: f64, keep: f64, first_is_safe: bool) -> f64 {
    let f = i32::from(first_is_safe);
    (1..=h.ceil() as i32).map(|i| keep.powi(i - f) * (h - f64::from(i - 1)).clamp(0.0, 1.0)).sum()
}

/// Damage that can still land; anything past this is wasted.
fn hit_points(c: &Combatant) -> f64 {
    f64::from(c.hp.max(1) + c.temp_hp)
}

fn hp_fraction(c: &Combatant) -> f64 {
    if c.max_hp <= 0 {
        return 0.0;
    }
    f64::from(c.hp.max(0)) / f64::from(c.max_hp)
}

/// A consumable is carried gear with a per-day or per-rest limit, such as a potion.
fn is_consumable(block: &StatBlock, ability: &AbilityEntry) -> bool {
    block.gear.contains(&ability.id) && matches!(ability.usage, Some(Usage::PerDay { .. } | Usage::PerRest { .. }))
}

/// The most target ids a plan fills for `ability`: the largest cap of a capped spell it casts at its
/// cast level, read through the engine as `bench action` reads it (ADR 0023). 1 when it casts none,
/// and 1 when it mixes an Attack with the cast (a homebrew shape that keeps one id).
fn fill_cap(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> usize {
    if ability.effects.iter().any(|e| matches!(e, Effect::Attack(_))) {
        return 1;
    }
    ability
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::Cast(cast) => {
                let spell = book.get(&cast.spell_id)?;
                let resolved = engine::cast_effects(spell, engine::cast_level(spell, cast).ok()?, Some(block)).ok()?;
                resolved.target_cap?;
                crate::cast_card::TargetCount::of(&resolved).max
            }
            _ => None,
        })
        .max()
        .map_or(1, |max| max.max(1) as usize)
}

/// The start of a filled plan's reason: every target and the count against the cap.
fn fill_note(ability_id: &str, targets: &[String], cap: usize) -> String {
    format!("{ability_id} on {} ({} of {cap})", targets.join(", "), targets.len())
}

fn is_limited(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> bool {
    slot_level(block, book, ability) > 0 || !matches!(ability.usage, None | Some(Usage::AtWill))
}

/// The slot a cast uses: its named slot level, or, when it names none and the caster has
/// spell slots, the spell's own level, as the engine's `cast_level` and `spend_slot` read it.
fn cast_slot(block: &StatBlock, book: &SpellBook, cast: &crate::effect::Cast) -> Option<u8> {
    let level = match cast.slot_level {
        Some(level) => level,
        None if block.spell_slots.is_some() => book.get(&cast.spell_id)?.level,
        None => 0,
    };
    (level > 0).then_some(level)
}

/// The AC bonus n a hit-trigger reaction gives: its `armor_class` timed
/// modifiers, read through a cast's bound effects. 0 when it gives none.
pub(crate) fn ac_bonus(block: &StatBlock, book: &SpellBook, reaction: &AbilityEntry) -> i32 {
    fn walk(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> i32 {
        if depth > 4 {
            return 0;
        }
        effects
            .iter()
            .map(|e| match e {
                Effect::TimedModifier(m) if m.target == ModifierTarget::ArmorClass => match m.change {
                    ModifierChange::Add(n) => n,
                    _ => 0,
                },
                Effect::Cast(c) => engine::bound_cast_effects(block, book, c).map_or(0, |(fx, _)| walk(block, book, &fx, depth + 1)),
                _ => 0,
            })
            .sum()
    }
    walk(block, book, &reaction.effects, 0)
}

fn slot_level(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> u8 {
    ability
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::Cast(c) => cast_slot(block, book, c),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

fn usage_word(block: &StatBlock, book: &SpellBook, ability: &AbilityEntry) -> Option<String> {
    let slot = ability.effects.iter().find_map(|e| match e {
        Effect::Cast(c) => cast_slot(block, book, c).map(|l| format!("level {l} slot")),
        _ => None,
    });
    let usage = match &ability.usage {
        None | Some(Usage::AtWill) => None,
        Some(Usage::Recharge { dice, .. }) => Some(format!("recharge {dice}")),
        Some(Usage::PerDay { uses, .. }) => Some(format!("{uses}/day")),
        Some(Usage::PerRest { uses, .. }) => Some(format!("{uses}/rest")),
        Some(Usage::CooldownUntilNextTurn) => Some("cooldown".into()),
    };
    match (slot, usage) {
        (Some(s), Some(u)) => Some(format!("{s}, {u}")),
        (s, u) => s.or(u),
    }
}

/// The effects of `list` with each cast resolved and each area replaced by its own effect, so a
/// saving throw inside either is seen. `resolved` goes false when a cast does not bind.
fn flatten_save_effects(block: &StatBlock, book: &SpellBook, list: &[Effect], out: &mut Vec<Effect>, resolved: &mut bool) {
    for effect in list {
        match effect {
            Effect::Cast(cast) => match engine::bound_cast_effects(block, book, cast) {
                Some((fx, _)) => flatten_save_effects(block, book, &fx, out, resolved),
                None => *resolved = false,
            },
            Effect::Area(area) => flatten_save_effects(block, book, std::slice::from_ref(&*area.effect), out, resolved),
            other => out.push(other.clone()),
        }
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

/// The ability's top-level area effect, looking through casts.
fn area_of(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<(Area, Effect)> {
    effects.iter().find_map(|e| match e {
        Effect::Area(a) => Some((a.area.clone(), (*a.effect).clone())),
        Effect::Cast(c) => engine::bound_cast_effects(block, book, c).and_then(|(fx, _)| area_of(block, book, &fx)),
        _ => None,
    })
}

/// Area for a saving-throw ability whose effects carry no shape but whose
/// text says "each creature in a 60-foot Cone", as imported SRD breath weapons do.
fn prose_area(ability: &AbilityEntry) -> Option<(Area, Effect)> {
    let effect = match ability.effects.as_slice() {
        [e @ Effect::SavingThrow(_)] => e.clone(),
        _ => return None,
    };
    let desc = ability.desc.as_deref()?;
    let words: Vec<&str> = desc.split_whitespace().collect();
    for pair in words.windows(2) {
        let size = pair[0].strip_suffix("-foot").or_else(|| pair[0].strip_suffix("-foot-radius"));
        let Some(feet) = size.and_then(|n| n.parse::<u32>().ok()) else { continue };
        let shape = pair[1].trim_end_matches(|c: char| !c.is_ascii_alphabetic());
        let area = match shape {
            "Cone" => Area::Cone { size: feet },
            "Line" => Area::Line { length: feet, width: 5 },
            "Emanation" => Area::Emanation { radius: feet },
            "Sphere" => Area::Sphere { radius: feet },
            "Cube" => Area::Cube { size: feet },
            "Cylinder" => Area::Cylinder { radius: feet, height: feet },
            _ => continue,
        };
        return Some((area, effect));
    }
    None
}

/// Whether the ability's attacks are all melee, so the actor must be engaged.
fn needs_engaged(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> bool {
    let mut melee = false;
    let mut other = false;
    walk_attacks(block, book, effects, depth, &mut |a| {
        if a.range.is_none() {
            melee = true;
        } else {
            other = true;
        }
    });
    melee && !other
}

fn melee_only(block: &StatBlock, book: &SpellBook) -> bool {
    let effects: Vec<Effect> = block.actions.iter().chain(&block.bonus_actions).flat_map(|a| a.effects.iter().cloned()).collect();
    needs_engaged(block, book, &effects, 0)
}

fn has_ranged_attack(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> bool {
    let mut ranged = false;
    walk_attacks(block, book, effects, depth, &mut |a| ranged |= a.range.is_some());
    ranged
}

fn walk_attacks(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8, f: &mut dyn FnMut(&crate::effect::Attack)) {
    if depth > 4 {
        return;
    }
    let nested = |id: &str| block.actions.iter().find(|a| a.id == id).map(|a| a.effects.clone()).unwrap_or_default();
    for e in effects {
        match e {
            Effect::Attack(a) => f(a),
            Effect::UseAction(u) => walk_attacks(block, book, &nested(&u.action_id), depth + 1, f),
            Effect::MoveThenAttack(m) => walk_attacks(block, book, &nested(&m.attack_id), depth + 1, f),
            Effect::Cast(c) => {
                if let Some((fx, _)) = engine::bound_cast_effects(block, book, c) {
                    walk_attacks(block, book, &fx, depth + 1, f);
                }
            }
            Effect::Multiattack(m) => {
                for step in &m.steps {
                    match step {
                        MultiattackStep::Action { action_id, cast: None, .. } => walk_attacks(block, book, &nested(action_id), depth + 1, f),
                        MultiattackStep::Action { cast: Some(c), .. } => walk_attacks(block, book, &[Effect::Cast(c.clone())], depth + 1, f),
                        MultiattackStep::Choice { options, .. } => {
                            for o in options {
                                match &o.cast {
                                    Some(c) => walk_attacks(block, book, &[Effect::Cast(c.clone())], depth + 1, f),
                                    None => walk_attacks(block, book, &nested(&o.action_id), depth + 1, f),
                                }
                            }
                        }
                        MultiattackStep::Alternatives { sets } => {
                            for set in sets {
                                walk_attacks(block, book, &[Effect::Multiattack(crate::effect::Multiattack { steps: set.clone() })], depth + 1, f);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn area_class(area: &Area) -> AreaClass {
    let (feet, small, medium) = match area {
        Area::Cone { size } => (*size, 15, 30),
        Area::Line { length, .. } => (*length, 30, 90),
        Area::Emanation { radius } | Area::Sphere { radius } | Area::Cylinder { radius, .. } => (*radius, 10, 20),
        Area::Cube { size } => (*size, 10, 20),
    };
    if feet <= small {
        AreaClass::Small
    } else if feet <= medium {
        AreaClass::Medium
    } else {
        AreaClass::Large
    }
}

fn class_word(class: AreaClass) -> &'static str {
    match class {
        AreaClass::Small => "small",
        AreaClass::Medium => "medium",
        AreaClass::Large => "large",
    }
}

/// Share of a creature's next-turn threat a condition removes.
fn condition_factor(condition: Condition) -> f64 {
    match condition {
        Condition::Incapacitated | Condition::Paralyzed | Condition::Petrified | Condition::Stunned | Condition::Unconscious => 1.0,
        Condition::Restrained | Condition::Blinded | Condition::Frightened | Condition::Poisoned | Condition::Prone | Condition::Grappled => 0.25,
        Condition::Charmed => 0.5,
        _ => 0.0,
    }
}

fn damage_applies(target: &Combatant, actor_id: &str, d: &crate::effect::Damage) -> bool {
    match d.if_target {
        None => true,
        Some(condition) => target
            .conditions
            .iter()
            .any(|c| c.condition == condition && (!d.if_target_from_actor || c.source.as_deref() == Some(actor_id))),
    }
}

fn adjusted(block: &StatBlock, kind: crate::stat_block::DamageType, amount: f64) -> f64 {
    if block.damage_immunities.contains(&kind) {
        0.0
    } else if block.damage_vulnerabilities.contains(&kind) {
        amount * 2.0
    } else if block.damage_resistances.contains(&kind) {
        amount / 2.0
    } else {
        amount
    }
}

/// Average of an `NdM` expression; anything else averages to 0.
pub fn dice_average(expr: &str) -> f64 {
    let Some((n, m)) = expr.split_once('d') else { return 0.0 };
    match (n.parse::<u32>(), m.parse::<u32>()) {
        (Ok(n), Ok(m)) if m > 0 => f64::from(n) * (f64::from(m) + 1.0) / 2.0,
        _ => 0.0,
    }
}

fn band_cost(from: RangeBand, to: RangeBand) -> u32 {
    match (from, to) {
        (a, b) if a == b => 0,
        (RangeBand::Engaged, RangeBand::Near) | (RangeBand::Near, RangeBand::Engaged) => 5,
        (RangeBand::Near, RangeBand::Far) | (RangeBand::Far, RangeBand::Near) => 30,
        _ => 35,
    }
}

fn band_word(band: RangeBand) -> &'static str {
    match band {
        RangeBand::Engaged => "engaged",
        RangeBand::Near => "near",
        RangeBand::Far => "far",
    }
}

fn section_word(section: Section) -> &'static str {
    match section {
        Section::Action => "action",
        Section::Bonus => "bonus action",
        Section::Legendary => "legendary action",
        Section::Extra => "extra action",
    }
}

/// Rounds of a modifier's duration that count toward its value, at most [`BUFF_HORIZON`].
fn horizon(duration: &Duration) -> u32 {
    match duration {
        Duration::Rounds(n) => (*n).min(BUFF_HORIZON),
        Duration::UntilEndOfNextTurn | Duration::UntilEndOfSourceNextTurn => 1.min(BUFF_HORIZON),
        Duration::Instant | Duration::TriggeringAttack | Duration::UntilEndOfTurn | Duration::UntilEndOfSourceTurn => 0,
        Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_) | Duration::UntilSave { .. } | Duration::Concentration | Duration::Permanent => BUFF_HORIZON,
    }
}

fn ability_word(ability: crate::stat_block::Ability) -> String {
    serde_json::to_value(ability).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

fn bonus_word(change: &ModifierChange) -> String {
    match change.die() {
        Some((sign, dice)) => format!("{}{dice}", if sign < 0 { '-' } else { '+' }),
        None => format!("{:+}", change.mean_bonus()),
    }
}

/// A Nimble Escape-style ability: it does nothing but Disengage, so it is never planned alone.
fn only_disengages(effects: &[Effect]) -> bool {
    !effects.is_empty() && effects.iter().all(|e| matches!(e, Effect::Disengage))
}

/// True when every effect, read through a cast's bound effects, teleports the creature using
/// the ability.
fn only_self_teleports(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> bool {
    !effects.is_empty()
        && effects.iter().all(|e| match e {
            Effect::Teleport(t) => t.subject == TeleportSubject::Actor,
            Effect::Cast(c) if depth < 4 => engine::bound_cast_effects(block, book, c).is_some_and(|(fx, _)| only_self_teleports(block, book, &fx, depth + 1)),
            _ => false,
        })
}

/// The top-level zone of an ability, read through a cast: the zone as cast, whether its spell takes concentration
/// and the spell id. An ally-only zone (`spares: opponents`) is left to the generic plan.
fn top_zone(block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> Option<(ZoneEffect, bool, String)> {
    effects.iter().find_map(|e| {
        let Effect::Cast(c) = e else { return None };
        let (fx, conc) = engine::bound_cast_effects(block, book, c)?;
        fx.into_iter().find_map(|f| match f {
            Effect::Zone(z) if z.spares != Some(ZoneSpares::Opponents) => Some((z, conc, c.spell_id.clone())),
            _ => None,
        })
    })
}

/// The summons among an ability's effects, read through a cast's bound effects, and whether the
/// cast holds concentration, when every effect is a summon. Otherwise `None`.
fn top_summons(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> Option<(Vec<crate::summon::Summon>, bool)> {
    let mut found = Vec::new();
    let mut concentration = false;
    for e in effects {
        match e {
            Effect::Summon(s) => found.push(s.clone()),
            Effect::Cast(c) if depth < 4 => {
                let (fx, conc) = engine::bound_cast_effects(block, book, c)?;
                let (inner, _) = top_summons(block, book, &fx, depth + 1)?;
                found.extend(inner);
                concentration |= conc;
            }
            _ => return None,
        }
    }
    (!found.is_empty()).then_some((found, concentration))
}

/// The timed modifiers among an ability's top-level effects, read through a cast's bound
/// effects, and whether those are all its effects. Modifiers under a save, attack or area
/// land on that effect's targets and are left out.
fn top_modifiers(block: &StatBlock, book: &SpellBook, effects: &[Effect], depth: u8) -> (Vec<TimedModifier>, bool) {
    let mut found = Vec::new();
    let mut only = true;
    for e in effects {
        match e {
            Effect::TimedModifier(m) => found.push(m.clone()),
            Effect::Cast(c) if depth < 4 => match engine::bound_cast_effects(block, book, c) {
                Some((fx, _)) => {
                    let (inner, inner_only) = top_modifiers(block, book, &fx, depth + 1);
                    found.extend(inner);
                    only &= inner_only;
                }
                None => only = false,
            },
            _ => only = false,
        }
    }
    (found, only)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::{Attack, ChoiceOption, Damage, Multiattack};
    use crate::encounter::{ActionEconomy, Side, StatBlockSnapshot};
    use crate::rng::RngState;
    use crate::stat_block::{AbilityKind, DamageType};
    use std::collections::HashMap;

    fn block(id: &str, hp: i32, ac: i32) -> StatBlock {
        serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "source": "test", "schema_version": "1", "size": "medium",
            "type": "humanoid", "alignment": "neutral", "armor_class": [{"value": ac}],
            "hit_points": {"average": hp, "dice": "1d8"}, "speeds": {"walk": {"feet": 30}},
            "ability_scores": {"strength": 10, "dexterity": 10, "constitution": 10, "intelligence": 10, "wisdom": 10, "charisma": 10},
            "initiative": 0, "proficiency_bonus": 2, "senses": {"passive_perception": 10}
        }))
        .unwrap()
    }

    fn melee(id: &str, modifier: i32, dice: &str) -> AbilityEntry {
        AbilityEntry {
            id: id.into(),
            name: id.into(),
            desc: None,
            kind: AbilityKind::Modeled,
            effects: vec![Effect::Attack(Attack {
                modifier,
                reach: Some(5),
                range: None,
                target_count: 1,
                damage: vec![Damage { dice: dice.into(), damage_type: DamageType::Slashing, modifier: 0, magical: false, if_target: None, if_target_from_actor: false }],
                on_hit: vec![],
            })],
            agent_clauses: vec![],
            default_resolution: None,
            usage: None,
            trigger: None,
        }
    }

    fn fighter(id: &str, side: &str, hp: i32) -> Combatant {
        Combatant {
            id: id.into(),
            stat_block_id: id.into(),
            name: id.into(),
            side_id: side.into(),
            hp,
            temp_hp: 0,
            max_hp: hp,
            conditions: vec![],
            concentration: None,
            resources: HashMap::new(),
            action_economy: ActionEconomy::default(),
            engagement: vec![],
            ranges: HashMap::new(),
            end_state: EndState::Active,
            death_saves: Default::default(),
            summon: None,
            repeat: None,
        }
    }

    fn encounter(blocks: Vec<StatBlock>, mut combatants: Vec<Combatant>) -> EncounterState {
        for i in 0..combatants.len() {
            for j in 0..combatants.len() {
                if combatants[i].side_id != combatants[j].side_id {
                    let other = combatants[j].id.clone();
                    combatants[i].ranges.insert(other, RangeBand::Near);
                }
            }
        }
        let order = combatants.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
        EncounterState {
            id: "t".into(),
            engine_version: "0".into(),
            origin_directory: "/tmp".into(),
            stat_blocks: blocks.into_iter().map(|b| StatBlockSnapshot::from_stat_block(b.id.clone(), b)).collect(),
            sides: vec![Side { id: "party".into(), name: "Party".into() }, Side { id: "monsters".into(), name: "Monsters".into() }],
            combatants,
            round: 1,
            active_turn: order.first().cloned(),
            initiative_order: order,
            active_effects: vec![],
            active_modifiers: vec![],
            standing_assumptions: vec![],
            pending_delayed: vec![],
            zones: vec![],
            zone_fired: vec![],
            repeat_damage: vec![],
            homebrew_spells: vec![],
            command_history: vec![],
            pending: None,
            rng: RngState::new(1),
            initiative_rolls: HashMap::new(),
            settings: Default::default(),
            ended: None,
            initial_snapshot: None,
            log: vec![],
            tamper_hash: String::new(),
            player_dice: Default::default(),
            reactions: Default::default(),
            rolled: vec![],
        by_spell: false,
        }
    }

    /// A monster with a claw against PCs whose threat is set by their weapon dice.
    fn duel(pc_dice: [&str; 2], pc_hp: [i32; 2]) -> EncounterState {
        let mut m = block("ogre", 50, 12);
        m.actions.push(melee("claw", 5, "2d8"));
        let mut a = block("a", pc_hp[0], 12);
        a.actions.push(melee("sword", 5, pc_dice[0]));
        let mut b = block("b", pc_hp[1], 12);
        b.actions.push(melee("sword", 5, pc_dice[1]));
        encounter(vec![m, a, b], vec![fighter("ogre", "monsters", 50), fighter("a", "party", pc_hp[0]), fighter("b", "party", pc_hp[1])])
    }

    fn choose_action(state: &EncounterState, actor: &str) -> Plan {
        choose(state, actor, Section::Action, &PolicyConstants::default()).expect("a plan")
    }

    #[test]
    fn target_priority_prefers_higher_threat() {
        let state = duel(["1d4", "2d12"], [20, 20]);
        assert_eq!(choose_action(&state, "ogre").targets, vec!["b"]);
    }

    #[test]
    fn target_ties_break_on_immediate_damage() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let b = state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap();
        b.stat_block.damage_resistances.push(DamageType::Slashing);
        assert_eq!(choose_action(&state, "ogre").targets, vec!["a"]);
    }

    #[test]
    fn target_ties_break_on_lowest_hp_fraction_then_id() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        state.combatants[2].hp = 10;
        assert_eq!(choose_action(&state, "ogre").targets, vec!["b"]);
        state.combatants[2].hp = 20;
        assert_eq!(choose_action(&state, "ogre").targets, vec!["a"]);
    }

    #[test]
    fn downed_opponents_are_not_targets_unless_enabled() {
        let mut state = duel(["1d4", "2d12"], [20, 20]);
        state.combatants[2].end_state = EndState::Unconscious;
        state.combatants[2].hp = 0;
        assert_eq!(choose_action(&state, "ogre").targets, vec!["a"]);
        let mut constants = PolicyConstants::default();
        constants.apply("policy.target_downed", &serde_json::json!(true)).unwrap();
        let plan = choose(&state, "ogre", Section::Action, &constants).unwrap();
        assert!(plan.targets == vec!["a"] || plan.targets == vec!["b"]);
    }

    #[test]
    fn melee_plan_moves_in_only_when_needed() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let plan = choose_action(&state, "ogre");
        assert_eq!(plan.movement.len(), 1);
        assert_eq!(plan.movement[0].band, RangeBand::Engaged);
        state.combatants[0].engagement.push(plan.targets[0].clone());
        assert!(choose_action(&state, "ogre").movement.is_empty());
    }

    #[test]
    fn melee_is_illegal_without_movement_and_fallback_closes() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        for c in &mut state.combatants {
            for band in c.ranges.values_mut() {
                *band = RangeBand::Far;
            }
        }
        assert!(choose(&state, "ogre", Section::Action, &PolicyConstants::default()).is_none());
        let fb = fallback(&state, "ogre", &PolicyConstants::default());
        assert_eq!(fb.movement[0].band, RangeBand::Near);
        assert!(fb.log_line().contains("no legal plan"));
    }

    #[test]
    fn limited_use_only_when_it_beats_at_will() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let ogre = state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap();
        let mut weak = melee("weak-burst", 5, "1d4");
        weak.usage = Some(Usage::PerDay { uses: 1, group: None });
        let mut big = melee("big-burst", 5, "6d10");
        big.usage = Some(Usage::Recharge { dice: "5-6".into(), group: None });
        ogre.stat_block.actions.push(weak);
        ogre.stat_block.actions.push(big);
        let plan = choose_action(&state, "ogre");
        assert_eq!(plan.action_id, "big-burst");
        assert_eq!(plan.resource.as_deref(), Some("recharge 5-6"));
        state.combatants[0].resources.insert("ogre:big-burst".into(), 0);
        assert_eq!(choose_action(&state, "ogre").action_id, "claw");
    }

    #[test]
    fn multiattack_choice_picks_best_options() {
        let mut state = duel(["1d8", "1d8"], [40, 40]);
        let ogre = state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap();
        ogre.stat_block.actions.push(melee("bite", 5, "4d10"));
        ogre.stat_block.actions.push(AbilityEntry {
            effects: vec![Effect::Multiattack(Multiattack {
                steps: vec![MultiattackStep::Action { action_id: "claw".into(), count: 1, cast: None }, MultiattackStep::Choice {
                    options: vec![
                        ChoiceOption { action_id: "claw".into(), count: 1, cast: None },
                        ChoiceOption { action_id: "bite".into(), count: 1, cast: None },
                    ],
                    pick: 1,
                }],
            })],
            ..melee("multiattack", 0, "1d1")
        });
        let plan = choose_action(&state, "ogre");
        assert_eq!(plan.action_id, "multiattack");
        assert_eq!(plan.picks, vec![vec![1]]);
    }

    #[test]
    fn healer_heals_only_low_ally_likely_downed() {
        let mut state = duel(["1d8", "1d8"], [30, 30]);
        let heal = AbilityEntry {
            effects: vec![Effect::Cast(crate::effect::Cast { spell_id: "cure-wounds".into(), slot_level: Some(1), upcast: false })],
            ..melee("cure", 0, "1d1")
        };
        state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap().stat_block.actions.push(heal);
        state.active_turn = Some("b".into());
        state.combatants[2].engagement.push("ogre".into());
        assert_eq!(choose_action(&state, "b").action_id, "sword");
        state.combatants[1].hp = 6;
        let plan = choose_action(&state, "b");
        assert_eq!((plan.action_id.as_str(), plan.targets[0].as_str()), ("cure", "a"));
        state.combatants[1].hp = 0;
        state.combatants[1].end_state = EndState::Unconscious;
        let plan = choose_action(&state, "b");
        assert!(plan.reason.starts_with("revives"), "{}", plan.reason);
    }

    #[test]
    fn a_slotless_leveled_cast_uses_a_slot_only_when_the_caster_has_slots() {
        let book = &SpellBook::srd().unwrap();
        let cast = |spell: &str, slot_level: Option<u8>| AbilityEntry {
            effects: vec![Effect::Cast(crate::effect::Cast { spell_id: spell.into(), slot_level, upcast: false })],
            ..melee("cast", 0, "1d1")
        };
        let mut pc = block("cleric", 20, 10);
        pc.spell_slots = Some(vec![2]);
        let monster = block("fey", 20, 10);
        let cure = cast("cure-wounds", None);
        assert!(is_limited(&pc, book, &cure));
        assert_eq!(slot_level(&pc, book, &cure), 1);
        assert_eq!(usage_word(&pc, book, &cure).as_deref(), Some("level 1 slot"));
        assert!(!is_limited(&monster, book, &cure));
        assert_eq!(usage_word(&monster, book, &cure), None);
        let bolt = cast("fire-bolt", None);
        assert!(!is_limited(&pc, book, &bolt));
        assert_eq!(usage_word(&pc, book, &bolt), None);
        let upcast = cast("guiding-bolt", Some(2));
        assert!(is_limited(&monster, book, &upcast));
        assert_eq!(usage_word(&monster, book, &upcast).as_deref(), Some("level 2 slot"));
    }

    #[test]
    fn bare_heal_is_self_only_and_never_revives() {
        let mut state = duel(["1d8", "1d8"], [30, 30]);
        let second_wind = AbilityEntry {
            effects: vec![Effect::Heal(crate::effect::Heal { dice: Some("1d10".into()), modifier: 1, spellcasting_modifier: true })],
            usage: Some(Usage::PerRest { rest: crate::effect::RestLength::Short, uses: 1 }),
            ..melee("second-wind", 0, "1d1")
        };
        state.stat_blocks.iter_mut().find(|s| s.id == "b").unwrap().stat_block.bonus_actions.push(second_wind);
        state.active_turn = Some("b".into());
        state.combatants[1].hp = 0;
        state.combatants[1].end_state = EndState::Unconscious;
        state.combatants[2].hp = 3;
        let plan = choose(&state, "b", Section::Bonus, &PolicyConstants::default()).unwrap();
        assert_eq!(plan.targets, vec!["b"]);
        state.combatants[2].hp = 30;
        assert!(choose(&state, "b", Section::Bonus, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn area_counts_and_ally_harm_are_logged() {
        let mut caster = block("mage", 20, 10);
        caster.actions.push(AbilityEntry {
            effects: vec![Effect::Area(crate::effect::AreaEffect {
                area: Area::Sphere { radius: 20 },
                origin: crate::effect::AreaOrigin::TargetPoint,
                effect: Box::new(Effect::Damage(Damage { dice: "8d6".into(), damage_type: DamageType::Fire, modifier: 0, magical: true, if_target: None, if_target_from_actor: false })),
                target_count: None,
            })],
            ..melee("fireball", 0, "1d1")
        });
        let mut ogre = block("ogre", 50, 12);
        ogre.actions.push(melee("claw", 5, "2d8"));
        let state = encounter(vec![caster, ogre], vec![fighter("mage", "party", 20), fighter("ogre", "monsters", 50)]);
        let plan = choose_action(&state, "mage");
        assert_eq!(plan.area.as_deref(), Some("medium area, 3 targets assumed (1 opponents, 0 allies, 2 wasted)"));
        let mut constants = PolicyConstants::default();
        constants.apply("policy.area_counts.medium", &serde_json::json!(1)).unwrap();
        let plan = choose(&state, "mage", Section::Action, &constants).unwrap();
        assert!(plan.area.as_deref().unwrap().contains("1 targets assumed"));
        assert!(plan.log_line().contains("area: medium area"));
    }

    #[test]
    fn breath_shape_is_read_from_prose() {
        let breath: AbilityEntry = serde_json::from_value(serde_json::json!({
            "id": "fire-breath", "name": "Fire Breath", "kind": "modeled",
            "desc": "Dexterity Saving Throw: DC 21, each creature in a 60-foot Cone. Failure: 59 (17d6) Fire damage.",
            "effects": [{"saving_throw": {"ability": "dex", "dc": 21, "half_on_success": true, "no_damage_on_success": false,
                "repeat_save": null, "two_stage": null, "hp_gate": null, "creature_type_gate": null,
                "damage": [{"dice": "17d6", "type": "fire"}]}}]
        }))
        .unwrap();
        let mut state = duel(["1d8", "1d8"], [80, 80]);
        state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap().stat_block.actions.push(breath);
        let plan = choose_action(&state, "ogre");
        assert_eq!(plan.action_id, "fire-breath");
        assert_eq!(plan.targets.len(), 2);
        assert!(plan.area.unwrap().contains("large area, 4 targets assumed (2 opponents, 0 allies, 2 wasted); shape read"));
    }

    #[test]
    fn fingerprint_changes_with_any_constant() {
        let base = fingerprint(&PolicyConstants::default());
        assert_eq!(base, fingerprint(&PolicyConstants::default()));
        let mut c = PolicyConstants::default();
        c.apply("policy.weights.control", &serde_json::json!(0.5)).unwrap();
        assert_ne!(base, fingerprint(&c));
        assert_eq!(c.apply("hp", &serde_json::json!(1)), Ok(false));
        assert!(c.apply("policy.nope", &serde_json::json!(1)).is_err());
    }

    #[test]
    fn decisions_are_deterministic() {
        let state = duel(["1d8", "1d8"], [20, 20]);
        let a = choose_action(&state, "ogre").log_line();
        let b = choose_action(&state, "ogre").log_line();
        assert_eq!(a, b);
        assert!(a.starts_with("DECISION ogre action: claw -> a | reason: top-priority target a"), "{a}");
    }

    #[test]
    fn standard_party_blocks_yield_plans() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("data/party/standard");
        let mut ogre = block("ogre", 59, 11);
        ogre.actions.push(melee("club", 6, "2d8"));
        for archetype in crate::party::ARCHETYPES {
            for level in [1u8, 5, 11, 20] {
                let id = crate::party::block_id(archetype, level);
                let text = std::fs::read_to_string(root.join(format!("{id}.json"))).unwrap();
                let pc: StatBlock = serde_json::from_str(&text).unwrap();
                let hp = pc.hit_points.average;
                let state = encounter(vec![pc, ogre.clone()], vec![fighter(&id, "party", hp), fighter("ogre", "monsters", 59)]);
                let plan = choose(&state, &id, Section::Action, &PolicyConstants::default());
                assert!(plan.is_some(), "{id} found no plan");
            }
        }
    }

    fn entry(value: serde_json::Value) -> AbilityEntry {
        serde_json::from_value(value).unwrap()
    }

    fn ranged(id: &str, modifier: i32, dice: &str) -> AbilityEntry {
        entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"attack": {"modifier": modifier, "range": [80, 320],
            "target_count": 1, "damage": [{"dice": dice, "type": "piercing"}]}}]}))
    }

    fn ac_reaction(id: &str, n: i32, filter: &str) -> AbilityEntry {
        entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "trigger": {"hit_by_attack_roll": {"attack": filter}},
            "effects": [{"timed_modifier": {"change": {"add": n}, "duration": "triggering_attack", "target": "armor_class"}}]}))
    }

    fn engage(state: &mut EncounterState, a: &str, b: &str) {
        for (x, y) in [(a, b), (b, a)] {
            let c = state.combatants.iter_mut().find(|c| c.id == x).unwrap();
            c.engagement.push(y.into());
            c.ranges.insert(y.into(), RangeBand::Engaged);
        }
    }

    fn snapshot<'a>(state: &'a mut EncounterState, id: &str) -> &'a mut StatBlock {
        &mut state.stat_blocks.iter_mut().find(|s| s.id == id).unwrap().stat_block
    }

    /// An archer with a bow engaged with a brute that has a claw.
    fn skirmish() -> EncounterState {
        let mut archer = block("archer", 20, 12);
        archer.actions.push(ranged("bow", 5, "2d6"));
        let mut brute = block("brute", 30, 12);
        brute.actions.push(melee("claw", 5, "1d8"));
        let mut state = encounter(vec![archer, brute], vec![fighter("archer", "party", 20), fighter("brute", "monsters", 30)]);
        engage(&mut state, "archer", "brute");
        state
    }

    fn ctx<'a>(state: &'a EncounterState, constants: &'a PolicyConstants) -> Ctx<'a> {
        Ctx::new(state, constants, Some(Section::Action))
    }

    fn penalty(state: &EncounterState) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.step_out_penalty(ctx.combatant("archer").unwrap(), &[ctx.combatant("brute").unwrap()])
    }

    fn pick(state: &EncounterState, reactor: &str, mover: &str) -> OpportunityPick {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.opportunity_value(ctx.combatant(reactor).unwrap(), ctx.combatant(mover).unwrap()).unwrap()
    }

    fn reserve(state: &EncounterState, reactor: &str) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.reaction_reserve(ctx.combatant(reactor).unwrap())
    }

    fn opportunity_window(reactor: &str, mover: &str, options: &[&str]) -> ReactionWindow {
        ReactionWindow {
            reactor_id: reactor.into(),
            trigger: WindowTrigger::Opportunity { mover_id: mover.into() },
            options: options.iter().map(|id| crate::reaction::ReactionOption { id: id.to_string(), name: id.to_string() }).collect(),
        }
    }

    #[test]
    fn the_step_out_penalty_is_the_value_of_the_attacks_the_decider_takes() {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
        let value = pick(&state, "brute", "archer").value;
        assert!(value > 0.0);
        assert_eq!(penalty(&state), value);
        let (answer, reason) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("claw".into()));
        assert_eq!(reason, format!("brute: Opportunity Attack on archer (claw, expected {value:.1} > reserve 0.0)"));
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
        assert!(plan.reason.contains(&format!("despite {value:.1} opportunity damage")), "{}", plan.reason);
        assert!((plan.survival + value).abs() < 1e-9, "{}", plan.survival);
    }

    #[test]
    fn step_outs_that_draw_no_attack_price_zero() {
        let setups: [fn(&mut EncounterState); 5] = [
            |s| s.combatants[0].action_economy.disengaged = true,
            |s| snapshot(s, "archer").traits.push(AbilityEntry { effects: vec![Effect::NoProvoke], ..melee("flyby", 0, "1d1") }),
            |s| s.combatants[1].conditions.push(crate::encounter::ConditionInstance { condition: Condition::Blinded, duration: crate::effect::Duration::Permanent, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None }),
            |s| snapshot(s, "brute").actions = vec![ranged("sling", 5, "1d4")],
            |s| {
                snapshot(s, "brute").actions = vec![melee("claw", 5, "1d4")];
                snapshot(s, "brute").reactions.push(ac_reaction("parry", 5, "any"));
                snapshot(s, "archer").actions = vec![ranged("bow", 8, "4d10")];
            },
        ];
        for (i, setup) in setups.into_iter().enumerate() {
            let mut state = skirmish();
            setup(&mut state);
            assert_eq!(penalty(&state), 0.0, "setup {i}");
        }
    }

    fn nimble_escape() -> AbilityEntry {
        entry(serde_json::json!({"id": "nimble-escape", "name": "Nimble Escape", "kind": "partly_modeled", "effects": ["disengage"]}))
    }

    /// The skirmish archer with a 4d10 bow, so it steps out to shoot, and Nimble Escape.
    fn escaping_archer() -> EncounterState {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![ranged("bow", 5, "4d10")];
        snapshot(&mut state, "archer").bonus_actions.push(nimble_escape());
        state
    }

    fn extra_action_only(state: &mut EncounterState, only: Vec<ExtraActionUse>) {
        state.active_modifiers = hasted_by("x", "archer");
        for m in &mut state.active_modifiers {
            if let ModifierTarget::ExtraAction { only: uses } = &mut m.target {
                *uses = only.clone();
            }
        }
    }

    #[test]
    fn a_free_bonus_disengage_steps_out_without_the_penalty() {
        let state = escaping_archer();
        let avoided = penalty(&state);
        assert!(avoided > 0.0);
        assert!(choose(&state, "archer", Section::Bonus, &PolicyConstants::default()).is_none(), "never a standalone Disengage");
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.disengage, Some(DisengageBy::Bonus("nimble-escape".into())));
        assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
        assert!(plan.reason.contains(&format!("steps out of melee, nimble-escape avoids {avoided:.1} opportunity damage")), "{}", plan.reason);
        assert!(!plan.reason.contains("despite"), "{}", plan.reason);
        assert!(plan.survival.abs() < 1e-9, "{}", plan.survival);
    }

    #[test]
    fn a_disengage_that_gives_up_a_better_bonus_plan_is_not_taken() {
        let mut state = escaping_archer();
        snapshot(&mut state, "archer").bonus_actions.push(melee("hidden-blade", 9, "8d6"));
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.disengage, None);
        assert!(plan.reason.contains("despite"), "{}", plan.reason);
    }

    #[test]
    fn an_extra_action_disengage_goes_first_at_equal_cost() {
        let mut state = escaping_archer();
        extra_action_only(&mut state, vec![ExtraActionUse::Disengage]);
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.disengage, Some(DisengageBy::Extra));
        assert!(plan.reason.contains("steps out of melee, haste's extra action avoids"), "{}", plan.reason);
        extra_action_only(&mut state, vec![ExtraActionUse::OneAttack, ExtraActionUse::Disengage]);
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.disengage, Some(DisengageBy::Bonus("nimble-escape".into())), "the extra action would shoot");
        snapshot(&mut state, "archer").bonus_actions.clear();
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.disengage, None, "the extra shot is worth more than the attacks it avoids: {}", plan.reason);
    }

    #[test]
    fn a_recharge_disengage_counts_its_resource_cost() {
        let mut state = escaping_archer();
        let hasten = &mut snapshot(&mut state, "archer").bonus_actions[0];
        hasten.id = "hasten".into();
        hasten.usage = Some(Usage::Recharge { dice: "5-6".into(), group: None });
        let avoided = penalty(&state);
        let mut constants = PolicyConstants::default();
        constants.weights.resource_cost = avoided + 1.0;
        let plan = choose(&state, "archer", Section::Action, &constants).unwrap();
        assert_eq!(plan.disengage, None, "{}", plan.reason);
        constants.weights.resource_cost = avoided / 2.0;
        let plan = choose(&state, "archer", Section::Action, &constants).unwrap();
        assert_eq!(plan.disengage, Some(DisengageBy::Bonus("hasten".into())), "{}", plan.reason);
        let plain = {
            let mut s = state.clone();
            snapshot(&mut s, "archer").bonus_actions.clear();
            choose(&s, "archer", Section::Action, &constants).unwrap()
        };
        assert!((plan.score - plain.score - avoided / 2.0).abs() < 1e-9, "{} vs {}", plan.score, plain.score);
        snapshot(&mut state, "archer").bonus_actions.push(nimble_escape());
        let plan = choose(&state, "archer", Section::Action, &constants).unwrap();
        assert_eq!(plan.disengage, Some(DisengageBy::Bonus("nimble-escape".into())));
        assert!((plan.score - plain.score - avoided).abs() < 1e-9, "an at-will Disengage listed after a recharge one costs nothing: {} vs {}", plan.score, plain.score);
    }

    #[test]
    fn after_a_spent_disengage_the_recompute_steps_out_for_free() {
        let mut state = escaping_archer();
        state.combatants[0].action_economy.disengaged = true;
        state.combatants[0].action_economy.bonus_action_used = true;
        assert!(choose(&state, "archer", Section::Bonus, &PolicyConstants::default()).is_none());
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.disengage, None);
        assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
        assert!(!plan.reason.contains("opportunity damage"), "{}", plan.reason);
        assert!(plan.survival.abs() < 1e-9);
    }

    #[test]
    fn a_free_disengage_caps_what_a_teleport_avoids() {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![misty_step()];
        assert!(teleport_value(&state) > 0.0);
        snapshot(&mut state, "archer").bonus_actions.push(nimble_escape());
        assert_eq!(teleport_value(&state), 0.0);
    }

    #[test]
    fn an_attack_that_drops_the_mover_adds_its_threat() {
        let mut state = skirmish();
        state.combatants[0].hp = 1;
        let constants = PolicyConstants::default();
        let threat = ctx(&state, &constants).threat(&state.combatants[0]);
        let p = pick(&state, "brute", "archer");
        assert!(p.drops && threat > 0.0);
        assert!((p.value - (1.0 + threat)).abs() < 1e-9, "{} vs 1 + {threat}", p.value);
    }

    #[test]
    fn the_opportunity_attack_is_the_best_melee_leaf_with_ties_in_stat_block_order() {
        let mut state = skirmish();
        let brute = snapshot(&mut state, "brute");
        brute.actions.push(melee("bite", 5, "2d10"));
        brute.actions.push(melee("rake", 5, "2d10"));
        brute.actions.insert(0, entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled",
            "effects": [{"multiattack": {"steps": [{"action": {"action_id": "rake", "count": 1}}, {"action": {"action_id": "claw", "count": 1}}]}}]})));
        assert_eq!(pick(&state, "brute", "archer").attack_id, "bite");
    }

    #[test]
    fn the_reserve_counts_only_matching_attack_rolls() {
        let mut state = skirmish();
        snapshot(&mut state, "brute").reactions.push(ac_reaction("guard", 2, "any"));
        assert!(reserve(&state, "brute") > 0.0);
        snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({
            "id": "breath", "name": "Breath", "kind": "modeled",
            "effects": [{"saving_throw": {"ability": "dex", "dc": 15, "half_on_success": true, "no_damage_on_success": false,
                "repeat_save": null, "two_stage": null, "hp_gate": null, "creature_type_gate": null, "damage": [{"dice": "8d6", "type": "fire"}]}}]}))];
        assert_eq!(reserve(&state, "brute"), 0.0, "save damage adds nothing");
        let (answer, _) = decide_reaction(&state, &opportunity_window("brute", "archer", &["claw"]), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("claw".into()));
        snapshot(&mut state, "archer").actions = vec![AbilityEntry {
            effects: vec![Effect::Heal(crate::effect::Heal { dice: Some("2d8".into()), modifier: 3, spellcasting_modifier: false })],
            ..melee("mend", 0, "1d1")
        }];
        assert_eq!(reserve(&state, "brute"), 0.0, "healing adds nothing");

        let mut state = skirmish();
        snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
        assert_eq!(reserve(&state, "brute"), 0.0, "Parry ignores the bow");
        snapshot(&mut state, "archer").actions.push(melee("knife", 5, "1d4"));
        assert!(reserve(&state, "brute") > 0.0, "Parry counts the knife");
    }

    #[test]
    fn a_reserve_never_exceeds_the_largest_single_hit() {
        let mut state = skirmish();
        snapshot(&mut state, "brute").reactions.push(ac_reaction("ward", 5, "any"));
        snapshot(&mut state, "archer").actions = vec![
            ranged("bow", 20, "1d6"),
            entry(serde_json::json!({"id": "volley", "name": "Volley", "kind": "modeled",
                "effects": [{"multiattack": {"steps": [{"action": {"action_id": "bow", "count": 8}}]}}]})),
        ];
        assert!((reserve(&state, "brute") - 3.5).abs() < 1e-9, "{}", reserve(&state, "brute"));
    }

    #[test]
    fn a_knight_with_parry_attacks_the_level_11_party_above_its_largest_hit() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let knight: StatBlock = serde_json::from_str(&std::fs::read_to_string(root.join("data/fixtures/knight.json")).unwrap()).unwrap();
        let mut blocks = vec![knight.clone()];
        let mut combatants = vec![fighter("knight", "monsters", knight.hit_points.average)];
        for archetype in crate::party::ARCHETYPES {
            let id = crate::party::block_id(archetype, 11);
            let pc: StatBlock = serde_json::from_str(&std::fs::read_to_string(root.join(format!("data/party/standard/{id}.json"))).unwrap()).unwrap();
            combatants.push(fighter(&id, "party", pc.hit_points.average));
            blocks.push(pc);
        }
        let mut state = encounter(blocks, combatants);
        let ids: Vec<String> = state.combatants[1..].iter().map(|c| c.id.clone()).collect();
        for id in &ids {
            engage(&mut state, "knight", id);
        }
        state.combatants.iter_mut().find(|c| c.id == "standard-caster-11").unwrap().hp = 1;
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let knight = ctx.combatant("knight").unwrap();
        let (_, largest) = ctx.incoming_rolls(knight, Rolls::Attacks(AttackFilter::Melee));
        let held = ctx.reaction_reserve(knight);
        assert!(held > 0.0 && held <= largest + 1e-9, "{held} vs {largest}");
        let mut above = 0;
        for id in &ids {
            let decision = ctx.opportunity_decision(knight, ctx.combatant(id).unwrap());
            let value = decision.pick.as_ref().unwrap().value;
            assert_eq!(decision.taken().is_some(), value > held, "{id}");
            if value > largest {
                assert!(decision.taken().is_some(), "{id}");
                above += 1;
            }
        }
        assert!(above > 0, "no party member is worth more than the largest hit {largest}");
    }

    #[test]
    fn the_penalty_and_reserve_stop_at_the_nesting_limit_and_teleports_return() {
        let mut state = skirmish();
        snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
        snapshot(&mut state, "archer").actions.push(entry(serde_json::json!({"id": "misty-step", "name": "Misty Step", "kind": "modeled",
            "effects": [{"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]})));
        assert!(choose(&state, "archer", Section::Action, &PolicyConstants::default()).is_some());
        snapshot(&mut state, "archer").actions.push(melee("knife", 5, "1d4"));
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let (archer, brute) = (ctx.combatant("archer").unwrap(), ctx.combatant("brute").unwrap());
        assert!(ctx.reaction_reserve(brute) > 0.0);
        ctx.threat_nesting.set(MAX_THREAT_NESTING);
        assert_eq!(ctx.step_out_penalty(archer, &[brute]), 0.0);
        assert_eq!(ctx.reaction_reserve(brute), 0.0);
        assert!(ctx.opportunity_value(brute, archer).is_none());
    }

    #[test]
    fn hit_windows_take_the_cheapest_reaction_that_stops_the_hit() {
        let mut state = skirmish();
        let brute = snapshot(&mut state, "brute");
        brute.reactions.push(ac_reaction("ward", 5, "any"));
        brute.reactions.push(ac_reaction("parry", 2, "any"));
        brute.reactions[0].usage = Some(Usage::PerDay { uses: 1, group: None });
        let hit = |total: i32, critical: bool| ReactionWindow {
            reactor_id: "brute".into(),
            trigger: WindowTrigger::Hit { attacker_id: "archer".into(), total, ac: 12, critical },
            options: ["ward", "parry"].iter().map(|id| crate::reaction::ReactionOption { id: id.to_string(), name: id.to_string() }).collect(),
        };
        let decide = |w: &ReactionWindow| decide_reaction(&state, w, &PolicyConstants::default());
        assert_eq!(decide(&hit(13, false)), (ReactionAnswer::Take("parry".into()), "brute: parry (13 vs AC 12+2 turns the hit into a miss)".into()));
        assert_eq!(decide(&hit(15, false)).0, ReactionAnswer::Take("ward".into()));
        assert_eq!(decide(&hit(17, false)), (ReactionAnswer::Pass, "brute: holds its reaction (17 vs AC 12+5 still hits)".into()));
        assert_eq!(decide(&hit(13, true)).0, ReactionAnswer::Pass);
    }

    fn counter_window(spell: &str, level: u8, target: &str) -> ReactionWindow {
        ReactionWindow {
            reactor_id: "brute".into(),
            trigger: WindowTrigger::SpellCast { caster_id: "archer".into(), spell_id: spell.into(), level, target_ids: vec![target.into()], origin: None },
            options: vec![crate::reaction::ReactionOption { id: "counter".into(), name: "Counter".into() }],
        }
    }

    fn countering() -> EncounterState {
        let mut state = skirmish();
        snapshot(&mut state, "brute").reactions.push(entry(serde_json::json!({"id": "counter", "name": "Counter", "kind": "modeled",
            "trigger": {"spell_cast": {"caster": "enemy"}},
            "effects": [{"cast": {"spell_id": "counterspell", "slot_level": null, "upcast": false}}]})));
        set_counter_dc(&mut state, 40);
        state
    }

    fn set_counter_dc(state: &mut EncounterState, save_dc: i32) {
        snapshot(state, "brute").spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc, attack_bonus: 0 });
    }

    #[test]
    fn a_counter_is_priced_by_the_chance_it_lands_and_the_costs_are_not() {
        let mut state = countering();
        set_counter_dc(&mut state, 14);
        snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
        combatant(&mut state, "brute").hp = 8;
        let window = counter_window("fireball", 3, "brute");
        let mut constants = PolicyConstants::default();
        assert_eq!(
            decide_reaction(&state, &window, &constants),
            (ReactionAnswer::Take("counter".into()), "brute: Counter on archer's fireball (expected 5.2 = 8.0 × 0.65 + effects 0.0 > reserve 0.0 + use 0.0 + cost 0.0)".into())
        );
        constants.weights.resource_cost = 6.0;
        assert_eq!(
            decide_reaction(&state, &window, &constants),
            (ReactionAnswer::Pass, "brute: holds its reaction against archer's fireball (expected 5.2 = 8.0 × 0.65 + effects 0.0 <= reserve 0.0 + use 0.0 + cost 6.0)".into())
        );
    }

    #[test]
    fn a_counter_lands_only_as_often_as_the_engine_will_roll_it() {
        let reason = |state: &EncounterState| decide_reaction(state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()).1;
        let mut state = countering();
        set_counter_dc(&mut state, 14);
        combatant(&mut state, "brute").hp = 8;
        snapshot(&mut state, "archer").saving_throws.insert(crate::stat_block::Ability::Con, 5);
        assert!(reason(&state).contains("= 8.0 × 0.40 + effects 0.0 >"), "{}", reason(&state));
        snapshot(&mut state, "brute").reactions[0].effects = vec![Effect::CounterSpell(crate::effect::CounterSpell { dc: 20 })];
        assert!(reason(&state).contains("= 8.0 × 0.70 + effects 0.0 >"), "{}", reason(&state));
        snapshot(&mut state, "brute").reactions[0].effects = vec![];
        assert_eq!(reason(&state), "brute: holds its reaction against archer's fireball (expected 0.0 = 8.0 × 0.00 + effects 0.0 <= reserve 0.0 + use 0.0 + cost 0.0)");
    }

    fn combatant<'a>(state: &'a mut EncounterState, id: &str) -> &'a mut Combatant {
        state.combatants.iter_mut().find(|c| c.id == id).unwrap()
    }

    #[test]
    fn a_counter_stops_at_what_the_cast_can_deal_and_logs_why() {
        let mut state = countering();
        combatant(&mut state, "brute").hp = 5;
        assert_eq!(
            decide_reaction(&state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()),
            (ReactionAnswer::Take("counter".into()), "brute: Counter on archer's fireball (expected 5.0 = 5.0 × 1.00 + effects 0.0 > reserve 0.0 + use 0.0 + cost 0.0)".into())
        );
    }

    #[test]
    fn a_counter_must_beat_the_reserve_and_its_usage_cost() {
        let mut state = countering();
        snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
        let window = counter_window("fireball", 3, "brute");
        let mut constants = PolicyConstants::default();
        constants.weights.resource_cost = 100.0;
        let (answer, reason) = decide_reaction(&state, &window, &constants);
        assert_eq!(answer, ReactionAnswer::Pass);
        assert!(reason.starts_with("brute: holds its reaction against archer's fireball (expected "), "{reason}");
        assert!(reason.ends_with("<= reserve 0.0 + use 0.0 + cost 100.0)"), "{reason}");
        constants.weights.resource_cost = 1.0;
        assert_eq!(decide_reaction(&state, &window, &constants).0, ReactionAnswer::Take("counter".into()));
    }

    #[test]
    fn a_held_shield_is_the_reserve_a_counter_must_beat() {
        let mut state = countering();
        snapshot(&mut state, "brute").reactions.push(ac_reaction("ward", 5, "any"));
        let held = reserve(&state, "brute");
        assert!(held > 1.0, "{held}");
        let window = counter_window("fireball", 3, "brute");
        let constants = PolicyConstants::default();
        combatant(&mut state, "brute").hp = 1;
        assert_eq!(
            decide_reaction(&state, &window, &constants),
            (ReactionAnswer::Pass, format!("brute: holds its reaction against archer's fireball (expected 1.0 = 1.0 × 1.00 + effects 0.0 <= reserve {held:.1} + use 0.0 + cost 0.0)"))
        );
        combatant(&mut state, "brute").hp = held.ceil() as i32 + 1;
        let (answer, reason) = decide_reaction(&state, &window, &constants);
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
        assert!(reason.ends_with(&format!("> reserve {held:.1} + use 0.0 + cost 0.0)")), "{reason}");
    }

    /// The counter and a Shield-like ward drawing on one per-day pool of `uses`.
    fn shared_pool(uses: u32) -> EncounterState {
        let mut state = countering();
        let brute = snapshot(&mut state, "brute");
        let pool = || Some(Usage::PerDay { uses, group: Some("pm".into()) });
        brute.reactions[0].usage = pool();
        let mut ward = ac_reaction("ward", 5, "any");
        ward.usage = pool();
        brute.reactions.push(ward);
        state
    }

    fn use_term(state: &EncounterState) -> String {
        let reason = decide_reaction(state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()).1;
        let at = reason.find("+ use ").unwrap_or_else(|| panic!("{reason}")) + "+ use ".len();
        reason[at..].split_whitespace().next().unwrap().to_string()
    }

    #[test]
    fn a_counter_pays_the_reserve_again_when_it_leaves_the_shared_pool_short() {
        let state = shared_pool(1);
        let held = reserve(&state, "brute");
        assert!(held > 1.0, "{held}");
        assert_eq!(use_term(&state), format!("{held:.1}"));
        let reason = decide_reaction(&state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()).1;
        assert!(reason.contains(&format!("reserve {held:.1} + use {held:.1} + cost 0.0")), "{reason}");
        // The counter leaves 2 uses and the fight has about 5.9 rounds left.
        let mut state = shared_pool(3);
        assert_eq!(use_term(&state), format!("{held:.1}"));
        // Spent uses count: one left before the counter, none after.
        state.combatants[1].resources.insert("brute:pm".into(), 2);
        assert_eq!(use_term(&state), format!("{held:.1}"));
    }

    #[test]
    fn a_counter_pays_no_use_cost_when_the_shared_pool_outlasts_the_fight() {
        let state = shared_pool(30);
        assert_eq!(use_term(&state), "0.0");
        // Rounds left is the unrounded real number: a pool that holds exactly that many is enough.
        let constants = PolicyConstants::default();
        let rounds = {
            let ctx = ctx(&state, &constants);
            ctx.rounds_left(ctx.combatant("brute").unwrap()).min(ctx.rounds_left(ctx.combatant("archer").unwrap()))
        };
        assert!(rounds > 1.0 && rounds < 7.0, "{rounds}");
        let uses = rounds.ceil() as u32 + 1;
        assert_eq!(use_term(&shared_pool(uses)), "0.0", "{rounds}");
        assert_ne!(use_term(&shared_pool(uses - 1)), "0.0", "{rounds}");
    }

    #[test]
    fn an_unlimited_counter_and_a_counter_only_pool_pay_no_use_cost() {
        let mut state = countering();
        snapshot(&mut state, "brute").reactions.push(ac_reaction("ward", 5, "any"));
        assert_eq!(use_term(&state), "0.0");
        let mut state = countering();
        snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 1, group: Some("pm".into()) });
        assert_eq!(use_term(&state), "0.0");
        let mut state = shared_pool(1);
        snapshot(&mut state, "brute").reactions[1].usage = Some(Usage::PerDay { uses: 1, group: Some("other".into()) });
        assert_eq!(use_term(&state), "0.0");
        let mut state = shared_pool(1);
        snapshot(&mut state, "brute").reactions[1] = {
            let mut ward = ac_reaction("ward", 0, "any");
            ward.usage = Some(Usage::PerDay { uses: 1, group: Some("pm".into()) });
            ward
        };
        assert_eq!(use_term(&state), "0.0", "a pool shared with a reaction that has no reserve is a counter-only pool");
    }

    #[test]
    fn a_lone_casters_rounds_left_come_from_the_opposing_side() {
        let mut state = shared_pool(2);
        snapshot(&mut state, "brute").actions.clear();
        let constants = PolicyConstants::default();
        {
            let ctx = ctx(&state, &constants);
            assert_eq!(ctx.rounds_left(ctx.combatant("brute").unwrap()), f64::from(BUFF_HORIZON));
        }
        // The brute deals nothing, so its own rounds left is the buff horizon of 2 and the pool's one
        // use left after the counter is short of it. The archer drops the brute inside one round.
        assert_ne!(use_term(&state), "0.0");
        combatant(&mut state, "brute").hp = 1;
        assert_eq!(use_term(&state), "0.0");
    }

    #[test]
    fn a_cast_worth_nothing_is_never_countered() {
        let state = countering();
        assert_eq!(
            decide_reaction(&state, &counter_window("misty-step", 2, "archer"), &PolicyConstants::default()),
            (ReactionAnswer::Pass, "brute: holds its reaction against archer's misty-step (no damage, healing, control or buff to deny)".into())
        );
    }

    fn spell_trigger() -> serde_json::Value {
        serde_json::json!({"spell_cast": {"caster": "enemy"}})
    }

    /// A spell-cast reaction that fires a ranged attack at the caster.
    fn fire_at(id: &str, dice: &str) -> AbilityEntry {
        entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "trigger": spell_trigger(), "effects": [{"attack": {"modifier": 5,
            "range": [80, 320], "target_count": 1, "damage": [{"dice": dice, "type": "fire"}]}}]}))
    }

    fn window_of(options: &[&str], spell: &str, level: u8) -> ReactionWindow {
        let mut window = counter_window(spell, level, "brute");
        window.options = options.iter().map(|id| crate::reaction::ReactionOption { id: id.to_string(), name: id.to_string() }).collect();
        window
    }

    fn effects_of(state: &EncounterState, reactor: &str, reaction: &str) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let reactor = ctx.combatant(reactor).unwrap();
        let block = ctx.block(reactor).unwrap();
        let reaction = block.reactions.iter().find(|r| r.id == reaction).unwrap();
        ctx.reaction_effects_value(reactor, block, reaction, ctx.combatant("archer").unwrap())
    }

    fn limited_pool(reaction: &mut AbilityEntry) {
        reaction.usage = Some(Usage::PerDay { uses: 3, group: None });
    }

    #[test]
    fn a_damage_only_reaction_is_taken_when_its_effects_beat_the_costs_and_held_when_not() {
        let mut state = skirmish();
        let mut shot = fire_at("shot", "6d6");
        limited_pool(&mut shot);
        snapshot(&mut state, "brute").reactions.push(shot);
        let effects = effects_of(&state, "brute", "shot");
        assert!(effects > 0.0, "{effects}");
        let window = window_of(&["shot"], "fireball", 3);
        let mut constants = PolicyConstants::default();
        constants.weights.resource_cost = 0.0;
        let (answer, reason) = decide_reaction(&state, &window, &constants);
        assert_eq!(answer, ReactionAnswer::Take("shot".into()), "{reason}");
        assert!(reason.contains(&format!("+ effects {effects:.1}")), "{reason}");
        assert!(reason.contains("× 0.00 + effects"), "a reaction that counters nothing lands no counter: {reason}");
        constants.weights.resource_cost = effects + 1.0;
        let (answer, reason) = decide_reaction(&state, &window, &constants);
        assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
        assert!(reason.contains(&format!("<= reserve 0.0 + use 0.0 + cost {:.1})", effects + 1.0)), "{reason}");
        let mut with_ward = state.clone();
        snapshot(&mut with_ward, "brute").reactions.push(ac_reaction("ward", 5, "any"));
        let held = reserve(&with_ward, "brute");
        constants.weights.resource_cost = 0.0;
        assert!(held > 0.0, "the ward must set a reserve: {held}");
        let expected = if effects > held { ReactionAnswer::Take("shot".into()) } else { ReactionAnswer::Pass };
        assert_eq!(decide_reaction(&with_ward, &window, &constants).0, expected, "effects {effects:.1} vs reserve {held:.1}");
    }

    #[test]
    fn a_cheaper_rider_no_longer_hides_a_counterspell() {
        let mut state = countering();
        snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
        snapshot(&mut state, "brute").reactions.push(fire_at("nick", "1d4"));
        let rider = effects_of(&state, "brute", "nick");
        let mut constants = PolicyConstants::default();
        constants.weights.resource_cost = 0.0;
        let (answer, reason) = decide_reaction(&state, &window_of(&["counter", "nick"], "fireball", 3), &constants);
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "the unlimited rider (effects {rider:.1}) is the cheaper key: {reason}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["nick", "counter"], "fireball", 3), &constants);
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    }

    #[test]
    fn a_counterspell_with_a_damage_rider_adds_the_riders_value() {
        let mut state = countering();
        combatant(&mut state, "brute").hp = 8;
        let plain = decide_reaction(&state, &window_of(&["counter"], "fireball", 3), &PolicyConstants::default()).1;
        assert!(plain.contains("= 8.0 × 1.00 + effects 0.0 >"), "{plain}");
        let rider = fire_at("rider", "6d6").effects;
        snapshot(&mut state, "brute").reactions[0].effects.extend(rider);
        let effects = effects_of(&state, "brute", "counter");
        assert!(effects > 0.0, "{effects}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["counter"], "fireball", 3), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
        assert!(reason.contains(&format!("= 8.0 × 1.00 + effects {effects:.1} >")), "{reason}");
    }

    #[test]
    fn a_reaction_with_effects_is_priced_against_a_cast_worth_nothing_and_a_pure_counter_holds() {
        let mut state = countering();
        snapshot(&mut state, "brute").reactions.push(fire_at("shot", "6d6"));
        let (answer, reason) = decide_reaction(&state, &window_of(&["shot"], "misty-step", 2), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("shot".into()), "{reason}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["counter"], "misty-step", 2), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
        assert!(reason.contains("no damage, healing, control or buff to deny"), "{reason}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["counter", "shot"], "misty-step", 2), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("shot".into()), "{reason}");
    }

    #[test]
    fn equal_net_counters_keep_the_cheapest_key() {
        let mut state = countering();
        let mut twin = state.stat_blocks.iter().find(|s| s.id == "brute").unwrap().stat_block.reactions[0].clone();
        twin.id = "twin".into();
        twin.name = "Twin".into();
        limited_pool(&mut twin);
        snapshot(&mut state, "brute").reactions.push(twin);
        let mut constants = PolicyConstants::default();
        constants.weights.resource_cost = 0.0;
        combatant(&mut state, "brute").hp = 8;
        for options in [["counter", "twin"], ["twin", "counter"]] {
            let (answer, reason) = decide_reaction(&state, &window_of(&options, "fireball", 3), &constants);
            assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
        }
        snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
        for options in [["counter", "twin"], ["twin", "counter"]] {
            let (answer, reason) = decide_reaction(&state, &window_of(&options, "fireball", 3), &constants);
            assert_eq!(answer, ReactionAnswer::Take(options[0].into()), "equal keys fall to the first offered: {reason}");
        }
    }

    #[test]
    fn a_limited_non_counter_reaction_pays_the_cost_and_the_use() {
        let mut state = skirmish();
        let brute = snapshot(&mut state, "brute");
        let pool = || Some(Usage::PerDay { uses: 1, group: Some("pm".into()) });
        let mut ward = ac_reaction("ward", 5, "any");
        ward.usage = pool();
        let mut shot = fire_at("shot", "6d6");
        shot.usage = pool();
        brute.reactions.push(ward);
        brute.reactions.push(shot);
        let held = reserve(&state, "brute");
        assert!(held > 1.0, "{held}");
        let cost = PolicyConstants::default().weights.resource_cost;
        let effects = effects_of(&state, "brute", "shot");
        let (answer, reason) = decide_reaction(&state, &window_of(&["shot"], "fireball", 3), &PolicyConstants::default());
        let paid = held + held + cost;
        let (cmp, expected) = if effects > paid { (">", ReactionAnswer::Take("shot".into())) } else { ("<=", ReactionAnswer::Pass) };
        assert_eq!(answer, expected, "effects {effects:.1} vs reserve + use + cost {paid:.1}: {reason}");
        assert!(reason.contains(&format!("{cmp} reserve {held:.1} + use {held:.1} + cost {cost:.1})")), "{reason}");
        let mut cheap = PolicyConstants::default();
        cheap.weights.resource_cost = 0.0;
        let (_, free) = decide_reaction(&state, &window_of(&["shot"], "fireball", 3), &cheap);
        assert!(free.contains(&format!("reserve {held:.1} + use {held:.1} + cost 0.0)")), "the cost term moves with the constant: {free}");
    }

    #[test]
    fn a_reactions_timed_modifier_scores_for_the_reactor_and_never_helps_the_caster() {
        let mut state = skirmish();
        let modifier = |bearer: &str, add: i32| entry(serde_json::json!({"id": "mod", "name": "Mod", "kind": "modeled", "trigger": spell_trigger(),
            "effects": [{"timed_modifier": {"bearer": bearer, "change": {"add": add}, "duration": {"rounds": 2},
                "source_ability": "mod", "target": {"armor_class": null}}}]}));
        let score = |state: &mut EncounterState, reaction: AbilityEntry| {
            snapshot(state, "brute").reactions.retain(|r| r.id != "mod");
            snapshot(state, "brute").reactions.push(reaction);
            effects_of(state, "brute", "mod")
        };
        let own = score(&mut state, modifier("self", 3));
        assert!(own > 0.0, "an AC bonus on the reactor is worth something: {own}");
        let debuff = score(&mut state, modifier("target", -2));
        assert!(debuff > 0.0, "an AC penalty on the casting enemy is worth something: {debuff}");
        let buff = score(&mut state, modifier("target", 2));
        assert_eq!(buff, 0.0, "an AC bonus on the casting enemy is worth nothing, never a gain: {buff}");
    }

    #[test]
    fn a_cast_reactions_bound_effects_score_against_the_caster() {
        let mut state = skirmish();
        let burn = entry(serde_json::json!({"id": "burn", "name": "Burn", "kind": "modeled", "trigger": spell_trigger(),
            "effects": [{"cast": {"spell_id": "fireball", "slot_level": 3, "upcast": false}}]}));
        snapshot(&mut state, "brute").reactions.push(burn);
        set_counter_dc(&mut state, 14);
        let effects = effects_of(&state, "brute", "burn");
        assert!(effects > 0.0, "{effects}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["burn"], "fireball", 3), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("burn".into()), "{reason}");
        assert!(reason.contains(&format!("+ effects {effects:.1}")), "{reason}");
        let weak = effects_of(&{
            let mut weak = state.clone();
            combatant(&mut weak, "archer").hp = 1;
            weak
        }, "brute", "burn");
        assert!(weak < effects, "damage stops at the caster's hit points: {weak} vs {effects}");
    }

    #[test]
    fn a_heal_reaction_scores_on_the_caster_and_is_not_taken() {
        let mut state = skirmish();
        combatant(&mut state, "archer").hp = 5;
        let mend = entry(serde_json::json!({"id": "mend", "name": "Mend", "kind": "modeled", "trigger": spell_trigger(),
            "effects": [{"heal": {"dice": "4d8", "spellcasting_modifier": false}}]}));
        snapshot(&mut state, "brute").reactions.push(mend);
        let effects = effects_of(&state, "brute", "mend");
        assert!(effects < 0.0, "healing the casting enemy counts against the reactor: {effects}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["mend"], "fireball", 3), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
    }

    #[test]
    fn a_reaction_the_engine_refuses_is_never_taken() {
        let mut state = countering();
        let charge = entry(serde_json::json!({"id": "charge", "name": "Charge", "kind": "modeled", "trigger": spell_trigger(),
            "effects": [{"move_then_attack": {"move_feet": 60, "attack_id": "claw"}}]}));
        snapshot(&mut state, "brute").reactions.push(charge);
        let (answer, reason) = decide_reaction(&state, &window_of(&["charge"], "fireball", 3), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
        assert!(reason.contains("no offered reaction the engine would resolve"), "{reason}");
        let (answer, reason) = decide_reaction(&state, &window_of(&["charge", "counter"], "fireball", 3), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    }

    #[test]
    fn a_limited_counter_denies_a_buff() {
        let state = countering();
        let (answer, reason) = decide_reaction(&state, &counter_window("haste", 3, "archer"), &PolicyConstants::default());
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    }

    fn haste_party() -> EncounterState {
        let mut squire = block("squire", 30, 5);
        squire.actions.clear();
        let mut state = caster_with(vec![squire]);
        only_haste(&mut state);
        state
    }

    fn denied(state: &EncounterState, spell: &str, level: u8, targets: &[&str]) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let ids: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
        ctx.cast_value(ctx.combatant("standard-caster-05").unwrap(), spell, level, &ids, None).0
    }

    fn homebrew(state: &mut EncounterState, id: &str, effects: serde_json::Value) {
        state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": id, "name": id, "level": 2, "casting_time": "action",
            "concentration": false, "source": "homebrew", "pasted_source": "x", "effects": effects})).unwrap());
    }

    fn ac_bonus(bearer: &str, source: &str) -> serde_json::Value {
        serde_json::json!({"timed_modifier": {"bearer": bearer, "change": {"add": 2}, "duration": {"rounds": 10},
            "source_ability": source, "target": {"armor_class": null}}})
    }

    #[test]
    fn a_counter_values_a_buff_as_the_casters_plan_scores_it() {
        let state = haste_party();
        let plan = choose_action(&state, "standard-caster-05");
        assert_eq!(plan.targets, ["squire"]);
        let value = denied(&state, "haste", 3, &["squire"]);
        assert!(value > 0.0 && (value - plan.score).abs() < 1e-9, "{value} {}", plan.score);
    }

    #[test]
    fn a_buff_already_on_its_target_is_nothing_to_deny() {
        let mut state = haste_party();
        state.active_modifiers = hasted_by("someone", "squire");
        assert_eq!(denied(&state, "haste", 3, &["squire"]), 0.0);
    }

    #[test]
    fn a_buff_on_several_targets_is_worth_each_of_them_once() {
        let mut state = haste_party();
        homebrew(&mut state, "group-ward", serde_json::json!([ac_bonus("target", "group-ward")]));
        let (caster, squire) = (denied(&state, "group-ward", 2, &["standard-caster-05"]), denied(&state, "group-ward", 2, &["squire"]));
        let both = denied(&state, "group-ward", 2, &["standard-caster-05", "squire", "squire"]);
        assert!(caster + squire > 0.0 && (both - caster - squire).abs() < 1e-9, "{both} {caster} {squire}");
    }

    #[test]
    fn a_self_buff_counts_once_whether_or_not_the_cast_names_a_target() {
        let mut state = haste_party();
        homebrew(&mut state, "iron-skin", serde_json::json!([ac_bonus("self", "iron-skin")]));
        let bare = denied(&state, "iron-skin", 2, &[]);
        assert!(bare > 0.0);
        assert_eq!(denied(&state, "iron-skin", 2, &["standard-caster-05"]), bare);
    }

    #[test]
    fn a_cast_that_also_attacks_counts_only_the_casters_own_modifiers() {
        let mut state = haste_party();
        let bolt = serde_json::json!({"attack": {"attack_type": "ranged", "modifier": 5, "range": [60, 60], "target_count": 1,
            "damage": [{"dice": "2d6", "modifier": 0, "type": "fire"}], "on_hit": []}});
        homebrew(&mut state, "bolt", serde_json::json!([bolt]));
        homebrew(&mut state, "warded-bolt", serde_json::json!([bolt, ac_bonus("self", "warded-bolt")]));
        homebrew(&mut state, "marking-bolt", serde_json::json!([bolt, ac_bonus("target", "marking-bolt")]));
        homebrew(&mut state, "ward", serde_json::json!([ac_bonus("self", "ward")]));
        let damage = denied(&state, "bolt", 2, &["ogre"]);
        let own = denied(&state, "ward", 2, &[]);
        assert!((denied(&state, "warded-bolt", 2, &["ogre"]) - damage - own).abs() < 1e-9);
        assert_eq!(denied(&state, "marking-bolt", 2, &["ogre"]), damage);
    }

    #[test]
    fn a_heal_counts_what_it_restores_and_a_revival_counts_the_ally_it_returns() {
        let mut state = countering();
        combatant(&mut state, "archer").hp = 18;
        let reason = decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &PolicyConstants::default()).1;
        assert_eq!(reason, "brute: Counter on archer's cure-wounds (expected 2.0 = 2.0 × 1.00 + effects 0.0 > reserve 0.0 + use 0.0 + cost 0.0)");
        combatant(&mut state, "archer").hp = 20;
        assert_eq!(decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &PolicyConstants::default()).0, ReactionAnswer::Pass);
        let archer = combatant(&mut state, "archer");
        archer.hp = 0;
        archer.end_state = EndState::Unconscious;
        let constants = PolicyConstants::default();
        let expected = {
            let ctx = ctx(&state, &constants);
            2.0 * ctx.revived_threat(ctx.combatant("archer").unwrap())
        };
        assert!(expected > 0.0);
        let reason = decide_reaction(&state, &counter_window("cure-wounds", 1, "archer"), &constants).1;
        assert!(reason.contains(&format!("expected {expected:.1} = {expected:.1} × 1.00 + effects 0.0 >")), "{reason}");
    }

    fn counter_window_from(spell: &str, level: u8, target: &str, origin: Option<&str>) -> ReactionWindow {
        let mut window = counter_window(spell, level, target);
        let WindowTrigger::SpellCast { origin: slot, .. } = &mut window.trigger else { unreachable!() };
        *slot = origin.map(str::to_string);
        window
    }

    /// The archer holds a `mend` action that casts Cure Wounds, with a spell slot and the given
    /// usage, and its ally downed; the brute holds the counter.
    fn reviver(usage: Option<serde_json::Value>) -> EncounterState {
        let mut state = countering();
        let archer = snapshot(&mut state, "archer");
        archer.spell_slots = Some(vec![2]);
        let mut mend = serde_json::json!({"id": "mend", "name": "Mend", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "cure-wounds", "slot_level": 1, "upcast": false}}]});
        if let Some(usage) = usage {
            mend["usage"] = usage;
        }
        archer.actions.push(entry(mend));
        let archer = combatant(&mut state, "archer");
        archer.hp = 0;
        archer.end_state = EndState::Unconscious;
        state
    }

    fn revive_reason(state: &EncounterState, origin: Option<&str>) -> (f64, String) {
        let constants = PolicyConstants::default();
        let one_round = {
            let ctx = ctx(state, &constants);
            ctx.revived_threat(ctx.combatant("archer").unwrap())
        };
        assert!(one_round > 0.0);
        let reason = decide_reaction(state, &counter_window_from("cure-wounds", 1, "archer", origin), &constants).1;
        (one_round, reason)
    }

    #[test]
    fn a_revive_the_caster_can_redo_is_worth_one_round_of_the_revived_ally() {
        let state = reviver(None);
        let (one_round, reason) = revive_reason(&state, Some("mend"));
        assert!(reason.contains("on archer's cure-wounds revive 1 round (expected"), "{reason}");
        assert!(reason.contains(&format!("expected {one_round:.1} = {one_round:.1} × 1.00")), "{reason}");
        let (_, reason) = revive_reason(&reviver(Some(serde_json::json!({"per_day": {"uses": 3}}))), Some("mend"));
        assert!(reason.contains("revive 1 round"), "a limited heal with a use left after this one: {reason}");
    }

    #[test]
    fn a_revive_the_caster_cannot_redo_keeps_the_planners_two_rounds() {
        let (one_round, reason) = revive_reason(&reviver(None), None);
        assert!(!reason.contains("revive 1 round"), "{reason}");
        assert!(reason.contains(&format!("expected {:.1} = {:.1} ×", 2.0 * one_round, 2.0 * one_round)), "{reason}");
        let mut state = reviver(Some(serde_json::json!({"per_day": {"uses": 2}})));
        combatant(&mut state, "archer").resources.insert("archer:mend".into(), 2);
        let (one_round, reason) = revive_reason(&state, Some("mend"));
        assert!(!reason.contains("revive 1 round"), "the second cast of a 2/day heal is the last: {reason}");
        assert!(reason.contains(&format!("expected {:.1} = {:.1} ×", 2.0 * one_round, 2.0 * one_round)), "{reason}");
        let mut state = reviver(None);
        combatant(&mut state, "archer").resources.insert("archer:slot:1".into(), 2);
        let (_, reason) = revive_reason(&state, Some("mend"));
        assert!(!reason.contains("revive 1 round"), "a cast with no slot left to redo it: {reason}");
    }

    #[test]
    fn a_heal_on_a_standing_ally_is_unchanged_and_carries_no_revive_tag() {
        let mut state = reviver(None);
        let archer = combatant(&mut state, "archer");
        archer.hp = 18;
        archer.end_state = EndState::Active;
        let reason = decide_reaction(&state, &counter_window_from("cure-wounds", 1, "archer", Some("mend")), &PolicyConstants::default()).1;
        assert_eq!(reason, "brute: Counter on archer's cure-wounds (expected 2.0 = 2.0 × 1.00 + effects 0.0 > reserve 0.0 + use 0.0 + cost 0.0)");
    }

    #[test]
    fn the_horizon_names_every_duration_with_no_catch_all() {
        assert_eq!(horizon(&Duration::UntilEndOfSourceNextTurn), 1.min(BUFF_HORIZON));
        assert_eq!(horizon(&Duration::UntilEndOfSourceTurn), 0);
        assert_eq!(horizon(&Duration::UntilEndOfNextTurn), 1.min(BUFF_HORIZON));
        assert_eq!(horizon(&Duration::UntilEndOfTurn), 0);
        assert_eq!(horizon(&Duration::Concentration), BUFF_HORIZON);
        assert_eq!(horizon(&Duration::Rounds(9)), BUFF_HORIZON);
    }

    #[test]
    fn the_fingerprint_carries_policy_version_17() {
        assert_eq!(POLICY_VERSION, 18);
        let constants = PolicyConstants::default();
        let v3 = crate::encounter::tamper_hash(&serde_json::json!({ "id": POLICY_ID, "version": 3, "constants": constants }));
        assert_ne!(fingerprint(&constants), v3);
    }

    fn shove(feet: u32, direction: &str) -> Effect {
        Effect::ForcedMove(crate::effect::ForcedMove { feet, direction: direction.into() })
    }

    fn forced_move_control(state: &EncounterState, effect: &Effect) -> (f64, f64) {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let (ogre, a) = (ctx.combatant("ogre").unwrap(), ctx.combatant("a").unwrap());
        let block = ctx.block(ogre).unwrap();
        (ctx.effect_value(ogre, block, effect, a, 0, Footing::default()).0.control, ctx.threat(a))
    }

    #[test]
    fn a_push_scores_a_quarter_of_a_melee_only_targets_threat() {
        let state = duel(["1d8", "1d8"], [20, 20]);
        let (control, threat) = forced_move_control(&state, &shove(10, "push"));
        assert!(threat > 0.0);
        assert_eq!(control, 0.25 * threat);
        assert_eq!(forced_move_control(&state, &shove(0, "push")).0, 0.0);
    }

    #[test]
    fn a_push_to_far_scores_the_whole_threat_of_a_slow_melee_only_target() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let (control, threat) = forced_move_control(&state, &shove(35, "push"));
        assert_eq!(control, threat);
        snapshot(&mut state, "a").speeds.get_mut("walk").unwrap().feet = 35;
        assert_eq!(forced_move_control(&state, &shove(35, "push")).0, 0.25 * threat);
    }

    #[test]
    fn a_pull_or_a_target_with_a_ranged_attack_scores_no_forced_movement() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        assert_eq!(forced_move_control(&state, &shove(40, "pull")).0, 0.0);
        snapshot(&mut state, "a").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
        assert_eq!(forced_move_control(&state, &shove(10, "push")).0, 0.0);
        snapshot(&mut state, "a").actions = vec![ranged("bow", 5, "1d8")];
        assert_eq!(forced_move_control(&state, &shove(40, "push")).0, 0.0);
    }

    #[test]
    fn a_shove_on_hit_scales_by_the_hit_chance() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let shoving = entry(serde_json::json!({"id": "slam", "name": "slam", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5,
            "target_count": 1, "damage": [], "on_hit": [{"forced_move": {"feet": 10, "direction": "push"}}]}}]}));
        snapshot(&mut state, "ogre").actions = vec![shoving];
        let plan = choose_action(&state, "ogre");
        assert_eq!(plan.action_id, "slam");
        assert!(plan.control > 0.0 && plan.reason.contains("control"), "{}", plan.reason);
    }

    fn party_block(archetype: &str, level: u8) -> StatBlock {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("data/party/standard");
        let id = crate::party::block_id(archetype, level);
        serde_json::from_str(&std::fs::read_to_string(root.join(format!("{id}.json"))).unwrap()).unwrap()
    }

    #[test]
    fn both_cast_valuations_count_delayed_effects_only_with_the_setting_on() {
        let mut state = caster_with(vec![]);
        let constants = PolicyConstants::default();
        let cast = crate::effect::Cast { spell_id: "acid-arrow".into(), slot_level: Some(2), upcast: false };
        let ids = vec!["ogre".to_string()];
        let mut values = Vec::new();
        for on in [false, true] {
            state.settings.delayed_effects = on;
            let ctx = Ctx::new(&state, &constants, None);
            let actor = ctx.combatant(&state.combatants[1].id).unwrap();
            let caster = ctx.block(actor).unwrap();
            let ogre = ctx.combatant("ogre").unwrap();
            let own = ctx.effect_value(actor, caster, &Effect::Cast(cast.clone()), ogre, 0, Footing::default()).0.damage;
            values.push((own, ctx.cast_value(actor, "acid-arrow", 2, &ids, None).0));
        }
        assert!(values[1].0 > values[0].0 && values[1].1 > values[0].1, "{values:?}");
    }

    #[test]
    fn an_area_cast_plan_counts_delayed_damage_only_with_the_setting_on() {
        let caster = party_block("caster", 7);
        let mut state = encounter(
            vec![caster.clone(), block("ogre", 80, 12)],
            vec![fighter(&caster.id, "party", 40), fighter("ogre", "monsters", 80)],
        );
        let constants = PolicyConstants::default();
        let sphere = caster.actions.iter().find(|a| a.id == "vitriolic-sphere").unwrap();
        let damage: Vec<f64> = [false, true]
            .into_iter()
            .map(|on| {
                state.settings.delayed_effects = on;
                let ctx = Ctx::new(&state, &constants, None);
                let actor = ctx.combatant(&caster.id).unwrap();
                ctx.plan_for(actor, ctx.block(actor).unwrap(), sphere, Section::Action).unwrap().expected_damage
            })
            .collect();
        assert!(damage[1] > damage[0], "{damage:?}");
    }

    /// The level 5 caster, the given allies and an ogre with a heavy claw.
    fn caster_with(allies: Vec<StatBlock>) -> EncounterState {
        let caster = party_block("caster", 5);
        let mut ogre = block("ogre", 80, 12);
        ogre.actions.push(melee("claw", 6, "3d10"));
        let mut combatants = vec![fighter("ogre", "monsters", 80)];
        let mut fighters: Vec<Combatant> = std::iter::once(&caster).chain(&allies).map(|b| fighter(&b.id, "party", b.hit_points.average)).collect();
        combatants.append(&mut fighters);
        let blocks = std::iter::once(caster).chain(allies).chain(std::iter::once(ogre)).collect();
        encounter(blocks, combatants)
    }

    fn hasted_by(source: &str, bearer: &str) -> Vec<crate::encounter::ActiveModifier> {
        let caster = party_block("caster", 5);
        let haste = caster.actions.iter().find(|a| a.id == "haste").unwrap();
        let Effect::Cast(cast) = &haste.effects[0] else { panic!() };
        engine::bound_cast_effects(&caster, &SpellBook::srd().unwrap(), cast)
            .unwrap()
            .0
            .into_iter()
            .map(|e| {
                let Effect::TimedModifier(m) = e else { panic!() };
                crate::encounter::ActiveModifier {
                    target: m.target,
                    change: m.change,
                    remaining: m.duration,
                    source: Some(source.into()),
                    bearer: Some(bearer.into()),
                    source_ability: m.source_ability,
                    ends_on_damage: false,
                    on_end: m.on_end,
                    started_round: 0,
                }
            })
            .collect()
    }

    fn only_haste(state: &mut EncounterState) {
        snapshot(state, "standard-caster-05").actions.retain(|a| a.id == "haste");
    }

    #[test]
    fn the_caster_hastes_the_ally_with_the_highest_incoming_damage() {
        let mut squire = block("squire", 30, 5);
        squire.actions.clear();
        let mut wall = block("wall", 30, 22);
        wall.actions.clear();
        let mut state = caster_with(vec![wall, squire]);
        only_haste(&mut state);
        let plan = choose_action(&state, "standard-caster-05");
        assert_eq!(plan.action_id, "haste");
        assert_eq!(plan.targets, ["squire"]);
        assert!(plan.reason.starts_with("haste on squire (+2 AC against "), "{}", plan.reason);
        assert!(plan.survival > 0.0 && plan.expected_damage == 0.0);
    }

    #[test]
    fn ties_between_bearers_go_to_the_actor_then_the_lower_id() {
        let mut twin = block("b-twin", 30, 12);
        twin.actions.clear();
        let mut other = block("a-twin", 30, 12);
        other.actions.clear();
        let mut state = caster_with(vec![twin, other]);
        only_haste(&mut state);
        snapshot(&mut state, "standard-caster-05").armor_class[0].value = 12;
        assert_eq!(choose_action(&state, "standard-caster-05").targets, ["standard-caster-05"]);
        state.active_modifiers = hasted_by("x", "standard-caster-05");
        assert_eq!(choose_action(&state, "standard-caster-05").targets, ["a-twin"]);
    }

    #[test]
    fn a_second_haste_on_an_already_hasted_ally_scores_zero() {
        let mut squire = block("squire", 30, 5);
        squire.actions.clear();
        let mut state = caster_with(vec![squire]);
        only_haste(&mut state);
        state.active_modifiers = hasted_by("someone", "squire");
        let plan = choose_action(&state, "standard-caster-05");
        assert_eq!(plan.targets, ["standard-caster-05"], "{}", plan.reason);
        state.active_modifiers.extend(hasted_by("someone", "standard-caster-05"));
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn slows_riders_add_no_buff_value_to_the_caster() {
        let mut state = caster_with(vec![]);
        let slow = entry(serde_json::json!({"id": "slow", "name": "Slow", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "slow", "slot_level": 3, "upcast": false}}]}));
        snapshot(&mut state, "standard-caster-05").actions = vec![slow];
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn a_self_modifier_is_valued_on_the_actor_only() {
        let mut squire = block("squire", 30, 5);
        squire.actions.clear();
        let mut state = caster_with(vec![squire]);
        let ward = entry(serde_json::json!({"id": "ward", "name": "Ward", "kind": "modeled",
            "effects": [{"timed_modifier": {"bearer": "self", "change": {"add": 3}, "duration": {"rounds": 1}, "source_ability": "ward", "target": "armor_class"}}]}));
        snapshot(&mut state, "standard-caster-05").actions = vec![ward];
        let plan = choose_action(&state, "standard-caster-05");
        assert!(plan.targets.is_empty());
        assert_eq!(plan.reason, "ward on standard-caster-05 (+3 AC against 13.2 attack damage)");
        let claw = 0.75 * 16.5 + 0.05 * 16.5;
        assert!((plan.survival - claw * 0.3).abs() < 1e-9, "{} vs {claw}", plan.survival);
    }

    fn self_buff(change: serde_json::Value, target: serde_json::Value) -> AbilityEntry {
        entry(serde_json::json!({"id": "ward", "name": "Ward", "kind": "modeled",
            "effects": [{"timed_modifier": {"bearer": "self", "change": change, "duration": {"rounds": 2}, "source_ability": "ward", "target": target}}]}))
    }

    fn breath(ability: &str) -> AbilityEntry {
        entry(serde_json::json!({"id": "breath", "name": "Breath", "kind": "modeled", "effects": [{"saving_throw": {"ability": ability, "dc": 15,
            "damage": [{"dice": "6d10", "type": "fire"}], "half_on_success": true, "no_damage_on_success": false}}]}))
    }

    #[test]
    fn an_ac_buff_is_worth_nothing_against_a_monster_whose_damage_is_all_saves() {
        let mut state = caster_with(vec![]);
        snapshot(&mut state, "standard-caster-05").actions = vec![self_buff(serde_json::json!({"add": 3}), serde_json::json!("armor_class"))];
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_some());
        snapshot(&mut state, "ogre").actions = vec![breath("dex")];
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn save_advantage_counts_only_damage_from_saves_of_its_ability() {
        let mut state = caster_with(vec![]);
        let nimble = self_buff(serde_json::json!("advantage"), serde_json::json!({"saving_throws": {"ability": "dex"}}));
        snapshot(&mut state, "standard-caster-05").actions = vec![nimble];
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none(), "the claw is no save");
        snapshot(&mut state, "ogre").actions = vec![breath("con")];
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none(), "a Con save");
        snapshot(&mut state, "ogre").actions = vec![breath("dex")];
        let plan = choose_action(&state, "standard-caster-05");
        assert!(plan.reason.starts_with("ward on standard-caster-05 (advantage on dex saves against "), "{}", plan.reason);
        assert!(plan.survival > 0.0);
    }

    #[test]
    fn a_bearer_that_cant_act_gets_no_extra_action_value() {
        let mut state = caster_with(vec![party_block("defender", 5), party_block("striker", 5)]);
        let striker = state.combatants.iter_mut().find(|c| c.id == "standard-striker-05").unwrap();
        striker.conditions.push(crate::encounter::ConditionInstance {
            source_ability: None,
            condition: Condition::Incapacitated,
            duration: Duration::UntilEndOfNextTurn,
            source: Some("standard-caster-05".into()),
            ends_on_damage: false,
            started_round: 0, zone: None, escape: None,
        });
        only_haste(&mut state);
        let plan = choose_action(&state, "standard-caster-05");
        assert_eq!(plan.targets, ["standard-defender-05"], "{}", plan.reason);
        state.combatants.retain(|c| c.id != "standard-defender-05");
        let plan = choose_action(&state, "standard-caster-05");
        assert!(!plan.reason.contains("extra action"), "{}", plan.reason);
    }

    /// `caster_with` the allies and a decoy the ogre ranks first, whose flat smite no extra
    /// action allows, against an ogre with 1000 HP: a long fight where the caster is safe.
    fn long_fight(allies: Vec<StatBlock>) -> EncounterState {
        let mut decoy = block("decoy", 60, 22);
        decoy.actions.push(flat("smite", 60));
        let mut state = caster_with(allies.into_iter().chain(std::iter::once(decoy)).collect());
        state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap().hp = 1000;
        state
    }

    #[test]
    fn the_caster_hastes_the_striker_over_itself_once_the_extra_attack_counts() {
        let state = long_fight(vec![party_block("defender", 5), party_block("striker", 5)]);
        let plan = choose_action(&state, "standard-caster-05");
        assert_eq!((plan.action_id.as_str(), plan.targets.as_slice()), ("haste", ["standard-striker-05".to_string()].as_slice()), "{}", plan.reason);
        assert!(plan.reason.contains("extra action "), "{}", plan.reason);
        assert!(plan.expected_damage > 0.0);
        assert!(!plan.reason.contains("rounds at keep") && !plan.reason.contains("lethargy"), "a safe caster in a long fight: {}", plan.reason);
    }

    #[test]
    fn the_caster_doesnt_haste_against_an_ogre_the_level_11_party_kills_within_a_round() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let ogre: StatBlock = serde_json::from_str(&std::fs::read_to_string(root.join("data/fixtures/ogre.json")).unwrap()).unwrap();
        let mut combatants = vec![fighter("ogre", "monsters", ogre.hit_points.average)];
        let mut blocks = vec![ogre];
        for archetype in crate::party::ARCHETYPES {
            let pc = party_block(archetype, 11);
            combatants.push(fighter(&pc.id, "party", pc.hit_points.average));
            blocks.push(pc);
        }
        let state = encounter(blocks, combatants);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let caster = ctx.combatant("standard-caster-11").unwrap();
        assert!(ctx.rounds_left(caster) < 1.0, "{}", ctx.rounds_left(caster));
        let plan = choose_action(&state, "standard-caster-11");
        assert_ne!(plan.action_id, "haste", "{}", plan.reason);
    }

    fn haste_modifiers() -> Vec<TimedModifier> {
        let caster = party_block("caster", 5);
        let haste = caster.actions.iter().find(|a| a.id == "haste").unwrap();
        let Effect::Cast(cast) = &haste.effects[0] else { panic!() };
        engine::bound_cast_effects(&caster, &SpellBook::srd().unwrap(), cast)
            .unwrap()
            .0
            .into_iter()
            .map(|e| match e {
                Effect::TimedModifier(m) => m,
                _ => panic!(),
            })
            .collect()
    }

    /// In initiative order: a Con +2 caster (80 HP, AC 12) with a flat zap, a striker whose
    /// +30 sword deals exactly its 2d6 average of 7, a decoy with a flat 10, and a brute with
    /// a +5 2d6 claw. The brute ranks the decoy first unless the caster's zap is above 10.
    fn haste_fight(caster_zap: i32, brute_hp: i32) -> EncounterState {
        let mut caster = block("caster", 80, 12);
        caster.ability_scores.constitution = 14;
        caster.actions.push(flat("zap", caster_zap));
        let mut striker = block("striker", 80, 12);
        striker.actions.push(melee("sword", 30, "2d6"));
        let mut decoy = block("decoy", 80, 12);
        decoy.actions.push(flat("smite", DECOY));
        let mut brute = block("brute", brute_hp, 12);
        brute.actions.push(melee("claw", 5, "2d6"));
        let combatants = vec![fighter("caster", "party", 80), fighter("striker", "party", 80), fighter("decoy", "party", 80), fighter("brute", "monsters", brute_hp)];
        encounter(vec![caster, striker, decoy, brute], combatants)
    }

    fn value_on(state: &EncounterState, bearer: &str, modifiers: &[TimedModifier]) -> BearerValue {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.bearer_value(&BuffOutlook::new(ctx.combatant("caster").unwrap()), ctx.combatant(bearer).unwrap(), modifiers.iter())
    }

    const SWORD: f64 = 7.0;
    const DECOY: i32 = 10;

    #[test]
    fn a_safe_caster_in_a_long_fight_values_haste_over_the_whole_horizon() {
        let value = value_on(&haste_fight(5, 300), "striker", &haste_modifiers());
        assert!((value.extra_action - SWORD).abs() < 1e-9, "{value:?}");
        assert!((value.damage - SWORD * f64::from(BUFF_HORIZON)).abs() < 1e-9, "{value:?}");
        assert!(value.horizon.is_none() && value.lethargy == 0.0, "{value:?}");
    }

    #[test]
    fn a_fight_with_half_a_round_left_halves_the_extra_action() {
        let state = haste_fight(5, 11);
        assert!((rounds_left(&state, "caster") - 11.0 / (5.0 + SWORD + f64::from(DECOY))).abs() < 1e-9);
        let value = value_on(&state, "striker", &haste_modifiers());
        assert!((value.damage - SWORD * 0.5).abs() < 1e-9, "{value:?}");
        let (rounds, h, k) = value.horizon.unwrap();
        assert!((rounds - 0.5).abs() < 1e-9 && (h - 0.5).abs() < 1e-9 && k == 1.0, "{value:?}");
    }

    #[test]
    fn the_first_round_is_safe_when_the_bearer_acts_before_the_opponents() {
        let mut state = haste_fight(25, 300);
        let mut modifiers = haste_modifiers();
        for m in &mut modifiers {
            m.on_end.clear();
        }
        let k = KEEP_DC_10.powf(CLAW_HITS);
        assert!((keep(&state) - k).abs() < 1e-9);
        let value = value_on(&state, "striker", &modifiers);
        assert!((value.damage - SWORD * (1.0 + k)).abs() < 1e-9, "{value:?}");
        assert_eq!(value.lethargy, 0.0, "no on_end, no lethargy");
        state.initiative_order = ["caster", "brute", "striker", "decoy"].map(String::from).to_vec();
        let value = value_on(&state, "striker", &modifiers);
        assert!((value.damage - SWORD * (k + k * k)).abs() < 1e-9, "{value:?}");
    }

    #[test]
    fn lethargy_costs_the_bearers_threat_times_the_chance_concentration_breaks() {
        let state = haste_fight(25, 300);
        let k = KEEP_DC_10.powf(CLAW_HITS);
        let cost = SWORD * (1.0 - k * k);
        let value = value_on(&state, "striker", &haste_modifiers());
        assert!((value.lethargy - cost).abs() < 1e-9, "{value:?}");
        assert!((value.damage - (SWORD * (1.0 + k) - cost)).abs() < 1e-9, "{value:?}");
        let haste = party_block("caster", 5).actions.into_iter().find(|a| a.id == "haste").unwrap();
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let caster = ctx.combatant("caster").unwrap();
        let plan = ctx.modifier_plan(caster, ctx.block(caster).unwrap(), &haste, Section::Action, None, &haste_modifiers()).unwrap();
        assert_eq!(plan.targets, ["striker"]);
        assert!(plan.reason.ends_with(&format!(", extra action 7.0, {:.1} of 2.0 rounds at keep {k:.2}, lethargy -{cost:.1})", 1.0 + k)), "{}", plan.reason);
    }

    #[test]
    fn a_modifier_tied_to_concentration_by_a_repeat_save_is_valued_with_keep_and_lethargy_as_a_concentration_one() {
        let state = haste_fight(25, 300);
        let tied = |concentration: bool| -> Vec<TimedModifier> {
            let mut modifiers = haste_modifiers();
            modifiers.iter_mut().for_each(|m| m.duration = Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration });
            modifiers
        };
        let plain = value_on(&state, "striker", &haste_modifiers());
        let with_flag = value_on(&state, "striker", &tied(true));
        assert!(plain.lethargy > 0.0 && (with_flag.lethargy - plain.lethargy).abs() < 1e-9, "{plain:?} {with_flag:?}");
        assert!((with_flag.damage - plain.damage).abs() < 1e-9, "{plain:?} {with_flag:?}");
        let without_flag = value_on(&state, "striker", &tied(false));
        assert_eq!(without_flag.lethargy, 0.0, "{without_flag:?}");
    }

    #[test]
    fn a_see_invisible_modifier_scores_nothing() {
        let state = haste_fight(25, 300);
        let mut modifier = haste_modifiers().remove(0);
        modifier.target = ModifierTarget::SeeInvisible;
        modifier.change = ModifierChange::None;
        modifier.duration = crate::effect::Duration::Permanent;
        modifier.on_end = vec![];
        let value = value_on(&state, "striker", &[modifier]);
        assert_eq!((value.damage, value.survival), (0.0, 0.0), "{value:?}");
    }

    #[test]
    fn a_shield_like_self_buff_is_cut_to_the_rounds_left_without_keep_or_lethargy() {
        let state = haste_fight(25, 26);
        let shield: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": {"add": 5}, "duration": {"rounds": 1},
            "source_ability": "shield", "target": "armor_class"}))
        .unwrap();
        let h = 26.0 / (25.0 + SWORD + f64::from(DECOY));
        let value = value_on(&state, "caster", &[shield]);
        let (rounds, cut, k) = value.horizon.unwrap();
        assert!((rounds - h).abs() < 1e-9 && (cut - h).abs() < 1e-9 && k == 1.0, "{value:?}");
        assert_eq!(value.lethargy, 0.0);
        let claw = 0.70 * 7.0 + 0.05 * 7.0;
        assert!((value.survival - claw * AC_POINT_VALUE * 5.0 * h).abs() < 1e-9, "{value:?}");
    }

    #[test]
    fn disadvantage_on_attacks_against_the_caster_scores_survival_like_five_ac() {
        let state = haste_fight(25, 26);
        let blur: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": "disadvantage", "duration": {"rounds": 1},
            "source_ability": "blur", "target": {"attacks_against": null}}))
        .unwrap();
        let h = 26.0 / (25.0 + SWORD + f64::from(DECOY));
        let value = value_on(&state, "caster", &[blur]);
        let claw = 0.70 * 7.0 + 0.05 * 7.0;
        assert_eq!(value.damage, 0.0, "{value:?}");
        assert!((value.survival - claw * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * h).abs() < 1e-9, "{value:?}");
    }

    #[test]
    fn the_caster_doesnt_recast_haste_while_it_holds_one() {
        let mut squire = block("squire", 30, 5);
        squire.actions.clear();
        let mut state = caster_with(vec![squire, party_block("striker", 5)]);
        only_haste(&mut state);
        state.active_modifiers = hasted_by("standard-caster-05", "standard-striker-05");
        assert_eq!(choose_action(&state, "standard-caster-05").targets, ["squire"]);
        state.combatants.iter_mut().find(|c| c.id == "standard-caster-05").unwrap().concentration = Some("haste".into());
        assert!(choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_none());
    }

    fn recast_after_holding(hold: impl FnOnce(&mut EncounterState)) -> bool {
        let mut squire = block("squire", 30, 5);
        squire.actions.clear();
        let mut state = caster_with(vec![squire, party_block("striker", 5)]);
        only_haste(&mut state);
        state.combatants.iter_mut().find(|c| c.id == "standard-caster-05").unwrap().concentration = Some("haste".into());
        hold(&mut state);
        choose(&state, "standard-caster-05", Section::Action, &PolicyConstants::default()).is_some()
    }

    #[test]
    fn a_modifier_tied_to_concentration_by_a_repeat_save_counts_as_held_and_an_untied_one_does_not() {
        let held_as = |tied: bool| {
            recast_after_holding(|state| {
                state.active_modifiers = hasted_by("standard-caster-05", "standard-striker-05");
                for m in &mut state.active_modifiers {
                    m.remaining = Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: tied };
                }
            })
        };
        assert!(!held_as(true), "a tied modifier is held: recasting would end it");
        assert!(held_as(false), "a bare until_save is not held by concentration");
    }

    #[test]
    fn a_condition_the_caster_put_on_an_opponent_counts_as_held_whatever_its_duration() {
        for duration in [Duration::Rounds(3), Duration::Concentration, Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: true }, Duration::UntilSave { ability: crate::stat_block::Ability::Wis, dc: Some(15), concentration: false }] {
            let recast = recast_after_holding(|state| {
                let ogre = state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap();
                ogre.conditions.push(crate::encounter::ConditionInstance { condition: Condition::Paralyzed, duration: duration.clone(), source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
            });
            assert!(!recast, "{duration:?}");
        }
        assert!(recast_after_holding(|_| {}), "with nothing held the caster may cast");
    }

    #[test]
    fn a_concentration_spell_sitting_only_on_downed_or_gone_creatures_may_be_recast() {
        let held_on = |down: &str, hp: i32, gone: bool| {
            recast_after_holding(|state| {
                state.active_modifiers = hasted_by("standard-caster-05", down);
                if gone {
                    state.combatants.retain(|c| c.id != down);
                } else {
                    state.combatants.iter_mut().find(|c| c.id == down).unwrap().hp = hp;
                }
            })
        };
        assert!(!held_on("standard-striker-05", 10, false), "a haste on a living ally still refuses the recast");
        assert!(held_on("standard-striker-05", 0, false), "a haste on a creature at 0 HP no longer holds the caster");
        assert!(held_on("standard-striker-05", 10, true), "nor does one on a creature gone from the encounter");
    }

    #[test]
    fn one_live_instance_among_dead_ones_still_refuses_the_recast() {
        let recast = recast_after_holding(|state| {
            state.active_modifiers = hasted_by("standard-caster-05", "standard-striker-05");
            let mut living = hasted_by("standard-caster-05", "squire");
            state.active_modifiers.append(&mut living);
            state.combatants.iter_mut().find(|c| c.id == "standard-striker-05").unwrap().hp = 0;
        });
        assert!(!recast);
    }

    #[test]
    fn a_condition_on_an_opponent_at_zero_hit_points_no_longer_holds_the_caster() {
        let recast = recast_after_holding(|state| {
            let ogre = state.combatants.iter_mut().find(|c| c.id == "ogre").unwrap();
            ogre.hp = 0;
            ogre.conditions.push(crate::encounter::ConditionInstance { condition: Condition::Paralyzed, duration: Duration::Concentration, source: Some("standard-caster-05".into()), ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
        });
        assert!(recast);
    }

    fn mark_of(dice: &str, damage_type: &str, attack: &str) -> TimedModifier {
        debuff("hex", serde_json::json!({"extra_damage": {"dice": dice, "type": damage_type, "from": "source", "attack": attack}}), serde_json::json!("none"))
    }

    /// `haste_fight` where the caster's one Action is a dagger and the brute has `brute_hp`.
    fn marking_fight(brute_hp: i32) -> EncounterState {
        let mut state = haste_fight(5, brute_hp);
        snapshot(&mut state, "caster").actions = vec![melee("dagger", 5, "1d4")];
        state
    }

    #[test]
    fn a_mark_is_the_riders_crit_weighted_average_times_the_expected_hits_over_the_horizon() {
        let state = marking_fight(300);
        let value = value_on(&state, "brute", &[mark_of("1d6", "necrotic", "any")]);
        let per_round = (0.70 + 0.05) * 3.5;
        let (h, k) = (f64::from(BUFF_HORIZON).min(rounds_left(&state, "caster")), keep(&state));
        assert!((value.damage - per_round * weighted_rounds(h, k, false)).abs() < 1e-9, "{value:?}");
        assert!(value.notes.iter().any(|n| n.starts_with("mark of 1d6 Necrotic")), "{value:?}");
    }

    #[test]
    fn a_mark_is_cut_to_the_rounds_the_target_survives_and_read_after_resistance() {
        let mut state = marking_fight(300);
        state.combatants.iter_mut().find(|c| c.id == "brute").unwrap().hp = 10;
        let constants = PolicyConstants::default();
        let drop = ctx(&state, &constants).rounds_to_drop(ctx(&state, &constants).combatant("caster").unwrap(), ctx(&state, &constants).combatant("brute").unwrap());
        assert!(drop < 1.0, "{drop}");
        let short = value_on(&state, "brute", &[mark_of("1d6", "necrotic", "any")]);
        let (_, h, k) = short.horizon.unwrap();
        assert!((h - drop).abs() < 1e-9 && k <= 1.0, "{short:?}");
        let mut resistant = marking_fight(300);
        snapshot(&mut resistant, "brute").damage_resistances = vec![crate::stat_block::DamageType::Necrotic];
        let plain = value_on(&marking_fight(300), "brute", &[mark_of("1d6", "necrotic", "any")]).damage;
        let resisted = value_on(&resistant, "brute", &[mark_of("1d6", "necrotic", "any")]).damage;
        assert!(resisted > 0.0 && (resisted - plain / 2.0).abs() < 1e-9, "{resisted} {plain}");
    }

    #[test]
    fn a_mark_scores_nothing_on_a_creature_the_action_doesnt_attack_or_with_no_matching_hit() {
        let mut state = marking_fight(300);
        let mut second = block("second", 300, 12);
        second.actions.push(melee("claw", 5, "2d6"));
        state.stat_blocks.push(crate::encounter::StatBlockSnapshot::from_stat_block("second".into(), second));
        state.combatants.push(fighter("second", "monsters", 300));
        let marks = [mark_of("1d6", "necrotic", "any")];
        let (a, b) = (value_on(&state, "brute", &marks).damage, value_on(&state, "second", &marks).damage);
        assert!((a > 0.0) != (b > 0.0), "only the opponent the Action goes at carries the mark: {a} {b}");
        let none = value_on(&marking_fight(300), "brute", &[mark_of("1d6", "necrotic", "ranged")]);
        assert_eq!(none.damage, 0.0, "a dagger never matches a ranged filter: {none:?}");
    }

    #[test]
    fn a_weapon_mark_ignores_the_attack_a_spell_makes_and_counts_the_one_a_dagger_makes() {
        let mut spell = marking_fight(300);
        snapshot(&mut spell, "caster").actions = vec![entry(serde_json::json!({"id": "fire-bolt", "name": "fire-bolt", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "fire-bolt", "slot_level": null, "upcast": false}}]}))];
        let weapon = [mark_of("1d6", "necrotic", "weapon")];
        let any = [mark_of("1d6", "necrotic", "any")];
        assert_eq!(value_on(&spell, "brute", &weapon).damage, 0.0, "Fire Bolt is a spell attack");
        assert!(value_on(&spell, "brute", &any).damage > 0.0, "an any-mark fires on Fire Bolt");
        assert!(value_on(&marking_fight(300), "brute", &weapon).damage > 0.0, "a dagger is a weapon attack");
    }

    #[test]
    fn an_extra_action_plan_is_one_allowed_attack_and_needs_an_extra_action() {
        let mut state = caster_with(vec![party_block("defender", 5)]);
        let extra = |state: &EncounterState| choose(state, "standard-defender-05", Section::Extra, &PolicyConstants::default());
        assert!(extra(&state).is_none());
        state.active_modifiers = hasted_by("standard-caster-05", "standard-defender-05");
        assert!(choose_action(&state, "standard-defender-05").action_id == "multiattack");
        let plan = extra(&state).expect("an extra action plan");
        assert_eq!((plan.action_id.as_str(), plan.section), ("longsword", Section::Extra));
        assert!(plan.log_line().starts_with("DECISION standard-defender-05 extra action: longsword -> ogre"), "{}", plan.log_line());
        state.combatants.iter_mut().find(|c| c.id == "standard-defender-05").unwrap().action_economy.extra_action_used = true;
        assert!(extra(&state).is_none());
    }

    #[test]
    fn movement_left_reads_speed_modifiers_on_the_bearer() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let hasted = |bearer: Option<&str>| crate::encounter::ActiveModifier {
            target: ModifierTarget::Speed,
            change: ModifierChange::Double,
            remaining: crate::effect::Duration::Concentration,
            source: Some("b".into()),
            bearer: bearer.map(Into::into),
            source_ability: Some("haste".into()),
            ends_on_damage: false,
            on_end: vec![],
            started_round: 0,
        };
        state.active_modifiers.push(hasted(Some("a")));
        state.combatants[1].action_economy.movement_used_feet = 5;
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        assert_eq!(ctx.movement_left(ctx.combatant("a").unwrap()), 55);
        assert_eq!(ctx.movement_left(ctx.combatant("b").unwrap()), 30);
        assert_eq!(ctx.movement_left(ctx.combatant("a").unwrap()), engine::walk_speed(&state, &state.combatants[1]) - 5);
    }

    fn afflict(state: &mut EncounterState, id: &str, condition: Condition) {
        let c = state.combatants.iter_mut().find(|c| c.id == id).unwrap();
        c.conditions.push(crate::encounter::ConditionInstance { condition, duration: Duration::Concentration, source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None });
    }

    fn bind(state: &mut EncounterState, id: &str, dc: i32) {
        let c = state.combatants.iter_mut().find(|c| c.id == id).unwrap();
        c.conditions[0].escape = Some(crate::effect::Escape { check: crate::effect::EscapeCheck::StrengthAthletics, dc: crate::effect::EscapeDc::Fixed(dc) });
    }

    #[test]
    fn a_check_succeeds_on_the_d20_faces_that_reach_the_dc() {
        assert_eq!(check_success(0, 21), 0.0);
        assert!((check_success(0, 11) - 0.5).abs() < 1e-9, "11 through 20");
        assert_eq!(check_success(5, 1), 1.0);
        assert!((check_success(2, 15) - 0.4).abs() < 1e-9, "13 through 20");
    }

    #[test]
    fn a_restrained_creature_with_nothing_in_reach_escapes_when_the_check_can_pass() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        afflict(&mut state, "ogre", Condition::Restrained);
        bind(&mut state, "ogre", 11);
        let constants = PolicyConstants::default();
        assert!(choose(&state, "ogre", Section::Action, &constants).is_none(), "speed 0 leaves the claw out of reach");
        let escape = choose_escape(&state, "ogre", None, &constants).expect("it escapes");
        assert_eq!(escape.condition, Condition::Restrained);
        let freed = {
            let mut freed = state.clone();
            freed.combatants[0].conditions.clear();
            choose(&freed, "ogre", Section::Action, &constants).expect("free, it closes and claws").score
        };
        // Strength 10 gives +0 against DC 11: 10 of 20 faces, times the 0.25 restrained factor.
        assert!((escape.value - 0.25 * freed * 0.5).abs() < 1e-9, "{} against {freed}", escape.value);
        assert!(escape.log_line().starts_with("DECISION ogre action: escape restrained | reason: escape wins back 0.25"), "{}", escape.log_line());
    }

    #[test]
    fn an_escape_that_cannot_pass_is_not_tried() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        afflict(&mut state, "ogre", Condition::Restrained);
        bind(&mut state, "ogre", 25);
        assert!(choose_escape(&state, "ogre", None, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn an_engaged_attacker_keeps_attacking_because_the_plan_beats_the_escape() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        engage(&mut state, "ogre", "a");
        afflict(&mut state, "ogre", Condition::Restrained);
        bind(&mut state, "ogre", 1);
        let constants = PolicyConstants::default();
        let best = choose(&state, "ogre", Section::Action, &constants).expect("it claws from where it stands");
        assert!(best.score > 0.0);
        assert!(choose_escape(&state, "ogre", Some(&best), &constants).is_none(), "0.25 of the free plan is below the attack in hand");
    }

    #[test]
    fn a_condition_with_no_escape_never_plans_one() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        afflict(&mut state, "ogre", Condition::Restrained);
        assert!(choose_escape(&state, "ogre", None, &PolicyConstants::default()).is_none());
    }

    fn expected_damage(state: &EncounterState, actor: &str, effect: &Effect, target: &str) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let actor = ctx.combatant(actor).unwrap();
        let block = ctx.block(actor).unwrap();
        ctx.effect_value(actor, block, effect, ctx.combatant(target).unwrap(), 0, Footing::default()).0.damage
    }

    #[test]
    fn two_advantage_sources_and_one_disadvantage_score_a_straight_roll() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        afflict(&mut state, "a", Condition::Invisible);
        afflict(&mut state, "a", Condition::Poisoned);
        afflict(&mut state, "ogre", Condition::Restrained);
        let sword = melee("sword", 5, "1d8").effects.remove(0);
        // +5 against AC 12 hits on 7 or more: 0.7 × 4.5 plus a 0.05 critical's extra 4.5.
        assert!((expected_damage(&state, "a", &sword, "ogre") - 3.375).abs() < 1e-9);
    }

    #[test]
    fn a_ranged_plan_against_a_prone_target_scores_disadvantage_and_a_melee_plan_advantage() {
        let mut state = skirmish();
        state.combatants.iter_mut().for_each(|c| c.engagement.clear());
        state.combatants.iter_mut().for_each(|c| c.ranges.values_mut().for_each(|b| *b = RangeBand::Near));
        afflict(&mut state, "brute", Condition::Prone);
        let plan = choose_action(&state, "archer");
        // Disadvantage at +5 against AC 12: 0.7² × 7 plus 0.0025 × 7.
        assert!((plan.expected_damage - 3.4475).abs() < 1e-9, "{}", plan.expected_damage);
        snapshot(&mut state, "archer").actions = vec![melee("knife", 5, "1d8")];
        let plan = choose_action(&state, "archer");
        assert_eq!(plan.movement.len(), 1, "{}", plan.reason);
        // Moving in puts the knife within 5 feet: Advantage, 0.91 × 4.5 plus 0.0975 × 4.5.
        assert!((plan.expected_damage - 4.53375).abs() < 1e-9, "{}", plan.expected_damage);
    }

    #[test]
    fn an_engaged_archer_scores_its_shot_at_disadvantage_and_stays_when_stepping_out_does_not_pay() {
        let plan = choose_action(&skirmish(), "archer");
        assert!(plan.movement.is_empty(), "{}", plan.reason);
        // Disadvantage at +5 against AC 12: 0.7² × 7 plus 0.0025 × 7. Stepping out would score
        // 5.25 less a 3.375 Opportunity Attack.
        assert!((plan.expected_damage - 3.4475).abs() < 1e-9, "{}", plan.expected_damage);
    }

    #[test]
    fn an_archer_engaged_only_with_an_incapacitated_brute_shoots_straight_without_stepping_out() {
        let mut state = skirmish();
        afflict(&mut state, "brute", Condition::Incapacitated);
        let plan = choose_action(&state, "archer");
        assert!(plan.movement.is_empty(), "{}", plan.reason);
        // Straight at +5 against AC 12: 0.7 × 7 plus 0.05 × 7.
        assert!((plan.expected_damage - 5.25).abs() < 1e-9, "{}", plan.expected_damage);
    }

    #[test]
    fn a_shot_reads_close_combat_from_where_the_plan_leaves_the_archer() {
        let shot = |state: &EncounterState, moves: Moves| {
            let constants = PolicyConstants::default();
            let ctx = ctx(state, &constants);
            let archer = ctx.combatant("archer").unwrap();
            let bow = ranged("bow", 5, "2d6").effects.remove(0);
            ctx.effect_value(archer, ctx.block(archer).unwrap(), &bow, ctx.combatant("brute").unwrap(), 0, Footing { moves }).0.damage
        };
        // Straight: 0.7 × 7 plus 0.05 × 7. Disadvantage: 0.7² × 7 plus 0.0025 × 7.
        let (straight, disadvantage) = (5.25, 3.4475);
        let engaged = skirmish();
        assert!((shot(&engaged, Moves::Stays) - disadvantage).abs() < 1e-9);
        assert!((shot(&engaged, Moves::Out) - straight).abs() < 1e-9);
        let mut apart = skirmish();
        apart.combatants.iter_mut().for_each(|c| c.engagement.clear());
        apart.combatants.iter_mut().for_each(|c| c.ranges.values_mut().for_each(|b| *b = RangeBand::Near));
        assert!((shot(&apart, Moves::Stays) - straight).abs() < 1e-9);
        assert!((shot(&apart, Moves::In) - disadvantage).abs() < 1e-9);
    }

    #[test]
    fn a_dexterity_save_against_a_paralyzed_target_is_a_certain_failure() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let fire = breath("dex").effects.remove(0);
        afflict(&mut state, "a", Condition::Paralyzed);
        assert!((expected_damage(&state, "ogre", &fire, "a") - 33.0).abs() < 1e-9);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let a = ctx.combatant("a").unwrap();
        assert_eq!(ctx.save_success(a, crate::stat_block::Ability::Dex, 15), 0.0);
        assert_eq!(ctx.save_success(a, crate::stat_block::Ability::Con, 15), 0.3);
    }

    #[test]
    fn a_restrained_target_saves_dexterity_at_disadvantage() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        afflict(&mut state, "a", Condition::Restrained);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let a = ctx.combatant("a").unwrap();
        assert!((ctx.save_success(a, crate::stat_block::Ability::Dex, 15) - 0.09).abs() < 1e-9);
        assert!((ctx.save_success(a, crate::stat_block::Ability::Str, 15) - 0.3).abs() < 1e-9);
    }

    fn misty_step() -> AbilityEntry {
        entry(serde_json::json!({"id": "misty-step", "name": "Misty Step", "kind": "modeled",
            "effects": [{"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]}))
    }

    fn teleport_value(state: &EncounterState) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let archer = ctx.combatant("archer").unwrap();
        let teleport = misty_step().effects.remove(0);
        ctx.effect_value(archer, ctx.block(archer).unwrap(), &teleport, ctx.combatant("brute").unwrap(), 0, Footing::default()).0.survival
    }

    #[test]
    fn a_teleport_scores_the_opportunity_attacks_it_avoids() {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![misty_step()];
        let avoided = pick(&state, "brute", "archer").value;
        assert!(avoided > 0.0);
        assert_eq!(teleport_value(&state), avoided);
        let plan = choose_action(&state, "archer");
        assert!((plan.survival - avoided).abs() < 1e-9, "{}", plan.reason);
        assert!(plan.reason.contains(&format!("teleports clear of {avoided:.1} opportunity damage")), "{}", plan.reason);
    }

    /// The archer holds Misty Step and is engaged by two brutes.
    fn blinker() -> EncounterState {
        let mut archer = block("archer", 20, 12);
        archer.actions.push(misty_step());
        let mut brute = block("brute", 30, 12);
        brute.actions.push(melee("claw", 5, "1d8"));
        let mut other = block("other", 30, 12);
        other.actions.push(melee("claw", 5, "1d8"));
        let mut state = encounter(
            vec![archer, brute, other],
            vec![fighter("archer", "party", 20), fighter("brute", "monsters", 30), fighter("other", "monsters", 30)],
        );
        engage(&mut state, "archer", "brute");
        engage(&mut state, "archer", "other");
        state
    }

    #[test]
    fn a_teleport_plan_targets_nobody_and_credits_exactly_what_the_engine_frees() {
        let mut state = blinker();
        let both = pick(&state, "brute", "archer").value + pick(&state, "other", "archer").value;
        let plan = choose_action(&state, "archer");
        assert!(plan.targets.is_empty(), "{}", plan.reason);
        assert!(plan.reason.contains(&format!("teleports clear of {both:.1} opportunity damage")), "{}", plan.reason);
        assert!((plan.survival - both).abs() < 1e-9, "{} vs {both}", plan.survival);
        engine::step_events(
            &mut state,
            crate::engine::StepRequest::Action { actor_id: plan.actor_id.clone(), action_id: plan.action_id.clone(), target_ids: plan.targets.clone(), slot_level: None, extra: false },
        )
        .unwrap();
        for id in ["archer", "brute", "other"] {
            assert!(state.combatants.iter().find(|c| c.id == id).unwrap().engagement.is_empty(), "{id} still engaged");
        }
    }

    #[test]
    fn a_cast_of_a_teleport_spell_targets_nobody() {
        let mut state = blinker();
        snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({"id": "step", "name": "Step", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "misty-step", "slot_level": 2, "upcast": false}}]}))];
        let plan = choose_action(&state, "archer");
        assert!(plan.targets.is_empty(), "{}", plan.reason);
        assert!(plan.reason.starts_with("teleports clear of "), "{}", plan.reason);
    }

    fn send_away(range: u32) -> Effect {
        serde_json::from_value(serde_json::json!({"teleport": {"range": range, "destination": "away", "subject": "target"}})).unwrap()
    }

    #[test]
    fn a_teleport_of_an_engaged_melee_only_target_scores_a_quarter_of_its_threat_at_any_range() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        engage(&mut state, "ogre", "a");
        for range in [0, 30, 120] {
            let (control, threat) = forced_move_control(&state, &send_away(range));
            assert!(threat > 0.0);
            assert_eq!(control, SHORT_DISPLACEMENT_SHARE * threat, "range {range}");
        }
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let (ogre, a) = (ctx.combatant("ogre").unwrap(), ctx.combatant("a").unwrap());
        assert_eq!(ctx.effect_value(ogre, ctx.block(ogre).unwrap(), &send_away(30), a, 0, Footing::default()).0.survival, 0.0);
    }

    #[test]
    fn a_teleport_of_a_target_engaged_on_either_list_alone_still_scores() {
        for holder in ["a", "ogre"] {
            let mut state = duel(["1d8", "1d8"], [20, 20]);
            let other = if holder == "a" { "ogre" } else { "a" };
            combatant(&mut state, holder).engagement.push(other.into());
            let (control, threat) = forced_move_control(&state, &send_away(30));
            assert_eq!(control, SHORT_DISPLACEMENT_SHARE * threat, "listed by {holder}");
        }
    }

    #[test]
    fn a_teleport_of_an_unengaged_or_ranged_target_scores_nothing() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        let (control, threat) = forced_move_control(&state, &send_away(30));
        assert!(threat > 0.0 && control == 0.0, "{control} {threat}");
        engage(&mut state, "ogre", "a");
        snapshot(&mut state, "a").bonus_actions = vec![ranged("dagger-throw", 5, "1d4")];
        let (control, threat) = forced_move_control(&state, &send_away(30));
        assert!(threat > 0.0 && control == 0.0, "{control} {threat}");
    }

    #[test]
    fn a_teleport_of_the_target_on_hit_scales_by_the_hit_chance() {
        let mut state = duel(["1d8", "1d8"], [20, 20]);
        engage(&mut state, "ogre", "a");
        let slam: Effect = serde_json::from_value(serde_json::json!({"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [],
            "on_hit": [{"teleport": {"range": 30, "destination": "away", "subject": "target"}}]}}))
        .unwrap();
        let (control, threat) = forced_move_control(&state, &slam);
        let p_hit = (21.0 - (12.0 - 5.0)) / 20.0;
        assert!(threat > 0.0 && (control - p_hit * SHORT_DISPLACEMENT_SHARE * threat).abs() < 1e-9, "{control} {threat}");
    }

    #[test]
    fn a_self_teleport_scores_no_control() {
        let state = skirmish();
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let archer = ctx.combatant("archer").unwrap();
        let value = ctx.effect_value(archer, ctx.block(archer).unwrap(), &misty_step().effects.remove(0), ctx.combatant("brute").unwrap(), 0, Footing::default()).0;
        assert_eq!(value.control, 0.0);
        assert!(value.survival > 0.0);
    }

    #[test]
    fn a_shot_that_teleports_stays_put_rather_than_pay_the_attacks_its_teleport_avoids() {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![entry(serde_json::json!({"id": "blink-shot", "name": "Blink Shot", "kind": "modeled", "effects": [
            {"attack": {"modifier": 5, "range": [80, 320], "target_count": 1, "damage": [{"dice": "4d10", "type": "piercing"}]}},
            {"teleport": {"range": 30, "destination": "unoccupied space you can see"}}]}))];
        let avoided = pick(&state, "brute", "archer").value;
        // Stepping out gains 16.5 - 10.835 = 5.665 of bow damage, more than one Opportunity Attack
        // (3.375) but less than paying it and losing the teleport's credit for avoiding it.
        assert!(5.665 > avoided && 5.665 < 2.0 * avoided, "{avoided}");
        let plan = choose_action(&state, "archer");
        assert!(plan.movement.is_empty(), "{}", plan.reason);
        assert!(plan.reason.contains(&format!("teleports clear of {avoided:.1} opportunity damage")), "{}", plan.reason);
    }

    #[test]
    fn a_teleport_avoids_nothing_the_reactors_would_not_take() {
        let mut state = skirmish();
        snapshot(&mut state, "archer").actions = vec![misty_step(), melee("knife", 5, "6d10")];
        snapshot(&mut state, "brute").reactions.push(ac_reaction("parry", 2, "melee"));
        assert!(reserve(&state, "brute") > pick(&state, "brute", "archer").value, "the brute holds its reaction for Parry");
        assert_eq!(teleport_value(&state), 0.0);
        let mut state = skirmish();
        state.combatants.iter_mut().for_each(|c| c.engagement.clear());
        assert_eq!(teleport_value(&state), 0.0, "nothing to avoid unengaged");
    }

    #[test]
    fn a_teleporting_multiattack_against_a_parrying_reactor_does_not_overflow() {
        let blinker = |id: &str| {
            let mut b = block(id, 40, 14);
            b.actions = vec![
                melee("claw", 5, "2d6"),
                misty_step(),
                entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled", "effects": [{"multiattack": {"steps": [
                    {"action": {"action_id": "claw", "count": 2}}, {"action": {"action_id": "misty-step", "count": 1}}]}}]})),
            ];
            b.reactions.push(ac_reaction("parry", 2, "melee"));
            b
        };
        let mut state = encounter(vec![blinker("x"), blinker("y")], vec![fighter("x", "party", 40), fighter("y", "monsters", 40)]);
        engage(&mut state, "x", "y");
        for id in ["x", "y"] {
            assert!(choose(&state, id, Section::Action, &PolicyConstants::default()).is_some(), "{id} found no plan");
        }
        let (answer, _) = decide_reaction(&state, &opportunity_window("y", "x", &["claw"]), &PolicyConstants::default());
        assert!(matches!(answer, ReactionAnswer::Take(_) | ReactionAnswer::Pass));
    }

    fn flat(id: &str, amount: i32) -> AbilityEntry {
        entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"damage": {"dice": "0d1", "type": "force", "modifier": amount}}]}))
    }

    fn mender(id: &str, amount: i32) -> AbilityEntry {
        entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"heal": {"modifier": amount}}]}))
    }

    /// Two foes of 30 and 20 HP against allies dealing a flat 10 and 15.
    fn short_fight() -> EncounterState {
        let mut a = block("a", 20, 12);
        a.actions.push(flat("zap", 10));
        let mut b = block("b", 20, 12);
        b.actions.push(flat("zap", 15));
        let mut x = block("x", 30, 12);
        x.actions.push(flat("zap", 1));
        let mut y = block("y", 20, 12);
        y.actions.push(flat("zap", 1));
        encounter(vec![a, b, x, y], vec![fighter("a", "party", 20), fighter("b", "party", 20), fighter("x", "monsters", 30), fighter("y", "monsters", 20)])
    }

    fn rounds_left(state: &EncounterState, actor: &str) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.rounds_left(ctx.combatant(actor).unwrap())
    }

    #[test]
    fn rounds_left_is_the_opponents_hit_points_over_the_sides_damage() {
        let mut state = short_fight();
        assert!((rounds_left(&state, "a") - (30.0 + 20.0) / (10.0 + 15.0)).abs() < 1e-9);
        snapshot(&mut state, "a").actions.push(mender("mend", 40));
        assert!((rounds_left(&state, "a") - 2.0).abs() < 1e-9, "healing doesn't shorten the fight");
        for id in ["a", "b"] {
            snapshot(&mut state, id).actions = vec![mender("mend", 40)];
        }
        assert_eq!(rounds_left(&state, "a"), f64::from(BUFF_HORIZON));
    }

    fn acts_before(state: &EncounterState, actor: &str, bearer: &str) -> bool {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.acts_before_opponents(ctx.combatant(actor).unwrap(), ctx.combatant(bearer).unwrap())
    }

    #[test]
    fn a_bearer_acts_first_when_its_turn_comes_before_any_able_opponents() {
        let mut state = short_fight();
        let order = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        state.initiative_order = order(&["a", "b", "x", "y"]);
        assert!(acts_before(&state, "a", "b"));
        assert!(!acts_before(&state, "a", "a"), "the actor's own buff");
        state.initiative_order = order(&["b", "y", "a", "x"]);
        assert!(!acts_before(&state, "a", "b"), "x comes up first, wrapping");
        afflict(&mut state, "x", Condition::Stunned);
        assert!(acts_before(&state, "a", "b"), "a stunned foe is skipped");
        state.initiative_order = order(&["b", "x", "y"]);
        assert!(!acts_before(&state, "a", "b"), "an actor out of the order");
    }

    /// A Con +2 caster with 80 HP and AC 12, an ally and a brute with a +5 2d6 claw. The brute
    /// ranks whichever of the two deals more first.
    fn vigil(caster_first: bool) -> EncounterState {
        let mut caster = block("caster", 80, 12);
        caster.ability_scores.constitution = 14;
        caster.actions.push(flat("zap", if caster_first { 20 } else { 10 }));
        let mut ally = block("ally", 80, 12);
        ally.actions.push(flat("zap", 15));
        let mut brute = block("brute", 300, 12);
        brute.actions.push(melee("claw", 5, "2d6"));
        encounter(vec![caster, ally, brute], vec![fighter("caster", "party", 80), fighter("ally", "party", 80), fighter("brute", "monsters", 300)])
    }

    fn keep(state: &EncounterState) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.concentration_keep(ctx.combatant("caster").unwrap())
    }

    fn blast(id: &str, amount: i32, area: bool) -> AbilityEntry {
        let save = serde_json::json!({"saving_throw": {"ability": "dex", "dc": 30, "damage": [{"dice": "0d1", "type": "fire", "modifier": amount}],
            "half_on_success": false, "no_damage_on_success": false}});
        let effect = if area { serde_json::json!({"area": {"area": {"cone": {"size": 60}}, "origin": "self_", "target_count": 4, "effect": save}}) } else { save };
        entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [effect]}))
    }

    /// Con +2 against DC 10: 13 of 20.
    const KEEP_DC_10: f64 = 0.65;
    /// The claw: 0.70 to hit plus 0.05 crit dice, over an average hit of 7.
    const CLAW_HITS: f64 = (0.70 * 7.0 + 0.05 * 7.0) / 7.0;

    #[test]
    fn an_opponent_aiming_elsewhere_without_saves_leaves_concentration_safe() {
        assert_eq!(keep(&vigil(false)), 1.0);
    }

    #[test]
    fn each_expected_hit_on_the_caster_is_a_dc_10_constitution_save() {
        let k = keep(&vigil(true));
        assert!((k - KEEP_DC_10.powf(CLAW_HITS)).abs() < 1e-9, "{k}");
    }

    #[test]
    fn save_damage_sets_the_dc_at_half_and_can_make_the_save_hopeless() {
        let mut state = vigil(true);
        snapshot(&mut state, "brute").actions = vec![blast("blast", 53, false)];
        assert_eq!(keep(&state), 0.0, "DC 26 against Con +2");
        snapshot(&mut state, "brute").actions = vec![blast("blast", 30, false)];
        let k = keep(&state);
        assert!((k - 8.0 / 20.0).abs() < 1e-9, "DC 15 against Con +2: {k}");
    }

    #[test]
    fn counted_damage_that_would_drop_the_caster_breaks_concentration() {
        let mut state = vigil(true);
        snapshot(&mut state, "brute").actions = vec![blast("blast", 20, false)];
        assert!(keep(&state) > 0.0);
        state.combatants.iter_mut().find(|c| c.id == "caster").unwrap().hp = 20;
        assert_eq!(keep(&state), 0.0);
    }

    #[test]
    fn an_opponent_picks_its_action_by_the_damage_counted_on_the_caster() {
        let mut state = vigil(false);
        let multiattack = entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled",
            "effects": [{"multiattack": {"steps": [{"action": {"action_id": "claw", "count": 20}}]}}]}));
        snapshot(&mut state, "brute").actions = vec![multiattack, melee("claw", 5, "2d6"), blast("breath", 53, true)];
        assert_eq!(keep(&state), 0.0, "the breath catches the caster at DC 26 though the brute ranks the ally first");
    }

    #[test]
    fn a_single_target_save_counts_only_from_an_opponent_aiming_at_the_caster() {
        let mut state = vigil(false);
        snapshot(&mut state, "brute").actions = vec![blast("bolt", 30, false)];
        assert_eq!(keep(&state), 1.0);
        snapshot(&mut state, "caster").actions = vec![flat("zap", 20)];
        assert!((keep(&state) - 8.0 / 20.0).abs() < 1e-9, "DC 15 against Con +2");
    }

    #[test]
    fn advantage_on_constitution_saves_squares_the_failure_chance() {
        let mut state = vigil(true);
        state.active_modifiers.push(crate::encounter::ActiveModifier {
            target: ModifierTarget::SavingThrows { ability: Some(crate::stat_block::Ability::Con) },
            change: ModifierChange::Advantage,
            remaining: Duration::Rounds(10),
            source: Some("caster".into()),
            bearer: Some("caster".into()),
            source_ability: Some("ward".into()),
            ends_on_damage: false,
            on_end: vec![],
            started_round: 0,
        });
        let k = keep(&state);
        let fail = 1.0 - KEEP_DC_10;
        assert!((k - (1.0 - fail * fail).powf(CLAW_HITS)).abs() < 1e-9, "{k}");
    }

    fn bonus(target: serde_json::Value, change: serde_json::Value) -> TimedModifier {
        serde_json::from_value(serde_json::json!({"change": change, "duration": {"concentration": null}, "source_ability": "bless", "target": target})).unwrap()
    }

    fn active(bearer: &str, target: serde_json::Value, change: serde_json::Value) -> crate::encounter::ActiveModifier {
        serde_json::from_value(serde_json::json!({"target": target, "change": change, "remaining": {"concentration": null},
            "source": "caster", "bearer": bearer, "source_ability": "bless"}))
        .unwrap()
    }

    /// `haste_fight` with a brute that also spits acid for a Dexterity save.
    fn spitting_fight() -> EncounterState {
        let mut state = haste_fight(25, 300);
        let brute = state.stat_blocks.iter_mut().find(|s| s.id == "brute").unwrap();
        brute.stat_block.actions = vec![entry(serde_json::json!({"id": "spit", "name": "spit", "kind": "modeled", "effects": [{"saving_throw": {
            "ability": "dex", "dc": 13, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "6d6", "type": "acid"}]}}]}))];
        state
    }

    #[test]
    fn an_attack_die_scores_as_its_mean_like_a_flat_bonus() {
        let state = haste_fight(25, 300);
        let die = value_on(&state, "striker", &[bonus(serde_json::json!("attack_rolls"), serde_json::json!({"add_dice": "1d4"}))]);
        let two = value_on(&state, "striker", &[bonus(serde_json::json!("attack_rolls"), serde_json::json!({"add": 2}))]);
        assert!(two.damage > 0.0 && (die.damage / two.damage - 1.25).abs() < 1e-9, "{die:?} {two:?}");
        assert_eq!(die.notes, ["+1d4 to attack rolls"]);
    }

    #[test]
    fn a_positive_save_bonus_scores_save_point_value_per_point_of_incoming_save_damage() {
        let state = spitting_fight();
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let saves = ctx.incoming_rolls(ctx.combatant("striker").unwrap(), Rolls::Saves(None)).0;
        assert!(saves > 0.0);
        let saving = |change: serde_json::Value| value_on(&state, "striker", &[bonus(serde_json::json!({"saving_throws": {"ability": null}}), change)]);
        let die = saving(serde_json::json!({"add_dice": "1d4"}));
        let two = saving(serde_json::json!({"add": 2}));
        let rounds = die.horizon.map_or(f64::from(BUFF_HORIZON), |(r, _, _)| r);
        assert!((die.survival - saves * SAVE_POINT_VALUE * 2.5 * rounds).abs() < 1e-9, "{die:?}");
        assert!((two.survival - saves * SAVE_POINT_VALUE * 2.0 * rounds).abs() < 1e-9, "{two:?}");
        assert_eq!(die.notes, [format!("+1d4 on saves against {saves:.1} save damage")]);
        for debuff in [serde_json::json!({"subtract_dice": "1d4"}), serde_json::json!({"add": -2})] {
            let value = saving(debuff);
            assert_eq!((value.damage, value.survival), (0.0, 0.0), "{value:?}");
        }
        let wis = value_on(&state, "striker", &[bonus(serde_json::json!({"saving_throws": {"ability": "wis"}}), serde_json::json!({"add_dice": "1d4"}))]);
        assert_eq!(wis.survival, 0.0, "a Wisdom bonus doesn't help against a Dexterity save");
    }

    #[test]
    fn the_policy_concentration_save_chance_matches_the_engine_with_a_flat_bonus_on() {
        let constants = PolicyConstants::default();
        let mut state = spitting_fight();
        state.active_modifiers.push(active("striker", serde_json::json!({"saving_throws": {"ability": null}}), serde_json::json!({"add": 3})));
        combatant(&mut state, "striker").concentration = Some("web".into());
        let policy = {
            let ctx = ctx(&state, &constants);
            ctx.save_success(ctx.combatant("striker").unwrap(), crate::stat_block::Ability::Con, 10)
        };
        let mut seeds = std::collections::BTreeMap::new();
        for seed in 0..1000 {
            seeds.entry(crate::rng::Stream::from_seed(seed).roll_die(20)).or_insert(seed);
        }
        assert_eq!(seeds.len(), 20);
        let engine_chance = |flat: bool| {
            let passed = seeds.values().filter(|seed| {
                let mut fight = state.clone();
                fight.settings.flat_save_bonuses = flat;
                let mut events = vec![];
                engine::apply_damage(&mut fight, &mut crate::rng::Stream::from_seed(**seed), "striker", 5, Some("brute"), false, false, &mut events).unwrap();
                events.iter().any(|e| e.kind == "concentration_save" && e.message.contains("passes"))
            });
            passed.count() as f64 / 20.0
        };
        assert!((engine_chance(true) - policy).abs() < 1e-9, "{} against {policy}", engine_chance(true));
        assert!((engine_chance(false) - (policy - 0.15)).abs() < 1e-9, "{} against {policy}", engine_chance(false));
    }

    #[test]
    fn save_and_hit_chances_read_a_die_as_its_mean() {
        let constants = PolicyConstants::default();
        let chances = |change: Option<serde_json::Value>| {
            let mut state = spitting_fight();
            let striker = state.stat_blocks.iter_mut().find(|s| s.id == "striker").unwrap();
            striker.stat_block.actions = vec![melee("sword", 3, "2d6")];
            if let Some(change) = change {
                state.active_modifiers.push(active("striker", serde_json::json!({"saving_throws": {"ability": null}}), change.clone()));
                state.active_modifiers.push(active("striker", serde_json::json!("attack_rolls"), change));
            }
            let ctx = ctx(&state, &constants);
            let (striker, brute) = (ctx.combatant("striker").unwrap(), ctx.combatant("brute").unwrap());
            let block = ctx.block(striker).unwrap();
            let damage = ctx.ability_value(striker, block, &block.actions[0], brute, 0, Footing::default()).0.damage;
            (ctx.save_success(striker, crate::stat_block::Ability::Dex, 13), damage)
        };
        let (save_die, hit_die) = chances(Some(serde_json::json!({"add_dice": "1d4"})));
        let (save_two, hit_two) = chances(Some(serde_json::json!({"add": 2})));
        let (save_three, hit_three) = chances(Some(serde_json::json!({"add": 3})));
        let (save_none, hit_none) = chances(None);
        assert!((save_die - (save_two + save_three) / 2.0).abs() < 1e-9, "{save_die} {save_two} {save_three}");
        assert!((hit_die - (hit_two + hit_three) / 2.0).abs() < 1e-9, "{hit_die} {hit_two} {hit_three}");
        assert!(save_two > save_none && hit_two > hit_none);
        let (save_bane, _) = chances(Some(serde_json::json!({"subtract_dice": "1d4"})));
        assert!((save_bane - (save_none - 0.125)).abs() < 1e-9, "{save_bane} {save_none}");
    }

    fn debuff(source: &str, target: serde_json::Value, change: serde_json::Value) -> TimedModifier {
        serde_json::from_value(serde_json::json!({"change": change, "duration": {"concentration": null}, "source_ability": source, "target": target})).unwrap()
    }

    /// The spell's first effect from the effects file, unwrapped from its area, at DC `dc`.
    fn spell_save(spell: &str, dc: i32) -> Effect {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("data/spells/effects.json")).unwrap()).unwrap();
        let mut effect: Effect = serde_json::from_value(file[spell]["effects"][0].clone()).unwrap();
        if let Effect::Area(area) = effect {
            effect = *area.effect;
        }
        let Effect::SavingThrow(mut save) = effect else { panic!() };
        save.dc = dc;
        Effect::SavingThrow(save)
    }

    fn spell_modifiers(effect: &Effect) -> Vec<TimedModifier> {
        let Effect::SavingThrow(save) = effect else { panic!() };
        save.on_failure.iter().map(|e| match e {
            Effect::TimedModifier(m) => m.clone(),
            _ => panic!(),
        }).collect()
    }

    /// `haste_fight` where the caster also scorches for a Dexterity save, so the brute takes
    /// save damage from the party.
    fn scorching_fight(brute_hp: i32) -> EncounterState {
        let mut state = haste_fight(25, brute_hp);
        snapshot(&mut state, "caster").actions.push(entry(serde_json::json!({"id": "scorch", "name": "scorch", "kind": "modeled", "effects": [{"saving_throw": {
            "ability": "dex", "dc": 13, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "6d6", "type": "fire"}]}}]})));
        state
    }

    fn dread(concentration: bool) -> Effect {
        serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "wis", "dc": 15, "half_on_success": false, "no_damage_on_success": true, "damage": [],
            "on_failure": [{"condition": {"condition": "frightened", "duration": {"until_save": {"ability": "wis", "concentration": concentration}}, "source_ability": "dread"}}],
            "repeat_damage": [{"dice": "2d6", "type": "force"}]}}))
        .unwrap()
    }

    #[test]
    fn repeat_damage_is_its_average_times_the_chance_sum_over_the_horizon_and_needs_repeat_saves() {
        let mut state = haste_fight(25, 300);
        let off = rider_on(&state, &dread(false)).damage;
        state.settings.repeat_saves = true;
        let constants = PolicyConstants::default();
        let p = 1.0 - ctx(&state, &constants).save_success(ctx(&state, &constants).combatant("brute").unwrap(), crate::stat_block::Ability::Wis, 15);
        let on = rider_on(&state, &dread(false)).damage;
        assert_eq!(off, 0.0);
        assert!((on - 7.0 * (p + p.powi(2)) * p).abs() < 1e-9, "{on} {p}");
        assert!(rider_on(&state, &dread(true)).damage < on, "concentration keep cuts the tied value");
    }

    fn rider_on(state: &EncounterState, effect: &Effect) -> Value {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let caster = ctx.combatant("caster").unwrap();
        ctx.effect_value(caster, ctx.block(caster).unwrap(), effect, ctx.combatant("brute").unwrap(), 0, Footing::default()).0
    }

    #[test]
    fn slows_ac_and_dexterity_penalties_score_as_damage_on_a_failed_save() {
        let state = scorching_fight(300);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let brute = ctx.combatant("brute").unwrap();
        let (d, s) = (ctx.incoming_rolls(brute, Rolls::Attacks(AttackFilter::Any)).0, ctx.incoming_rolls(brute, Rolls::Saves(Some(crate::stat_block::Ability::Dex))).0);
        assert!(d > 0.0 && s > 0.0, "{d} {s}");
        let slow = spell_save("slow", 15);
        let value = value_on(&state, "brute", &spell_modifiers(&slow));
        let rounds = value.horizon.map_or(f64::from(BUFF_HORIZON), |(r, _, _)| r);
        let expected = (d * AC_POINT_VALUE * 2.0 + s * SAVE_POINT_VALUE * 2.0) * rounds;
        assert!((value.damage - expected).abs() < 1e-9 && value.control == 0.0 && value.survival == 0.0, "{value:?}");
        assert_eq!(value.notes, [format!("-2 AC against {d:.1} attack damage"), format!("-2 on dex saves against {s:.1} dex save damage")]);
        let p_fail = 1.0 - ctx.save_success(brute, crate::stat_block::Ability::Wis, 15);
        let rider = rider_on(&state, &slow);
        assert!(p_fail > 0.0 && (rider.damage - p_fail * expected).abs() < 1e-9 && rider.control == 0.0, "{rider:?}");
    }

    #[test]
    fn banes_die_reads_as_its_mean_on_attacks_as_control_and_on_saves_as_damage() {
        let state = scorching_fight(300);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let brute = ctx.combatant("brute").unwrap();
        let (threat, s) = (ctx.threat(brute), ctx.incoming_rolls(brute, Rolls::Saves(None)).0);
        let bane = spell_save("bane", 13);
        let value = value_on(&state, "brute", &spell_modifiers(&bane));
        let rounds = value.horizon.map_or(f64::from(BUFF_HORIZON), |(r, _, _)| r);
        assert!((value.control - threat * AC_POINT_VALUE * 2.5 * rounds).abs() < 1e-9, "{value:?}");
        assert!((value.damage - s * SAVE_POINT_VALUE * 2.5 * rounds).abs() < 1e-9, "{value:?}");
        assert_eq!(value.notes, [format!("-1d4 to attack rolls against {threat:.1} threat"), format!("-1d4 on saves against {s:.1} save damage")]);
        let p_fail = 1.0 - ctx.save_success(brute, crate::stat_block::Ability::Cha, 13);
        let rider = rider_on(&state, &bane);
        assert!((rider.control - p_fail * value.control).abs() < 1e-9 && (rider.damage - p_fail * value.damage).abs() < 1e-9, "{rider:?}");
    }

    #[test]
    fn an_on_hit_disadvantage_rider_scores_the_bearers_threat_as_control_by_the_hit_chance() {
        let state = haste_fight(25, 300);
        let hex = entry(serde_json::json!({"id": "hex-blade", "name": "hex-blade", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1,
            "damage": [{"dice": "1d8", "type": "slashing"}],
            "on_hit": [{"timed_modifier": {"change": "disadvantage", "duration": {"rounds": 1}, "source_ability": "hex-blade", "target": "attack_rolls"}}]}}]}));
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let threat = ctx.threat(ctx.combatant("brute").unwrap());
        let rider = rider_on(&state, &hex.effects[0]);
        let p_hit = (21.0 - (12.0 - 5.0)) / 20.0;
        assert!(threat > 0.0 && (rider.control - threat * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS * p_hit).abs() < 1e-9, "{rider:?} {threat}");
    }

    #[test]
    fn a_concentration_debuff_is_weighted_by_keep_with_no_safe_first_round_and_cut_to_the_rounds_left() {
        let state = scorching_fight(60);
        let (h, k) = (rounds_left(&state, "caster"), keep(&state));
        assert!(h < f64::from(BUFF_HORIZON) && k < 1.0, "{h} {k}");
        assert!(acts_before(&state, "caster", "brute"), "the brute's turn comes next, yet an opponent never gets a safe round");
        let value = value_on(&state, "brute", &[debuff("slow", serde_json::json!("armor_class"), serde_json::json!({"add": -2}))]);
        let rounds = weighted_rounds(h, k, false);
        let (r, vh, vk) = value.horizon.unwrap();
        assert!((r - rounds).abs() < 1e-9 && (vh - h).abs() < 1e-9 && (vk - k).abs() < 1e-9, "{value:?}");
        assert!((value.damage - SWORD * AC_POINT_VALUE * 2.0 * rounds).abs() < 1e-9, "{value:?}");
    }

    #[test]
    fn a_change_on_the_side_it_doesnt_serve_scores_zero() {
        let state = scorching_fight(300);
        let harmful = [
            debuff("curse", serde_json::json!("armor_class"), serde_json::json!({"add": -2})),
            debuff("curse", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage")),
            debuff("curse", serde_json::json!({"saving_throws": {"ability": null}}), serde_json::json!({"subtract_dice": "1d4"})),
        ];
        let on_ally = value_on(&state, "striker", &harmful);
        assert_eq!((on_ally.damage, on_ally.control, on_ally.survival), (0.0, 0.0, 0.0), "{on_ally:?}");
        let mut helpful = haste_modifiers();
        helpful.push(bonus(serde_json::json!("attack_rolls"), serde_json::json!({"add_dice": "1d4"})));
        let on_foe = value_on(&state, "brute", &helpful);
        assert_eq!((on_foe.damage, on_foe.control, on_foe.survival, on_foe.extra_action, on_foe.lethargy), (0.0, 0.0, 0.0, 0.0, 0.0), "{on_foe:?}");
        assert!(on_foe.notes.is_empty() && on_foe.horizon.is_none(), "{on_foe:?}");
    }

    #[test]
    fn a_second_slow_on_a_slowed_foe_scores_zero_on_both_paths() {
        let mut state = scorching_fight(300);
        let slow = spell_save("slow", 15);
        assert!(rider_on(&state, &slow).damage > 0.0);
        let curse = entry(serde_json::json!({"id": "slow", "name": "slow", "kind": "modeled",
            "effects": [{"timed_modifier": {"change": {"add": -2}, "duration": {"concentration": null}, "source_ability": "slow", "target": "armor_class"}}]}));
        snapshot(&mut state, "caster").actions = vec![curse];
        assert_eq!(choose_action(&state, "caster").targets, ["brute"]);
        state.active_modifiers.push(serde_json::from_value(serde_json::json!({"target": "armor_class", "change": {"add": -2}, "remaining": {"concentration": null},
            "source": "someone", "bearer": "brute", "source_ability": "slow"})).unwrap());
        let rider = rider_on(&state, &slow);
        assert_eq!((rider.damage, rider.control), (0.0, 0.0), "{rider:?}");
        assert!(choose(&state, "caster", Section::Action, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn riders_that_reach_each_other_through_incoming_damage_stop_at_the_nesting_limit() {
        let rending = |id: &str| entry(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1,
            "damage": [{"dice": "1d8", "type": "slashing"}],
            "on_hit": [{"timed_modifier": {"change": {"add": -2}, "duration": {"rounds": 2}, "source_ability": id, "target": "armor_class"}}]}}]}));
        let mut state = haste_fight(25, 300);
        snapshot(&mut state, "striker").actions = vec![rending("rend")];
        snapshot(&mut state, "brute").actions = vec![rending("maul")];
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let (striker, brute) = (ctx.combatant("striker").unwrap(), ctx.combatant("brute").unwrap());
        let block = ctx.block(striker).unwrap();
        let top = ctx.effect_value(striker, block, &block.actions[0].effects[0], brute, 0, Footing::default()).0;
        let plain = 0.7 * 4.5 + 0.05 * 4.5;
        assert!(top.damage > plain, "the rider scores at the top level: {top:?}");
        ctx.threat_nesting.set(MAX_THREAT_NESTING);
        let capped = ctx.effect_value(striker, block, &block.actions[0].effects[0], brute, 0, Footing::default()).0;
        assert!((capped.damage - plain).abs() < 1e-9, "only the hit itself at the limit: {capped:?}");
    }

    #[test]
    fn a_no_save_harmful_modifier_is_cast_on_an_opponent_while_haste_never_picks_one() {
        let mut state = scorching_fight(300);
        let withering = entry(serde_json::json!({"id": "withering-curse", "name": "withering-curse", "kind": "modeled",
            "effects": [{"timed_modifier": {"change": "disadvantage", "duration": {"concentration": null}, "source_ability": "withering-curse", "target": "attack_rolls"}}]}));
        snapshot(&mut state, "caster").actions = vec![withering];
        let value = value_on(&state, "brute", &[debuff("withering-curse", serde_json::json!("attack_rolls"), serde_json::json!("disadvantage"))]);
        let plan = choose_action(&state, "caster");
        assert_eq!(plan.targets, ["brute"], "{}", plan.reason);
        assert!(value.control > 0.0 && (plan.control - value.control).abs() < 1e-9 && (plan.score - value.control).abs() < 1e-9, "{plan:?}");
        assert!(plan.reason.starts_with("withering-curse on brute (disadvantage on attack rolls against "), "{}", plan.reason);
        let haste = party_block("caster", 5).actions.into_iter().find(|a| a.id == "haste").unwrap();
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let caster = ctx.combatant("caster").unwrap();
        let plan = ctx.modifier_plan(caster, ctx.block(caster).unwrap(), &haste, Section::Action, None, &haste_modifiers()).unwrap();
        assert_eq!(plan.targets, ["striker"], "{}", plan.reason);
        assert_eq!(plan.control, 0.0);
    }

    /// A caster whose only action casts `spell` at `slot`, with `allies` (id, hp) beside it and
    /// one claw-armed ogre per foe.
    fn filler(spell: &str, slot: Option<u8>, allies: &[(&str, i32)], foes: usize) -> EncounterState {
        let mut cleric = block("cleric", 30, 12);
        cleric.spell_slots = Some(vec![4; 9]);
        cleric.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Wis, save_dc: 14, attack_bonus: 5 });
        cleric.actions.push(AbilityEntry {
            effects: vec![Effect::Cast(crate::effect::Cast { spell_id: spell.into(), slot_level: slot, upcast: false })],
            ..melee("cast", 0, "1d1")
        });
        let mut blocks = vec![cleric];
        let mut combatants = vec![fighter("cleric", "party", 30)];
        for (id, hp) in allies {
            let mut ally = block(id, *hp, 12);
            ally.actions.push(melee("sword", 5, "1d8"));
            blocks.push(ally);
            combatants.push(fighter(id, "party", *hp));
        }
        for n in 0..foes {
            let id = format!("ogre-{n}");
            let mut ogre = block(&id, 60, 12);
            ogre.actions.push(melee("claw", 6, "2d8"));
            combatants.push(fighter(&id, "monsters", 60));
            blocks.push(ogre);
        }
        encounter(blocks, combatants)
    }

    fn cast_plan(state: &EncounterState) -> Plan {
        choose(state, "cleric", Section::Action, &PolicyConstants::default()).expect("a plan")
    }

    #[test]
    fn a_buff_fills_to_its_cap_and_names_every_target() {
        let state = filler("bless", Some(1), &[("a", 30), ("b", 30), ("c", 30)], 1);
        let plan = cast_plan(&state);
        assert_eq!(plan.targets.len(), 3, "{}", plan.reason);
        assert!(plan.reason.starts_with(&format!("cast on {} (3 of 3)", plan.targets.join(", "))), "{}", plan.reason);
        assert_eq!(cast_plan(&state).targets, plan.targets, "same state, same ids in the same order");
        let upcast = cast_plan(&filler("bless", Some(3), &[("a", 30), ("b", 30), ("c", 30), ("d", 30)], 1));
        assert_eq!(upcast.targets.len(), 4, "{}", upcast.reason);
        assert!(upcast.reason.contains("(4 of 5)"), "{}", upcast.reason);
    }

    #[test]
    fn a_buff_takes_fewer_ids_than_its_cap_when_fewer_candidates_are_worth_it() {
        let state = filler("bless", Some(1), &[("a", 30)], 1);
        let plan = cast_plan(&state);
        assert_eq!(plan.targets, ["a"], "the caster's own attack gains nothing from the buff, so it is not padded in: {}", plan.reason);
        assert!(plan.reason.contains("(1 of 3)"), "{}", plan.reason);
    }

    #[test]
    fn a_filled_buff_scores_the_sum_of_its_targets_and_pays_the_resource_cost_once() {
        let one = cast_plan(&filler("bless", Some(1), &[("a", 30)], 1));
        let two = cast_plan(&filler("bless", Some(1), &[("a", 30), ("b", 30)], 1));
        let w = PolicyConstants::default().weights;
        assert_eq!((one.targets.len(), two.targets.len()), (1, 2));
        assert!(two.score > one.score);
        let sum = w.expected_damage * two.expected_damage + w.control * two.control + w.survival * two.survival;
        assert!((two.score - (sum - w.resource_cost)).abs() < 1e-9, "{} vs {}", two.score, sum - w.resource_cost);
    }

    #[test]
    fn an_opponent_debuff_fills_with_opponents_in_ranked_order_up_to_its_cap() {
        let full = cast_plan(&filler("bane", Some(1), &[("a", 30)], 5));
        assert_eq!(full.targets.len(), 3, "{}", full.reason);
        assert!(full.targets.iter().all(|t| t.starts_with("ogre-")), "{}", full.reason);
        assert!(full.reason.starts_with(&format!("cast on {} (3 of 3)", full.targets.join(", "))), "{}", full.reason);
        let short = cast_plan(&filler("bane", Some(1), &[("a", 30)], 2));
        assert_eq!(short.targets.len(), 2, "{}", short.reason);
        assert!(short.reason.contains("(2 of 3)"), "{}", short.reason);
        assert!(short.score < full.score);
    }

    #[test]
    fn a_target_the_spell_cannot_affect_is_not_padded_in() {
        let mut state = filler("hold-person", Some(3), &[("a", 30)], 2);
        let both = cast_plan(&state);
        assert_eq!(both.targets.len(), 2, "{}", both.reason);
        snapshot(&mut state, "ogre-1").condition_immunities.push(Condition::Paralyzed);
        let one = cast_plan(&state);
        assert_eq!(one.targets, ["ogre-0"], "{}", one.reason);
        assert!(one.reason.contains("(1 of 2)"), "{}", one.reason);
    }

    #[test]
    fn a_target_outside_the_spells_creature_type_limit_is_not_planned_or_padded_in() {
        let mut state = filler("hold-person", Some(3), &[("a", 30)], 3);
        snapshot(&mut state, "ogre-0").creature_type = "undead".into();
        let plan = cast_plan(&state);
        assert!(!plan.targets.contains(&"ogre-0".to_string()), "{}", plan.reason);
        assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
        assert!(plan.reason.contains("(2 of 2)"), "{}", plan.reason);
    }

    #[test]
    fn hold_monster_drops_an_undead_target_and_fills_with_the_rest() {
        let mut state = filler("hold-monster", Some(6), &[("a", 30)], 3);
        snapshot(&mut state, "ogre-0").creature_type = "undead".into();
        snapshot(&mut state, "ogre-1").creature_type = "monstrosity".into();
        let plan = cast_plan(&state);
        assert!(!plan.targets.contains(&"ogre-0".to_string()), "{}", plan.reason);
        assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
    }

    #[test]
    fn a_party_facing_only_undead_gets_no_hold_person_plan() {
        let mut state = filler("hold-person", Some(2), &[("a", 30)], 2);
        for id in ["ogre-0", "ogre-1"] {
            snapshot(&mut state, id).creature_type = "Undead".into();
        }
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.is_none(), "no cast may list an undead target: {:?}", plan.map(|p| (p.reason, p.targets)));
    }

    fn gated_area_homebrew(state: &mut EncounterState, id: &str, gate: serde_json::Value) {
        let mut save = serde_json::json!({"saving_throw": {"ability": "dex", "damage": [{"dice": "8d6", "magical": true, "type": "fire"}], "dc": 0,
            "half_on_success": true, "no_damage_on_success": false}});
        save["saving_throw"].as_object_mut().unwrap().extend(gate.as_object().unwrap().clone());
        let effect = serde_json::json!({"area": {"area": {"sphere": {"radius": 20}}, "effect": save, "origin": "target_point"}});
        state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": id, "name": id, "level": 2, "casting_time": "action",
            "concentration": false, "source": "homebrew", "pasted_source": "x", "effects": [effect]})).unwrap());
    }

    #[test]
    fn a_gated_area_save_lists_neither_a_barred_foe_nor_a_barred_ally() {
        for gate in [serde_json::json!({"creature_type_gate": ["humanoid"]}), serde_json::json!({"creature_type_exclude": ["undead"]})] {
            let mut state = filler("zone", Some(2), &[("a", 30), ("b", 30)], 3);
            gated_area_homebrew(&mut state, "zone", gate.clone());
            engage(&mut state, "b", "ogre-0");
            engage(&mut state, "b", "ogre-1");
            let open = cast_plan(&state);
            assert!(open.targets.contains(&"ogre-0".to_string()) && open.targets.contains(&"b".to_string()), "{gate}: {} {:?}", open.reason, open.targets);
            snapshot(&mut state, "ogre-0").creature_type = "undead".into();
            snapshot(&mut state, "b").creature_type = "undead".into();
            let plan = cast_plan(&state);
            assert!(!plan.targets.contains(&"ogre-0".to_string()), "{gate}: {} {:?}", plan.reason, plan.targets);
            assert!(!plan.targets.contains(&"b".to_string()), "{gate}: {} {:?}", plan.reason, plan.targets);
        }
    }

    #[test]
    fn a_party_facing_only_barred_foes_gets_no_gated_area_plan() {
        let mut state = filler("zone", Some(2), &[("a", 30)], 2);
        gated_area_homebrew(&mut state, "zone", serde_json::json!({"creature_type_exclude": ["undead"]}));
        for id in ["ogre-0", "ogre-1"] {
            snapshot(&mut state, id).creature_type = "Undead".into();
        }
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.is_none(), "no cast may list an undead target: {:?}", plan.map(|p| (p.reason, p.targets)));
    }

    #[test]
    fn a_gated_modifier_save_drops_a_barred_target_and_fills_with_the_rest() {
        let mut state = filler("bane-like", Some(2), &[("a", 30)], 3);
        state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "bane-like", "name": "bane-like", "level": 2, "casting_time": "action",
            "concentration": true, "target_count": 3, "source": "homebrew", "pasted_source": "x", "effects": [{"saving_throw": {"ability": "cha", "damage": [],
            "dc": 0, "half_on_success": false, "no_damage_on_success": false, "creature_type_exclude": ["undead"],
            "on_failure": [{"timed_modifier": {"change": {"subtract_dice": "1d4"}, "duration": {"concentration": null}, "source_ability": "bane-like",
            "target": {"attack_rolls": null}}}]}}]})).unwrap());
        let open = cast_plan(&state);
        assert!(open.targets.contains(&"ogre-0".to_string()), "{}", open.reason);
        snapshot(&mut state, "ogre-0").creature_type = "undead".into();
        let plan = cast_plan(&state);
        assert!(!plan.targets.contains(&"ogre-0".to_string()), "{}", plan.reason);
        assert_eq!(plan.targets.len(), 2, "{}", plan.reason);
        assert!(plan.reason.contains("(2 of 3)"), "{}", plan.reason);
    }

    #[test]
    fn modifier_plan_reads_the_same_filter_when_handed_a_gated_save() {
        let mut state = filler("bane-like", Some(2), &[("a", 30)], 3);
        let save: Effect = serde_json::from_value(serde_json::json!({"saving_throw": {"ability": "cha", "damage": [], "dc": 0, "half_on_success": false,
            "no_damage_on_success": false, "creature_type_exclude": ["undead"],
            "on_failure": [{"timed_modifier": {"change": {"subtract_dice": "1d4"}, "duration": {"concentration": null}, "source_ability": "bane-like",
            "target": {"attack_rolls": null}}}]}}))
        .unwrap();
        let Effect::SavingThrow(inner) = &save else { unreachable!() };
        let modifiers: Vec<TimedModifier> = inner.on_failure.iter().filter_map(|e| if let Effect::TimedModifier(m) = e { Some(m.clone()) } else { None }).collect();
        let ability = AbilityEntry { effects: vec![save.clone()], ..melee("bane-like", 0, "1d1") };
        snapshot(&mut state, "ogre-0").creature_type = "undead".into();
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let actor = ctx.combatant("cleric").unwrap();
        let block = ctx.block(actor).unwrap();
        let plan = ctx.modifier_plan(actor, block, &ability, Section::Action, None, &modifiers).expect("a plan");
        assert!(!plan.targets.contains(&"ogre-0".to_string()), "{} {:?}", plan.reason, plan.targets);
    }

    #[test]
    fn a_heal_fills_with_the_most_hurt_allies_and_skips_those_at_full_health() {
        let mut state = filler("mass-healing-word", Some(3), &[("a", 30), ("b", 30), ("c", 30), ("d", 30)], 1);
        combatant(&mut state, "a").hp = 4;
        combatant(&mut state, "b").hp = 28;
        combatant(&mut state, "c").hp = 26;
        let plan = cast_plan(&state);
        assert_eq!(plan.targets, ["a", "c", "b"], "{}", plan.reason);
        assert!(plan.reason.contains("(3 of 6)"), "{}", plan.reason);
        assert!(plan.survival > 0.0 && (plan.score - PolicyConstants::default().weights.survival * plan.survival).abs() < 1e-9);
    }

    #[test]
    fn a_revive_takes_downed_allies_first_and_spills_the_rest_into_the_hurt() {
        let mut state = filler("mass-healing-word", Some(3), &[("a", 30), ("b", 30), ("c", 30)], 1);
        for id in ["a", "b"] {
            let ally = combatant(&mut state, id);
            ally.hp = 0;
            ally.end_state = EndState::Unconscious;
        }
        combatant(&mut state, "c").hp = 12;
        let plan = cast_plan(&state);
        assert_eq!(plan.targets.len(), 3, "{}", plan.reason);
        assert_eq!(&plan.targets[..2], ["a", "b"], "{}", plan.reason);
        assert_eq!(plan.targets[2], "c", "{}", plan.reason);
        assert!(plan.reason.contains("2 revived"), "{}", plan.reason);
    }

    #[test]
    fn an_uncapped_or_cap_of_one_spell_keeps_one_id() {
        let attack = cast_plan(&filler("fire-bolt", None, &[("a", 30)], 3));
        assert_eq!(attack.targets.len(), 1, "{}", attack.reason);
        let held = cast_plan(&filler("hold-person", Some(2), &[("a", 30)], 3));
        assert_eq!(held.targets.len(), 1, "{}", held.reason);
        assert!(!held.reason.contains(" of "), "{}", held.reason);
        let mut foe = filler("fire-bolt", None, &[("a", 30)], 3);
        snapshot(&mut foe, "cleric").actions.retain(|a| a.id == "cast");
        assert_eq!(cast_plan(&foe).targets.len(), 1);
    }

    #[test]
    fn an_ability_that_mixes_an_attack_with_a_capped_cast_keeps_one_id() {
        let book = SpellBook::srd().unwrap();
        let mut state = filler("bless", Some(1), &[("pc-00", 30)], 1);
        let block = snapshot(&mut state, "cleric");
        let cast = Effect::Cast(crate::effect::Cast { spell_id: "bless".into(), slot_level: Some(1), upcast: false });
        let mut ability = AbilityEntry { effects: vec![cast.clone()], ..melee("mixed", 0, "1d1") };
        assert_eq!(fill_cap(block, &book, &ability), 3);
        ability.effects.push(melee("x", 0, "1d1").effects.remove(0));
        assert_eq!(fill_cap(block, &book, &ability), 1);
    }

    #[test]
    fn every_capped_srd_spell_the_planners_can_plan_casts_at_each_level_without_a_refusal() {
        let book = SpellBook::srd().unwrap();
        let allies: Vec<(String, i32)> = (0..12).map(|n| (format!("pc-{n:02}"), 30)).collect();
        let allies: Vec<(&str, i32)> = allies.iter().map(|(id, hp)| (id.as_str(), *hp)).collect();
        let mut planned = 0;
        for spell in book.srd_entries().into_iter().filter(|s| s.target_count.is_some() && !s.effects.is_empty() && s.casting_time != crate::spell::CastingTime::Long ) {
            let levels: Vec<u8> = if spell.level == 0 { vec![0] } else { (spell.level..=9).collect() };
            for level in levels {
                let mut state = filler(&spell.id, (spell.level > 0).then_some(level), &allies, 12);
                combatant(&mut state, "pc-00").hp = 3;
                combatant(&mut state, "pc-01").hp = 8;
                let Some(plan) = choose(&state, "cleric", Section::Action, &PolicyConstants::default()) else { continue };
                if plan.action_id != "cast" {
                    continue;
                }
                planned += 1;
                let cast = crate::effect::Cast { spell_id: spell.id.clone(), slot_level: (spell.level > 0).then_some(level), upcast: false };
                let cap = fill_cap(snapshot(&mut state, "cleric"), &book, &AbilityEntry { effects: vec![Effect::Cast(cast)], ..melee("cast", 0, "1d1") });
                assert!(plan.targets.len() <= cap, "{} at {level}: {} ids over cap {cap}", spell.id, plan.targets.len());
                let result = engine::step_events(
                    &mut state,
                    crate::engine::StepRequest::Action { actor_id: plan.actor_id.clone(), action_id: plan.action_id.clone(), target_ids: plan.targets.clone(), slot_level: None, extra: false },
                );
                if let Err(e) = result {
                    panic!("{} at {level} was refused: {e} ({})", spell.id, plan.reason);
                }
            }
        }
        assert!(planned >= 20, "only {planned} capped casts planned");
    }

    fn wolf_block() -> StatBlock {
        let mut wolf = block("wolf", 11, 13);
        wolf.actions.push(melee("bite", 4, "2d4"));
        wolf
    }

    fn summon_spell(state: &mut EncounterState, id: &str, count: u32, command: &str, concentration: bool) {
        let effect = serde_json::json!({"summon": {"count": count, "command": command, "stat_block": wolf_block()}});
        state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": id, "name": id, "level": 2, "casting_time": "action",
            "concentration": concentration, "source": "homebrew", "pasted_source": "x", "effects": [effect]})).unwrap());
    }

    /// A wolf of the cleric's side, held by `spell`, Near to every foe.
    fn hold_wolf(state: &mut EncounterState, spell: &str, command: crate::summon::SummonCommand, commanded: bool) {
        crate::encounter::add_snapshot(&mut state.stat_blocks, &wolf_block()).unwrap();
        let mut wolf = fighter("wolf", "party", 11);
        wolf.summon = Some(crate::encounter::SummonLink { summoner: "cleric".into(), spell_id: spell.into(), command, commanded });
        for o in state.combatants.iter_mut().filter(|o| o.side_id != "party") {
            wolf.ranges.insert(o.id.clone(), RangeBand::Near);
            o.ranges.insert("wolf".into(), RangeBand::Near);
        }
        state.initiative_order.push("wolf".into());
        state.combatants.push(wolf);
    }

    #[test]
    fn a_summon_cast_is_valued_as_the_damage_its_summons_deal_and_is_cast_over_nothing() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 1, "free", true);
        let one = cast_plan(&state);
        assert_eq!(one.action_id, "cast");
        assert!(one.targets.is_empty());
        assert!(one.expected_damage > 0.0 && one.score > 0.0, "{}", one.reason);
        assert!(one.reason.starts_with("summons 1,"), "{}", one.reason);
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 3, "free", true);
        let three = cast_plan(&state);
        assert!((three.expected_damage - 3.0 * one.expected_damage).abs() < 1e-9, "{} vs {}", three.expected_damage, one.expected_damage);
    }

    #[test]
    fn a_summon_with_no_attack_is_worth_nothing_because_soak_is_unvalued() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        let effect = serde_json::json!({"summon": {"count": 4, "command": "free", "stat_block": block("sponge", 90, 20)}});
        state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "pack", "name": "pack", "level": 2, "casting_time": "action",
            "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [effect]})).unwrap());
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.is_none_or(|p| p.expected_damage == 0.0));
    }

    #[test]
    fn the_command_bonus_action_is_worth_what_its_summons_deal_commanded() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        hold_wolf(&mut state, "pack", crate::summon::SummonCommand::BonusAction, false);
        let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).expect("command is planned");
        assert_eq!(plan.action_id, "command");
        assert_eq!(plan.section, Section::Bonus);
        assert!(plan.expected_damage > 0.0, "{}", plan.reason);
        assert!(plan.reason.starts_with("commands 1 summons"), "{}", plan.reason);
        let mut commanded = state.clone();
        hold_wolf_commanded(&mut commanded);
        let direct = choose(&commanded, "wolf", Section::Action, &PolicyConstants::default()).expect("the commanded wolf attacks");
        assert_eq!(plan.expected_damage, direct.expected_damage);
    }

    fn hold_wolf_commanded(state: &mut EncounterState) {
        state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().summon.as_mut().unwrap().commanded = true;
    }

    #[test]
    fn the_command_is_not_planned_with_no_summons_or_with_every_summon_commanded_or_free() {
        let state = filler("pack", Some(2), &[("a", 30)], 2);
        assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none());
        for (command, commanded) in [(crate::summon::SummonCommand::BonusAction, true), (crate::summon::SummonCommand::Free, false)] {
            let mut state = filler("pack", Some(2), &[("a", 30)], 2);
            hold_wolf(&mut state, "pack", command, commanded);
            assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none(), "{command:?} {commanded}");
        }
    }

    #[test]
    fn a_better_bonus_plan_beats_the_command() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        hold_wolf(&mut state, "pack", crate::summon::SummonCommand::BonusAction, false);
        let command = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
        snapshot(&mut state, "cleric").bonus_actions.push(melee("slam", 30, "10d10"));
        let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
        assert_eq!(plan.action_id, "slam", "{}", plan.reason);
        assert!(plan.score > command.score);
    }

    #[test]
    fn a_new_concentration_cast_counts_the_summons_it_would_dismiss_as_lost() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 3, "free", true);
        let clean = cast_plan(&state);
        assert!(!clean.reason.contains("dismisses"));
        hold_wolf(&mut state, "pack", crate::summon::SummonCommand::Free, true);
        state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("pack".into());
        let again = cast_plan(&state);
        assert!(again.reason.contains("dismisses 1 summons"), "{}", again.reason);
        assert!(again.survival < 0.0);
        assert!(again.score < clean.score, "{} vs {}", again.score, clean.score);
        let lost = -again.survival;
        assert!((clean.score - again.score - PolicyConstants::default().weights.survival * lost).abs() < 1e-9);
    }

    #[test]
    fn recasting_the_same_concentration_summon_over_its_own_is_not_worth_it() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 1, "free", true);
        hold_wolf(&mut state, "pack", crate::summon::SummonCommand::Free, true);
        state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("pack".into());
        assert!(choose(&state, "cleric", Section::Action, &PolicyConstants::default()).is_none());
    }

    #[test]
    fn a_cast_that_keeps_the_summons_pays_no_dismissal() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 1, "free", false);
        hold_wolf(&mut state, "pack", crate::summon::SummonCommand::Free, true);
        state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().concentration = Some("pack".into());
        assert!(!cast_plan(&state).reason.contains("dismisses"));
    }

    fn blade_spell(state: &mut EncounterState, repeat: bool) {
        state.homebrew_spells.push(serde_json::from_value(serde_json::json!({"id": "blade", "name": "Blade", "level": 2, "casting_time": "action",
            "concentration": true, "repeat": repeat, "source": "homebrew", "pasted_source": "x", "target_count": 1,
            "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1, "damage": [{"dice": "2d8", "type": "force", "magical": true}]}}]})).unwrap());
    }

    fn hold_grant(state: &mut EncounterState, armed: bool) {
        let cleric = state.combatants.iter_mut().find(|c| c.id == "cleric").unwrap();
        cleric.concentration = Some("blade".into());
        cleric.repeat = Some(crate::encounter::RepeatGrant { spell_id: "blade".into(), level: 2, armed });
    }

    #[test]
    fn a_repeat_cast_is_valued_as_its_cast_turn_effects_plus_the_repeat_over_the_buff_horizon() {
        let mut plain = filler("blade", Some(2), &[("a", 30)], 2);
        blade_spell(&mut plain, false);
        let mut repeating = filler("blade", Some(2), &[("a", 30)], 2);
        blade_spell(&mut repeating, true);
        let (plain, repeating) = (cast_plan(&plain), cast_plan(&repeating));
        assert!(!plain.reason.contains("repeats"), "{}", plain.reason);
        assert!(repeating.reason.contains("blade repeats on later turns"), "{}", repeating.reason);
        assert!(repeating.score > plain.score, "{} vs {}", repeating.score, plain.score);
    }

    #[test]
    fn the_repeat_bonus_action_is_planned_only_on_a_later_turn_with_no_move() {
        let mut state = filler("blade", Some(2), &[("a", 30)], 2);
        blade_spell(&mut state, true);
        hold_grant(&mut state, false);
        assert!(choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).is_none(), "never on the cast turn");
        hold_grant(&mut state, true);
        let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).expect("the repeat is planned");
        assert_eq!(plan.action_id, "repeat");
        assert_eq!(plan.section, Section::Bonus);
        assert!(plan.movement.is_empty(), "no engagement check, no move");
        assert!(plan.expected_damage > 0.0 && plan.reason.starts_with("repeats blade"), "{}", plan.reason);
    }

    #[test]
    fn a_better_bonus_plan_beats_the_repeat() {
        let mut state = filler("blade", Some(2), &[("a", 30)], 2);
        blade_spell(&mut state, true);
        hold_grant(&mut state, true);
        let repeat = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
        snapshot(&mut state, "cleric").bonus_actions.push(melee("slam", 30, "10d10"));
        let plan = choose(&state, "cleric", Section::Bonus, &PolicyConstants::default()).unwrap();
        assert_eq!(plan.action_id, "slam", "{}", plan.reason);
        assert!(plan.score > repeat.score);
    }

    #[test]
    fn a_new_concentration_cast_counts_the_repeat_it_would_end_as_lost() {
        let mut state = filler("pack", Some(2), &[("a", 30)], 2);
        summon_spell(&mut state, "pack", 4, "free", true);
        blade_spell(&mut state, true);
        let clean = cast_plan(&state);
        hold_grant(&mut state, true);
        let again = cast_plan(&state);
        assert!(again.reason.contains("dismisses its repeat"), "{}", again.reason);
        assert!(again.score < clean.score, "{} vs {}", again.score, clean.score);
    }

    fn guardians_state(foes: usize) -> EncounterState {
        filler("spirit-guardians", Some(3), &[("a", 30)], foes)
    }

    fn set_band(state: &mut EncounterState, band: RangeBand) {
        for c in state.combatants.iter_mut().filter(|c| c.side_id == "party") {
            for r in c.ranges.values_mut() {
                *r = band;
            }
        }
        for c in state.combatants.iter_mut().filter(|c| c.side_id != "party") {
            for r in c.ranges.values_mut() {
                *r = band;
            }
        }
    }

    fn engage_pair(state: &mut EncounterState, a: &str, b: &str) {
        state.combatants.iter_mut().find(|c| c.id == a).unwrap().engagement.push(b.into());
    }

    /// Spirit Guardians' 3d8 radiant against an Ogre's Wisdom save at DC 14: it fails on 13 of 20 and
    /// takes half on a success, so 13.5 x (0.65 + 0.35 / 2).
    const GUARDIANS_PER_FOE: f64 = 13.5 * 0.825;

    /// The firings a projected aura earns: one round of closing off the horizon, the bearer's end-of-turn
    /// firing at the chance concentration holds, and the `enter` firing as the foes arrive.
    fn closing_firings(state: &EncounterState) -> f64 {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        let actor = ctx.combatant("cleric").unwrap();
        let (h, k) = (f64::from(BUFF_HORIZON).min(ctx.rounds_left(actor)), ctx.concentration_keep(actor));
        k * weighted_rounds((h - 1.0).max(0.0), k, false) + k
    }

    #[test]
    fn an_aura_at_far_has_no_members_and_is_worth_nothing() {
        let mut state = guardians_state(2);
        set_band(&mut state, RangeBand::Far);
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.as_ref().is_none_or(|p| p.expected_damage == 0.0 && p.score <= 0.0), "{plan:?}");
    }

    #[test]
    fn spirit_guardians_batch_value_hand_checks_against_the_aura_reading() {
        let state = guardians_state(2);
        let plan = cast_plan(&state);
        let n = closing_firings(&state);
        assert!(plan.reason.contains("projected"), "{}", plan.reason);
        assert!(plan.targets.is_empty());
        let by_hand = 2.0 * GUARDIANS_PER_FOE * n;
        assert!((plan.expected_damage - by_hand).abs() < 1e-6, "{} vs {by_hand}: {}", plan.expected_damage, plan.reason);
        assert!(plan.reason.contains("2 opponents, 0 allies"), "{}", plan.reason);
    }

    #[test]
    fn a_projected_aura_counts_the_size_class_capped_by_living_opponents() {
        let many = cast_plan(&guardians_state(5));
        assert!(many.reason.contains("3 opponents"), "the 15 ft emanation is medium, three foes: {}", many.reason);
        let one = cast_plan(&guardians_state(1));
        assert!(one.reason.contains("1 opponents"), "{}", one.reason);
    }

    #[test]
    fn an_engaged_aura_reads_its_members_and_gets_the_full_horizon() {
        let mut state = guardians_state(2);
        engage_pair(&mut state, "cleric", "ogre-0");
        let plan = cast_plan(&state);
        assert!(plan.reason.contains("read from engagement"), "{}", plan.reason);
        let constants = PolicyConstants::default();
        let ctx = ctx(&state, &constants);
        let actor = ctx.combatant("cleric").unwrap();
        let (h, k) = (f64::from(BUFF_HORIZON).min(ctx.rounds_left(actor)), ctx.concentration_keep(actor));
        let by_hand = GUARDIANS_PER_FOE * weighted_rounds(h, k, false);
        assert!((plan.expected_damage - by_hand).abs() < 1e-6, "{} vs {by_hand}: {}", plan.expected_damage, plan.reason);
        let projected = cast_plan(&guardians_state(2));
        assert!(projected.expected_damage > plan.expected_damage, "two projected members beat one engaged one");
    }

    #[test]
    fn a_zone_that_nets_ally_harm_is_worth_less_than_the_same_zone_that_spares_them() {
        let mut spared = guardians_state(2);
        engage_pair(&mut spared, "cleric", "ogre-0");
        engage_pair(&mut spared, "cleric", "ogre-1");
        engage_pair(&mut spared, "a", "ogre-0");
        let mut unspared = spared.clone();
        let zone = serde_json::json!({"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["enter", "end_turn"],
            "effect": {"saving_throw": {"ability": "wis", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
                "damage": [{"dice": "3d8", "type": "radiant"}]}}});
        unspared.homebrew_spells.push(
            serde_json::from_value(serde_json::json!({"id": "spirit-guardians", "name": "Guardians", "level": 3, "casting_time": "action",
                "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": zone}]}))
            .unwrap(),
        );
        let (spared, unspared) = (cast_plan(&spared), cast_plan(&unspared));
        assert!(unspared.survival < 0.0 && spared.survival == 0.0, "{} / {}", unspared.reason, spared.reason);
        assert!(unspared.score < spared.score, "{} vs {}", unspared.score, spared.score);
    }

    #[test]
    fn an_ally_only_zone_is_not_planned_as_a_zone() {
        let mut state = guardians_state(2);
        engage_pair(&mut state, "cleric", "ogre-0");
        engage_pair(&mut state, "cleric", "ogre-1");
        let zone = serde_json::json!({"area": {"emanation": {"radius": 15}}, "origin": "self_", "on": ["enter", "end_turn"], "spares": "opponents",
            "effect": {"saving_throw": {"ability": "wis", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
                "damage": [{"dice": "3d8", "type": "radiant"}]}}});
        state.homebrew_spells.push(
            serde_json::from_value(serde_json::json!({"id": "spirit-guardians", "name": "Guardians", "level": 3, "casting_time": "action",
                "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": zone}]}))
            .unwrap(),
        );
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.as_ref().is_none_or(|p| !p.reason.starts_with("zone, ")), "{:?}", plan.map(|p| p.reason));
    }

    #[test]
    fn a_placed_zone_takes_the_area_pick_and_adds_its_appear_value() {
        let mut state = filler("storm-cloud", Some(3), &[("a", 30)], 2);
        let zone = serde_json::json!({"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["appear", "end_turn"],
            "effect": {"saving_throw": {"ability": "dex", "dc": 14, "half_on_success": true, "no_damage_on_success": false,
                "damage": [{"dice": "4d6", "type": "fire"}]}}});
        state.homebrew_spells.push(
            serde_json::from_value(serde_json::json!({"id": "storm-cloud", "name": "Cloud", "level": 3, "casting_time": "action",
                "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": zone}]}))
            .unwrap(),
        );
        let plan = cast_plan(&state);
        assert!(plan.reason.starts_with("zone, "), "{}", plan.reason);
        assert!(plan.expected_damage > 0.0, "{}", plan.reason);
        let area_alone = {
            let mut once = state.clone();
            once.homebrew_spells[0] = serde_json::from_value(serde_json::json!({"id": "storm-cloud", "name": "Cloud", "level": 3, "casting_time": "action",
                "concentration": true, "source": "homebrew", "pasted_source": "x", "effects": [{"zone": {"area": {"sphere": {"radius": 20}}, "origin": "target_point",
                "on": ["appear"], "effect": zone["effect"].clone()}}]}))
            .unwrap();
            cast_plan(&once)
        };
        assert!(plan.expected_damage > area_alone.expected_damage, "{} vs {}: the end_turn firings add to the appear value", plan.expected_damage, area_alone.expected_damage);
    }

    #[test]
    fn a_zone_is_weighted_by_the_chance_concentration_holds() {
        let mut state = filler("spirit-guardians", Some(3), &[], 2);
        engage_pair(&mut state, "cleric", "ogre-0");
        let safe = cast_plan(&state);
        let mut brutal = state.clone();
        for snap in brutal.stat_blocks.iter_mut().filter(|s| s.id.starts_with("ogre")) {
            snap.stat_block.actions[0].effects = melee("claw", 20, "10d10").effects;
        }
        brutal.combatants.iter_mut().find(|c| c.id == "cleric").unwrap().hp = 10;
        let constants = PolicyConstants::default();
        let ctx = ctx(&brutal, &constants);
        let k = ctx.concentration_keep(ctx.combatant("cleric").unwrap());
        assert!(k < 1.0, "heavy hitters put the hold at risk: {k}");
        let risky = choose(&brutal, "cleric", Section::Action, &constants);
        assert!(risky.as_ref().is_none_or(|p| p.expected_damage < safe.expected_damage), "{risky:?} vs {}", safe.expected_damage);
    }

    #[test]
    fn a_caster_already_holding_the_zone_does_not_recast_it() {
        let mut state = guardians_state(2);
        let fresh = cast_plan(&state);
        assert!(fresh.expected_damage > 0.0);
        let book = crate::spell::SpellBook::srd().unwrap();
        let spell = book.get("spirit-guardians").unwrap();
        let crate::effect::Effect::Zone(zone) = &spell.effects[0] else { panic!("a zone") };
        state.zones.push(crate::encounter::ZoneInstance {
            id: "z1".into(),
            spell_id: "spirit-guardians".into(),
            source: "cleric".into(),
            level: 3,
            zone: zone.clone(),
            concentration: true,
            members: vec![],
            fill: vec![],
            added: vec![],
            removed: vec![],
            started_round: 1,
            rounds_left: None,
            by_source: false,
            cast: 1,
            source_turn: 1,
        });
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.is_none_or(|p| p.expected_damage == 0.0), "no second copy while the first holds");
    }

    #[test]
    fn a_caster_concentrating_on_a_zone_does_not_start_another() {
        let mut state = guardians_state(2);
        let mut other = state.zones.clone();
        assert!(other.is_empty());
        let book = crate::spell::SpellBook::srd().unwrap();
        let crate::effect::Effect::Zone(zone) = &book.get("spirit-guardians").unwrap().effects[0] else { panic!("a zone") };
        other.push(crate::encounter::ZoneInstance {
            id: "z1".into(),
            spell_id: "moonbeam".into(),
            source: "cleric".into(),
            level: 2,
            zone: zone.clone(),
            concentration: true,
            members: vec![],
            fill: vec![],
            added: vec![],
            removed: vec![],
            started_round: 1,
            rounds_left: None,
            by_source: false,
            cast: 1,
            source_turn: 1,
        });
        state.zones = other;
        let plan = choose(&state, "cleric", Section::Action, &PolicyConstants::default());
        assert!(plan.is_none_or(|p| p.expected_damage == 0.0), "one concentration zone at a time");
    }
}
