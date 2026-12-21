//! Rules the engine resolves and the tactics policy scores. One copy, so the planner cannot drift from the engine.

use crate::effect::Damage;
use crate::encounter::Combatant;
use crate::stat_block::{DamageType, StatBlock};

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
