//! Rules the engine resolves and the tactics policy scores. One copy, so the planner cannot drift from the engine.

use crate::effect::{Damage, Effect, RollDisposition, SaveAdvantage, SavingThrow, TargetRequirement};
use crate::encounter::{Combatant, EncounterState, EndState};
use crate::engine::{target_blind_reason, STOPS_ACTING};
use crate::stat_block::{Condition, DamageType, StatBlock};

/// Whether `target` has a condition `requirement` asks of a creature `actor_id` uses an ability on.
pub fn meets_requirement(target: &Combatant, actor_id: &str, requirement: &TargetRequirement) -> bool {
    let implies = |held: Condition, wanted: Condition| match wanted {
        Condition::Incapacitated => STOPS_ACTING.contains(&held),
        Condition::Prone => matches!(held, Condition::Prone | Condition::Unconscious),
        _ => held == wanted,
    };
    let down = matches!(target.end_state, EndState::Unconscious | EndState::Stable);
    requirement.any_of.iter().any(|&wanted| {
        (down && !requirement.from_actor && implies(Condition::Unconscious, wanted))
            || target.conditions.iter().any(|c| implies(c.condition, wanted) && (!requirement.from_actor || c.source.as_deref() == Some(actor_id)))
    })
}

/// Who makes a save happen: the creature and the ability it is using, in the fight it happens in.
/// A spell or a zone has no `ability`.
#[derive(Clone, Copy)]
pub struct SaveSource<'a> {
    pub state: &'a EncounterState,
    pub actor: &'a str,
    pub ability: Option<&'a str>,
}

impl<'a> SaveSource<'a> {
    pub fn new(state: &'a EncounterState, actor: &'a str, ability: Option<&'a str>) -> Self {
        Self { state, actor, ability }
    }

    /// `actor` with whatever ability of its own is resolving now.
    pub fn resolving(state: &'a EncounterState, actor: &'a str) -> Self {
        let ability = state.resolving.as_ref().filter(|(user, _)| user == actor).map(|(_, ability)| ability.as_str());
        Self::new(state, actor, ability)
    }

    /// Whether `target_id` is immune to `save` after an earlier success against this ability.
    pub fn bars(&self, save: &SavingThrow, target_id: &str) -> bool {
        save.immunity_after_success
            && self.ability.is_some_and(|ability| {
                self.state.aura_immunities.iter().any(|i| i.creature == target_id && i.bearer == self.actor && i.trait_id == ability)
            })
    }
}

/// Why a save leaves a target out with no roll.
pub enum SaveSkip<'a> {
    Immune,
    Type,
    Requirement(&'a TargetRequirement),
    /// The reason its `target_sees` isn't met.
    Unseen(String),
}

/// Why `save` skips `target`, when it does: the creature is immune to it, its creature-type limit or
/// its `target_has` rules the creature out, or the creature can't see what `target_sees` asks.
pub fn save_skip<'s>(save: &'s SavingThrow, source: SaveSource, target: &Combatant, creature_type: &str) -> Option<SaveSkip<'s>> {
    if source.bars(save, &target.id) {
        return Some(SaveSkip::Immune);
    }
    if !save.reaches(creature_type) {
        return Some(SaveSkip::Type);
    }
    if let Some(requirement) = save.target_has.as_ref().filter(|r| !meets_requirement(target, source.actor, r)) {
        return Some(SaveSkip::Requirement(requirement));
    }
    target_blind_reason(source.state, target, source.actor, save.target_sees?).map(SaveSkip::Unseen)
}

/// [`save_skip`] as a yes or no. The engine and the planner both ask this.
pub fn save_skips(save: &SavingThrow, source: SaveSource, target: &Combatant, creature_type: &str) -> bool {
    save_skip(save, source, target, creature_type).is_some()
}

/// The Advantage or Disadvantage `save` itself gives `target` against `source`. The engine and the
/// planner both ask this.
pub fn save_advantage(save: &SavingThrow, source: &Combatant, target: &Combatant) -> Option<RollDisposition> {
    match save.advantage? {
        SaveAdvantage::Fighting => (source.side_id != target.side_id).then_some(RollDisposition::Advantage),
    }
}

/// Whether `effects` cannot touch `target`: there are effects, and every one is a saving throw that
/// [`save_skips`] it. With no `source` there is nobody to judge a `target_has`, a `target_sees` or an
/// immunity against, so only the creature-type limit skips. The planner and the cast card both ask this.
pub fn all_saves_skip(effects: &[Effect], source: Option<SaveSource>, target: &Combatant, creature_type: &str) -> bool {
    !effects.is_empty()
        && effects.iter().all(|e| {
            let Effect::SavingThrow(save) = e else { return false };
            match source {
                Some(source) => save_skips(save, source, target, creature_type),
                None => !save.reaches(creature_type),
            }
        })
}

/// Whether a damage entry applies to this target: unconditional entries always do, gated entries need the
/// condition on the target (and, for `if_target_from_actor`, applied by the damaging creature).
pub fn damage_applies(target: &Combatant, actor_id: &str, damage: &Damage) -> bool {
    match damage.if_target {
        None => true,
        Some(condition) => target.conditions.iter().any(|c| {
            c.condition == condition && (!damage.if_target_from_actor || c.source.as_deref() == Some(actor_id))
        }),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scale {
    Immune,
    Vulnerable,
    Resistant,
    Normal,
}

fn scale(block: &StatBlock, kind: DamageType) -> Scale {
    if block.damage_immunities.contains(&kind) { Scale::Immune }
    else if block.damage_vulnerabilities.contains(&kind) { Scale::Vulnerable }
    else if block.damage_resistances.contains(&kind) { Scale::Resistant }
    else { Scale::Normal }
}

/// A rolled amount after the target's immunity, vulnerability or resistance; resistance halves rounding down.
pub fn adjust_damage(block: &StatBlock, kind: DamageType, amount: i32) -> i32 {
    match scale(block, kind) {
        Scale::Immune => 0,
        Scale::Vulnerable => amount * 2,
        Scale::Resistant => amount / 2,
        Scale::Normal => amount,
    }
}

/// The expected-value form of [`adjust_damage`] the policy scores with: the same scale, but resistance halves without rounding.
pub fn adjust_damage_mean(block: &StatBlock, kind: DamageType, amount: f64) -> f64 {
    match scale(block, kind) {
        Scale::Immune => 0.0,
        Scale::Vulnerable => amount * 2.0,
        Scale::Resistant => amount / 2.0,
        Scale::Normal => amount,
    }
}
