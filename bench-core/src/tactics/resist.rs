//! The Legendary Resistance spend rule (ADR 0037), read by the batch decider and the planner.

use super::*;
use crate::effect::{ConditionEffect, SavingThrow};
use crate::engine::SaveStakes;

/// The value of a failure at which a holder with `left` uses spends one.
pub(super) fn resistance_threshold(saver: &Combatant, left: u32) -> f64 {
    hit_points(saver) / f64::from(left + 1)
}

impl<'a> Ctx<'a> {
    /// A save's value as the attacker reads it: when the target would spend on a failure, the
    /// success value plus a credit for stripping the use.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn credited_save_value(&self, actor: &Combatant, block: &StatBlock, save: &SavingThrow, target: &Combatant, target_block: &StatBlock, depth: u8, footing: Footing, p_success: f64) -> Value {
        let left = query::resistance_uses_left(self.state, &target.id);
        if left > 0 {
            let (spends, loss) = self.save_stakes(footing.by(actor), block, save, target, target_block, depth);
            if spends {
                let mut v = self.save_value(actor, block, save, target, target_block, depth, footing, 1.0);
                v.control += (1.0 - p_success) * loss.max(0.0) / f64::from(left + 1) / self.constants.weights.control;
                return v;
            }
        }
        self.save_value(actor, block, save, target, target_block, depth, footing, p_success)
    }

    /// The chance `target` ends up failing `save`: none when it would spend a use on the failure.
    pub(super) fn failed_save_chance(&self, actor: &Combatant, block: &StatBlock, save: &SavingThrow, target: &Combatant, depth: u8, footing: Footing) -> f64 {
        let spends = query::resistance_uses_left(self.state, &target.id) > 0
            && self.block(target).is_some_and(|b| self.save_stakes(footing.by(actor), block, save, target, b, depth).0);
        if spends {
            return 0.0;
        }
        1.0 - self.save_success(target, save.ability, save.dc, footing.magic)
    }

    /// Whether `target` would spend a use on failing `save`, and what the failure costs it over
    /// a success.
    #[allow(clippy::too_many_arguments)]
    fn save_stakes(&self, by: Scored, block: &StatBlock, save: &SavingThrow, target: &Combatant, target_block: &StatBlock, depth: u8) -> (bool, f64) {
        // The decider has no plan to stand on, so the planner's footing stays out of the rule.
        let footing = Footing { magic: by.magic, ..Footing::default() };
        let worth = |p_success| {
            let v = self.save_value(by.actor, block, save, target, target_block, depth, footing, p_success);
            self.constants.weights.value(v.total_damage(), v.control, v.survival)
        };
        let loss = worth(0.0) - worth(1.0);
        let average = |d: &crate::effect::Damage| {
            if damage_applies(target, &by.actor.id, d) {
                adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier))
            } else {
                0.0
            }
        };
        let own: f64 = save.damage.iter().map(average).sum();
        let listed: f64 = save
            .on_failure
            .iter()
            .filter_map(|e| match e {
                Effect::Damage(d) => Some(d.entries().map(average).sum::<f64>()),
                _ => None,
            })
            .sum();
        let on_success = if save.no_damage_on_success { 0.0 } else if save.half_on_success { own / 2.0 } else { own };
        let pool = f64::from(target.hp + target.temp_hp);
        let drops = own + listed >= pool && on_success < pool;
        let left = query::resistance_uses_left(self.state, &target.id);
        let spends = drops || self.takes_out(&save.on_failure, target) || loss >= resistance_threshold(target, left);
        (spends, loss)
    }

    /// Whether landing `effects` removes `target` or stops it acting. Only what would land counts.
    fn takes_out(&self, effects: &[Effect], target: &Combatant) -> bool {
        self.removes(effects, target)
            || effects.iter().any(|effect| match effect {
                Effect::DropToZero => self.state.ward_on(&target.id).is_none(),
                Effect::Condition(c) => self.stops(c, target),
                // No ids: a save's stakes skip the checks for what this ability already holds.
                Effect::Grapple(g) => crate::engine::grapple_refusal(self.state, "", "", target, g).is_none() && g.conditions().any(|c| self.stops(&c, target)),
                Effect::HitPointBands(bands) => self.takes_out(bands.applying(target.hp), target),
                _ => false,
            })
    }

    fn stops(&self, c: &ConditionEffect, target: &Combatant) -> bool {
        stops_acting(c) && !self.block(target).is_some_and(|b| b.condition_immunities.contains(&c.condition))
    }

    pub(super) fn decide_resistance(&self, window: &ReactionWindow, source_id: &str, stakes: &SaveStakes) -> (ReactionAnswer, String) {
        let id = &window.reactor_id;
        let hold = (ReactionAnswer::Pass, format!("{id}: keeps its Legendary Resistance"));
        let (Some(saver), Some(option)) = (self.combatant(id), window.options.first()) else { return hold };
        let left = query::resistance_uses_left(self.state, id);
        let spends = match stakes {
            SaveStakes::Effect { save, magic } => {
                let actor = self.combatant(source_id);
                match (actor.and_then(|a| Some((a, self.block(a)?))), self.block(saver)) {
                    (Some((actor, block)), Some(saver_block)) => {
                        self.save_stakes(Scored { actor, magic: *magic }, block, save, saver, saver_block, 0).0
                    }
                    _ => false,
                }
            }
            SaveStakes::Repeat { held, no_actions, converts } => {
                *no_actions
                    || held.iter().any(|c| query::STOPS_ACTING.contains(c))
                    || converts.iter().any(|c| self.stops(c, saver))
            }
            SaveStakes::Counter(None) => false,
            SaveStakes::Counter(Some(cast)) => {
                self.cast_value(saver, &cast.spell_id, cast.level, &cast.target_ids, cast.origin.as_deref()).0 >= resistance_threshold(saver, left)
            }
            SaveStakes::Concentration => false,
        };
        if !spends {
            return hold;
        }
        (ReactionAnswer::Take(option.id.clone()), format!("{id}: spends Legendary Resistance ({left} left before)"))
    }
}
