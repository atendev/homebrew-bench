//! What a Charmed condition is worth to the planner (ADR 0012).
use super::*;
use crate::encounter::ConditionInstance;

impl<'a> Ctx<'a> {
    /// Whether every Active opponent of `bearer` has charmed it: the recorded sources of its
    /// Charmed conditions, plus `caster`, whose charm is being scored. Reads the conditions itself,
    /// since `engine::charmers` names none for a bearer that can't act.
    pub(super) fn only_charmers_left(&self, bearer: &Combatant, caster: Option<&str>) -> bool {
        !self.opponents(bearer).any(|o| {
            o.end_state == EndState::Active
                && caster != Some(o.id.as_str())
                && !bearer.conditions.iter().any(|c| c.condition == Condition::Charmed && c.source.as_deref() == Some(o.id.as_str()))
        })
    }

    /// Whether `c` can act and has someone it may still act against.
    pub(super) fn fights_on(&self, c: &Combatant) -> bool {
        can_act(c) && !self.controlled(c) && !(c.conditions.iter().any(|i| i.condition == Condition::Charmed) && self.only_charmers_left(c, None))
    }

    /// The share of `bearer`'s threat a charm takes: all of it when `alone`, else half the chance
    /// `survives` that the charm outlasts one damage event, since the ban only moves its attacks.
    pub(super) fn charm_price(alone: bool, survives: f64) -> f64 {
        if alone {
            1.0
        } else {
            condition_factor(Condition::Charmed) * survives
        }
    }

    /// [`Self::charm_price`] of a Charmed instance `bearer` carries.
    pub(super) fn carried_charm_price(&self, bearer: &Combatant, c: &ConditionInstance) -> f64 {
        let survives = self.survives_damage(bearer, c.ends_on_damage, &c.duration, None, c.magic);
        Self::charm_price(self.only_charmers_left(bearer, None), survives)
    }

    /// The factor an escape wins back by ending `c`, read while `bearer` still carries it.
    pub(super) fn escape_factor(&self, bearer: &Combatant, c: &ConditionInstance) -> f64 {
        if c.condition == Condition::Charmed {
            self.carried_charm_price(bearer, c)
        } else {
            condition_factor(c.condition)
        }
    }

    /// The charmers of `bearer` that the ban keeps this use of `effects` away from.
    pub(super) fn barred_charmers<'b>(&self, bearer: &'b Combatant, block: &StatBlock, effects: &[Effect]) -> Vec<&'b str> {
        let charmers = crate::engine::charmers(self.state, bearer);
        if charmers.is_empty() || !crate::engine::charm_harms(self.state.settings.rules_vintage, block, &self.book, effects) {
            return Vec::new();
        }
        charmers
    }
}
