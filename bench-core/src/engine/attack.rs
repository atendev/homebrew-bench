//! Attack helpers: the damage riders a hit carries (ADR 0031).

use super::*;

/// A damage rider that a hit carries: the dice, their type, and the ability that made it.
pub(super) struct HitRider {
    pub(super) dice: String,
    pub(super) damage_type: DamageType,
    pub(super) name: Option<String>,
}

/// The damage riders on a hit by `actor_id` on `target_id` (ADR 0031), in the order they roll:
/// marks the target carries from `actor_id`, then riders `actor_id` carries. Only an attack roll
/// the rider's filter matches carries one.
pub(super) fn hit_riders(state: &EncounterState, actor_id: &str, target_id: &str, attack: &Attack, engaged: bool) -> Vec<HitRider> {
    let carried = |bearer: &str, wanted: RiderFrom, from_actor: bool| -> Vec<HitRider> {
        state
            .modifiers_on(bearer)
            .filter(|m| !from_actor || m.source.as_deref() == Some(actor_id))
            .filter_map(|m| match &m.target {
                ModifierTarget::ExtraDamage { dice, damage_type, from, attack: filter }
                    if *from == wanted && filter.matches_roll(attack, state.by_spell, engaged) =>
                {
                    Some(HitRider { dice: dice.clone(), damage_type: *damage_type, name: m.source_ability.clone() })
                }
                _ => None,
            })
            .collect()
    };
    let mut riders = carried(target_id, RiderFrom::Source, true);
    riders.extend(carried(actor_id, RiderFrom::Bearer, false));
    riders
}
