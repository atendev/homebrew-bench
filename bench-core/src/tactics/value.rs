use super::*;
use crate::rules_vintage::RulesVintage;

impl<'a> Ctx<'a> {
    pub(super) fn ability_value(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let footing = Footing { ability: Some(&ability.id), magic: Magic::of(ability), ..footing };
        // Only a use of its own: a Multiattack step is read through at a greater depth.
        if depth == 0 && self.unseen(actor, block, ability, [target.id.as_str()]) {
            return Default::default();
        }
        let mut total = Value::default();
        let mut picks = Vec::new();
        for effect in &ability.effects {
            let (v, p) = self.effect_value(actor, block, effect, target, depth, footing);
            total.add(v);
            picks.extend(p);
        }
        (total, picks)
    }

    pub(super) fn action_value(&self, actor: &Combatant, block: &StatBlock, action_id: &str, target: &Combatant, depth: u8, footing: Footing) -> Value {
        if depth > 4 {
            return Value::default();
        }
        block
            .actions
            .iter()
            .find(|a| a.id == action_id)
            .map(|a| self.ability_value(actor, block, a, target, depth + 1, footing).0)
            .unwrap_or_default()
    }

    /// A save's value when `target` succeeds on it with chance `p_success`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn save_value(&self, actor: &Combatant, block: &StatBlock, save: &crate::effect::SavingThrow, target: &Combatant, target_block: &StatBlock, depth: u8, footing: Footing, p_success: f64) -> Value {
        let p_fail = 1.0 - p_success;
        let dmg: f64 = save
            .damage
            .iter()
            .filter(|d| damage_applies(target, &actor.id, d))
            .map(|d| adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier)))
            .sum();
        let on_success = if save.no_damage_on_success { 0.0 } else if save.half_on_success { 0.5 } else { 1.0 };
        let mut v = Value { damage: dmg * (p_fail + p_success * on_success), ..Default::default() };
        v.add(self.landed_value(actor, block, &save.on_failure, Some(save.dc), target, depth + 1, footing).scaled(p_fail));
        v.add(self.rider_value(footing.by(actor), &save.on_failure, target, depth + 1, footing).scaled(p_fail));
        v.later += self.repeat_damage_value(footing.by(actor), target, target_block, save) * p_fail;
        v.add(self.save_count_value(actor, block, target, save, depth, footing).scaled(p_fail));
        v
    }

    pub(super) fn effect_value(&self, actor: &Combatant, block: &StatBlock, effect: &Effect, target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let Some(target_block) = self.block(target) else { return (Value::default(), vec![]) };
        let value = match effect {
            Effect::Attack(attack) => {
                let (p_hit, p_crit) = self.hit_chance(actor, target, target_block, attack, footing);
                let mut dmg = 0.0;
                let mut crit_dice = 0.0;
                for d in attack.damage.iter().filter(|d| damage_applies(target, &actor.id, d)) {
                    dmg += adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier));
                    crit_dice += adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice));
                }
                let mut v = Value { damage: p_hit * dmg + p_crit * crit_dice, ..Default::default() };
                // A later attack roll of the same cast can carry an on-hit mark (ADR 0012).
                let on_hit = Footing { through_hit: true, ..footing };
                v.add(self.landed_value(actor, block, &attack.on_hit, None, target, depth + 1, on_hit).scaled(p_hit));
                v.add(self.rider_value(footing.by(actor), &attack.on_hit, target, depth + 1, on_hit).scaled(p_hit));
                v
            }
            Effect::SavingThrow(save) if save_skips(save, SaveSource::new(self.state, &actor.id, footing.ability), target, &target_block.creature_type) => Value::default(),
            Effect::SavingThrow(save) => {
                let p_success = self.first_save_success(actor, save, target, footing.magic);
                self.credited_save_value(actor, block, save, target, target_block, depth, footing, p_success)
            }
            Effect::Damage(d) => {
                let amount = d
                    .entries()
                    .filter(|entry| damage_applies(target, &actor.id, entry))
                    .map(|entry| adjust_damage_mean(target_block, entry.damage_type, dice_mean(&entry.dice) + f64::from(entry.modifier)))
                    .sum();
                Value { damage: amount, ..Default::default() }
            }
            Effect::Condition(c) => self.condition_value(footing.by(actor), c, None, target, depth),
            Effect::Heal(h) => Value { heal: h.dice.as_deref().map_or(0.0, dice_mean) + f64::from(h.modifier), ..Default::default() },
            Effect::MoveThenAttack(m) => self.action_value(actor, block, &m.attack_id, target, depth, footing),
            Effect::UseAction(u) => self.action_value(actor, block, &u.action_id, target, depth, footing),
            Effect::Cast(cast) => match query::bound_cast_effects(block, &self.book, cast) {
                Some((effects, _)) if depth < 4 => {
                    let footing = Footing { magic: Magic::Spell, ..footing };
                    let mut v = self.delayed_value(actor, block, cast, target, depth + 1, footing);
                    for e in &effects {
                        v.add(self.effect_value(actor, block, e, target, depth + 1, footing).0);
                    }
                    v
                }
                _ => Value::default(),
            },
            Effect::Area(area) => self.effect_value(actor, block, &area.effect, target, depth + 1, footing).0,
            // A zone cast is planned by `zone_plan`; read inside another effect it is no value.
            Effect::Zone(_) => Value::default(),
            Effect::HitPointBands(_) | Effect::ChooseOne(_) | Effect::Grapple(_) => self.landed_value(actor, block, std::slice::from_ref(effect), None, target, depth, footing),
            Effect::Dies if self.state.ward_on(&target.id).is_some() => Value::default(),
            Effect::Dies => removal_value(target),
            Effect::Vanishes(vanishes) if vanishes.reaches(&target_block.creature_type) => removal_value(target),
            Effect::Vanishes(_) => Value::default(),
            Effect::DropToZero if target.end_state != EndState::Active => Value::default(),
            Effect::DropToZero if self.state.ward_on(&target.id).is_some() => Value { damage: f64::from((target.hp - 1).max(0)), ..Default::default() },
            Effect::DropToZero => Value { damage: f64::from(target.hp + target.temp_hp), ..Default::default() },
            Effect::Multiattack(multi) => return self.multiattack_value(actor, block, &multi.steps, target, depth, footing),
            Effect::ForcedMove(m) => {
                let factor = if depth > 3 { 0.0 } else { self.forced_move_factor(target, target_block, m) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::Teleport(teleport) if query::teleport_blocked(self.state, actor, teleport).is_some() => Value::default(),
            Effect::Teleport(teleport) if teleport.subject == TeleportSubject::Actor => Value { survival: self.teleport_value(actor, footing), ..Default::default() },
            Effect::Teleport(_) => {
                let factor = if depth > 3 { 0.0 } else { self.target_teleport_factor(target, target_block) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::ForcedDodge | Effect::TempHp(_) | Effect::TimedModifier(_) | Effect::RollModifier(_) | Effect::MagicResistance(_) | Effect::LegendaryResistance(_) | Effect::NoProvoke | Effect::SeeInvisible | Effect::Disengage | Effect::CounterSpell(_) | Effect::BreakConcentration | Effect::Summon(_) => Value::default(),
        };
        (value, vec![])
    }

    /// What a failed save's `repeat_damage` adds if the target fails: its average damage times
    /// `Σ_{k=1..H} p^k` over the buff horizon `H`, `p` being the chance a repeat save fails and, for a
    /// concentration-tied repeat save, the actor keeps concentration (ADR 0032). 0 without `repeat_saves`.
    pub(super) fn repeat_damage_value(&self, by: Scored, target: &Combatant, target_block: &StatBlock, save: &crate::effect::SavingThrow) -> f64 {
        if self.state.settings.rules_vintage < RulesVintage::RepeatSaves || save.repeat_damage.is_empty() {
            return 0.0;
        }
        let each: f64 = save
            .repeat_damage
            .iter()
            .filter(|d| damage_applies(target, &by.actor.id, d))
            .map(|d| adjust_damage_mean(target_block, d.damage_type, dice_mean(&d.dice) + f64::from(d.modifier)))
            .sum();
        let ability = save.repeat_group().map_or(save.ability, |(ability, _)| ability);
        let tied = save.on_failure.iter().any(|e| {
            let duration = match e {
                Effect::Condition(c) => &c.duration,
                Effect::TimedModifier(m) => &m.duration,
                _ => return false,
            };
            matches!(duration, Duration::UntilSave { concentration: true, .. })
        });
        let keep = if tied { self.concentration_keep(by.actor) } else { 1.0 };
        let p = (1.0 - self.save_success(target, ability, save.dc, by.magic)) * keep;
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(by.actor));
        each * weighted_rounds(h, p, false)
    }

    /// What a failed save's `save_count` changes in the value of the repeat-save group the save already
    /// counted (ADR 0005), as a difference to add. A walk over the tally states (successes, failures) for
    /// the rounds a condition counts over gives, per round `r` and after the `r - 1` repeat saves before it,
    /// the chance the group has converted (`c_r`) and the chance it has ended on its successes (`e_r`). The
    /// value is the sum over the rounds of
    /// `held × (1 - c_r - e_r) + rest × e_r + converted × c_r`, each list valued for round `r` alone
    /// ([`Turns`]), less the whole `held` already counted: `held` values
    /// the whole `on_failure` list, `rest` the list without the group, `converted` the rest with the count's
    /// conditions, so conditions of one roll are never summed (ADR 0012). A group tied to
    /// concentration is weighed by the chance the actor still concentrates; converted conditions that last
    /// for concentration stay weighed, and others only up to the round they converted. 0 without `repeat_saves`.
    pub(super) fn save_count_value(&self, actor: &Combatant, block: &StatBlock, target: &Combatant, save: &crate::effect::SavingThrow, depth: u8, footing: Footing) -> Value {
        let Some(count) = save.save_count.as_ref().filter(|_| self.state.settings.rules_vintage >= RulesVintage::RepeatSaves) else { return Value::default() };
        let Ok((ability, _)) = save.repeat_group() else { return Value::default() };
        let group: Vec<&Effect> = save
            .on_failure
            .iter()
            .filter(|e| match e {
                Effect::Condition(c) => matches!(c.duration, Duration::UntilSave { .. }),
                Effect::TimedModifier(m) => matches!(m.duration, Duration::UntilSave { .. }),
                _ => false,
            })
            .collect();
        let immune = |c: &crate::effect::ConditionEffect| self.block(target).is_some_and(|b| b.condition_immunities.contains(&c.condition));
        if group.iter().all(|e| matches!(e, Effect::Condition(c) if immune(c))) {
            return Value::default();
        }
        let tied = group.iter().any(|e| match e {
            Effect::Condition(c) => c.duration.held_by_concentration(),
            Effect::TimedModifier(m) => m.duration.held_by_concentration(),
            _ => false,
        });
        let converted_tied = count.conditions.iter().any(|c| matches!(c.duration, Duration::Concentration));
        let keep = if tied || converted_tied { self.concentration_keep(actor) } else { 1.0 };
        let held_keep = if tied { keep } else { 1.0 };
        let p = 1.0 - self.save_success(target, ability, save.dc, footing.magic);
        let (successes, failures) = (count.successes as usize, count.failures as usize);
        let mut live = vec![vec![0.0f64; failures]; successes];
        live[0][1] = 1.0;
        // `reached` is the conversion mass, each part weighed by concentration up to the round it converted.
        let (mut converted, mut reached, mut ended) = (0.0, 0.0, 0.0);
        let (mut in_converted, mut in_held, mut sum_alive) = ([0.0; 2], [0.0; 2], 0.0);
        let rounds = self.condition_rounds(actor, &Duration::Permanent);
        let weights = [1.0, rounds - 1.0];
        for (saves, weight) in (0i32..).zip(weights) {
            let round = saves.unsigned_abs() as usize;
            in_converted[round] = if converted_tied { converted * keep.powi(saves) } else { reached };
            in_held[round] = (1.0 - converted - ended) * held_keep.powi(saves);
            sum_alive += weight * (1.0 - converted - ended);
            let held_kept = held_keep.powi(saves + 1);
            let mut next = vec![vec![0.0f64; failures]; successes];
            for (s, row) in live.iter().enumerate() {
                for (f, &mass) in row.iter().enumerate() {
                    if mass == 0.0 {
                        continue;
                    }
                    if f + 1 >= failures {
                        converted += mass * p;
                        reached += mass * p * held_kept;
                    } else {
                        next[s][f + 1] += mass * p;
                    }
                    if s + 1 >= successes { ended += mass * (1.0 - p) } else { next[s + 1][f] += mass * (1.0 - p) }
                }
            }
            live = next;
        }
        let rest: Vec<Effect> = save.on_failure.iter().filter(|e| !group.iter().any(|g| std::ptr::eq(*g, *e))).cloned().collect();
        let converted_list: Vec<Effect> = rest.iter().cloned().chain(count.conditions.iter().cloned().map(Effect::Condition)).collect();
        let value_of = |list: &[Effect]| self.landed_value(actor, block, list, Some(save.dc), target, depth + 1, footing);
        let less = |list: &[Effect], without: &[Effect]| {
            let mut value = value_of(list);
            value.add(value_of(without).scaled(-1.0));
            value
        };
        let counted = less(&save.on_failure, &rest);
        let read = |turns| self.reading(turns, || (less(&save.on_failure, &rest), less(&converted_list, &rest)));
        let first = read(Turns::First);
        // A read that counts one turn, or a fight with no second round, has nothing to add.
        let second = if rounds > 1.0 { read(Turns::Second) } else { Default::default() };
        let modifiers: Vec<Effect> = group.iter().filter(|e| matches!(e, Effect::TimedModifier(_))).map(|e| (*e).clone()).collect();
        let riders = self.rider_value(footing.by(actor), &modifiers, target, depth + 1, footing);
        let mut delta = counted.scaled(-1.0);
        for (round, (held, landed)) in [first, second].into_iter().enumerate() {
            delta.add(landed.scaled(in_converted[round]));
            delta.add(held.scaled(in_held[round]));
        }
        // A tied modifier's own value already carries the concentration discount.
        delta.add(riders.scaled(sum_alive / weights.iter().sum::<f64>() - 1.0));
        delta
    }

    /// The chances `attack` by `actor` hits `target` and crits it.
    pub(super) fn hit_chance(&self, actor: &Combatant, target: &Combatant, target_block: &StatBlock, attack: &crate::effect::Attack, footing: Footing) -> (f64, f64) {
        if target_block.turns_aside(footing.magic) {
            return (0.0, 0.0);
        }
        let ac = target_block.armor_class.first().map_or(10, |a| a.value);
        let within = match footing.moves {
            Moves::Stays => Within::Held,
            Moves::In => Within::HeldAnd(&target.id),
            Moves::Out => Within::Nobody,
        };
        let granted = footing.granted_advantage.then_some(RollDisposition::Advantage);
        let disposition = query::disposition_with(self.state, actor, target, attack, within, granted);
        let bonus = query::mean_attack_bonus(self.state, actor);
        let base = ((f64::from(21 - (ac - attack.modifier)) + bonus) / 20.0).clamp(0.05, 0.95);
        match disposition {
            RollDisposition::Advantage => (1.0 - (1.0 - base).powi(2), 1.0 - 0.95f64.powi(2)),
            RollDisposition::Disadvantage => (base * base, 0.0025),
            RollDisposition::Normal => (base, 0.05),
        }
    }

    /// What a cast's delayed effects add against `target`: each one's value times the chance its
    /// trigger is met. A delayed area counts everyone it would reach, the caster's own side against it.
    pub(super) fn delayed_value(&self, actor: &Combatant, block: &StatBlock, cast: &crate::effect::Cast, target: &Combatant, depth: u8, footing: Footing) -> Value {
        let mut total = Value::default();
        if self.state.settings.rules_vintage < RulesVintage::DelayedEffects || depth > 4 {
            return total;
        }
        let footing = Footing { magic: Magic::Spell, ..footing };
        let delayed = query::bound_cast_delayed(block, &self.book, cast);
        if delayed.is_empty() {
            return total;
        }
        let Some((effects, _)) = query::bound_cast_effects(block, &self.book, cast) else { return total };
        for entry in &delayed {
            let source = effects.get(entry.effect_index).map(|e| match e {
                Effect::Area(area) => &*area.effect,
                other => other,
            });
            let chance = match (entry.trigger, source) {
                (Some(DelayTrigger::Always), _) => 1.0,
                (Some(DelayTrigger::Hit), Some(Effect::Attack(attack))) => {
                    self.block(target).map_or(0.0, |b| self.hit_chance(actor, target, b, attack, footing).0)
                }
                (Some(DelayTrigger::FailedSave), Some(Effect::SavingThrow(save))) => self.failed_save_chance(actor, block, save, target, depth, footing),
                _ => 0.0,
            };
            let value = match &entry.effect {
                Effect::Area(area) => {
                    let mut sum = self.effect_value(actor, block, &area.effect, target, depth + 1, footing).0;
                    let near = self.state.combatants.iter().filter(|c| {
                        c.id != target.id && c.end_state == EndState::Active && (c.engagement.contains(&target.id) || target.engagement.contains(&c.id))
                    });
                    for other in near {
                        let sign = if other.side_id == actor.side_id { -1.0 } else { 1.0 };
                        sum.add(self.effect_value(actor, block, &area.effect, other, depth + 1, footing).0.scaled(sign));
                    }
                    sum
                }
                other => self.effect_value(actor, block, other, target, depth + 1, footing).0,
            };
            let value = match entry.delay {
                crate::effect::Duration::Instant => value,
                _ => Value { damage: 0.0, later: value.total_damage(), ..value },
            };
            total.add(value.scaled(chance));
        }
        total
    }

    /// The chance `saver` succeeds on a save of `ability` against `dc`, from every source the engine
    /// reads: the stat block's save, timed save bonuses, Advantage and Disadvantage, and the
    /// automatic Strength and Dexterity failures. A save has no natural 1 or 20 rule.
    pub(super) fn save_success(&self, saver: &Combatant, ability: crate::stat_block::Ability, dc: i32, magic: Magic) -> f64 {
        self.save_success_with(saver, ability, dc, magic, None)
    }

    /// The chance `target` succeeds on `save` as `actor` forces it. A repeat save is `save_success`,
    /// without the save's own Advantage.
    pub(super) fn first_save_success(&self, actor: &Combatant, save: &crate::effect::SavingThrow, target: &Combatant, magic: Magic) -> f64 {
        self.save_success_with(target, save.ability, save.dc, magic, save_advantage(save, actor, target))
    }

    fn save_success_with(&self, saver: &Combatant, ability: crate::stat_block::Ability, dc: i32, magic: Magic, extra: Option<RollDisposition>) -> f64 {
        if magic.is_magical() && self.block(saver).is_some_and(StatBlock::succeeds_against_magic) {
            return 1.0;
        }
        if query::automatic_save_failure(saver, ability).is_some() {
            return 0.0;
        }
        let Some(block) = self.block(saver) else { return 0.0 };
        let modifier = block.saving_throws.get(&ability).copied().unwrap_or_else(|| block.ability_scores.modifier(ability));
        let bonus = query::mean_save_bonus(self.state, saver, ability);
        let p = ((f64::from(21 - (dc - modifier)) + bonus) / 20.0).clamp(0.0, 1.0);
        match query::save_disposition_with(self.state, saver, ability, magic.is_magical(), extra) {
            RollDisposition::Advantage => 1.0 - (1.0 - p).powi(2),
            RollDisposition::Disadvantage => p * p,
            RollDisposition::Normal => p,
        }
    }

    /// A teleport's value (ADR 0012): the Opportunity Attacks the actor avoids by teleporting
    /// rather than walking out of the engagements the plan leaves it in, priced by the step-out
    /// penalty, and no more than a ready Disengage would cost. Nothing when the plan already
    /// stepped out or nothing is engaged.
    pub(super) fn teleport_value(&self, actor: &Combatant, footing: Footing) -> f64 {
        if footing.moves == Moves::Out {
            return 0.0;
        }
        let engaged: Vec<&Combatant> = self
            .opponents(actor)
            .filter(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Engaged)
            .collect();
        if engaged.is_empty() {
            return 0.0;
        }
        let avoided = self.step_out_penalty(actor, &engaged);
        let w = &self.constants.weights;
        match self.disengage_option(actor) {
            Some((_, cost)) if w.survival > 0.0 => avoided.min(cost / w.survival),
            _ => avoided,
        }
    }

    /// Share of the target's threat a push denies (ADR 0012): 1.0 for a push of 35 feet or more
    /// to Far on a target slower than 35 feet, 0.25 for a push of 5 feet or more, and 0 for a
    /// pull or a target with any attack that doesn't need engagement.
    pub(super) fn forced_move_factor(&self, target: &Combatant, target_block: &StatBlock, m: &crate::effect::ForcedMove) -> f64 {
        if m.direction.eq_ignore_ascii_case("pull") || m.feet < 5 || !melee_only(target_block, &self.book) {
            return 0.0;
        }
        if m.feet >= 35 && query::walk_speed(self.state, target) < 35 {
            1.0
        } else {
            SHORT_DISPLACEMENT_SHARE
        }
    }

    pub(super) fn target_teleport_factor(&self, target: &Combatant, target_block: &StatBlock) -> f64 {
        let engaged = !target.engagement.is_empty() || self.state.combatants.iter().any(|c| c.engagement.contains(&target.id));
        if engaged && melee_only(target_block, &self.book) {
            SHORT_DISPLACEMENT_SHARE
        } else {
            0.0
        }
    }

    /// Value of a multiattack and the picks that reach it: the best `pick`
    /// options of each `Choice` and the best set of each `Alternatives`.
    pub(super) fn multiattack_value(&self, actor: &Combatant, block: &StatBlock, steps: &[MultiattackStep], target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let mut total = Value::default();
        let mut picks = Vec::new();
        let unseen = |action_id: &str, cast: Option<&crate::effect::Cast>| self.step_unseen(actor, block, action_id, cast, target);
        let slot = |action_id: &str, cast: Option<&crate::effect::Cast>| match cast {
            _ if unseen(action_id, cast) => Value::default(),
            Some(c) => self.effect_value(actor, block, &Effect::Cast(c.clone()), target, depth + 1, footing).0,
            None => self.action_value(actor, block, action_id, target, depth, footing),
        };
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, count, cast } => {
                    total.add_uses(slot(action_id, cast.as_ref()), *count);
                }
                MultiattackStep::Choice { options, pick } => {
                    // The engine refuses a picked option that can't see while another can.
                    let mut scored: Vec<(bool, f64, usize, Value)> = options
                        .iter()
                        .enumerate()
                        .map(|(i, o)| {
                            let mut v = Value::default();
                            v.add_uses(slot(&o.action_id, o.cast.as_ref()), o.count);
                            (unseen(&o.action_id, o.cast.as_ref()), v.worth(), i, v)
                        })
                        .collect();
                    scored.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2)));
                    let mut chosen: Vec<usize> = Vec::new();
                    for (_, _, i, v) in scored.into_iter().take(*pick as usize) {
                        total.add_uses(v, 1);
                        chosen.push(i);
                    }
                    chosen.sort_unstable();
                    picks.push(chosen);
                }
                MultiattackStep::Alternatives { sets } => {
                    let mut best: Option<(f64, usize, Value, Vec<Vec<usize>>)> = None;
                    for i in self.pickable_sets(actor, block, sets, target) {
                        let set = &sets[i];
                        let (v, p) = self.multiattack_value(actor, block, set, target, depth, footing);
                        let s = v.worth();
                        if best.as_ref().map_or(true, |b| s > b.0 + 1e-9) {
                            best = Some((s, i, v, p));
                        }
                    }
                    if let Some((_, i, v, p)) = best {
                        total.add_uses(v, 1);
                        picks.push(vec![i]);
                        picks.extend(p);
                    }
                }
            }
        }
        (total, picks)
    }

    pub(super) fn nested<T: Default>(&self, f: impl FnOnce() -> T) -> T {
        let open = self.threat_nesting.get();
        if open >= MAX_THREAT_NESTING {
            return T::default();
        }
        self.threat_nesting.set(open + 1);
        let value = f();
        self.threat_nesting.set(open);
        value
    }

    /// Reads `f` with every condition it lands counted for one turn.
    pub(super) fn one_turn<T>(&self, f: impl FnOnce() -> T) -> T {
        self.reading(Turns::First, f)
    }

    fn reading<T>(&self, turns: Turns, f: impl FnOnce() -> T) -> T {
        let outer = self.turns.replace(turns);
        let value = f();
        self.turns.set(outer);
        value
    }

    /// Whether this read is of the second turn alone. A nested or a foe's read never is.
    pub(super) fn reads_second_turn(&self) -> bool {
        self.turns.get() == Turns::Second && self.threat_nesting.get() == 0 && !self.reading_rolls.get()
    }

    /// The rounds a condition `actor` lands for `duration` counts over (ADR 0012): up to 2 of
    /// the rounds the fight has left, never less than its first. 1 under [`Self::one_turn`] and
    /// in a nested or a foe's read.
    pub(super) fn condition_rounds(&self, actor: &Combatant, duration: &Duration) -> f64 {
        if self.turns.get() == Turns::First || self.reading_rolls.get() || self.threat_nesting.get() > 0 || horizon(duration) < 2 {
            return 1.0;
        }
        self.rounds_left(actor).clamp(1.0, 2.0)
    }

    /// Rounds the fight has left: the actor's active opponents' hit points over the damage its
    /// side's able combatants deal per round, or [`BUFF_HORIZON`] when the side deals none or the
    /// threat nesting limit is reached.
    pub(super) fn rounds_left(&self, actor: &Combatant) -> f64 {
        if self.threat_nesting.get() >= MAX_THREAT_NESTING {
            return f64::from(BUFF_HORIZON);
        }
        let hp: f64 = self.opponents(actor).filter(|o| o.end_state == EndState::Active).map(hit_points).sum();
        let damage: f64 = self.allies(actor).filter(|a| can_act(a)).map(|a| self.damage_threat(a)).sum();
        if damage > 0.0 {
            hp / damage
        } else {
            f64::from(BUFF_HORIZON)
        }
    }

    /// A modifier value weighed as a plan's score is, before any resource cost.
    pub(super) fn buff_score(&self, value: &BearerValue) -> f64 {
        self.constants.weights.value(value.damage, value.control, value.survival)
    }

    /// What `actor`'s `modifiers` are worth on `bearer` over the buff horizon (ADR 0012), cut to
    /// the rounds the fight has left and, for concentration, weighted round by round by the
    /// chance the actor keeps concentration. A modifier on an opponent of the actor takes the
    /// mirrored debuff terms and never counts its first round as safe. A concentration modifier
    /// whose `on_end` stops an allied bearer acting costs its threat times the chance
    /// concentration breaks in the horizon. A modifier scores 0 on a bearer that already has one
    /// from the same `source_ability`.
    pub(super) fn bearer_value<'m>(&self, outlook: &BuffOutlook, bearer: &Combatant, modifiers: impl Iterator<Item = &'m TimedModifier>) -> BearerValue {
        let actor = outlook.by.actor;
        let opposed = bearer.side_id != actor.side_id;
        let in_read = outlook.in_read.unwrap_or_else(|| self.in_read());
        let mut out = BearerValue::default();
        for m in modifiers {
            let held = m.source_ability.as_deref().is_some_and(|ability| {
                self.state.active_modifiers.iter().any(|a| a.bearer() == Some(bearer.id.as_str()) && a.source_ability.as_deref() == Some(ability))
            });
            let cap = f64::from(if m.target == ModifierTarget::SourceTurnStart { firing_span(&m.duration, true) } else { horizon(&m.duration) });
            if held || cap == 0.0 {
                continue;
            }
            let concentration = m.duration.held_by_concentration();
            let lethargic = !opposed
                && concentration
                && can_act(bearer)
                && m.on_end.iter().any(|e| matches!(e, Effect::Condition(c) if query::STOPS_ACTING.contains(&c.condition)));
            // The rounds below multiply the term.
            let term = self.one_turn(|| self.modifier_term(outlook.by, bearer, m, opposed, in_read));
            if term.is_none() && !lethargic {
                continue;
            }
            let mut h = cap.min(*outlook.rounds_left.get_or_init(|| self.rounds_left(actor)));
            if matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. }) {
                h = h.min(self.rounds_to_drop(actor, bearer));
            }
            // As for a condition's Advantage, attacks past the hit that drops the bearer don't count.
            if opposed && m.target == ModifierTarget::AttacksAgainst {
                h = h.min(self.rounds_to_drop(actor, bearer).max(1.0));
            }
            let k = if concentration { *outlook.keep.get_or_init(|| self.concentration_keep(actor)) } else { 1.0 };
            let safe = !opposed && self.acts_before_opponents(actor, bearer);
            let mut rounds = weighted_rounds(h, k, safe);
            // Its first firing is on the source's next turn: turn `t` weighs `keep^(t-1)`.
            if m.target == ModifierTarget::SourceTurnStart {
                rounds = weighted_rounds(h, k, true) - weighted_rounds(h.min(1.0), k, true);
            }
            // A mark cast with the Action lands after the caster's hits this turn.
            if outlook.action_cast && !outlook.through_hit && matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. }) {
                rounds -= weighted_rounds(h.min(1.0), k, safe);
            }
            if (k < 1.0 || h < cap) && out.horizon.is_none() {
                out.horizon = Some((rounds, h, k));
            }
            if lethargic {
                let cost = self.threat(bearer) * (1.0 - k.powf(h));
                out.damage -= cost;
                out.lethargy += cost;
            }
            let Some(mut term) = term else { continue };
            if m.target == ModifierTarget::SourceTurnStart && rounds == 0.0 {
                term.once = Value::default();
            }
            out.damage += (term.value.total_damage() * rounds + term.once.total_damage()).min(term.damage_cap);
            // The caster's Action went on the cast, so its own rolls gain nothing the first round.
            if outlook.action_cast {
                out.damage -= term.caster_part * weighted_rounds(h.min(1.0), k, safe);
            }
            out.control += term.value.control * rounds + term.once.control;
            out.survival += term.value.survival * rounds + term.once.survival;
            if term.extra_action {
                out.extra_action += term.value.total_damage();
            }
            out.notes.extend(term.note);
        }
        out
    }

    /// What one modifier is worth per round on `bearer` (ADR 0012), or `None` when it scores
    /// nothing there. A helpful change counts only on the actor's side and a harmful one only on
    /// an `opposed` bearer.
    pub(super) fn modifier_term(&self, by: Scored, bearer: &Combatant, m: &TimedModifier, opposed: bool, in_read: bool) -> Option<Term> {
        let actor = by.actor;
        let attacks = || self.incoming_rolls(bearer, Rolls::Attacks(AttackFilter::Any)).0;
        let saves = |ability: Option<crate::stat_block::Ability>| self.incoming_rolls(bearer, Rolls::Saves(ability)).0;
        let saves_note = |word: String, ability: &Option<crate::stat_block::Ability>, saves: f64| match ability {
            Some(a) => format!("{word} on {0} saves against {saves:.1} {0} save damage", ability_word(*a)),
            None => format!("{word} on saves against {saves:.1} save damage"),
        };
        let term = |value: Value, note: String| Some(Term { value, extra_action: false, once: Value::default(), damage_cap: f64::INFINITY, caster_part: 0.0, note: Some(note) });
        let bonus = m.change.mean_bonus();
        match (&m.target, &m.change, opposed) {
            (ModifierTarget::ArmorClass, ModifierChange::Add(n), false) if *n > 0 => {
                let d = attacks();
                term(Value { survival: d * AC_POINT_VALUE * f64::from(*n), ..Default::default() }, format!("+{n} AC against {d:.1} attack damage"))
            }
            (ModifierTarget::ArmorClass, ModifierChange::Add(n), true) if *n < 0 => {
                let d = attacks();
                term(Value { damage: d * AC_POINT_VALUE * f64::from(-n), ..Default::default() }, format!("{n} AC against {d:.1} attack damage"))
            }
            (ModifierTarget::SavingThrows { ability }, ModifierChange::Advantage, false) => {
                let s = saves(*ability);
                term(Value { survival: s * SAVE_ADVANTAGE_VALUE, ..Default::default() }, saves_note("advantage".into(), ability, s))
            }
            (ModifierTarget::SavingThrows { ability }, ModifierChange::Disadvantage, true) => {
                let s = saves(*ability);
                term(Value { damage: s * SAVE_ADVANTAGE_VALUE, ..Default::default() }, saves_note("disadvantage".into(), ability, s))
            }
            (ModifierTarget::SavingThrows { ability }, change, false) if bonus > 0.0 => {
                let s = saves(*ability);
                term(Value { survival: s * SAVE_POINT_VALUE * bonus, ..Default::default() }, saves_note(bonus_word(change), ability, s))
            }
            (ModifierTarget::SavingThrows { ability }, change, true) if bonus < 0.0 => {
                let s = saves(*ability);
                term(Value { damage: s * SAVE_POINT_VALUE * -bonus, ..Default::default() }, saves_note(bonus_word(change), ability, s))
            }
            (ModifierTarget::AttackRolls, change, false) if bonus > 0.0 => {
                term(Value { damage: self.threat(bearer) * AC_POINT_VALUE * bonus, ..Default::default() }, format!("{} to attack rolls", bonus_word(change)))
            }
            (ModifierTarget::AttackRolls, ModifierChange::Advantage, false) => {
                if in_read || !can_act(bearer) || self.state.settings.rules_vintage < RulesVintage::AttackAdvantageValue {
                    return None;
                }
                let damage = self.own_advantage_per_round(bearer);
                let caster_part = if bearer.id == actor.id { damage } else { 0.0 };
                let value = Value { damage, ..Default::default() };
                (damage > 0.0).then(|| Term { value, extra_action: false, once: Value::default(), damage_cap: f64::INFINITY, caster_part, note: Some(format!("advantage on its attack rolls worth {damage:.1} damage a round")) })
            }
            (ModifierTarget::AttackRolls, change, true) if bonus < 0.0 => {
                let threat = self.threat(bearer);
                term(Value { control: threat * AC_POINT_VALUE * -bonus, ..Default::default() }, format!("{} to attack rolls against {threat:.1} threat", bonus_word(change)))
            }
            (ModifierTarget::AttackRolls, ModifierChange::Disadvantage, true) => {
                let threat = self.threat(bearer);
                term(Value { control: threat * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS, ..Default::default() }, format!("disadvantage on attack rolls against {threat:.1} threat"))
            }
            (ModifierTarget::AttacksAgainst, ModifierChange::Disadvantage, false) => {
                let d = attacks();
                term(Value { survival: d * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS, ..Default::default() }, format!("disadvantage on attacks against {d:.1} attack damage"))
            }
            (ModifierTarget::AttacksAgainst, ModifierChange::Advantage, true) => {
                if in_read || !self.is_top_target(actor, bearer) {
                    return None;
                }
                let (damage, caster_part) = self.granted_advantage_per_round(actor, bearer);
                let value = Value { damage, ..Default::default() };
                term(value, format!("advantage on attacks against it worth {damage:.1} damage a round")).map(|t| Term { caster_part, ..t })
            }
            (ModifierTarget::AttackRollsAgainstSource, ModifierChange::Disadvantage, true) => {
                if self.ranked_opponents(bearer, None).first().map(|c| c.id.as_str()) != Some(actor.id.as_str()) {
                    return None;
                }
                let d = self.foe_rolls(bearer, actor, Rolls::Attacks(AttackFilter::Any)).0;
                term(Value { survival: d * AC_POINT_VALUE * ATTACK_DISADVANTAGE_POINTS, ..Default::default() }, format!("disadvantage on its attacks against {d:.1} attack damage"))
            }
            (ModifierTarget::ExtraDamage { dice, damage_type, from: RiderFrom::Source, attack, spell_damage }, _, true) => {
                let (per_round, hits) = self.mark_per_round(actor, bearer, dice, *damage_type, *attack, *spell_damage)?;
                term(Value { damage: per_round, ..Default::default() }, format!("mark of {dice} {damage_type:?} on {hits:.1} expected hits a round"))
            }
            (ModifierTarget::TurnStart | ModifierTarget::SourceTurnStart, _, _) => {
                let worth = self.turn_start_value(by, bearer, &m.on_turn_start, opposed);
                let total = |v: &Value| v.worth();
                if total(&worth.per_round) + total(&worth.once) <= 0.0 {
                    return None;
                }
                let note = format!("turn-start effects worth {:.1} a round", total(&worth.per_round));
                Some(Term { value: worth.per_round, extra_action: false, once: worth.once, damage_cap: hit_points(bearer), caster_part: 0.0, note: Some(note) })
            }
            (ModifierTarget::Actions, _, true) => {
                let threat = self.threat(bearer);
                term(Value { control: threat * NO_ACTION_FACTOR, ..Default::default() }, format!("no actions against {threat:.1} threat"))
            }
            (ModifierTarget::DeathWard, _, false) => {
                let saved = self.ward_price(actor, bearer, &m.duration)?;
                let once = Value { survival: saved, ..Default::default() };
                Some(Term { value: Value::default(), extra_action: false, once, damage_cap: f64::INFINITY, caster_part: 0.0, note: Some(format!("a ward against a {saved:.1} damage hit")) })
            }
            (ModifierTarget::ExtraAction { only }, _, false) => {
                let value = Value { damage: self.extra_action_value(bearer, only), ..Default::default() };
                Some(Term { value, extra_action: true, once: Value::default(), damage_cap: f64::INFINITY, caster_part: 0.0, note: None })
            }
            _ => None,
        }
    }

    /// What a ward is worth on `bearer`, once: the largest average attack hit an opponent has
    /// ready, or the expected save damage when none has an attack. `None` when the bearer has a
    /// ward already, or is unlikely to drop before the buff horizon or the fight ends.
    fn ward_price(&self, actor: &Combatant, bearer: &Combatant, duration: &Duration) -> Option<f64> {
        if self.state.ward_on(&bearer.id).is_some() {
            return None;
        }
        let (mut per_round, mut hit, mut save) = (0.0, 0.0_f64, 0.0);
        for foe in self.opponents(bearer).filter(|o| can_act(o)) {
            let (attack, largest) = self.foe_rolls(foe, bearer, Rolls::Attacks(AttackFilter::Any));
            let saves = self.foe_rolls(foe, bearer, Rolls::Saves(None)).0;
            per_round += f64::max(attack, saves);
            hit = hit.max(largest);
            save += saves;
        }
        let rounds = f64::from(horizon(duration)).min(self.rounds_left(actor));
        if per_round * rounds < hit_points(bearer) {
            return None;
        }
        Some(if hit > 0.0 { hit } else { save })
    }

    /// The timed modifiers among an attack's `on_hit` or a save's `on_failure` that land on the
    /// target, valued there through `bearer_value` (ADR 0012). The caller scales them by the hit
    /// or failure chance. Nothing past the depth or threat-nesting limit conditions use. `footing`
    /// says what of the first round an Action cast leaves out.
    pub(super) fn rider_value(&self, by: Scored, riders: &[Effect], target: &Combatant, depth: u8, footing: Footing) -> Value {
        let modifiers: Vec<&TimedModifier> = riders
            .iter()
            .filter_map(|e| match e {
                Effect::TimedModifier(m) if m.bearer == ModifierBearer::Target => Some(m),
                _ => None,
            })
            .collect();
        if modifiers.is_empty() || depth > 3 || self.removes(riders, target) {
            return Value::default();
        }
        let outlook = BuffOutlook { action_cast: footing.action_cast, through_hit: footing.through_hit, in_read: Some(self.in_read()), ..BuffOutlook::new(by) };
        let value = self.nested(|| self.bearer_value(&outlook, target, modifiers.into_iter()));
        Value { later: value.damage, control: value.control, survival: value.survival, ..Default::default() }
    }

    /// The bearer's best expected damage from one action its extra action allows, against its
    /// top-priority opponent, capped at that opponent's hit points; 0 when it can't act now,
    /// as in Haste's lethargy.
    pub(super) fn extra_action_value(&self, bearer: &Combatant, only: &[ExtraActionUse]) -> f64 {
        if !can_act(bearer) {
            return 0.0;
        }
        let Some(block) = self.block(bearer) else { return 0.0 };
        let Some(target) = self.ranked_opponents(bearer, None).into_iter().next() else { return 0.0 };
        block
            .actions
            .iter()
            .filter(|a| !a.effects.is_empty() && query::extra_action_allows(only, a) && query::ability_ready(self.state, &bearer.id, a))
            .map(|a| self.ability_value(bearer, block, a, target, 0, Footing::default()).0.total_damage().min(hit_points(target)))
            .fold(0.0, f64::max)
    }

    /// What a mark of `dice` on `target` adds per round from `actor`'s Action plan
    /// (ADR 0031): the rider's average after the target's resistance, crit-weighted, times the
    /// expected hits per round. `None` when that plan doesn't go at `target`, or lands no
    /// matching hit on it. The second number is the expected matching hits. With
    /// `spell_damage`, the casts of that Action that damage `target` without an attack roll count too.
    pub(super) fn mark_per_round(&self, actor: &Combatant, target: &Combatant, dice: &str, damage_type: crate::stat_block::DamageType, filter: AttackFilter, spell_damage: bool) -> Option<(f64, f64)> {
        let block = self.block(actor)?;
        let target_block = self.block(target)?;
        let (ability_id, targets) = self.action_targets(actor, block)?;
        if !targets.contains(&target.id) {
            return None;
        }
        let best = block.actions.iter().find(|a| a.id == ability_id)?;
        let average = adjust_damage_mean(target_block, damage_type, dice_mean(dice));
        let kind = Rolls::Rider { filter, average, by_spell: false };
        let mut per_round = self.roll_value(actor, block, &best.effects, target, kind, 0, Footing::of(best)).0;
        if spell_damage {
            per_round += self.roll_value(actor, block, &best.effects, target, Rolls::SpellDamage { average }, 0, Footing::of(best)).0;
        }
        let hits = if average > 0.0 { per_round / average } else { 0.0 };
        (per_round > 0.0).then_some((per_round, hits))
    }

    /// The ready Action whose strike does the most expected damage this round, the first listed
    /// on a tie, and who it goes at. A summon, zone or buff plan sums damage over later rounds and
    /// lands no hit now, so it is not read. When no strike reaches anyone, the caster is taken to
    /// close on the top-ranked opponent with the Action that would hurt it most.
    fn action_targets(&self, actor: &Combatant, block: &StatBlock) -> Option<ActionTargets> {
        if let Some(known) = self.action_targets.borrow().get(&actor.id) {
            return known.clone();
        }
        // A plan that reads a mark on the way finds no targets here, which ends the recursion.
        self.action_targets.borrow_mut().insert(actor.id.clone(), None);
        let found = self.reading(Turns::All, || {
            let ready = || block.actions.iter().filter(|a| !a.effects.is_empty() && query::ability_ready(self.state, &actor.id, a));
            let struck = ready()
                .filter_map(|a| self.plan_for_inner(actor, block, a, Section::Action))
                .filter(|p| p.kind == PlanKind::Strike && !p.targets.is_empty())
                .fold(None, |best: Option<Plan>, p| if best.as_ref().map_or(true, |b| p.expected_damage > b.expected_damage + 1e-9) { Some(p) } else { best });
            if let Some(plan) = struck {
                return Some((plan.action_id, plan.targets));
            }
            let top = self.ranked_opponents(actor, None).into_iter().next()?;
            ready()
                .map(|a| (self.ability_value(actor, block, a, top, 0, Footing::default()).0.total_damage().min(hit_points(top)), a))
                .fold(None, |best: Option<(f64, &AbilityEntry)>, c| if best.map_or(true, |b| c.0 > b.0 + 1e-9) { Some(c) } else { best })
                .map(|(_, a)| (a.id.clone(), vec![top.id.clone()]))
        });
        self.action_targets.borrow_mut().insert(actor.id.clone(), found.clone());
        found
    }
}
