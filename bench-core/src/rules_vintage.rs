//! The rules vintage: which step of the live-rule chain an encounter runs under (ADR 0035).

use serde::{Deserialize, Serialize};

use crate::effect::Lighting;
use crate::encounter::{EncounterSettings, PcDice};

/// The step in the chain of live-rule changes that an encounter runs under. Each step is named
/// after the rule it adds and includes every step before it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, schemars::JsonSchema)]
pub enum RulesVintage {
    /// Saves from before any rule flag existed.
    #[default]
    Original,
    /// The engine opens reaction windows (ADR 0018).
    ReactionWindows,
    /// The engine opens a window for each leveled cast by an enemy (ADR 0019).
    SpellCastWindows,
    /// A teleport writes Near into the range entries of every pair it frees (ADR 0005).
    TeleportNear,
    /// `minutes`, `hours` and `days` durations count against the round clock (ADR 0005).
    LongDurations,
    /// A `rounds: N` effect ends on its source's Nth turn after it landed (ADR 0005).
    RoundDurations,
    /// Concentration, repeat and death saves read flat timed save bonuses (ADR 0005).
    FlatSaveBonuses,
    /// A repeat save rolls against the DC that landed the effect (ADR 0005).
    RepeatSaves,
    /// An `until_save` instance rolls its repeat save at the end of the bearer's turn (ADR 0005).
    EndOfTurnRepeatSaves,
    /// A cast's `delayed` effects resolve on their own clock (ADR 0005).
    DelayedEffects,
    /// A dying creature rolls its death save at the start of its own turn (ADR 0010).
    DeathSaveTurns,
    /// A cast binds and scales the effects nested in an `on_hit`, `on_failure` or `on_end` list, a
    /// Hit Point band or a `choose_one` option (ADR 0035).
    NestedBinding,
    /// An `until_save` with `on_damage` rolls when its bearer takes damage (ADR 0005).
    DamageRepeatSaves,
    /// One `damage` or `repeat_damage` list on one target is one damage event, and a
    /// concentration DC stops at 30 (ADR 0005).
    DamageEvents,
    /// A vanished summon's self-origin zones end and a heal leaves it at 0 Hit Points (ADR 0026).
    Departures,
    /// Every Dodge gives the Dodge's benefit, and any creature may take the Dodge action (ADR 0026).
    Dodge,
    /// `immunity_after_success` on a stat block ability records the creature that saves (ADR 0005).
    SaveImmunity,
    /// A Frightened creature can't willingly move closer to the source of its fear (ADR 0017).
    FearApproach,
    /// A typed `extra_dice` rule grows only dice of its type, and a nested heal with no dice gains none
    /// (ADR 0014).
    TypedUpcast,
    /// A save that `bench add` or `bench override` sets off is held like any command's, so it opens
    /// its windows (ADR 0037).
    AddOverrideWindows,
    /// `bench remove` is held whole, so a save from the turn it ends or the concentration it ends
    /// opens its windows (ADR 0037).
    RemoveWindows,
    /// A Paralyzed, Petrified or Unconscious creature has Speed 0, as a downed one does (ADR 0017).
    HeldSpeedZero,
    /// A pre-cast makes the creature of a top-level `summon`, at its caster's range from each
    /// enemy, and takes no target for it (ADR 0022).
    PreCastSummons,
    /// A `must_see` action, cast or repeat, and a `needs_sight` teleport, read the user's sight
    /// (ADR 0017).
    SightTargeting,
    /// A Charmed creature can't attack its charmer or target it with a harmful effect (ADR 0017).
    CharmerBan,
    /// A trait aura's `needs_sight` skips an Unconscious or downed member (ADR 0017).
    UnawareTargets,
    /// Multiattack steps and both reaction windows read sight too (ADR 0017, ADR 0019).
    SightSteps,
    /// Escape checks and Initiative read Advantage and Disadvantage on ability checks: Poisoned,
    /// `ability_checks` modifiers and lighting traits.
    CheckModifiers,
    /// Death saves read Advantage and Disadvantage from modifiers and lighting traits that reach
    /// every saving throw.
    DeathSaveModifiers,
    /// The planner values Advantage on a buff bearer's attack rolls.
    AttackAdvantageValue,
    /// A `command` that names a target uses the actor's own `command` ability, not the summon order.
    CommandSpell,
}

impl RulesVintage {
    /// What `bench start` and batch run under.
    pub const CURRENT: Self = Self::CommandSpell;

    const CHAIN: [Self; 31] = [
        Self::Original,
        Self::ReactionWindows,
        Self::SpellCastWindows,
        Self::TeleportNear,
        Self::LongDurations,
        Self::RoundDurations,
        Self::FlatSaveBonuses,
        Self::RepeatSaves,
        Self::EndOfTurnRepeatSaves,
        Self::DelayedEffects,
        Self::DeathSaveTurns,
        Self::NestedBinding,
        Self::DamageRepeatSaves,
        Self::DamageEvents,
        Self::Departures,
        Self::Dodge,
        Self::SaveImmunity,
        Self::FearApproach,
        Self::TypedUpcast,
        Self::AddOverrideWindows,
        Self::RemoveWindows,
        Self::HeldSpeedZero,
        Self::PreCastSummons,
        Self::SightTargeting,
        Self::CharmerBan,
        Self::UnawareTargets,
        Self::SightSteps,
        Self::CheckModifiers,
        Self::DeathSaveModifiers,
        Self::AttackAdvantageValue,
        Self::CommandSpell,
    ];

    /// The step just before this one; `Original` has none and stays itself.
    pub fn before(self) -> Self {
        Self::CHAIN[(self as usize).saturating_sub(1)]
    }

    /// This step if `on`, the one before it otherwise.
    pub fn gate(self, on: bool) -> Self {
        if on { self } else { self.before() }
    }
}

/// The on-disk form of the settings: one boolean per step, true up to the vintage and left out
/// above it, as every engine before the vintage wrote them.
#[derive(Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename = "EncounterSettings")]
pub(crate) struct SettingsWire {
    #[serde(default)]
    pc_dice: PcDice,
    #[serde(default, skip_serializing_if = "Lighting::is_unspecified")]
    lighting: Lighting,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    reaction_windows: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    spell_cast_windows: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    teleport_near: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    long_durations: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    round_durations: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    flat_save_bonuses: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    repeat_saves: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    end_of_turn_repeat_saves: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    delayed_effects: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    death_save_turns: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    nested_binding: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    damage_repeat_saves: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    damage_events: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    departures: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    dodge: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    save_immunity: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    fear_approach: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    typed_upcast: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    add_override_windows: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    remove_windows: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    held_speed_zero: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pre_cast_summons: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sight_targeting: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    charmer_ban: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    unaware_targets: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sight_steps: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    check_modifiers: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    death_save_modifiers: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    attack_advantage_value: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    command_spell: bool,
}

impl SettingsWire {
    fn keys(&self) -> [bool; 30] {
        [
            self.reaction_windows,
            self.spell_cast_windows,
            self.teleport_near,
            self.long_durations,
            self.round_durations,
            self.flat_save_bonuses,
            self.repeat_saves,
            self.end_of_turn_repeat_saves,
            self.delayed_effects,
            self.death_save_turns,
            self.nested_binding,
            self.damage_repeat_saves,
            self.damage_events,
            self.departures,
            self.dodge,
            self.save_immunity,
            self.fear_approach,
            self.typed_upcast,
            self.add_override_windows,
            self.remove_windows,
            self.held_speed_zero,
            self.pre_cast_summons,
            self.sight_targeting,
            self.charmer_ban,
            self.unaware_targets,
            self.sight_steps,
            self.check_modifiers,
            self.death_save_modifiers,
            self.attack_advantage_value,
            self.command_spell,
        ]
    }
}

impl From<EncounterSettings> for SettingsWire {
    fn from(s: EncounterSettings) -> Self {
        let on = |step: RulesVintage| s.rules_vintage >= step;
        Self {
            pc_dice: s.pc_dice,
            lighting: s.lighting,
            reaction_windows: on(RulesVintage::ReactionWindows),
            spell_cast_windows: on(RulesVintage::SpellCastWindows),
            teleport_near: on(RulesVintage::TeleportNear),
            long_durations: on(RulesVintage::LongDurations),
            round_durations: on(RulesVintage::RoundDurations),
            flat_save_bonuses: on(RulesVintage::FlatSaveBonuses),
            repeat_saves: on(RulesVintage::RepeatSaves),
            end_of_turn_repeat_saves: on(RulesVintage::EndOfTurnRepeatSaves),
            delayed_effects: on(RulesVintage::DelayedEffects),
            death_save_turns: on(RulesVintage::DeathSaveTurns),
            nested_binding: on(RulesVintage::NestedBinding),
            damage_repeat_saves: on(RulesVintage::DamageRepeatSaves),
            damage_events: on(RulesVintage::DamageEvents),
            departures: on(RulesVintage::Departures),
            dodge: on(RulesVintage::Dodge),
            save_immunity: on(RulesVintage::SaveImmunity),
            fear_approach: on(RulesVintage::FearApproach),
            typed_upcast: on(RulesVintage::TypedUpcast),
            add_override_windows: on(RulesVintage::AddOverrideWindows),
            remove_windows: on(RulesVintage::RemoveWindows),
            held_speed_zero: on(RulesVintage::HeldSpeedZero),
            pre_cast_summons: on(RulesVintage::PreCastSummons),
            sight_targeting: on(RulesVintage::SightTargeting),
            charmer_ban: on(RulesVintage::CharmerBan),
            unaware_targets: on(RulesVintage::UnawareTargets),
            sight_steps: on(RulesVintage::SightSteps),
            check_modifiers: on(RulesVintage::CheckModifiers),
            death_save_modifiers: on(RulesVintage::DeathSaveModifiers),
            attack_advantage_value: on(RulesVintage::AttackAdvantageValue),
            command_spell: on(RulesVintage::CommandSpell),
        }
    }
}

impl TryFrom<SettingsWire> for EncounterSettings {
    type Error = String;

    fn try_from(wire: SettingsWire) -> Result<Self, String> {
        let keys = wire.keys();
        let steps = keys.iter().take_while(|on| **on).count();
        if keys[steps..].iter().any(|on| *on) {
            return Err("the rule keys in settings are not a prefix of the rules vintage chain, which no engine writes".into());
        }
        Ok(Self { pc_dice: wire.pc_dice, lighting: wire.lighting, rules_vintage: RulesVintage::CHAIN[steps] })
    }
}
