use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn ability_value(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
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

    pub(super) fn effect_value(&self, actor: &Combatant, block: &StatBlock, effect: &Effect, target: &Combatant, depth: u8, footing: Footing) -> (Value, Vec<Vec<usize>>) {
        let Some(target_block) = self.block(target) else { return (Value::default(), vec![]) };
        let value = match effect {
            Effect::Attack(attack) => {
                let (p_hit, p_crit) = self.hit_chance(actor, target, target_block, attack, footing);
                let mut dmg = 0.0;
                let mut crit_dice = 0.0;
                for d in attack.damage.iter().filter(|d| damage_applies(target, &actor.id, d)) {
                    dmg += adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier));
                    crit_dice += adjusted(target_block, d.damage_type, dice_average(&d.dice));
                }
                let mut v = Value { damage: p_hit * dmg + p_crit * crit_dice, ..Default::default() };
                for on_hit in &attack.on_hit {
                    v.add(self.effect_value(actor, block, on_hit, target, depth + 1, footing).0.scaled(p_hit));
                }
                v.add(self.rider_value(actor, &attack.on_hit, target, depth + 1).scaled(p_hit));
                v
            }
            Effect::SavingThrow(save) if !save.reaches(&target_block.creature_type) => Value::default(),
            Effect::SavingThrow(save) => {
                let p_success = self.save_success(target, save.ability, save.dc);
                let p_fail = 1.0 - p_success;
                let dmg: f64 = save
                    .damage
                    .iter()
                    .filter(|d| damage_applies(target, &actor.id, d))
                    .map(|d| adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier)))
                    .sum();
                let on_success = if save.no_damage_on_success { 0.0 } else if save.half_on_success { 0.5 } else { 1.0 };
                let mut v = Value { damage: dmg * (p_fail + p_success * on_success), ..Default::default() };
                for fail in &save.on_failure {
                    v.add(self.effect_value(actor, block, fail, target, depth + 1, footing).0.scaled(p_fail));
                }
                v.add(self.rider_value(actor, &save.on_failure, target, depth + 1).scaled(p_fail));
                v.damage += self.repeat_damage_value(actor, target, target_block, save) * p_fail;
                v
            }
            Effect::Damage(d) => {
                let amount = if damage_applies(target, &actor.id, d) {
                    adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier))
                } else {
                    0.0
                };
                Value { damage: amount, ..Default::default() }
            }
            Effect::Condition(c) => {
                let immune = target_block.condition_immunities.contains(&c.condition);
                let has = target.conditions.iter().any(|x| x.condition == c.condition);
                let factor = if immune || has || depth > 3 { 0.0 } else { condition_factor(c.condition) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::Heal(h) => Value { heal: h.dice.as_deref().map_or(0.0, dice_average) + f64::from(h.modifier), ..Default::default() },
            Effect::MoveThenAttack(m) => self.action_value(actor, block, &m.attack_id, target, depth, footing),
            Effect::UseAction(u) => self.action_value(actor, block, &u.action_id, target, depth, footing),
            Effect::Cast(cast) => match engine::bound_cast_effects(block, &self.book, cast) {
                Some((effects, _)) if depth < 4 => {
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
            Effect::Multiattack(multi) => return self.multiattack_value(actor, block, &multi.steps, target, depth, footing),
            Effect::ForcedMove(m) => {
                let factor = if depth > 3 { 0.0 } else { self.forced_move_factor(target, target_block, m) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::Teleport(teleport) if teleport.subject == TeleportSubject::Actor => Value { survival: self.teleport_value(actor, footing), ..Default::default() },
            Effect::Teleport(_) => {
                let factor = if depth > 3 { 0.0 } else { self.target_teleport_factor(target, target_block) };
                let target_threat = if factor == 0.0 || self.threat_nesting.get() >= MAX_THREAT_NESTING { 0.0 } else { self.threat(target) };
                Value { control: factor * target_threat, ..Default::default() }
            }
            Effect::TempHp(_) | Effect::TimedModifier(_) | Effect::RollModifier(_) | Effect::NoProvoke | Effect::SeeInvisible | Effect::Disengage | Effect::CounterSpell(_) | Effect::BreakConcentration | Effect::Summon(_) => Value::default(),
        };
        (value, vec![])
    }

    /// What a failed save's `repeat_damage` adds if the target fails: its average damage times
    /// `Σ_{k=1..H} p^k` over the buff horizon `H`, `p` being the chance a repeat save fails and, for a
    /// concentration-tied repeat save, the actor keeps concentration (ADR 0032). 0 without `repeat_saves`.
    pub(super) fn repeat_damage_value(&self, actor: &Combatant, target: &Combatant, target_block: &StatBlock, save: &crate::effect::SavingThrow) -> f64 {
        if !self.state.settings.repeat_saves || save.repeat_damage.is_empty() {
            return 0.0;
        }
        let each: f64 = save
            .repeat_damage
            .iter()
            .filter(|d| damage_applies(target, &actor.id, d))
            .map(|d| adjusted(target_block, d.damage_type, dice_average(&d.dice) + f64::from(d.modifier)))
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
        let keep = if tied { self.concentration_keep(actor) } else { 1.0 };
        let p = (1.0 - self.save_success(target, ability, save.dc)) * keep;
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        each * weighted_rounds(h, p, false)
    }

    /// The chances `attack` by `actor` hits `target` and crits it.
    pub(super) fn hit_chance(&self, actor: &Combatant, target: &Combatant, target_block: &StatBlock, attack: &crate::effect::Attack, footing: Footing) -> (f64, f64) {
        let ac = target_block.armor_class.first().map_or(10, |a| a.value);
        let within = match footing.moves {
            Moves::Stays => Within::Held,
            Moves::In => Within::HeldAnd(&target.id),
            Moves::Out => Within::Nobody,
        };
        let disposition = engine::disposition_with(self.state, actor, target, attack, within);
        let bonus = engine::mean_attack_bonus(self.state, actor);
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
        if !self.state.settings.delayed_effects || depth > 4 {
            return total;
        }
        let delayed = engine::bound_cast_delayed(block, &self.book, cast);
        if delayed.is_empty() {
            return total;
        }
        let Some((effects, _)) = engine::bound_cast_effects(block, &self.book, cast) else { return total };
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
                (Some(DelayTrigger::FailedSave), Some(Effect::SavingThrow(save))) => 1.0 - self.save_success(target, save.ability, save.dc),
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
            total.add(value.scaled(chance));
        }
        total
    }

    /// The chance `saver` succeeds on a save of `ability` against `dc`, from every source the engine
    /// reads: the stat block's save, timed save bonuses, Advantage and Disadvantage, and the
    /// automatic Strength and Dexterity failures. A save has no natural 1 or 20 rule.
    pub(super) fn save_success(&self, saver: &Combatant, ability: crate::stat_block::Ability, dc: i32) -> f64 {
        if engine::automatic_save_failure(saver, ability).is_some() {
            return 0.0;
        }
        let Some(block) = self.block(saver) else { return 0.0 };
        let modifier = block.saving_throws.get(&ability).copied().unwrap_or_else(|| block.ability_scores.modifier(ability));
        let bonus = engine::mean_save_bonus(self.state, saver, ability);
        let p = ((f64::from(21 - (dc - modifier)) + bonus) / 20.0).clamp(0.0, 1.0);
        match engine::save_disposition(self.state, saver, ability) {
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
        if m.feet >= 35 && engine::walk_speed(self.state, target) < 35 {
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
        let slot = |action_id: &str, cast: Option<&crate::effect::Cast>| match cast {
            Some(c) => self.effect_value(actor, block, &Effect::Cast(c.clone()), target, depth + 1, footing).0,
            None => self.action_value(actor, block, action_id, target, depth, footing),
        };
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, count, cast } => {
                    total.add(slot(action_id, cast.as_ref()).scaled(f64::from(*count)));
                }
                MultiattackStep::Choice { options, pick } => {
                    let mut scored: Vec<(f64, usize, Value)> = options
                        .iter()
                        .enumerate()
                        .map(|(i, o)| {
                            let v = slot(&o.action_id, o.cast.as_ref()).scaled(f64::from(o.count));
                            (v.worth(), i, v)
                        })
                        .collect();
                    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                    let mut chosen: Vec<usize> = Vec::new();
                    for (_, i, v) in scored.into_iter().take(*pick as usize) {
                        total.add(v);
                        chosen.push(i);
                    }
                    chosen.sort_unstable();
                    picks.push(chosen);
                }
                MultiattackStep::Alternatives { sets } => {
                    let mut best: Option<(f64, usize, Value, Vec<Vec<usize>>)> = None;
                    for (i, set) in sets.iter().enumerate() {
                        let (v, p) = self.multiattack_value(actor, block, set, target, depth, footing);
                        let s = v.worth();
                        if best.as_ref().map_or(true, |b| s > b.0 + 1e-9) {
                            best = Some((s, i, v, p));
                        }
                    }
                    if let Some((_, i, v, p)) = best {
                        total.add(v);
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

    /// Rounds the fight has left: the actor's active opponents' hit points over the damage its
    /// side's able combatants deal per round, or [`BUFF_HORIZON`] when the side deals none.
    pub(super) fn rounds_left(&self, actor: &Combatant) -> f64 {
        let hp: f64 = self.opponents(actor).filter(|o| o.end_state == EndState::Active).map(hit_points).sum();
        let damage: f64 = self.allies(actor).filter(|a| can_act(a)).map(|a| self.damage_threat(a)).sum();
        if damage > 0.0 {
            hp / damage
        } else {
            f64::from(BUFF_HORIZON)
        }
    }
}
