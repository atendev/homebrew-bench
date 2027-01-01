//! What recurring effects are worth: a turn-start modifier's listed effects through the existing
//! valuation, and a grapple's damage each turn.

use super::*;
use crate::effect::{EachTurn, Grapple, TickAt};
use crate::encounter::{ActiveModifier, GrappleMark};

/// What the listed effects are worth: `per_round` happens again at each of the bearer's turn
/// starts, `once` lasts longer than the round and counts one time.
#[derive(Default)]
pub(super) struct TurnStartValue {
    pub per_round: Value,
    pub once: Value,
}

impl<'a> Ctx<'a> {
    /// Damage and control on an `opposed` bearer; healing and helpful modifiers on an ally.
    pub(super) fn turn_start_value(&self, by: Scored, bearer: &Combatant, effects: &[Effect], opposed: bool) -> TurnStartValue {
        let mut out = TurnStartValue::default();
        if let (Some(block), Some(bearer_block)) = (self.block(by.actor), self.block(bearer)) {
            self.one_turn(|| {
                for effect in effects {
                    self.add_turn_start(&mut out, (by, block), (bearer, bearer_block), effect, opposed, 1.0);
                }
            });
        }
        out
    }

    fn add_turn_start(&self, out: &mut TurnStartValue, caster: (Scored, &StatBlock), bearer: (&Combatant, &StatBlock), effect: &Effect, opposed: bool, chance: f64) {
        let (by, block) = caster;
        let footing = Footing { magic: by.magic, ..Footing::default() };
        let value = |e: &Effect| self.effect_value(by.actor, block, e, bearer.0, 1, footing).0;
        let lasting = |duration: &Duration| horizon(duration) > 1;
        match effect {
            Effect::SavingThrow(save) if save_skips(save, SaveSource::new(self.state, &by.actor.id, None), bearer.0, &bearer.1.creature_type) => {}
            Effect::SavingThrow(save) => {
                if opposed {
                    let own = Effect::SavingThrow(crate::effect::SavingThrow { on_failure: vec![], ..save.clone() });
                    out.per_round.add(value(&own).scaled(chance));
                }
                let fail = chance * self.failed_save_chance(by.actor, block, save, bearer.0, 1, footing);
                for e in &save.on_failure {
                    self.add_turn_start(out, caster, bearer, e, opposed, fail);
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
                held.add(self.rider_value(by, std::slice::from_ref(effect), bearer.0, 1, Footing::default()).scaled(chance));
            }
            Effect::ForcedDodge if opposed => out.per_round.control += self.forced_dodge_value(bearer.0) * chance,
            _ => {}
        }
    }

    /// What a grapple's damage each turn is worth on `target`: a tick in round `i` counts the chance
    /// the target has not yet escaped, up to its Hit Points.
    pub(super) fn grapple_ticks_value(&self, actor: &Combatant, target: &Combatant, grapple: &Grapple, each_turn: &EachTurn) -> f64 {
        let (Some(block), Some(escape)) = (self.block(target), grapple.conditions().next().and_then(|c| c.escape)) else { return 0.0 };
        let held = 1.0 - escape_odds(self.state, target, block, &escape).2;
        // At its turn's start the grappler waits a round, so the target gets a turn before the first tick.
        let first_is_safe = each_turn.at != TickAt::SourceTurnStart;
        let ticks = weighted_rounds(self.rounds_left(actor), held, first_is_safe);
        (self.tick_mean(&actor.id, target, each_turn) * ticks).min(hit_points(target))
    }

    /// What escaping a grapple saves `held` over the next two rounds of its damage, weighed as survival.
    pub(super) fn ticks_stopped_by_escape(&self, held: &Combatant, mark: &GrappleMark) -> f64 {
        let (Some(each_turn), Some(source)) = (&mark.each_turn, self.combatant(&mark.source)) else { return 0.0 };
        let stopped = self.tick_mean(&source.id, held, each_turn) * self.rounds_left(source).min(2.0);
        self.constants.weights.value(0.0, 0.0, stopped.min(hit_points(held)))
    }

    fn tick_mean(&self, source: &str, held: &Combatant, each_turn: &EachTurn) -> f64 {
        let Some(block) = self.block(held) else { return 0.0 };
        each_turn
            .damage
            .iter()
            .filter(|d| damage_applies(held, source, d))
            .map(|d| adjust_damage_mean(block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier)))
            .sum::<f64>()
            .max(0.0)
    }

    /// What ending `held` saves its `bearer`: its turn-start effects over the firings due in the
    /// next two rounds, each weighted by the chance the source still concentrates, up to the
    /// bearer's Hit Points, weighed as survival.
    pub(super) fn stopped_by_escape(&self, bearer: &Combatant, held: &ActiveModifier) -> f64 {
        let Some(source) = held.source.as_deref().and_then(|id| self.combatant(id)) else { return 0.0 };
        if held.target == ModifierTarget::SourceTurnStart && source.end_state != EndState::Active {
            return 0.0;
        }
        let due = firing_span(&held.remaining, false);
        if due == 0 {
            return 0.0;
        }
        let by = Scored { actor: source, magic: held.magic };
        let worth = self.turn_start_value(by, bearer, &held.on_turn_start, source.side_id != bearer.side_id);
        let keep = if held.remaining.held_by_concentration() { self.concentration_keep(source) } else { 1.0 };
        let h = f64::from(due).min(self.rounds_left(source));
        let stopped = worth.per_round.worth() * weighted_rounds(h, keep, false) + worth.once.worth() * keep;
        self.constants.weights.value(0.0, 0.0, stopped.min(hit_points(bearer)))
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
