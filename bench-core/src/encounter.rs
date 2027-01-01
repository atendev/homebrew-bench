//! Encounter state model.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::effect::{Duration, Resources};
use crate::engine::{self, EngineError, InitiativeOptions, StepRequest};
use crate::{FastMap, ENGINE_VERSION};
use crate::rng::RngState;
use crate::rules_vintage::RulesVintage;
use crate::stat_block::{Condition, StatBlock};

/// One side in an encounter (party or monsters).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Side {
    pub id: String,
    pub name: String,
}

/// Coarse range band from one combatant to another side.
/// Ordered from the nearest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RangeBand {
    #[default]
    Engaged,
    Near,
    Far,
}

impl RangeBand {
    pub fn word(self) -> &'static str {
        match self {
            RangeBand::Engaged => "engaged",
            RangeBand::Near => "near",
            RangeBand::Far => "far",
        }
    }

    /// Feet of movement to change from this band to `to`.
    pub fn cost_to(self, to: RangeBand) -> u32 {
        match (self, to) {
            (a, b) if a == b => 0,
            (RangeBand::Engaged, RangeBand::Near) | (RangeBand::Near, RangeBand::Engaged) => 5,
            (RangeBand::Near, RangeBand::Far) | (RangeBand::Far, RangeBand::Near) => 30,
            _ => 35,
        }
    }
}

/// Engagement set for a combatant: which other combatants it is in melee with.
pub type Engagement = Vec<String>;

/// End state of a combatant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EndState {
    #[default]
    Active,
    Unconscious,
    Stable,
    Dead,
    /// A summon that has gone: at 0 HP, when its spell ended or when its summoner died. Never Dead or Unconscious (ADR 0026).
    Vanished,
}

impl EndState {
    /// Dead or vanished: out of the fight for good, so no effect or target can reach it.
    pub fn is_gone(self) -> bool {
        matches!(self, EndState::Dead | EndState::Vanished)
    }
}

/// One applied condition instance on a combatant.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ConditionInstance {
    pub condition: Condition,
    pub duration: Duration,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ends_on_damage: bool,
    /// The round the condition was applied, read by `minutes`, `hours` and `days` durations
    /// from the `LongDurations` rules vintage on. From the `RoundDurations` rules vintage on, each tick of a
    /// `rounds` count moves it on by one, so it plus the count stays the end round.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub started_round: u32,
    /// The ability or spell that applied the condition. From the `RepeatSaves` rules vintage on,
    /// instances that share it, the source, the save ability and the DC roll one repeat save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ability: Option<String>,
    /// How the bearer ends this instance by spending its action on a check. A `spell` DC is
    /// already bound to a `fixed` one here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape: Option<crate::effect::Escape>,
    /// The magic that applied this instance, so its repeat save is one against magic. Set only
    /// on an instance that a save ends.
    #[serde(default, rename = "magical", skip_serializing_if = "crate::effect::Magic::is_none")]
    pub magic: crate::effect::Magic,
    /// The id of the held zone that applied this condition. A held zone counts the living creatures that carry one of its
    /// conditions (ADR 0025, held zones). Cleared when the zone ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// The grapple this instance belongs to. Whatever ends the grapple removes every instance
    /// with the same mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grapple: Option<GrappleMark>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GrappleMark {
    pub source: String,
    /// The id of the grappler's ability that landed it.
    pub ability: String,
    /// The farthest band the two may be in before the grappler lets go.
    pub hold: RangeBand,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carries: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each_turn: Option<crate::effect::EachTurn>,
}

/// One active modifier from a timed effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActiveModifier {
    pub target: crate::effect::ModifierTarget,
    pub change: crate::effect::ModifierChange,
    pub remaining: Duration,
    /// The combatant whose ability made the modifier; concentration ends what it holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The combatant the modifier changes. Engine 0.1.6 and later always set it; a modifier
    /// saved without it is a legacy one, borne by `source` (read it through
    /// [`ActiveModifier::bearer`]), whose Speed change stays inert as it was before 0.1.6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ability: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ends_on_damage: bool,
    /// Effects that land on the bearer when this instance ends, from its `source`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_end: Vec<crate::effect::Effect>,
    /// Effects that happen to the bearer at the start of each of its turns, or of its source's
    /// turns for `source_turn_start`, from its `source`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_turn_start: Vec<crate::effect::Effect>,
    /// The check that ends everything this modifier's `source_ability` holds on the bearer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escape: Option<crate::effect::Escape>,
    /// Whether a spell made this turn-start modifier, so each firing is that spell's damage.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_spell: bool,
    /// The spell that made this modifier, kept when it has `on_turn_start` or `on_end` effects. Each
    /// turn-start firing's damage and healing tally to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_spell: Option<String>,
    /// The round the modifier was applied, read by `minutes`, `hours` and `days` durations
    /// from the `LongDurations` rules vintage on. From the `RoundDurations` rules vintage on, each tick of a
    /// `rounds` count moves it on by one, so it plus the count stays the end round.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub started_round: u32,
    /// The condition this modifier is tied to (a `while` entry of a condition effect). It applies
    /// only while its bearer carries that condition from `source`, and the engine drops it once
    /// the condition is gone, by whatever road.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub while_condition: Option<Condition>,
    /// The magic that made this modifier, which its repeat save, turn-start effects and `on_end`
    /// effects carry. Set only on a modifier that has one of those.
    #[serde(default, rename = "magical", skip_serializing_if = "crate::effect::Magic::is_none")]
    pub magic: crate::effect::Magic,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl ActiveModifier {
    /// The combatant the modifier changes: `bearer`, or else `source`.
    pub fn bearer(&self) -> Option<&str> {
        self.bearer.as_deref().or(self.source.as_deref())
    }

    /// True for a modifier saved before engine 0.1.6, which recorded no bearer.
    pub fn is_legacy(&self) -> bool {
        self.bearer.is_none()
    }

    /// False for a `while` modifier whose condition its bearer no longer carries from its source.
    pub(crate) fn is_held(&self, state: &EncounterState) -> bool {
        let Some(condition) = self.while_condition else { return true };
        let Some(bearer) = self.bearer() else { return false };
        state.combatants.iter().any(|c| c.id == bearer && c.conditions.iter().any(|x| x.condition == condition && x.source == self.source))
    }

    /// One is a flat `add` and the other a die, both on the same attack rolls or saving throws.
    fn stacks_beside(&self, other: &Self) -> bool {
        use crate::effect::{ModifierChange, ModifierTarget};
        let flat_and_die = |a: &ModifierChange, b: &ModifierChange| matches!(a, ModifierChange::Add(_)) && b.die().is_some();
        matches!(self.target, ModifierTarget::AttackRolls | ModifierTarget::SavingThrows { .. })
            && (flat_and_die(&self.change, &other.change) || flat_and_die(&other.change, &self.change))
    }

    /// Twice the change's magnitude, so a die's mean compares in whole numbers: 1d4 (mean 2.5)
    /// is 5, beating a +2 (4) and losing to a +3 (6).
    fn potency(&self, walk: u32) -> i64 {
        use crate::effect::{ModifierChange, ModifierTarget};
        match (&self.target, &self.change) {
            (_, ModifierChange::Add(n)) => 2 * i64::from(*n).abs(),
            (ModifierTarget::Speed, ModifierChange::Set(n)) => 2 * (i64::from(*n) - i64::from(walk)).abs(),
            (_, change) => change
                .die()
                .and_then(|(_, dice)| crate::effect::parse_dice(dice))
                .map_or(0, |(count, sides)| i64::from(count) * (i64::from(sides) + 1)),
        }
    }
}

fn checked_modifiers<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<ActiveModifier>, D::Error> {
    let modifiers = Vec::<ActiveModifier>::deserialize(deserializer)?;
    for m in &modifiers {
        crate::effect::check_die_target(&m.target, &m.change).map_err(serde::de::Error::custom)?;
        crate::effect::check_ward_ending(&m.target, m.ends_on_damage).map_err(serde::de::Error::custom)?;
        m.on_end.iter().try_for_each(crate::effect::Effect::check_dice).map_err(serde::de::Error::custom)?;
        if m.target.takes_turn_start() == m.on_turn_start.is_empty() {
            return Err(serde::de::Error::custom("the targets turn_start and source_turn_start go together with a non-empty on_turn_start"));
        }
        m.on_turn_start.iter().try_for_each(|e| e.check_turn_start(true).and_then(|()| e.check_die_targets())).map_err(serde::de::Error::custom)?;
    }
    Ok(modifiers)
}

/// Snapshot of a stat block stored in the encounter file, with a tamper hash.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StatBlockSnapshot {
    pub id: String,
    pub stat_block: StatBlock,
    pub hash: String,
}

impl StatBlockSnapshot {
    /// Build a snapshot from a stat block, computing a hash of the stat block.
    pub fn from_stat_block(id: String, stat_block: StatBlock) -> Self {
        let value = serde_json::to_value(&stat_block).unwrap_or_default();
        let hash = tamper_hash(&value);
        Self {
            id,
            stat_block,
            hash,
        }
    }

    /// Recompute the hash and check it against `self.hash`.
    pub fn verify(&self) -> bool {
        let value = serde_json::to_value(&self.stat_block).unwrap_or_default();
        tamper_hash(&value) == self.hash
    }
}

/// One combatant in play.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Combatant {
    pub id: String,
    pub stat_block_id: String,
    pub name: String,
    pub side_id: String,
    pub hp: i32,
    pub temp_hp: i32,
    pub max_hp: i32,
    pub conditions: Vec<ConditionInstance>,
    pub concentration: Option<String>,
    pub resources: Resources,
    pub action_economy: ActionEconomy,
    pub engagement: Engagement,
    pub ranges: FastMap<String, RangeBand>,
    pub end_state: EndState,
    #[serde(default)]
    pub death_saves: crate::stat_block::DeathSaves,
    /// Set on a combatant a spell made (ADR 0026).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summon: Option<SummonLink>,
    /// Set on a caster whose concentration spell repeats on its later turns (ADR 0030).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<RepeatGrant>,
}

/// The Bonus Action a repeating spell gives its caster while the spell lasts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
pub struct RepeatGrant {
    pub spell_id: String,
    /// The level the spell was cast at; the repeat scales as the cast did.
    pub level: u8,
    /// False on the cast turn: the repeat starts at the caster's next turn.
    pub armed: bool,
}

/// What ties a summoned combatant to its cast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
pub struct SummonLink {
    pub summoner: String,
    pub spell_id: String,
    pub command: crate::summon::SummonCommand,
    /// Commanded since its last turn, or since it appeared if it has had none.
    #[serde(default)]
    pub commanded: bool,
}

impl SummonLink {
    /// A summon that waits on its summoner's command and has not had it (ADR 0026): its only legal action is Dodge.
    pub fn is_uncommanded(&self) -> bool {
        self.command == crate::summon::SummonCommand::BonusAction && !self.commanded
    }
}

/// What a combatant has already done this turn.
#[derive(Debug, Clone, Default, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActionEconomy {
    pub action_used: bool,
    pub bonus_action_used: bool,
    pub reaction_used: bool,
    pub movement_used_feet: u32,
    /// Took the Disengage action this turn; its moves provoke nothing until the turn ends (ADR 0015).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disengaged: bool,
    /// Spent the extra action a modifier grants (Haste) this turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extra_action_used: bool,
    /// It took the Dodge action, chosen or forced, whose benefit lasts until its next turn starts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dodging: bool,
}

/// A standing assumption applied by the agent at intake.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StandingAssumption {
    pub path: String,
    pub value: serde_json::Value,
    pub reason: String,
}

/// One recorded mutating command in a live encounter.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CommandRecord {
    pub name: String,
    pub args: serde_json::Value,
    /// User-entered die faces for prompts that draw from the RNG. There may be
    /// more than one face when an action asks for multiple dice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_dice: Vec<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Game hash of the state after this command, compared by `bench replay`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state_hash: String,
}

/// Who rolls a PC's dice in a live encounter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PcDice {
    #[default]
    Engine,
    Ask,
}

/// Per-encounter settings fixed at `bench start`. On disk each rules vintage step is one boolean
/// key (ADR 0035), so a save keeps the bytes its hashes were taken over.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(try_from = "crate::rules_vintage::SettingsWire", into = "crate::rules_vintage::SettingsWire")]
#[schemars(with = "crate::rules_vintage::SettingsWire")]
pub struct EncounterSettings {
    pub pc_dice: PcDice,
    /// The whole encounter's lighting, read by roll modifiers on traits.
    pub lighting: crate::effect::Lighting,
    /// The live rules the encounter plays under. `Default` is `Original`, which saves from before
    /// the rule keys existed refold under.
    pub rules_vintage: crate::rules_vintage::RulesVintage,
}

impl EncounterSettings {
    /// The rules `bench start` and batch run under: the newest vintage, engine dice, no lighting.
    pub fn current() -> Self {
        Self { pc_dice: PcDice::Engine, lighting: crate::effect::Lighting::Unspecified, rules_vintage: RulesVintage::CURRENT }
    }
}

/// A delayed effect of a cast, waiting on its clock.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PendingDelayed {
    pub spell_id: String,
    pub source: String,
    pub bearer: String,
    pub level: u8,
    /// `until_end_of_next_turn` (`until_end_of_turn` once that turn starts) or `rounds` left.
    pub clock: Duration,
    /// The effect as scaled and bound at the cast.
    pub effect: crate::effect::Effect,
    pub concentration: bool,
    /// The round a `rounds` clock fires in if its source is not in the initiative order. Set at
    /// the cast, so turns the source already counted do not shorten it.
    pub fallback_round: u32,
}

/// One attack roll or save, read by delayed-effect triggers while a cast resolves.
#[derive(Debug, Clone)]
pub struct Rolled {
    pub actor: String,
    pub target: String,
    pub kind: crate::spell::DelayTrigger,
    pub met: bool,
}

/// Record of an encounter ended early through `bench end`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EncounterEnd {
    pub round: u32,
    pub reason: String,
}

/// A prompt that must be answered before the current action can finish.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PendingPrompt {
    pub id: String,
    pub kind: String,
    pub actor_id: String,
    pub message: String,
    pub sides: Option<u32>,
    pub remaining: u32,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

impl PendingPrompt {
    /// The kind of a prompt for a reaction window.
    pub const REACTION: &'static str = "reaction";
    /// The kind of a prompt for a Legendary Resistance window.
    pub const RESISTANCE: &'static str = "resistance";

    /// Whether `bench respond` answers this prompt with a choice rather than dice.
    pub fn is_window(&self) -> bool {
        self.kind == Self::REACTION || self.kind == Self::RESISTANCE
    }
}

/// One active effect in the encounter, such as a zone or lingering modifier.
/// Zones and spawns stay unmodeled in phase 1; this struct is the placeholder
/// for any engine-tracked area effect.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActiveEffect {
    pub id: String,
    pub source_ability: String,
    pub source_combatant: String,
    pub remaining: Duration,
}

/// One live zone: a spell's area that acts on its members at listed moments (ADR 0025).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ZoneInstance {
    pub id: String,
    pub spell_id: String,
    /// The caster, and the bearer of an aura.
    pub source: String,
    pub level: u8,
    /// The zone as cast, scaled and bound to the caster's save DC.
    pub zone: crate::effect::ZoneEffect,
    /// Whether the caster's concentration holds the zone.
    pub concentration: bool,
    /// A placed zone's roster; an aura's members that stand engaged with the bearer.
    pub members: Vec<String>,
    /// An aura's fill members: opponents in the bearer's melee and the allies in it, up to the area's size-class count. They never fire `enter`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fill: Vec<String>,
    /// Creatures a `zone enter` command added to an aura, until the creature or the bearer next changes band or engagement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<String>,
    /// Creatures a `zone leave` command removed from an aura, until the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    /// The charmers of the caster when it put up a harmful aura, which the aura leaves alone (ADR 0017).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spared: Vec<String>,
    pub started_round: u32,
    /// Rounds the zone has left; absent, it lasts while its spell is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rounds_left: Option<u32>,
    /// Whether the rounds count the caster's turns (the `RoundDurations` rules vintage) rather than the round clock.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_source: bool,
    /// The cast that put the zone up; the zones of one cast share a roster.
    #[serde(default)]
    pub cast: u32,
    /// The caster's turn of the spell the zone has reached, the cast turn counting as 1.
    #[serde(default)]
    pub source_turn: u32,
    /// Raised by a trait of `source`, not by a cast; `spell_id` is then the trait's id.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trait_aura: bool,
    /// The bearer of a trait aura was down when the roster was last checked, so it holds no members.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lapsed: bool,
    /// A granted move is usable: the caster has passed the turn it cast on (ADR 0025).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub armed: bool,
}

/// A creature a spell's zones have already acted on during the current initiative turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ZoneFired {
    pub creature: String,
    pub spell_id: String,
    /// Set for a trait aura, so each bearer's aura acts on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearer: Option<String>,
}

/// A creature that saved against a trait aura or an ability and is immune to it for the rest of the
/// encounter (ADR 0005, ADR 0025). `trait_id` is the ability's id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename = "AuraImmunity")]
#[schemars(rename = "AuraImmunity")]
pub struct SaveImmunity {
    pub creature: String,
    pub bearer: String,
    pub trait_id: String,
}

/// The repeat-save damage a failed save left on a bearer (ADR 0032), keyed by the repeat-save group it
/// rides on: the bearer, the source, the `source_ability`, the save ability and the stored DC. Dealt
/// once each time that group's repeat save fails, and dropped once the group has no instance left.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RepeatDamage {
    pub bearer: String,
    pub source: String,
    pub source_ability: String,
    pub ability: crate::stat_block::Ability,
    pub dc: i32,
    pub damage: Vec<crate::effect::Damage>,
    /// Whether a spell made it, so a `spell_damage` mark fires on each tick (ADR 0031).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_spell: bool,
    /// The spell that left it, so a batch tally credits each tick to that spell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_spell: Option<String>,
}

impl RepeatDamage {
    /// Whether this record rides on the repeat-save group of `bearer` named by the rest.
    pub fn is_group(&self, bearer: &str, source: Option<&str>, source_ability: &str, ability: crate::stat_block::Ability, dc: Option<i32>) -> bool {
        self.bearer == bearer && source == Some(self.source.as_str()) && self.source_ability == source_ability && self.ability == ability && dc == Some(self.dc)
    }
}

/// The failed and passed repeat saves of one repeat-save group that carries a `save_count` (ADR 0005),
/// keyed like `RepeatDamage`. `failures` starts at 1, the landing failure. A success count or a conversion drops
/// it; a group ended any other way leaves it until the bearer's next repeat-save moment.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SaveTally {
    pub bearer: String,
    pub source: String,
    pub source_ability: String,
    pub ability: crate::stat_block::Ability,
    pub dc: i32,
    pub successes: u32,
    pub failures: u32,
    pub count: crate::effect::SaveCount,
}

impl SaveTally {
    /// Whether this tally rides on the repeat-save group of `bearer` named by the rest.
    pub fn is_group(&self, bearer: &str, source: Option<&str>, source_ability: &str, ability: crate::stat_block::Ability, dc: Option<i32>) -> bool {
        self.bearer == bearer && source == Some(self.source.as_str()) && self.source_ability == source_ability && self.ability == ability && dc == Some(self.dc)
    }
}

/// Full encounter state stored in `~/.bench/encounters/<id>.json`.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EncounterState {
    pub id: String,
    pub engine_version: String,
    pub origin_directory: String,
    pub stat_blocks: Vec<StatBlockSnapshot>,
    pub sides: Vec<Side>,
    pub combatants: Vec<Combatant>,
    pub round: u32,
    pub initiative_order: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_turn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_behavior: Option<TurnBehavior>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_effects: Vec<ActiveEffect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "checked_modifiers")]
    pub active_modifiers: Vec<ActiveModifier>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standing_assumptions: Vec<StandingAssumption>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending_delayed: Vec<PendingDelayed>,
    /// Zones that are up (ADR 0025).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<ZoneInstance>,
    /// Who a spell's zones have acted on this initiative turn; cleared when the active turn changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zone_fired: Vec<ZoneFired>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aura_immunities: Vec<SaveImmunity>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeat_damage: Vec<RepeatDamage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub save_tallies: Vec<SaveTally>,
    /// Homebrew spell entries copied in at creation, so replay and the tamper check don't read the file.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "crate::spell::checked_homebrew")]
    pub homebrew_spells: Vec<crate::spell::SpellEffect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command_history: Vec<CommandRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<PendingPrompt>,
    pub rng: RngState,
    /// Initiative totals by combatant id, used to slot mid-fight additions.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub initiative_rolls: HashMap<String, i32>,
    #[serde(default)]
    pub settings: EncounterSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<EncounterEnd>,
    /// State right after `bench start`, with empty history and log. Undo and
    /// replay re-execute `command_history` from here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_snapshot: Option<Box<EncounterState>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<crate::log::LogEntry>,
    pub tamper_hash: String,
    /// User-entered faces for the command being resolved. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub player_dice: PlayerDice,
    /// Who answers reaction windows for the command being resolved. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub reactions: crate::engine::Reactions,
    /// Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub rolled: Vec<Rolled>,
    /// True while a spell's effects resolve, so an attack roll they make is a spell attack and
    /// carries no `weapon` rider (ADR 0031). Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub by_spell: bool,
    /// The magic of the current resolution, which a save or attack roll reads. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub magic: crate::effect::Magic,
    /// The id of the spell the current resolution is of. A trait aura resolves as a spell and
    /// has none. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub source_spell: Option<String>,
    /// The creatures a `spell_damage` mark has fired on in the resolution under way. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub spell_marked: Vec<String>,
    /// The creature and the id of the ability whose effects are resolving, so a save knows which
    /// ability an immunity names. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub resolving: Option<(String, String)>,
    /// The option picked for the action being resolved. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub choice: Option<String>,
    /// The targets the actor couldn't see when its action began, so a Multiattack step that
    /// loses a target midway drops it and one that never saw it is skipped. Never stored.
    #[serde(skip)]
    #[schemars(skip)]
    pub unseen_at_start: Vec<String>,
}

/// What the active creature's behavior table gave this turn (`digest.turn_behavior`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TurnBehavior {
    pub bearer: String,
    /// The source and ability of the modifier that holds the table; the behavior lasts as long
    /// as that modifier does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ability: Option<String>,
    /// The die face, when one was rolled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub die: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row: Option<crate::effect::BehaviorRow>,
    /// The creature drawn for `attack_random`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Why no behavior or no target was set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Faces the user entered for PC rolls, consumed in draw order while one
/// command resolves.
#[derive(Debug, Clone, Default)]
pub struct PlayerDice {
    pub faces: std::collections::VecDeque<u32>,
    /// PC rolls that found no face, in draw order.
    pub missing: Vec<MissingDie>,
    /// Multiattack picks for the next action, one entry per `Choice` (option indexes) or
    /// `Alternatives` (one set index) step in resolution order. Empty means the first
    /// options. Supplied by the batch tactics policy; never stored.
    pub picks: std::collections::VecDeque<Vec<usize>>,
    /// Batch mode: attacks aimed at a downed creature move to a living opponent.
    pub retarget_downed: bool,
    /// Per owner since its last event: (some die used an entered face, some die did not).
    pub since_event: HashMap<String, (bool, bool)>,
    /// Use the engine's draw for any roll past the entered faces.
    pub engine_fills_rest: bool,
    pub next_group: u32,
}

/// A PC roll still waiting for a user-entered face. Dice in one group (one
/// damage expression, or an advantage pair) are always drawn together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingDie {
    pub sides: u32,
    pub owner: String,
    pub group: u32,
}

impl PlayerDice {
    pub fn take(&mut self, owner: &str, sides: u32, drawn: u32, group_start: bool) -> u32 {
        if group_start {
            self.next_group += 1;
        }
        let missing = MissingDie { sides, owner: owner.into(), group: self.next_group };
        if !self.missing.is_empty() {
            self.missing.push(missing);
            return drawn;
        }
        match self.faces.pop_front() {
            Some(face) => {
                self.since_event.entry(owner.into()).or_default().0 = true;
                face
            }
            None => {
                self.since_event.entry(owner.into()).or_default().1 = true;
                if !self.engine_fills_rest {
                    self.missing.push(missing);
                }
                drawn
            }
        }
    }

    /// Whether every die `owner` rolled since its last event used an entered
    /// face, then start counting afresh for its next event.
    pub fn all_entered_since(&mut self, owner: &str) -> bool {
        matches!(self.since_event.remove(owner), Some((true, false)))
    }

    /// The dice to ask for next: the first missing group.
    pub fn next_prompt(&self) -> Option<(u32, String, u32)> {
        let first = self.missing.first()?;
        let count = self.missing.iter().take_while(|d| d.group == first.group).count() as u32;
        Some((first.sides, first.owner.clone(), count))
    }
}

impl EncounterState {
    /// Where `id` sits in initiative order; a creature not in it ranks last.
    pub fn initiative_rank(&self, id: &str) -> usize {
        self.initiative_order.iter().position(|x| x == id).unwrap_or(usize::MAX)
    }

    /// The ward that would catch `bearer`'s next drop to 0 Hit Points or instant kill.
    pub fn ward_on<'a>(&'a self, bearer: &'a str) -> Option<&'a ActiveModifier> {
        self.modifiers_on(bearer).find(|m| m.target == crate::effect::ModifierTarget::DeathWard)
    }

    /// The newest `controlled` modifier still held on `bearer`: the control that rules it now.
    pub(crate) fn control_of(&self, bearer: &str) -> Option<&ActiveModifier> {
        self.active_modifiers
            .iter()
            .rev()
            .find(|m| m.target == crate::effect::ModifierTarget::Controlled && m.bearer() == Some(bearer) && m.is_held(self))
    }

    /// The side `c` acts for (ADR 0038): its controller's on its own turn while it is controlled,
    /// else its own `side_id`. Only comparisons on the acting path read this.
    pub(crate) fn acting_side<'a>(&'a self, c: &'a Combatant) -> &'a str {
        if self.active_turn.as_deref() != Some(c.id.as_str()) {
            return &c.side_id;
        }
        let controller = self.control_of(&c.id).and_then(|m| m.source.as_deref());
        controller.and_then(|id| self.combatants.iter().find(|s| s.id == id)).map_or(&c.side_id, |s| &s.side_id)
    }

    /// The modifiers that apply to `bearer`. Among modifiers on one bearer with the same
    /// `source_ability` and the same `target`, only one applies: the most potent, else the
    /// most recent (PHB "Combining Spell Effects"). Potency is the size of the change in
    /// either direction: the largest `add` magnitude, so -3 beats -1 and +3 beats +1, and
    /// for a `set` on Speed the farthest from the bearer's walk speed, so a 0 beats a 10 on a
    /// 30-foot walker and a 60 beats a 40. Modifiers with no `source_ability` always apply.
    /// From the `FlatSaveBonuses` rules vintage on, a flat `add` and a die on attack rolls or saving
    /// throws don't compete, so a "+1d4+1" written as two modifiers keeps both.
    pub fn modifiers_on<'a>(&'a self, bearer: &'a str) -> impl Iterator<Item = &'a ActiveModifier> + 'a {
        // Only competing modifiers need the speed, and most calls have none: looked up on demand.
        let walk = move || {
            self.combatants
                .iter()
                .find(|c| c.id == bearer)
                .and_then(|c| self.stat_blocks.iter().find(|s| s.id == c.stat_block_id))
                .and_then(|s| s.stat_block.speeds.get("walk"))
                .map_or(0, |s| s.feet)
        };
        let on = move || self.active_modifiers.iter().enumerate().filter(move |(_, m)| m.bearer() == Some(bearer) && m.is_held(self));
        on().filter(move |(i, m)| {
            let Some(ability) = m.source_ability.as_deref() else { return true };
            let walk = if m.target == crate::effect::ModifierTarget::Speed { walk() } else { 0 };
            let winner = on()
                .filter(|(_, o)| o.source_ability.as_deref() == Some(ability) && o.target == m.target)
                .filter(|(_, o)| !(self.settings.rules_vintage >= RulesVintage::FlatSaveBonuses && m.stacks_beside(o)))
                .max_by_key(|(j, o)| (o.potency(walk), *j))
                .map(|(j, _)| j);
            winner == Some(*i)
        })
        .map(|(_, m)| m)
    }

    /// The spell book for this encounter: its homebrew entries, then the SRD.
    pub fn spell_book(&self) -> Result<crate::spell::SpellBook<'_>, &'static str> {
        Ok(crate::spell::SpellBook::new(&self.homebrew_spells)?.as_of(self.settings.rules_vintage))
    }

    /// Compute the tamper hash for this encounter state. The hash excludes the
    /// existing `tamper_hash` field so the value can be verified after the field
    /// is updated.
    pub fn compute_tamper_hash(&self) -> String {
        let mut value = match serde_json::to_value(self) {
            Ok(v) => v,
            Err(_) => return String::new(),
        };
        if let Some(obj) = value.as_object_mut() {
            obj.insert("tamper_hash".into(), serde_json::Value::String(String::new()));
        }
        tamper_hash(&value)
    }

    /// Refresh `self.tamper_hash` to match the rest of the state.
    pub fn update_tamper_hash(&mut self) {
        self.tamper_hash = self.compute_tamper_hash();
    }

    /// Verify that `self.tamper_hash` matches the rest of the state.
    pub fn verify_tamper_hash(&self) -> bool {
        self.compute_tamper_hash() == self.tamper_hash
    }

    /// Hash of the game state alone, leaving out the log, command history,
    /// initial snapshot and tamper hash. Log entries and command records carry
    /// it, and replay compares it command by command.
    pub fn game_hash(&self) -> String {
        let mut value = match serde_json::to_value(self) {
            Ok(v) => v,
            Err(_) => return String::new(),
        };
        if let Some(obj) = value.as_object_mut() {
            for key in ["tamper_hash", "log", "command_history", "initial_snapshot"] {
                obj.remove(key);
            }
        }
        tamper_hash(&value)
    }

    /// Copy of the state with bookkeeping cleared, used as the replay origin.
    pub fn bare(&self) -> EncounterState {
        let mut bare = self.clone();
        bare.log.clear();
        bare.command_history.clear();
        bare.initial_snapshot = None;
        bare.tamper_hash.clear();
        bare
    }

    /// Whether a combatant id belongs to the party side, which the public view
    /// shows in full.
    pub fn is_party(&self, combatant_id: &str) -> bool {
        self.combatants
            .iter()
            .find(|c| c.id == combatant_id)
            .is_some_and(|c| c.side_id == PARTY_SIDE)
    }

    /// Whether `prompt` asks the party. A creature whose `bench add` the prompt holds is not a
    /// combatant yet, so its side is read off the held command.
    pub fn asks_party(&self, prompt: &PendingPrompt) -> bool {
        if self.combatants.iter().any(|c| c.id == prompt.actor_id) {
            return self.is_party(&prompt.actor_id);
        }
        let side = prompt.metadata.pointer("/request/command/side").or_else(|| prompt.metadata.pointer("/add/side"));
        side.and_then(|s| s.as_str()) == Some(PARTY_SIDE)
    }
}

/// Side id of the player party. Every other side is hidden in the public view.
pub const PARTY_SIDE: &str = "party";

/// Compute a simple tamper hash of a serialized value. Not cryptographic; it is
/// enough to catch accidental edits to the encounter file.
pub fn tamper_hash(value: &serde_json::Value) -> String {
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(value).unwrap_or_default();
    let digest = Sha256::digest(&bytes);
    hex::encode(&digest[..16])
}

pub(crate) fn add_snapshot(snapshots: &mut Vec<StatBlockSnapshot>, block: &StatBlock) -> Result<(), String> {
    let snapshot = StatBlockSnapshot::from_stat_block(block.id.clone(), block.clone());
    match snapshots.iter().find(|s| s.id == block.id) {
        Some(existing) if existing.hash == snapshot.hash => Ok(()),
        Some(_) => Err(format!("two different stat blocks share the id `{}`; give one a new id", block.id)),
        None => {
            snapshots.push(snapshot);
            Ok(())
        }
    }
}

pub(crate) fn new_combatant(id: String, name: String, block: &StatBlock, side_id: &str) -> Combatant {
    Combatant {
        id,
        stat_block_id: block.id.clone(),
        name,
        side_id: side_id.into(),
        hp: block.hit_points.average,
        temp_hp: 0,
        max_hp: block.hit_points.average,
        conditions: vec![],
        concentration: None,
        resources: Default::default(),
        action_economy: ActionEconomy::default(),
        engagement: vec![],
        ranges: Default::default(),
        end_state: if block.hit_points.average > 0 { EndState::Active } else { EndState::Dead },
        death_saves: block.death_saves.clone(),
        summon: None,
        repeat: None,
    }
}

/// One combatant entering at `bench start`.
#[derive(Debug, Clone)]
pub struct Entrant {
    pub stat_block: StatBlock,
    pub side: String,
    pub band: RangeBand,
}

/// Everything `bench start` needs to build an encounter.
#[derive(Debug, Clone)]
pub struct StartSpec {
    pub id: String,
    pub origin_directory: String,
    pub entrants: Vec<Entrant>,
    pub seed: u64,
    /// Combatant ids or side ids that start surprised.
    pub surprised: Vec<String>,
    pub individual_initiative: bool,
    pub settings: EncounterSettings,
    /// Homebrew spell entries from `--spell` files, copied into the encounter (ADR 0022).
    pub homebrew_spells: Vec<crate::spell::SpellEffect>,
    /// Long spells cast before initiative, in order (ADR 0022).
    pub pre_casts: Vec<engine::Declaration>,
    /// Set by batch fights. Only [`prepare`] and `build` read it; `live::start` leaves it alone.
    pub batch: Option<BatchMode>,
}

/// An encounter before initiative is rolled, shared by `live::start` and `build`.
pub(crate) struct Setup {
    pub state: EncounterState,
    pub surprised: Vec<String>,
    pub warnings: Vec<String>,
}

pub(crate) fn setup(spec: &StartSpec) -> Result<Setup, EngineError> {
    if spec.entrants.is_empty() {
        return Err(EngineError::Invalid("an encounter needs at least one combatant".into()));
    }
    crate::spell::check_homebrew_list(&spec.homebrew_spells).map_err(EngineError::Invalid)?;
    let book = crate::spell::SpellBook::new(&spec.homebrew_spells).map_err(|e| EngineError::Invalid(e.into()))?;
    let mut warnings: Vec<String> = Vec::new();
    for entrant in &spec.entrants {
        let block = &entrant.stat_block;
        crate::stat_block::check_live_casts(block, &book).map_err(EngineError::Invalid)?;
        for (ability, spell_id) in crate::stat_block::unknown_casts(block, &book) {
            let warning = format!(
                "{}: {ability} casts {spell_id}, which neither the SRD nor a --spell file supplies, so a cast of it is an unmodeled_cast that does nothing",
                block.id
            );
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
        }
    }
    for d in &spec.pre_casts {
        let Some(spell) = book.get(&d.spell_id) else { continue };
        let level = d.slot_level.unwrap_or(spell.level);
        if !engine::lasts(spec.settings.rules_vintage, spell, level) {
            warnings.push(format!(
                "--pre-cast {}:{}: nothing it does lasts into the fight by itself, so it only spends the slot; resolve anything else by hand",
                d.caster, d.spell_id
            ));
        }
    }
    let mut snapshots: Vec<StatBlockSnapshot> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for entrant in &spec.entrants {
        *counts.entry(entrant.stat_block.id.clone()).or_default() += 1;
        add_snapshot(&mut snapshots, &entrant.stat_block).map_err(EngineError::Invalid)?;
    }
    let mut taken: HashSet<String> = counts.iter().filter(|(_, &n)| n == 1).map(|(id, _)| id.clone()).collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut sides: Vec<Side> = Vec::new();
    let mut combatants = Vec::new();
    let mut bands = Vec::new();
    for entrant in &spec.entrants {
        if entrant.band == RangeBand::Engaged {
            return Err(EngineError::Invalid("starting bands are near or far; engage with `bench move`".into()));
        }
        let block = &entrant.stat_block;
        let (id, name) = if counts[&block.id] > 1 {
            let n = seen.entry(block.id.clone()).or_default();
            *n += 1;
            while taken.contains(&format!("{}-{n}", block.id)) {
                *n += 1;
            }
            let id = format!("{}-{n}", block.id);
            taken.insert(id.clone());
            (id, format!("{} {n}", block.name))
        } else {
            (block.id.clone(), block.name.clone())
        };
        if !sides.iter().any(|s| s.id == entrant.side) {
            sides.push(side(&entrant.side));
        }
        combatants.push(new_combatant(id, name, block, &entrant.side));
        bands.push(entrant.band);
    }
    for i in 0..combatants.len() {
        for j in 0..combatants.len() {
            if combatants[i].side_id != combatants[j].side_id {
                let band = farther(bands[i], bands[j]);
                let other = combatants[j].id.clone();
                combatants[i].ranges.insert(other, band);
            }
        }
    }
    let mut surprised = Vec::new();
    for name in &spec.surprised {
        let matched: Vec<String> = combatants
            .iter()
            .filter(|c| &c.id == name || &c.side_id == name)
            .map(|c| c.id.clone())
            .collect();
        if matched.is_empty() {
            return Err(EngineError::NotFound(format!("surprised `{name}` is neither a combatant nor a side")));
        }
        surprised.extend(matched);
    }

    let state = EncounterState {
        turn_behavior: None,
        id: spec.id.clone(),
        engine_version: ENGINE_VERSION.into(),
        origin_directory: spec.origin_directory.clone(),
        stat_blocks: snapshots,
        sides,
        combatants,
        round: 0,
        initiative_order: vec![],
        active_turn: None,
        active_effects: vec![],
        active_modifiers: vec![],
        standing_assumptions: vec![],
        pending_delayed: vec![],
        zones: vec![],
        zone_fired: vec![],
        aura_immunities: vec![],
        repeat_damage: vec![],
        save_tallies: vec![],
        homebrew_spells: spec.homebrew_spells.clone(),
        command_history: vec![],
        pending: None,
        rng: RngState::new(spec.seed),
        initiative_rolls: HashMap::new(),
        settings: spec.settings,
        ended: None,
        initial_snapshot: None,
        log: vec![],
        tamper_hash: String::new(),
        player_dice: PlayerDice::default(),
        reactions: Default::default(),
        rolled: vec![],
        by_spell: false,
        magic: Default::default(),
        source_spell: None,
        spell_marked: vec![],
        resolving: None,
        choice: None,
        unseen_at_start: Vec::new(),
    };
    Ok(Setup { state, surprised, warnings })
}

/// What a batch fight adds to the encounter it starts: its reaction decider, and attacks aimed at
/// a downed creature moving to a living opponent. Neither is stored.
#[derive(Debug, Clone)]
pub struct BatchMode {
    pub decider: Box<dyn engine::ReactionDecider>,
}

/// Build an encounter and roll initiative, with no log, hashes or replay snapshot.
pub fn build(spec: &StartSpec) -> Result<EncounterState, EngineError> {
    prepare(spec)?.start(spec.id.clone(), spec.seed)
}

/// An encounter built once and cloned per fight. It holds everything `build` does before the first
/// die: `setup` draws nothing, so only `start` touches the seed's stream.
pub struct Template {
    state: EncounterState,
    initiative: InitiativeOptions,
    batch: Option<BatchMode>,
}

/// Build the part of `build` that does not depend on the fight's id or seed.
pub fn prepare(spec: &StartSpec) -> Result<Template, EngineError> {
    if spec.settings.pc_dice == PcDice::Ask {
        return Err(EngineError::Invalid("build rolls every die itself; use live::start to ask for player dice".into()));
    }
    let Setup { state, surprised, .. } = setup(spec)?;
    let initiative = InitiativeOptions { individual: spec.individual_initiative, surprised, pre_casts: spec.pre_casts.clone() };
    Ok(Template { state, initiative, batch: spec.batch.clone() })
}

impl Template {
    /// Clone the template under a fight's id and seed and roll its initiative.
    pub fn start(&self, id: String, seed: u64) -> Result<EncounterState, EngineError> {
        let mut state = self.state.clone();
        state.id = id;
        state.rng = RngState::new(seed);
        engine::step_events(&mut state, StepRequest::RollInitiative(self.initiative.clone()))?;
        state.player_dice = PlayerDice::default();
        state.reactions = Default::default();
        if let Some(batch) = &self.batch {
            state.reactions.decider = batch.decider.clone();
            state.player_dice.retarget_downed = true;
        }
        Ok(state)
    }

    #[cfg(test)]
    pub(crate) fn cursor(&self) -> u64 {
        self.state.rng.cursor
    }
}

pub(crate) fn side(id: &str) -> Side {
    let name = match id {
        PARTY_SIDE => "Party".to_string(),
        "monsters" => "Monsters".to_string(),
        other => other.to_string(),
    };
    Side { id: id.into(), name }
}

fn farther(a: RangeBand, b: RangeBand) -> RangeBand {
    let rank = |band| match band {
        RangeBand::Engaged => 0,
        RangeBand::Near => 1,
        RangeBand::Far => 2,
    };
    if rank(a) >= rank(b) {
        a
    } else {
        b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Stream;

    #[test]
    fn tamper_hash_stable_for_same_value() {
        let v = serde_json::json!({"a": 1, "b": "two"});
        assert_eq!(tamper_hash(&v), tamper_hash(&v));
    }

    #[test]
    fn tamper_hash_changes_for_different_value() {
        let a = serde_json::json!({"a": 1});
        let b = serde_json::json!({"a": 2});
        assert_ne!(tamper_hash(&a), tamper_hash(&b));
    }

    #[test]
    fn rng_state_round_trip() {
        let mut stream = Stream::from_seed(123);
        stream.draw_u32();
        let state = stream.state();
        let restored = Stream::from_state(state.clone());
        assert_eq!(restored.state(), state);
    }

    #[test]
    fn stat_block_snapshot_verifies() {
        use crate::stat_block::{AbilityScores, ArmorClass, HitPoints, Senses, Size};
        let stat_block = StatBlock {
            id: "test".into(),
            name: "Test".into(),
            source: "test".into(),
            schema_version: "1".into(),
            size: Size::Medium,
            size_choice: vec![],
            creature_type: "humanoid".into(),
            alignment: "neutral".into(),
            armor_class: vec![ArmorClass { value: 10, source: None }],
            hit_points: HitPoints { average: 10, dice: "1d8".into() },
            speeds: Default::default(),
            ability_scores: AbilityScores {
                strength: 10,
                dexterity: 10,
                constitution: 10,
                intelligence: 10,
                wisdom: 10,
                charisma: 10,
            },
            saving_throws: Default::default(),
            skills: Default::default(),
            initiative: 0,
            proficiency_bonus: 2,
            damage_vulnerabilities: vec![],
            damage_resistances: vec![],
            damage_immunities: vec![],
            condition_immunities: vec![],
            senses: Senses { passive_perception: 10, ..Default::default() },
            languages: vec![],
            challenge_rating: None,
            xp: None,
            lair_xp: None,
            traits: vec![],
            actions: vec![],
            bonus_actions: vec![],
            reactions: vec![],
            legendary_actions: vec![],
            legendary_uses_per_round: 0,
            class: None,
            level: None,
            spell_slots: None,
            dying: false,
            death_saves: Default::default(),
            gear: vec![],
            spellcasting: None,
            notes: vec![],
            pasted_source: None,
            intake_flags: vec![],
        };
        let snapshot = StatBlockSnapshot::from_stat_block("test".into(), stat_block.clone());
        assert!(snapshot.verify());

        let mut altered = stat_block.clone();
        altered.name = "Altered".into();
        let altered_snapshot = StatBlockSnapshot::from_stat_block("test".into(), altered);
        assert_ne!(snapshot.hash, altered_snapshot.hash);
    }

    #[test]
    fn encounter_tamper_hash_excludes_itself() {
        let mut state = EncounterState {
            turn_behavior: None,
            id: "enc".into(),
            engine_version: "0.1.0".into(),
            origin_directory: "/tmp".into(),
            stat_blocks: vec![],
            sides: vec![],
            combatants: vec![],
            round: 1,
            initiative_order: vec![],
            active_turn: None,
            active_effects: vec![],
            active_modifiers: vec![],
            standing_assumptions: vec![],
            pending_delayed: vec![],
            zones: vec![],
            zone_fired: vec![],
            aura_immunities: vec![],
            repeat_damage: vec![],
            save_tallies: vec![],
            homebrew_spells: vec![],
            command_history: vec![],
            pending: None,
            rng: RngState::new(1),
            initiative_rolls: HashMap::new(),
            settings: EncounterSettings::default(),
            ended: None,
            initial_snapshot: None,
            log: vec![],
            tamper_hash: String::new(),
            player_dice: Default::default(),
            reactions: Default::default(),
            rolled: vec![],
            by_spell: false,
            magic: Default::default(),
            source_spell: None,
            spell_marked: vec![],
            resolving: None,
            choice: None,
            unseen_at_start: Vec::new(),
        };
        state.update_tamper_hash();
        let first = state.tamper_hash.clone();
        assert!(state.verify_tamper_hash());
        state.round = 2;
        assert!(!state.verify_tamper_hash());
        state.round = 1;
        state.update_tamper_hash();
        assert_eq!(state.tamper_hash, first);
    }
}

#[cfg(test)]
mod disengage_tests {
    use super::*;

    #[test]
    fn action_economy_without_the_disengaged_flag_still_loads() {
        let old = r#"{"action_used":true,"bonus_action_used":false,"reaction_used":false,"movement_used_feet":10}"#;
        let economy: ActionEconomy = serde_json::from_str(old).unwrap();
        assert!(economy.action_used && !economy.disengaged);
        let unchanged = serde_json::to_value(&economy).unwrap();
        assert!(unchanged.get("disengaged").is_none(), "{unchanged}");
        assert!(unchanged.get("extra_action_used").is_none(), "{unchanged}");
        assert_eq!(serde_json::from_value::<ActionEconomy>(unchanged).unwrap().movement_used_feet, 10);
        let set = ActionEconomy { disengaged: true, extra_action_used: true, ..economy };
        assert_eq!(serde_json::to_value(&set).unwrap()["disengaged"], true);
        assert_eq!(serde_json::to_value(&set).unwrap()["extra_action_used"], true);
    }
}
