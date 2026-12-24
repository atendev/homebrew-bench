//! Rules the engine resolves and the tactics policy scores. One copy, so the planner cannot drift from the engine.

use crate::effect::{Damage, Effect, SavingThrow, TargetRequirement};
use crate::encounter::{Combatant, EndState};
use crate::engine::STOPS_ACTING;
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

/// Whether `save` skips `target` with no roll: its creature-type limit or its `target_has` rules the
/// creature out. The engine and the planner both ask this.
pub fn save_skips(save: &SavingThrow, actor_id: &str, target: &Combatant, creature_type: &str) -> bool {
    !save.reaches(creature_type) || save.target_has.as_ref().is_some_and(|r| !meets_requirement(target, actor_id, r))
}

/// Whether `effects` cannot touch `target`: there are effects, and every one is a saving throw that
/// [`save_skips`] it. With no `actor_id` there is nobody to judge a `target_has` against, so only the
/// creature-type limit skips. The planner and the cast card both ask this.
pub fn all_saves_skip(effects: &[Effect], actor_id: Option<&str>, target: &Combatant, creature_type: &str) -> bool {
    !effects.is_empty()
        && effects.iter().all(|e| {
            let Effect::SavingThrow(save) = e else { return false };
            match actor_id {
                Some(actor_id) => save_skips(save, actor_id, target, creature_type),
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
