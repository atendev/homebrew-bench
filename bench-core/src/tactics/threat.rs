use super::*;

impl<'a> Ctx<'a> {
    /// Expected damage plus healing the combatant can put out on its next
    /// action, against its living opponents on average.
    pub(super) fn threat(&self, c: &Combatant) -> f64 {
        self.threat_parts(c).total
    }

    /// `threat` without healing, each foe's share capped at its hit points: what the combatant
    /// takes off its opponents on its next action.
    pub(super) fn damage_threat(&self, c: &Combatant) -> f64 {
        self.threat_parts(c).damage
    }

    /// Every level from `MAX_THREAT_NESTING` up values the same, so they share one cache slot.
    /// A value being computed holds zero in its slot: only that shared slot can be re-entered,
    /// by a `threat` read that skips the nesting limit, and the zero ends that cycle.
    pub(super) fn threat_parts(&self, c: &Combatant) -> ThreatParts {
        let level = &self.threats[usize::from(self.threat_nesting.get().min(MAX_THREAT_NESTING))];
        if let Some(known) = level.borrow().get(&c.id) {
            return *known;
        }
        level.borrow_mut().insert(c.id.clone(), ThreatParts::default());
        let value = self.threat_parts_fresh(c);
        level.borrow_mut().insert(c.id.clone(), value);
        value
    }

    pub(super) fn threat_parts_fresh(&self, c: &Combatant) -> ThreatParts {
        let open = self.threat_nesting.get();
        self.threat_nesting.set(open + 1);
        let value = self.threat_unnested(c);
        self.threat_nesting.set(open);
        value
    }

    pub(super) fn threat_unnested(&self, c: &Combatant) -> ThreatParts {
        let mut best = ThreatParts::default();
        if !can_act(c) {
            return best;
        }
        let Some(block) = self.block(c) else { return best };
        let foes: Vec<&Combatant> = self.opponents(c).filter(|o| o.end_state == EndState::Active).collect();
        if foes.is_empty() {
            return best;
        }
        for (index, a) in block.actions.iter().enumerate().filter(|(_, a)| !a.effects.is_empty() && query::ability_ready(self.state, &c.id, a)) {
            let mut parts = ThreatParts::default();
            let barred = self.barred_charmers(c, block, &a.effects);
            let n = foes.iter().filter(|f| !barred.contains(&f.id.as_str())).count() as f64;
            for f in foes.iter().filter(|f| !barred.contains(&f.id.as_str())) {
                let v = self.ability_value(c, block, a, f, 0, Footing::default()).0;
                parts.damage += v.total_damage().min(hit_points(f)) / n;
                parts.total += (v.total_damage() + v.heal) / n;
            }
            if parts.damage > best.damage {
                best.damage = parts.damage;
                best.likely = Some(index);
            }
            best.total = best.total.max(parts.total);
        }
        best
    }

    /// Rounds `target` is expected to stand against the actor's side: its hit points over the
    /// damage the side's able combatants deal per round, or [`BUFF_HORIZON`] when the side deals none.
    pub(super) fn rounds_to_drop(&self, actor: &Combatant, target: &Combatant) -> f64 {
        let damage: f64 = self.allies(actor).filter(|a| can_act(a)).map(|a| self.damage_threat(a)).sum();
        if damage > 0.0 {
            hit_points(target) / damage
        } else {
            f64::from(BUFF_HORIZON)
        }
    }

    /// Whether `bearer`'s next turn, walking the initiative order on from the actor's, comes
    /// before every able opponent's. Never for the actor itself or an actor outside the order.
    pub(super) fn acts_before_opponents(&self, actor: &Combatant, bearer: &Combatant) -> bool {
        let order = &self.state.initiative_order;
        let Some(at) = order.iter().position(|id| *id == actor.id) else { return false };
        if bearer.id == actor.id {
            return false;
        }
        for id in order.iter().cycle().skip(at + 1).take(order.len() - 1) {
            if *id == bearer.id {
                return true;
            }
            if self.combatant(id).is_some_and(|c| !self.with(actor, c) && can_act(c)) {
                return false;
            }
        }
        false
    }

    /// The chance `caster` keeps concentration through one round of its opponents' turns (ADR
    /// 0012). An able opponent that ranks the caster first counts its attack-roll and save damage
    /// on it; any other counts only its area saves. Each uses the ready action with the most
    /// counted damage. Each expected hit, and each save effect, is one Constitution save at
    /// `concentration_dc`. 0 when the counted damage would drop the caster.
    pub(super) fn concentration_keep(&self, caster: &Combatant) -> f64 {
        let save_at = |damage: f64| self.save_success(caster, crate::stat_block::Ability::Con, concentration_dc(damage as i32), Magic::None);
        let mut counted = 0.0;
        let mut keep = 1.0;
        for foe in self.opponents(caster).filter(|o| can_act(o) && !self.controlled(o)) {
            let Some(block) = self.block(foe) else { continue };
            let focused = self.ranked_opponents(foe, None).first().is_some_and(|t| t.id == caster.id);
            let mut best: Option<((f64, f64), f64)> = None;
            let usable = block.actions.iter().filter(|a| !a.effects.is_empty() && query::ability_ready(self.state, &foe.id, a) && !self.unseen(foe, block, a, [caster.id.as_str()]));
            for a in usable.filter(|a| !self.barred_charmers(foe, block, &a.effects).contains(&caster.id.as_str())) {
                let attacks = if focused { self.roll_value(foe, block, &a.effects, caster, Rolls::Attacks(AttackFilter::Any), 0, Footing::of(a)) } else { (0.0, 0.0) };
                let saves = self.roll_value(foe, block, &a.effects, caster, if focused { Rolls::Saves(None) } else { area_save_rolls(a) }, 0, Footing::of(a)).0;
                if best.map_or(true, |(b, s)| attacks.0 + saves > b.0 + s + 1e-9) {
                    best = Some((attacks, saves));
                }
            }
            let Some(((d, a), s)) = best else { continue };
            counted += d + s;
            if d > 0.0 && a > 0.0 {
                keep *= save_at(a).powf(d / a);
            }
            if s > 0.0 {
                keep *= save_at(s);
            }
        }
        if counted >= hit_points(caster) {
            0.0
        } else {
            keep
        }
    }

    /// Sum of every living opponent's threat: what could land before `c` acts again.
    pub(super) fn incoming(&self, c: &Combatant) -> f64 {
        self.opponents(c).filter(|o| o.end_state == EndState::Active).map(|o| self.threat(o)).sum()
    }

    /// A healer heals others through spells; a bare `heal` effect, like Second Wind, heals only its user.
    pub(super) fn is_healer(&self, block: &StatBlock) -> bool {
        block.actions.iter().chain(&block.bonus_actions).any(|a| self.heals_others(block, &a.effects))
    }

    pub(super) fn heals_others(&self, block: &StatBlock, effects: &[Effect]) -> bool {
        self.reaches_heal(block, effects, 1)
    }

    /// Casting a concentration spell would end one whose concentration-held conditions still sit
    /// on an opponent, or whose concentration modifiers are still on a combatant (a Haste on an
    /// ally), or whose Invisibility is still on the caster or an ally. Any other condition on an
    /// ally came from friendly fire, so ending it costs nothing. A condition concentration does not
    /// hold, like Sunburst's Blinded, survives the new spell. An instance on a creature at 0 HP or gone from the encounter holds nothing, so the
    /// caster may recast (ADR 0031).
    pub(super) fn breaks_own_concentration(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> bool {
        let concentration = ability.effects.iter().any(|e| match e {
            Effect::Cast(c) => query::bound_cast_effects(block, &self.book, c).is_some_and(|(_, conc)| conc),
            _ => false,
        });
        let own = Some(actor.id.as_str());
        let standing = |id: Option<&str>| id.and_then(|id| self.combatant(id)).is_some_and(|c| c.hp > 0);
        let holds_modifier = self
            .state
            .active_modifiers
            .iter()
            .any(|m| m.source.as_deref() == own && m.remaining.held_by_concentration() && standing(m.bearer()));
        let held = |c: &crate::encounter::ConditionInstance| c.source.as_deref() == own && c.duration.held_by_concentration();
        concentration
            && actor.concentration.is_some()
            && (holds_modifier
                || self.opponents(actor).any(|o| o.hp > 0 && o.conditions.iter().any(held))
                || self.allies(actor).any(|a| a.hp > 0 && a.conditions.iter().any(|c| c.condition == Condition::Invisible && held(c))))
    }
}
