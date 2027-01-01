use crate::engine::SaveStakes;
use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn step_out_penalty(&self, mover: &Combatant, reactors: &[&Combatant]) -> f64 {
        self.nested(|| {
            reactors
                .iter()
                .filter(|r| query::opportunity_eligible(self.state, &r.id, &mover.id))
                .filter_map(|r| self.opportunity_decision(r, mover).taken())
                .sum()
        })
    }

    pub(super) fn opportunity_decision(&self, reactor: &Combatant, mover: &Combatant) -> OpportunityDecision {
        // Neither side of a control swings at the bearer, and it swings at nobody off its turn (ADR 0038).
        let pick = if self.controlled(reactor) || self.controlled(mover) { None } else { self.opportunity_value(reactor, mover) };
        let reserve = self.reaction_reserve(reactor);
        OpportunityDecision { pick, reserve }
    }

    pub(super) fn opportunity_value(&self, reactor: &Combatant, mover: &Combatant) -> Option<OpportunityPick> {
        self.nested(|| {
            let block = self.block(reactor)?;
            let mut best: Option<(f64, usize, &AbilityEntry)> = None;
            let mut best_drops = false;
            for attack in query::opportunity_attack_candidates(block) {
                let value = self.ability_value(reactor, block, attack, mover, 0, Footing::default()).0;
                let damage = value.total_damage();
                let order = block.actions.iter().position(|a| a.id == attack.id).unwrap_or(usize::MAX);
                let better = best.map_or(true, |(d, o, _)| damage > d + 1e-9 || ((damage - d).abs() <= 1e-9 && order < o));
                if better {
                    best = Some((damage, order, attack));
                    best_drops = drops(value, mover);
                }
            }
            let (damage, _, attack) = best?;
            let drops = best_drops && self.state.ward_on(&mover.id).is_none();
            let value = damage.min(hit_points(mover)) + if drops { self.threat(mover) } else { 0.0 };
            Some(OpportunityPick { attack_id: attack.id.clone(), value, drops })
        })
    }

    pub(super) fn reaction_reserve(&self, reactor: &Combatant) -> f64 {
        self.nested(|| {
            let Some(block) = self.block(reactor) else { return 0.0 };
            block
                .reactions
                .iter()
                .filter_map(|r| match r.trigger {
                    Some(ReactionTrigger::HitByAttackRoll { attack }) => Some((r, attack)),
                    _ => None,
                })
                .filter(|(r, _)| query::ability_ready(self.state, &reactor.id, r))
                .map(|(r, filter)| {
                    let n = ac_bonus(block, &self.book, r);
                    if n <= 0 {
                        return 0.0;
                    }
                    let (d, h) = self.incoming_rolls(reactor, Rolls::Attacks(filter));
                    (AC_POINT_VALUE * f64::from(n) * d).min(h)
                })
                .fold(0.0, f64::max)
        })
    }

    /// Expected damage `reactor`'s opponents deal it through the rolls `kind` selects, each
    /// opponent using its best ready action for them, and the largest average attack hit among them.
    pub(super) fn incoming_rolls(&self, reactor: &Combatant, kind: Rolls) -> (f64, f64) {
        let mut expected = 0.0;
        let mut largest: f64 = 0.0;
        for foe in self.opponents(reactor).filter(|o| can_act(o)) {
            let best = self.foe_rolls(foe, reactor, kind);
            expected += best.0;
            largest = largest.max(best.1);
        }
        (expected, largest)
    }

    /// The expected damage `foe`'s best ready action for them deals `reactor` through the rolls
    /// `kind` selects, and that action's largest average attack hit.
    pub(super) fn foe_rolls(&self, foe: &Combatant, reactor: &Combatant, kind: Rolls) -> (f64, f64) {
        self.foe_rolls_with(foe, reactor, kind, false)
    }

    /// [`Self::foe_rolls`], its attack rolls granted one more Advantage source when asked.
    pub(super) fn foe_rolls_with(&self, foe: &Combatant, reactor: &Combatant, kind: Rolls, granted_advantage: bool) -> (f64, f64) {
        let Some(block) = self.block(foe) else { return (0.0, 0.0) };
        let outer = self.reading_rolls.replace(true);
        let best = block
            .actions
            .iter()
            .filter(|a| !a.effects.is_empty() && query::ability_ready(self.state, &foe.id, a) && !self.unseen(foe, block, a, [reactor.id.as_str()]))
            .map(|a| self.roll_value(foe, block, &a.effects, reactor, kind, 0, Footing { granted_advantage, ..Footing::of(a) }))
            .fold((0.0, 0.0), |b, v| if v.0 > b.0 + 1e-9 { v } else { b });
        self.reading_rolls.set(outer);
        best
    }

    pub(super) fn roll_value(&self, actor: &Combatant, block: &StatBlock, effects: &[Effect], target: &Combatant, kind: Rolls, depth: u8, footing: Footing) -> (f64, f64) {
        if depth > 4 {
            return (0.0, 0.0);
        }
        let nested = |id: &str| {
            block
                .actions
                .iter()
                .find(|a| a.id == id)
                .map_or((0.0, 0.0), |a| self.roll_value(actor, block, &a.effects, target, kind, depth + 1, Footing { granted_advantage: footing.granted_advantage, ..Footing::of(a) }))
        };
        let mut total = (0.0, 0.0f64);
        let mut add = |v: (f64, f64), count: f64| {
            total.0 += v.0 * count;
            total.1 = total.1.max(v.1);
        };
        for effect in effects {
            match effect {
                Effect::Attack(a) if matches!(kind, Rolls::Attacks(filter) if filter.matches(a)) => {
                    let expected = self.effect_value(actor, block, effect, target, depth, footing).0.total_damage();
                    add((expected, self.hit_average(actor, a, target)), 1.0);
                }
                Effect::Attack(a) if matches!(kind, Rolls::Rider { filter, by_spell, .. } if filter.matches_roll(a, by_spell, a.reach.is_some())) => {
                    let (Rolls::Rider { average, .. }, Some(target_block)) = (kind, self.block(target)) else { continue };
                    let (p_hit, p_crit) = self.hit_chance(actor, target, target_block, a, footing);
                    add(((p_hit + p_crit) * average, 0.0), 1.0);
                }
                Effect::SavingThrow(save) if matches!(kind, Rolls::Saves(ability) if ability.map_or(true, |a| a == save.ability)) => {
                    add((self.effect_value(actor, block, effect, target, depth, footing).0.total_damage(), 0.0), 1.0);
                }
                Effect::Area(area) if matches!(kind, Rolls::Saves(_) | Rolls::AreaSaves) => {
                    let inner = if matches!(kind, Rolls::AreaSaves) { Rolls::Saves(None) } else { kind };
                    add(self.roll_value(actor, block, std::slice::from_ref(&*area.effect), target, inner, depth + 1, footing), 1.0);
                }
                Effect::UseAction(u) => add(nested(&u.action_id), 1.0),
                Effect::MoveThenAttack(m) => add(nested(&m.attack_id), 1.0),
                Effect::Cast(c) => {
                    if let Some((fx, _)) = query::bound_cast_effects(block, &self.book, c) {
                        if let Rolls::SpellDamage { average } = kind {
                            add((average * self.spell_damage_chance(actor, &fx, target), 0.0), 1.0);
                            continue;
                        }
                        let inside = match kind {
                            Rolls::Rider { filter, average, .. } => Rolls::Rider { filter, average, by_spell: true },
                            other => other,
                        };
                        add(self.roll_value(actor, block, &fx, target, inside, depth + 1, Footing { magic: Magic::Spell, ..footing }), 1.0);
                    }
                }
                Effect::Multiattack(m) => {
                    for step in &m.steps {
                        add(self.multiattack_step_rolls(actor, block, step, target, kind, depth + 1, footing), 1.0);
                    }
                }
                _ => {}
            }
        }
        total
    }

    pub(super) fn multiattack_step_rolls(&self, actor: &Combatant, block: &StatBlock, step: &MultiattackStep, target: &Combatant, kind: Rolls, depth: u8, footing: Footing) -> (f64, f64) {
        let slot = |action_id: &str, cast: Option<&crate::effect::Cast>| match cast {
            _ if self.step_unseen(actor, block, action_id, cast, target) => (0.0, 0.0),
            Some(c) => self.roll_value(actor, block, &[Effect::Cast(c.clone())], target, kind, depth, footing),
            None => self.roll_value(actor, block, &[Effect::UseAction(crate::effect::UseAction { action_id: action_id.into() })], target, kind, depth, footing),
        };
        match step {
            MultiattackStep::Action { action_id, count, cast } => {
                let v = slot(action_id, cast.as_ref());
                (v.0 * f64::from(*count), v.1)
            }
            MultiattackStep::Choice { options, pick } => {
                let mut scored: Vec<(usize, (f64, f64))> = options
                    .iter()
                    .enumerate()
                    .map(|(i, o)| {
                        let v = slot(&o.action_id, o.cast.as_ref());
                        (i, (v.0 * f64::from(o.count), v.1))
                    })
                    .collect();
                scored.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0).then(a.0.cmp(&b.0)));
                scored.into_iter().take(*pick as usize).fold((0.0, 0.0), |acc, (_, v)| (acc.0 + v.0, acc.1.max(v.1)))
            }
            MultiattackStep::Alternatives { sets } => self
                .pickable_sets(actor, block, sets, target)
                .into_iter()
                .map(|i| {
                    sets[i]
                        .iter()
                        .map(|s| self.multiattack_step_rolls(actor, block, s, target, kind, depth + 1, footing))
                        .fold((0.0, 0.0), |acc, v| (acc.0 + v.0, f64::max(acc.1, v.1)))
                })
                .fold((0.0, 0.0), |b, v| if v.0 > b.0 + 1e-9 { v } else { b }),
        }
    }

    /// The chance one cast of `effects` deals `target` damage above 0 without an attack roll:
    /// 1 when a passed save still deals some.
    pub(super) fn spell_damage_chance(&self, actor: &Combatant, effects: &[Effect], target: &Combatant) -> f64 {
        let Some(target_block) = self.block(target) else { return 0.0 };
        let dealt = |d: &crate::effect::Damage| {
            damage_applies(target, &actor.id, d) && adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier)) > 0.0
        };
        let none = effects.iter().fold(1.0, |none, effect| {
            let chance = match effect {
                Effect::Damage(damage) => f64::from(u8::from(damage.entries().any(dealt))),
                Effect::SavingThrow(save) if !save_skips(save, SaveSource::new(self.state, &actor.id, None), target, &target_block.creature_type) => {
                    let Some(block) = self.block(actor) else { return none };
                    let footing = Footing { magic: Magic::Spell, ..Footing::default() };
                    let p_fail = self.failed_save_chance(actor, block, save, target, 1, footing);
                    let own = save.damage.iter().any(dealt);
                    if own && !save.no_damage_on_success {
                        1.0
                    } else if own {
                        p_fail
                    } else {
                        p_fail * self.spell_damage_chance(actor, &save.on_failure, target)
                    }
                }
                Effect::Area(area) => self.spell_damage_chance(actor, std::slice::from_ref(&*area.effect), target),
                _ => 0.0,
            };
            none * (1.0 - chance)
        });
        1.0 - none
    }

    pub(super) fn hit_average(&self, actor: &Combatant, attack: &crate::effect::Attack, target: &Combatant) -> f64 {
        let Some(target_block) = self.block(target) else { return 0.0 };
        attack
            .damage
            .iter()
            .filter(|d| damage_applies(target, &actor.id, d))
            .map(|d| adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier)))
            .sum()
    }

    pub(super) fn decide_hit(&self, window: &ReactionWindow, total: i32, ac: i32, critical: bool) -> (ReactionAnswer, String) {
        let reactor = &window.reactor_id;
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor}: holds its reaction ({why})"));
        let Some(block) = self.combatant(reactor).and_then(|c| self.block(c)) else { return hold("no stat block".into()) };
        let offered: Vec<(usize, &AbilityEntry, i32)> = window
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| block.reactions.iter().find(|r| r.id == o.id).map(|r| (i, r, ac_bonus(block, &self.book, r))))
            .collect();
        if critical {
            return hold(format!("{total} is a critical hit, which no reaction turns into a miss"));
        }
        let cheapest = offered
            .iter()
            .filter(|(_, _, n)| *n > 0 && total < ac + n)
            .min_by_key(|(i, r, _)| (u8::from(is_limited(block, &self.book, r)), slot_level(block, &self.book, r), *i));
        if let Some((_, r, n)) = cheapest {
            return (ReactionAnswer::Take(r.id.clone()), format!("{reactor}: {} ({total} vs AC {ac}+{n} turns the hit into a miss)", r.name));
        }
        match offered.iter().map(|(_, _, n)| *n).max().filter(|n| *n > 0) {
            Some(n) => hold(format!("{total} vs AC {ac}+{n} still hits")),
            None => hold("no reaction offered raises AC".into()),
        }
    }

    pub(super) fn decide_opportunity(&self, window: &ReactionWindow, mover_id: &str) -> (ReactionAnswer, String) {
        let reactor_id = &window.reactor_id;
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor_id}: holds its reaction against {mover_id} ({why})"));
        let (Some(reactor), Some(mover)) = (self.combatant(reactor_id), self.combatant(mover_id)) else {
            return hold("no such combatant".into());
        };
        if self.controlled(mover) {
            return hold("it is controlled".into());
        }
        let decision = self.opportunity_decision(reactor, mover);
        let Some(pick) = decision.pick.as_ref().filter(|p| window.option(&p.attack_id).is_some()) else {
            return hold("no at-will melee attack".into());
        };
        let drops = if pick.drops { ", likely drops it" } else { "" };
        if decision.taken().is_some() {
            let line = format!(
                "{reactor_id}: Opportunity Attack on {mover_id} ({}, expected {:.1} > reserve {:.1}{drops})",
                pick.attack_id, pick.value, decision.reserve
            );
            return (ReactionAnswer::Take(pick.attack_id.clone()), line);
        }
        hold(format!("{}, expected {:.1} <= reserve {:.1}{drops}", pick.attack_id, pick.value, decision.reserve))
    }

    /// ADR 0019: counter when the chance the counter lands times the cast's value beats the
    /// reaction reserve plus the counter's resource cost, and never a cast worth nothing. The
    /// costs are not weighted: the reaction and the use are spent whether or not it lands. The
    /// cheapest offered reaction is used.
    pub(super) fn decide_counter(&self, window: &ReactionWindow, caster_id: &str, spell_id: &str, level: u8, target_ids: &[String], origin: Option<&str>) -> (ReactionAnswer, String) {
        let reactor_id = &window.reactor_id;
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor_id}: holds its reaction against {caster_id}'s {spell_id} ({why})"));
        let (Some(reactor), Some(caster)) = (self.combatant(reactor_id), self.combatant(caster_id)) else {
            return hold("no such combatant".into());
        };
        let Some(block) = self.block(reactor) else { return hold("no stat block".into()) };
        let offered: Vec<(usize, &AbilityEntry)> = window
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| block.reactions.iter().find(|r| r.id == o.id).map(|r| (i, r)))
            .collect();
        if offered.is_empty() {
            return hold("no reaction offered".into());
        }
        let legal: Vec<(usize, &AbilityEntry)> =
            offered.into_iter().filter(|(_, r)| query::reaction_refusal(self.state, reactor_id, r, std::slice::from_ref(&caster.id)).is_ok()).collect();
        if legal.is_empty() {
            return hold("no offered reaction the engine would resolve".into());
        }
        let (value, redo) = self.cast_value(caster, spell_id, level, target_ids, origin);
        let riders: Vec<(usize, &AbilityEntry, f64)> = legal.into_iter().map(|(i, r)| (i, r, self.reaction_effects_value(reactor, block, r, caster))).collect();
        if value <= 0.0 && riders.iter().all(|(_, _, e)| *e <= 0.0) {
            return hold("no damage, healing, control or buff to deny".into());
        }
        let spell_id = &format!("{spell_id}{}", if redo { " revive 1 round" } else { "" });
        let hold = |why: String| (ReactionAnswer::Pass, format!("{reactor_id}: holds its reaction against {caster_id}'s {spell_id} ({why})"));
        let reserve = self.reaction_reserve(reactor);
        let priced = riders.into_iter().map(|(i, r, effects)| {
            let cost = if is_limited(block, &self.book, r) { self.constants.weights.resource_cost } else { 0.0 };
            let use_cost = if self.counter_spends_scarce_use(reactor, caster, block, r) { reserve } else { 0.0 };
            let mut chance = self.counter_chance(block, r, caster);
            let left = query::resistance_uses_left(self.state, &caster.id);
            if left > 0 && value >= resist::resistance_threshold(caster, left) {
                chance /= f64::from(left + 1);
            }
            let expected = chance * value.max(0.0) + effects;
            let key = (u8::from(is_limited(block, &self.book, r)), slot_level(block, &self.book, r), i);
            (r, expected, chance, effects, use_cost, cost, key)
        });
        let net = |(_, expected, _, _, use_cost, cost, _): &(&AbilityEntry, f64, f64, f64, f64, f64, (u8, u8, usize))| expected - (reserve + use_cost + cost);
        let best = priced.reduce(|a, b| match net(&b).total_cmp(&net(&a)) {
            std::cmp::Ordering::Greater => b,
            std::cmp::Ordering::Equal if b.6 < a.6 => b,
            _ => a,
        });
        let Some((pick, expected, chance, effects, use_cost, cost, _)) = best else { return hold("no reaction offered".into()) };
        let terms = format!("expected {expected:.1} = {value:.1} × {chance:.2} + effects {effects:.1}");
        if expected > reserve + use_cost + cost {
            let line = format!("{reactor_id}: {} on {caster_id}'s {spell_id} ({terms} > reserve {reserve:.1} + use {use_cost:.1} + cost {cost:.1})", pick.name);
            return (ReactionAnswer::Take(pick.id.clone()), line);
        }
        hold(format!("{terms} <= reserve {reserve:.1} + use {use_cost:.1} + cost {cost:.1}"))
    }

    /// Policy v10 (ADR 0019): what the effects of a spell-cast reaction other than its counter
    /// are worth, scored as the engine resolves them. `spell_cast_countered` hands the reaction
    /// the casting enemy as its one target, so damage, conditions, saves, forced moves and
    /// attacks land on the caster, a heal lands on the caster too and counts against the
    /// reactor, and a modifier lands on whoever its bearer names. A `cast` scores the bound
    /// spell's effects as `counter_chance` binds them. No new constant: the planner's own
    /// `effect_value` and weights.
    pub(super) fn reaction_effects_value(&self, reactor: &Combatant, block: &StatBlock, reaction: &AbilityEntry, caster: &Combatant) -> f64 {
        let w = &self.constants.weights;
        let target_ids = std::slice::from_ref(&caster.id);
        let mut flat = Vec::new();
        let mut value = Value::default();
        for effect in &reaction.effects {
            match effect {
                Effect::CounterSpell(_) => {}
                Effect::Cast(cast) => {
                    value.add(self.delayed_value(reactor, block, cast, caster, 0, Footing::default()));
                    flat.extend(query::bound_cast_effects(block, &self.book, cast).map(|(effects, _)| effects).unwrap_or_default().into_iter().filter(|e| !matches!(e, Effect::CounterSpell(_))));
                }
                other => flat.push(other.clone()),
            }
        }
        for effect in &flat {
            value.add(self.effect_value(reactor, block, effect, caster, 0, Footing::of(reaction)).0);
        }
        let healed = value.heal.min(f64::from(caster.max_hp - caster.hp).max(0.0));
        w.expected_damage * value.total_damage().min(hit_points(caster)) + w.control * value.control + w.survival * value.survival - w.survival * healed
            + self.cast_buff_value(reactor, block, &flat, target_ids)
    }

    /// Policy v9 (ADR 0019): whether taking `counter` spends a use from a per-day pool it shares
    /// with a reserve-priced reaction, such as Shield, while the pool would then hold fewer uses
    /// than the fight has rounds left. The shorter of the reactor's and the caster's rounds left
    /// counts, since the fight ends when either side falls. A counter-only pool, an unlimited
    /// counter and a pool that stays full enough are not charged.
    pub(super) fn counter_spends_scarce_use(&self, reactor: &Combatant, caster: &Combatant, block: &StatBlock, counter: &AbilityEntry) -> bool {
        let Some((group, left)) = query::per_day_group_left(self.state, &reactor.id, counter) else { return false };
        let shares_with_reserve = block.reactions.iter().filter(|r| r.id != counter.id).any(|r| {
            matches!(r.usage.as_ref(), Some(Usage::PerDay { group: Some(g), .. }) if *g == group)
                && matches!(r.trigger, Some(ReactionTrigger::HitByAttackRoll { .. }))
                && ac_bonus(block, &self.book, r) > 0
        });
        if !shares_with_reserve {
            return false;
        }
        let rounds = self.rounds_left(reactor).min(self.rounds_left(caster));
        f64::from(left - 1) < rounds
    }

    /// The chance `counter` stops `caster`'s spell: the caster fails the Constitution save at
    /// the DC the engine will roll, which a `counter_spell` effect with no DC of its own takes
    /// from the reactor's spell save DC. A reaction that counters nothing never lands.
    pub(super) fn counter_chance(&self, block: &StatBlock, counter: &AbilityEntry, caster: &Combatant) -> f64 {
        let stays: f64 = counter
            .effects
            .iter()
            .flat_map(|effect| match effect {
                Effect::Cast(cast) => query::bound_cast_effects(block, &self.book, cast).map(|(effects, _)| effects).unwrap_or_default(),
                other => vec![other.clone()],
            })
            .filter_map(|effect| match effect {
                Effect::CounterSpell(c) => Some(self.save_success(caster, crate::stat_block::Ability::Con, c.dc, Magic::Spell)),
                _ => None,
            })
            .product();
        1.0 - stays
    }

    /// The damage, healing, control and buffs a held cast would deliver, scored as the caster's
    /// own plans are: damage stops at a target's hit points, healing at its missing hit points,
    /// and a heal on a downed target is worth what reviving it is, except that a counter stops
    /// no more than one round of it when the caster can redo the cast (policy v9, ADR 0019): the
    /// ability that made the cast, `origin`, is still ready. The flag says that rule applied.
    pub(super) fn cast_value(&self, caster: &Combatant, spell_id: &str, level: u8, target_ids: &[String], origin: Option<&str>) -> (f64, bool) {
        let Some(block) = self.block(caster) else { return (0.0, false) };
        let cast = crate::effect::Cast { spell_id: spell_id.to_string(), slot_level: Some(level), upcast: false };
        let Some((effects, _)) = query::bound_cast_effects(block, &self.book, &cast) else { return (0.0, false) };
        let w = &self.constants.weights;
        let can_redo = origin
            .and_then(|id| block.actions.iter().chain(&block.bonus_actions).chain(&block.reactions).find(|a| a.id == id))
            .is_some_and(|ability| query::ability_ready(self.state, &caster.id, ability));
        let mut redone = false;
        let delivered: f64 = target_ids
            .iter()
            .filter_map(|id| self.combatant(id))
            .map(|target| {
                let mut value = Value::default();
                for effect in &effects {
                    value.add(self.effect_value(caster, block, effect, target, 0, Footing { magic: Magic::Spell, ..Footing::default() }).0);
                }
                value.add(self.delayed_value(caster, block, &cast, target, 0, Footing::default()));
                let downed = matches!(target.end_state, EndState::Unconscious | EndState::Stable);
                let healing = match value.heal > 0.0 {
                    true if downed && can_redo => {
                        redone = true;
                        self.revived_threat(target)
                    }
                    true if downed => 2.0 * self.revived_threat(target),
                    true => value.heal.min(f64::from(target.max_hp - target.hp)),
                    false => 0.0,
                };
                w.expected_damage * value.total_damage().min(hit_points(target)) + w.control * value.control + w.survival * healing
            })
            .sum();
        (delivered + self.cast_buff_value(caster, block, &effects, target_ids), redone)
    }

    /// What a held cast's timed modifiers are worth as the caster's own planner values them (ADR
    /// 0019). A cast of nothing but modifiers counts the target-borne ones on each standing target
    /// and the caster-borne ones once; any other counts only the caster-borne ones. A cast the
    /// planner scores as a heal or an area counts none.
    pub(super) fn cast_buff_value(&self, caster: &Combatant, block: &StatBlock, effects: &[Effect], target_ids: &[String]) -> f64 {
        if self.heals(block, effects) || area_of(block, &self.book, effects).is_some() {
            return 0.0;
        }
        let (modifiers, only_modifiers) = top_modifiers(block, &self.book, effects);
        let outlook = BuffOutlook::new(Scored { actor: caster, magic: Magic::Spell });
        let borne_by = |bearer: ModifierBearer| modifiers.iter().filter(move |m| m.bearer == bearer);
        let mut value = self.bearer_value(&outlook, caster, borne_by(ModifierBearer::Actor));
        if only_modifiers {
            let targets = target_ids
                .iter()
                .enumerate()
                .filter(|(i, id)| !target_ids[..*i].contains(id))
                .filter_map(|(_, id)| self.combatant(id))
                .filter(|target| target.end_state == EndState::Active);
            for target in targets {
                value.add(&self.bearer_value(&outlook, target, borne_by(ModifierBearer::Target)));
            }
        }
        self.buff_score(&value)
    }
}

impl query::ReactionDecider for PolicyConstants {
    fn decide(&mut self, state: &EncounterState, window: &ReactionWindow) -> query::Decision {
        let (answer, reason) = decide_reaction(state, window, self);
        query::Decision::Answer { answer, reason: Some(reason) }
    }

    fn decide_resistance(&mut self, state: &EncounterState, window: &ReactionWindow, stakes: &SaveStakes) -> query::Decision {
        let WindowTrigger::FailedSave { source_id, .. } = &window.trigger else { unreachable!("only a failed save has stakes") };
        let (answer, reason) = Ctx::new(state, self, None).decide_resistance(window, source_id, stakes);
        query::Decision::Answer { answer, reason: Some(reason) }
    }

    fn boxed_clone(&self) -> Box<dyn query::ReactionDecider> {
        Box::new(self.clone())
    }
}
