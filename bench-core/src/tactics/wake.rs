//! The wake cost (ADR 0012): the share of a held creature's next turn a plan's damage gives back.
use super::*;
use crate::encounter::ConditionInstance;
use crate::rules_vintage::RulesVintage;

/// One independent way a creature is held: its factor, and the chance it stands before and after the plan.
struct Hold {
    factor: f64,
    before: f64,
    after: f64,
}

/// The expected highest factor among independent holds.
fn expected_factor(holds: &[Hold], standing: impl Fn(&Hold) -> f64) -> f64 {
    let mut none_higher = 1.0;
    let mut total = 0.0;
    for hold in holds {
        let p = standing(hold);
        total += hold.factor * p * none_higher;
        none_higher *= 1.0 - p;
    }
    total
}

impl<'a> Ctx<'a> {
    fn damage_ended(&self, c: &ConditionInstance) -> bool {
        c.ends_on_damage
            || (matches!(c.duration, Duration::UntilSave { on_damage: Some(_), .. }) && self.state.settings.rules_vintage >= RulesVintage::DamageRepeatSaves)
    }

    pub(super) fn holds_damage_ended(&self, target: &Combatant) -> bool {
        target.conditions.iter().any(|c| self.damage_ended(c))
    }

    /// Whether no opponent of `actor` can act against anyone, so a plan's first target is free to wake.
    pub(super) fn only_held_left(&self, actor: &Combatant) -> bool {
        !self.opponents(actor).any(|o| self.fights_on(o))
    }

    /// The control one plan gives back by damaging `target` with `effects`: the drop in the
    /// expected highest factor the target carries, times the threat it has once woken. 0 for a
    /// target the plan drops, which `dropped` says, and inside a `threat` read.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wake_cost(&self, actor: &Combatant, block: &StatBlock, effects: &[Effect], target: &Combatant, footing: Footing, dropped: impl FnOnce() -> bool) -> f64 {
        if self.threat_nesting.get() > 0 || target.end_state != EndState::Active || !self.holds_damage_ended(target) || dropped() {
            return 0.0;
        }
        let mut rolls = Vec::new();
        self.damage_rolls(actor, block, effects, target, footing, 1.0, false, 0, &mut rolls);
        if rolls.is_empty() {
            return 0.0;
        }
        let mut woken = target.clone();
        woken.conditions.retain(|c| !self.damage_ended(c));
        let parts = self.threat_parts_fresh(&woken);
        let share = self.attack_share_of(&woken, parts.likely);
        let factor = |c: &ConditionInstance| self.carried_condition_factor(target, c, share);

        let events = self.damage_events(actor, target);
        let mut groups: Vec<(&ConditionInstance, f64)> = Vec::new();
        let mut holds = Vec::new();
        for c in &target.conditions {
            if !self.damage_ended(c) {
                holds.push(Hold { factor: factor(c), before: 1.0, after: 1.0 });
                continue;
            }
            match groups.iter_mut().find(|(g, _)| g.source == c.source && g.source_ability == c.source_ability) {
                Some(group) if factor(c) > group.1 => *group = (c, factor(c)),
                Some(_) => {}
                None => groups.push((c, factor(c))),
            }
        }
        for (c, factor) in groups {
            let survives = self.survives_damage(target, c.ends_on_damage, &c.duration, None, c.magic);
            let before = (-events * (1.0 - survives)).exp();
            let keep: f64 = rolls.iter().map(|p_land| 1.0 - p_land * (1.0 - survives)).product();
            holds.push(Hold { factor, before, after: before * keep });
        }
        holds.sort_by(|a, b| b.factor.total_cmp(&a.factor));
        let turned = if self.controlled(target) { self.turned_damage(target) } else { 0.0 };
        (expected_factor(&holds, |h| h.before) - expected_factor(&holds, |h| h.after)).max(0.0) * (parts.total + turned)
    }

    /// The chance of each roll in `effects` that damages `target`. `chance` is that of the roll
    /// they sit under; `dealt` says that roll already counts, so damage with no roll of its own
    /// is part of it.
    #[allow(clippy::too_many_arguments)]
    fn damage_rolls(&self, actor: &Combatant, block: &StatBlock, effects: &[Effect], target: &Combatant, footing: Footing, chance: f64, dealt: bool, depth: u8, out: &mut Vec<f64>) {
        let Some(target_block) = self.block(target).filter(|_| depth <= 4) else { return };
        let hurts = |d: &crate::effect::Damage| {
            damage_applies(target, &actor.id, d) && adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier)) > 0.0
        };
        for effect in effects {
            match effect {
                Effect::Attack(attack) => {
                    let p = chance * self.hit_chance(actor, target, target_block, attack, footing).0;
                    let hits = attack.damage.iter().any(hurts);
                    if hits {
                        out.push(p);
                    }
                    self.damage_rolls(actor, block, &attack.on_hit, target, footing, p, hits, depth + 1, out);
                }
                Effect::SavingThrow(save) if !save_skips(save, SaveSource::new(self.state, &actor.id, footing.ability), target, &target_block.creature_type) => {
                    let p_fail = chance * self.failed_save_chance(actor, block, save, target, depth, footing);
                    let hits = save.damage.iter().any(hurts);
                    if hits {
                        out.push(if save.no_damage_on_success { p_fail } else { chance });
                    }
                    self.damage_rolls(actor, block, &save.on_failure, target, footing, p_fail, hits, depth + 1, out);
                }
                Effect::Damage(damage) if !dealt && damage.entries().any(hurts) => out.push(chance),
                Effect::Area(area) => self.damage_rolls(actor, block, std::slice::from_ref(&*area.effect), target, footing, chance, dealt, depth + 1, out),
                Effect::Cast(cast) => {
                    if let Some((fx, _)) = query::bound_cast_effects(block, &self.book, cast) {
                        self.damage_rolls(actor, block, &fx, target, Footing { magic: Magic::Spell, ..footing }, chance, dealt, depth + 1, out);
                    }
                }
                Effect::UseAction(u) => self.action_rolls(actor, block, &u.action_id, target, footing, chance, depth, out),
                Effect::MoveThenAttack(m) => self.action_rolls(actor, block, &m.attack_id, target, footing, chance, depth, out),
                Effect::Multiattack(multiattack) => {
                    let (_, picks) = self.multiattack_value(actor, block, &multiattack.steps, target, depth, footing);
                    self.step_rolls(actor, block, &multiattack.steps, &mut picks.into_iter(), target, footing, chance, depth, out);
                }
                Effect::HitPointBands(bands) => self.damage_rolls(actor, block, bands.applying(target.hp), target, footing, chance, dealt, depth + 1, out),
                Effect::ChooseOne(choice) => {
                    let worth = |effects: &[Effect]| self.landed_value(actor, block, effects, None, target, depth, footing).worth();
                    if let Some(option) = choice.options.iter().max_by(|a, b| worth(&a.effects).total_cmp(&worth(&b.effects))) {
                        self.damage_rolls(actor, block, &option.effects, target, footing, chance, dealt, depth + 1, out);
                    }
                }
                _ => {}
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn action_rolls(&self, actor: &Combatant, block: &StatBlock, action_id: &str, target: &Combatant, footing: Footing, chance: f64, depth: u8, out: &mut Vec<f64>) {
        if let Some(a) = block.actions.iter().find(|a| a.id == action_id) {
            let footing = Footing { ability: Some(&a.id), magic: Magic::of(a), ..footing };
            self.damage_rolls(actor, block, &a.effects, target, footing, chance, false, depth + 1, out);
        }
    }

    /// [`Self::damage_rolls`] over Multiattack steps, taking `picks` in the order `multiattack_value` made them.
    #[allow(clippy::too_many_arguments)]
    fn step_rolls(&self, actor: &Combatant, block: &StatBlock, steps: &[MultiattackStep], picks: &mut std::vec::IntoIter<Vec<usize>>, target: &Combatant, footing: Footing, chance: f64, depth: u8, out: &mut Vec<f64>) {
        let slot = |action_id: &str, cast: Option<&crate::effect::Cast>, count: u32, out: &mut Vec<f64>| {
            if self.step_unseen(actor, block, action_id, cast, target) {
                return;
            }
            for _ in 0..count {
                match cast {
                    Some(c) => self.damage_rolls(actor, block, &[Effect::Cast(c.clone())], target, footing, chance, false, depth + 1, out),
                    None => self.action_rolls(actor, block, action_id, target, footing, chance, depth, out),
                }
            }
        };
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, count, cast } => slot(action_id, cast.as_ref(), *count, out),
                MultiattackStep::Choice { options, .. } => {
                    for i in picks.next().unwrap_or_default() {
                        let o = &options[i];
                        slot(&o.action_id, o.cast.as_ref(), o.count, out);
                    }
                }
                MultiattackStep::Alternatives { sets } => {
                    if let Some(&[i]) = picks.next().as_deref() {
                        self.step_rolls(actor, block, &sets[i], picks, target, footing, chance, depth, out);
                    }
                }
            }
        }
    }
}
