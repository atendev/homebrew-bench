//! What a behavior table is worth to the planner, and the one attack `attack_random` makes.

use super::*;
use crate::effect::{Behavior, BehaviorRow};
use crate::engine::is_single_melee_attack;

/// Share of a creature's turn threat a behavior removes.
fn factor(behavior: Behavior) -> f64 {
    match behavior {
        Behavior::Nothing | Behavior::MoveAway => 1.0,
        Behavior::AttackRandom => 0.5,
        Behavior::Normal => 0.0,
    }
}

/// The row-weighted share of threat a behavior table removes.
pub(super) fn table_factor(die: u32, rows: &[BehaviorRow]) -> f64 {
    rows.iter().map(|r| f64::from(r.to - r.from + 1) * factor(r.behavior)).sum::<f64>() / f64::from(die)
}

/// The melee attack with the best expected damage against the creature `attack_random` drew,
/// or `None` when it drew none or no melee attack is ready.
pub fn choose_behavior_attack(state: &EncounterState, actor_id: &str, constants: &PolicyConstants) -> Option<Plan> {
    let drawn = crate::engine::turn_behavior(state, actor_id)?.target.as_ref()?;
    let ctx = Ctx::new(state, constants, Some(Section::Action));
    let actor = ctx.combatant(actor_id)?;
    let target = ctx.combatant(drawn)?;
    let block = ctx.block(actor)?;
    let damage = |a: &AbilityEntry| ctx.roll_value(actor, block, &a.effects, target, Rolls::Attacks(AttackFilter::Any), 0, Footing::of(a)).0;
    let (attack, expected) = block
        .actions
        .iter()
        .filter(|a| is_single_melee_attack(a) && query::ability_ready(state, actor_id, a) && !ctx.unseen(actor, block, a, [drawn.as_str()]))
        .map(|a| (a, damage(a)))
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    Some(Plan {
        kind: PlanKind::Strike,
        actor_id: actor_id.into(),
        section: Section::Action,
        action_id: attack.id.clone(),
        targets: vec![drawn.clone()],
        movement: vec![],
        picks: vec![],
        expected_damage: expected,
        control: 0.0,
        survival: 0.0,
        score: expected,
        reason: "its behavior table drew the target".into(),
        resource: None,
        area: None,
        choice: None,
        disengage: None,
        zone_moves: Vec::new(),
    })
}
