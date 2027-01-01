use super::*;
use crate::effect::{ConditionEffect, Duration, Effect, HitPointBand, ModifierBearer, ModifierChange, ModifierTarget, ReactionTrigger, RiderFrom};
use crate::spell::CastingTime;
use crate::stat_block::Condition;
use crate::summon::Inputs;

/// A part of the rules with its own epoch. A row's fingerprint reads the epoch of a feature only
/// when the row's inputs use it, so a change that can only move such fights stales only those rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feature {
    /// Everything no other feature names. Every row reads it.
    Core,
    /// A `zone` effect.
    Zones,
    /// A `summon` effect.
    Summons,
    /// An `until_save` duration, repeat-save damage or a save count.
    RepeatSaves,
    /// A save's `repeat_damage`.
    RepeatDamage,
    /// An entry under a stat block's `reactions`, or a spell cast as a reaction. Opportunity
    /// Attacks and modifiers that take Reactions away are `core`.
    Reactions,
    /// A `counter_spell` effect or a reaction with a spell-cast trigger.
    Counterspell,
    /// A `condition` effect that lands Restrained.
    Restrained,
    /// A `behavior_table` modifier target.
    BehaviorTables,
    /// A save whose failure list holds a source-only `extra_damage` modifier on the target.
    SaveMarks,
    /// A `condition` effect that lands Frightened.
    Frightened,
    /// A Hit Point band that holds `dies` or `drop_to_zero`.
    KillBands,
    /// A source-only `extra_damage` modifier: a mark.
    Marks,
    /// A `grapple` effect.
    Grapples,
    /// A save with its own `advantage`.
    SaveAdvantage,
    /// A Charmed condition that can land without Incapacitated beside it for as long.
    Charmed,
    /// An `attacks_against` modifier with `advantage` borne by the target.
    GrantedAdvantage,
    /// A grapple, or a `condition` effect that concentration does not hold and that can still be
    /// there on its user's next turn, landed by a spell or by a block that casts.
    UnheldConditions,
    /// A Poisoned condition, or a modifier or trait on `ability_checks`.
    CheckModifiers,
    /// Advantage or Disadvantage on every saving throw, which a death save is.
    DeathSaveModifiers,
    /// An `attack_rolls` modifier with `advantage`.
    AttackAdvantage,
    /// A `controlled` modifier target.
    Control,
}

impl Feature {
    pub fn word(self) -> &'static str {
        match self {
            Feature::Core => "core",
            Feature::Zones => "zones",
            Feature::Summons => "summons",
            Feature::RepeatSaves => "repeat saves",
            Feature::RepeatDamage => "repeat damage",
            Feature::Reactions => "reactions",
            Feature::Counterspell => "counterspell",
            Feature::Restrained => "restrained",
            Feature::BehaviorTables => "behavior tables",
            Feature::SaveMarks => "save marks",
            Feature::Frightened => "frightened",
            Feature::KillBands => "kill bands",
            Feature::Marks => "marks",
            Feature::Grapples => "grapples",
            Feature::SaveAdvantage => "save advantage",
            Feature::Charmed => "charmed",
            Feature::GrantedAdvantage => "granted advantage",
            Feature::CheckModifiers => "check modifiers",
            Feature::DeathSaveModifiers => "death save modifiers",
            Feature::AttackAdvantage => "attack advantage",
            Feature::Control => "control",
            Feature::UnheldConditions => "unheld conditions",
        }
    }
}

/// The rules epoch of each feature. Raise one, in the same commit, when a change to the engine or
/// the batch tactics policy can move only fights whose inputs use that feature; say why here. A
/// change that could reach any other fight raises [`RULES_EPOCH`] instead, and so does any doubt.
pub const RULES: &[(Feature, u32)] = &[
    (Feature::Core, RULES_EPOCH),
    // 1: the planner discounts an escape by the zone saves that would undo it (ticket 108).
    (Feature::Zones, 1),
    // 1: an uncommanded summon's Dodge gives the Dodge's benefit (ticket 193).
    // 2: the planner no longer drops a held control spell to cast a summon (ticket 265).
    (Feature::Summons, 2),
    (Feature::RepeatSaves, 0),
    // 1: a batch tally credits repeat-save damage to its spell (ticket 247).
    (Feature::RepeatDamage, 1),
    (Feature::Reactions, 0),
    (Feature::Counterspell, 0),
    // 1: the planner prices a landed Restrained at 0.5 of threat plus the side's Advantage (ticket 196).
    (Feature::Restrained, 1),
    // 1: `move_away` leaves the bands of unengaged creatures alone.
    (Feature::BehaviorTables, 1),
    // 1: a mark an Action cast lands on a failed save skips its first round (ticket 199).
    (Feature::SaveMarks, 1),
    // 1: a Frightened creature can't willingly move closer to its source (ticket 219).
    (Feature::Frightened, 1),
    // 1: a strike switches to a lower threat it can band-kill when that removes more danger (ticket 226).
    (Feature::KillBands, 1),
    // 1: the planner values a mark on every creature its Action plan goes at (ticket 150).
    (Feature::Marks, 1),
    (Feature::Grapples, 0),
    (Feature::SaveAdvantage, 0),
    // 1: a Charmed creature can't attack or harm its charmer (ticket 273).
    // 2: the planner prices Charmed by who is left to attack and whether damage ends it (ticket 277).
    (Feature::Charmed, 2),
    // 1: the planner prices a granted Advantage from real hit chances (ticket 263).
    (Feature::GrantedAdvantage, 1),
    // 1: the planner replaces a concentration spell that holds no condition or modifier (ticket 237).
    (Feature::UnheldConditions, 1),
    // 1: escape checks and Initiative read Advantage and Disadvantage on ability checks (ticket 242).
    (Feature::CheckModifiers, 1),
    // 1: death saves read Advantage and Disadvantage that reach every saving throw (ticket 243).
    (Feature::DeathSaveModifiers, 1),
    // 1: the planner values Advantage on a buff bearer's attack rolls (ticket 244).
    (Feature::AttackAdvantage, 1),
    (Feature::Control, 0),
];

/// Every feature the block's own abilities use. Spells it casts are in its spell closure.
pub(super) fn of_block(block: &StatBlock) -> BTreeSet<Feature> {
    let mut out = BTreeSet::new();
    add_block(block, &mut out);
    out
}

pub(super) fn of_spell(spell: &SpellEffect) -> BTreeSet<Feature> {
    let mut out = BTreeSet::new();
    if spell.casting_time == CastingTime::Reaction {
        out.insert(Feature::Reactions);
    }
    add_list(&spell.effects, &mut out);
    for delayed in &spell.delayed {
        add_list(std::slice::from_ref(&delayed.effect), &mut out);
    }
    out
}

fn add_block(block: &StatBlock, out: &mut BTreeSet<Feature>) {
    if !block.reactions.is_empty() {
        out.insert(Feature::Reactions);
    }
    let entries = || [&block.traits, &block.actions, &block.bonus_actions, &block.reactions, &block.legendary_actions].into_iter().flatten();
    let mut own = BTreeSet::new();
    for entry in entries() {
        if matches!(entry.trigger, Some(ReactionTrigger::SpellCast { .. })) {
            out.insert(Feature::Counterspell);
        }
        add_list(&entry.effects, &mut own);
    }
    // A trait's modifier is its owner's alone, and only a dying block rolls death saves.
    if block.dying && entries().flat_map(|e| &e.effects).any(|e| matches!(e, Effect::RollModifier(m) if on_all_saves(&m.target))) {
        out.insert(Feature::DeathSaveModifiers);
    }
    // Only a block that casts can hold concentration, so its conditions matter to no other.
    if !entries().flat_map(|e| &e.effects).any(|e| matches!(e, Effect::Cast(_))) {
        own.remove(&Feature::UnheldConditions);
    }
    out.append(&mut own);
}

/// The features of one effect list and everything under it. A Charmed bearer that is also
/// Incapacitated for as long never acts against its charmer, so that pair alone is not `charmed`.
fn add_list(effects: &[Effect], out: &mut BTreeSet<Feature>) {
    let held = |c: &ConditionEffect| {
        effects.iter().any(|e| {
            matches!(e, Effect::Condition(i) if i.condition == Condition::Incapacitated && i.duration == c.duration && i.ends_on_damage == c.ends_on_damage)
        })
    };
    if effects.iter().any(|e| matches!(e, Effect::Condition(c) if c.condition == Condition::Charmed && !held(c))) {
        out.insert(Feature::Charmed);
    }
    for effect in effects {
        add_effect(effect, out);
    }
}

fn add_effect(effect: &Effect, out: &mut BTreeSet<Feature>) {
    let mut lasts = |duration: &Duration| {
        if matches!(duration, Duration::UntilSave { .. }) {
            out.insert(Feature::RepeatSaves);
        }
    };
    // No wildcard arm: a new effect has to say which feature it belongs to.
    match effect {
        Effect::Condition(c) => {
            lasts(&c.duration);
            if c.while_.iter().any(|m| sways_death_saves(&m.target, &m.change)) {
                out.insert(Feature::DeathSaveModifiers);
            }
            if c.condition == Condition::Poisoned || c.while_.iter().any(|m| on_checks(&m.target)) {
                out.insert(Feature::CheckModifiers);
            }
            if outlasts_concentration(&c.duration) {
                out.insert(Feature::UnheldConditions);
            }
            if c.while_.iter().any(|m| matches!(m.target, ModifierTarget::BehaviorTable { .. })) {
                out.insert(Feature::BehaviorTables);
            }
            if c.while_.iter().any(|m| m.target == ModifierTarget::Controlled) {
                out.insert(Feature::Control);
            }
            if c.condition == Condition::Restrained {
                out.insert(Feature::Restrained);
            }
            if c.condition == Condition::Frightened {
                out.insert(Feature::Frightened);
            }
        }
        Effect::Grapple(g) => {
            out.insert(Feature::Grapples);
            out.insert(Feature::UnheldConditions);
            if g.also.contains(&Condition::Poisoned) {
                out.insert(Feature::CheckModifiers);
            }
            if g.also.contains(&Condition::Restrained) {
                out.insert(Feature::Restrained);
            }
            if g.also.contains(&Condition::Frightened) {
                out.insert(Feature::Frightened);
            }
            if g.also.contains(&Condition::Charmed) {
                out.insert(Feature::Charmed);
            }
        }
        Effect::TimedModifier(m) => {
            lasts(&m.duration);
            if sways_death_saves(&m.target, &m.change) {
                out.insert(Feature::DeathSaveModifiers);
            }
            if on_checks(&m.target) {
                out.insert(Feature::CheckModifiers);
            }
            if matches!(m.target, ModifierTarget::BehaviorTable { .. }) {
                out.insert(Feature::BehaviorTables);
            }
            if matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. }) {
                out.insert(Feature::Marks);
            }
            if m.target == ModifierTarget::AttackRolls && matches!(m.change, ModifierChange::Advantage) {
                out.insert(Feature::AttackAdvantage);
            }
            if m.bearer == ModifierBearer::Target && m.target == ModifierTarget::AttacksAgainst && matches!(m.change, ModifierChange::Advantage) {
                out.insert(Feature::GrantedAdvantage);
            }
        }
        Effect::SavingThrow(s) => {
            if !s.repeat_damage.is_empty() || s.save_count.is_some() {
                out.insert(Feature::RepeatSaves);
            }
            if !s.repeat_damage.is_empty() {
                out.insert(Feature::RepeatDamage);
            }
            if s.save_count.iter().flat_map(|count| &count.conditions).any(|c| outlasts_concentration(&c.duration)) {
                out.insert(Feature::UnheldConditions);
            }
            if s.advantage.is_some() {
                out.insert(Feature::SaveAdvantage);
            }
            if s.on_failure.iter().any(holds_mark) {
                out.insert(Feature::SaveMarks);
            }
        }
        Effect::Zone(_) => {
            out.insert(Feature::Zones);
        }
        Effect::Summon(summon) => {
            out.insert(Feature::Summons);
            add_block(&summon.stat_block_at(&Inputs::LOW).expect("the loader reads every summon template"), out);
        }
        Effect::CounterSpell(_) => {
            out.insert(Feature::Counterspell);
        }
        Effect::HitPointBands(h) => {
            if h.bands.iter().any(HitPointBand::is_kill) {
                out.insert(Feature::KillBands);
            }
        }
        Effect::RollModifier(m) => {
            if on_checks(&m.target) {
                out.insert(Feature::CheckModifiers);
            }
        }
        Effect::Attack(_)
        | Effect::Damage(_)
        | Effect::MagicResistance(_)
        | Effect::LegendaryResistance(_)
        | Effect::ForcedMove(_)
        | Effect::Heal(_)
        | Effect::TempHp(_)
        | Effect::Teleport(_)
        | Effect::MoveThenAttack(_)
        | Effect::Multiattack(_)
        | Effect::UseAction(_)
        | Effect::Cast(_)
        | Effect::Area(_)
        | Effect::BreakConcentration
        | Effect::NoProvoke
        | Effect::SeeInvisible
        | Effect::Disengage
        | Effect::Dies
        | Effect::Vanishes(_)
        | Effect::DropToZero
        | Effect::ChooseOne(_)
        | Effect::ForcedDodge => {}
    }
    for (_, list) in effect.child_lists() {
        add_list(list, out);
    }
}

fn on_all_saves(target: &ModifierTarget) -> bool {
    matches!(target, ModifierTarget::SavingThrows { ability: None })
}

fn sways_death_saves(target: &ModifierTarget, change: &ModifierChange) -> bool {
    on_all_saves(target) && matches!(change, ModifierChange::Advantage | ModifierChange::Disadvantage)
}

fn on_checks(target: &ModifierTarget) -> bool {
    matches!(target, ModifierTarget::AbilityChecks { .. })
}

/// Concentration does not hold it, and it does not end with a turn of its bearer's.
fn outlasts_concentration(duration: &Duration) -> bool {
    match duration {
        Duration::UntilEndOfNextTurn | Duration::UntilEndOfTurn | Duration::UntilStartOfNextTurn | Duration::TriggeringAttack => false,
        Duration::Rounds(_)
        | Duration::Minutes(_)
        | Duration::Hours(_)
        | Duration::Days(_)
        | Duration::UntilSave { .. }
        | Duration::Concentration
        | Duration::Instant
        | Duration::Permanent
        | Duration::UntilEndOfSourceNextTurn
        | Duration::UntilEndOfSourceTurn => !duration.held_by_concentration(),
    }
}

fn holds_mark(effect: &Effect) -> bool {
    match effect {
        Effect::TimedModifier(m) => m.bearer == ModifierBearer::Target && matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. }),
        Effect::HitPointBands(_) | Effect::ChooseOne(_) => effect.children().into_iter().any(holds_mark),
        _ => false,
    }
}
