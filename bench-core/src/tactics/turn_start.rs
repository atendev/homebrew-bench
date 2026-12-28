//! What a turn-start modifier is worth: its listed effects through the existing valuation.

use super::*;

/// What the listed effects are worth: `per_round` happens again at each of the bearer's turn
/// starts, `once` lasts longer than the round and counts one time.
#[derive(Default)]
pub(super) struct TurnStartValue {
    pub per_round: Value,
    pub once: Value,
}

impl<'a> Ctx<'a> {
    /// Damage and control on an `opposed` bearer; healing and helpful modifiers on an ally.
    pub(super) fn turn_start_value(&self, actor: &Combatant, bearer: &Combatant, effects: &[Effect], opposed: bool, magic: Magic) -> TurnStartValue {
        let mut out = TurnStartValue::default();
        if let (Some(block), Some(bearer_block)) = (self.block(actor), self.block(bearer)) {
            for effect in effects {
                self.add_turn_start(&mut out, (actor, block), (bearer, bearer_block), effect, opposed, 1.0, magic);
            }
        }
        out
    }

    fn add_turn_start(&self, out: &mut TurnStartValue, actor: (&Combatant, &StatBlock), bearer: (&Combatant, &StatBlock), effect: &Effect, opposed: bool, chance: f64, magic: Magic) {
        let value = |e: &Effect| self.effect_value(actor.0, actor.1, e, bearer.0, 1, Footing { magic, ..Footing::default() }).0;
        let lasting = |duration: &Duration| horizon(duration) > 1;
        match effect {
            Effect::SavingThrow(save) if save_skips(save, SaveSource::new(self.state, &actor.0.id, None), bearer.0, &bearer.1.creature_type) => {}
            Effect::SavingThrow(save) => {
                if opposed {
                    let own = Effect::SavingThrow(crate::effect::SavingThrow { on_failure: vec![], ..save.clone() });
                    out.per_round.add(value(&own).scaled(chance));
                }
                let footing = Footing { magic, ..Footing::default() };
                let fail = chance * self.failed_save_chance(actor.0, actor.1, save, bearer.0, 1, footing);
                for e in &save.on_failure {
                    self.add_turn_start(out, actor, bearer, e, opposed, fail, magic);
                }
            }
            Effect::Damage(_) if opposed => out.per_round.add(value(effect).scaled(chance)),
            Effect::Heal(_) if !opposed => out.per_round.survival += value(effect).heal * chance,
            Effect::Condition(c) if opposed => {
                let held = if lasting(&c.duration) { &mut out.once } else { &mut out.per_round };
                held.add(value(effect).scaled(chance));
            }
            Effect::TimedModifier(m) => {
                let held = if lasting(&m.duration) { &mut out.once } else { &mut out.per_round };
                held.add(self.rider_value(actor.0, std::slice::from_ref(effect), bearer.0, 1, false, magic).scaled(chance));
            }
            Effect::ForcedDodge if opposed => out.per_round.control += self.forced_dodge_value(bearer.0) * chance,
            _ => {}
        }
    }

    /// What taking the bearer's Action for a Dodge is worth per round: its lost threat, less the
    /// attacks and Dexterity saves of ours that the Dodge blunts.
    fn forced_dodge_value(&self, bearer: &Combatant) -> f64 {
        let attacks = self.incoming_rolls(bearer, Rolls::Attacks(AttackFilter::Any)).0;
        let dex_saves = self.incoming_rolls(bearer, Rolls::Saves(Some(crate::stat_block::Ability::Dex))).0;
        let benefit = attacks * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS + dex_saves * SAVE_ADVANTAGE_VALUE;
        (NO_ACTION_FACTOR * self.threat(bearer) - benefit).max(0.0)
    }
}
