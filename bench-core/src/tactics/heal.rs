use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn heal_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>) -> Option<Plan> {
        let amount = self.heal_amount(block, &ability.effects);
        if amount <= 0.0 {
            return None;
        }
        let self_only = !self.heals_others(block, &ability.effects);
        let barred = self.target_barred(actor, block, ability);
        let healer = !self_only && self.is_healer(block);
        let enemies_left = self.opponents(actor).any(|o| o.end_state == EndState::Active);
        if !enemies_left {
            return None;
        }
        let downed: Vec<&Combatant> = self
            .allies(actor)
            .filter(|a| (a.end_state == EndState::Unconscious || a.end_state == EndState::Stable) && !barred(a))
            .collect();
        let w = &self.constants.weights;
        let cap = fill_cap(block, &self.book, ability);
        let spill = |taken: &[String], room: usize| -> Vec<(f64, &'a Combatant)> {
            let mut rows: Vec<(f64, &'a Combatant)> = self
                .allies(actor)
                .filter(|a| a.end_state == EndState::Active && (!self_only || a.id == actor.id) && !taken.contains(&a.id) && !barred(a))
                .map(|a| (amount.min(f64::from(a.max_hp - a.hp)), a))
                .filter(|(restored, _)| *restored > 0.0)
                .collect();
            rows.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.id.cmp(&y.1.id)));
            rows.truncate(room);
            rows
        };
        if healer {
            let mut revivable: Vec<(f64, &Combatant)> = downed.iter().map(|a| (self.revived_threat(a), *a)).filter(|(t, _)| *t > 0.0).collect();
            revivable.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.id.cmp(&y.1.id)));
            revivable.truncate(cap);
            if let Some(&(contribution, ally)) = revivable.first() {
                let mut targets: Vec<String> = revivable.iter().map(|(_, a)| a.id.clone()).collect();
                let mut survival: f64 = revivable.iter().map(|(t, _)| 2.0 * t).sum();
                let revived = targets.len();
                for (restored, a) in spill(&targets, cap - revived) {
                    targets.push(a.id.clone());
                    survival += restored;
                }
                let mut reason = format!("revives downed {} (expected {:.1} per round over two rounds)", ally.id, contribution);
                if cap > 1 {
                    reason = format!("{}: {reason}, {revived} revived", fill_note(&ability.id, &targets, cap));
                }
                return Some(Plan {
                    kind: PlanKind::Revive,
                    actor_id: actor.id.clone(),
                    section,
                    action_id: ability.id.clone(),
                    targets,
                    movement: vec![],
                    picks: vec![],
                    expected_damage: 0.0,
                    control: 0.0,
                    survival,
                    score: w.survival * survival,
                    reason,
                    resource,
                    area: None,
                    choice: None,
                    disengage: None,
                    zone_moves: Vec::new(),
                });
            }
        }
        let mut best: Option<(f64, &Combatant)> = None;
        for ally in self.allies(actor).filter(|a| a.end_state == EndState::Active && (!self_only || a.id == actor.id) && !barred(a)) {
            if hp_fraction(ally) >= self.constants.heal_threshold {
                continue;
            }
            let likely_downed = self.incoming(ally) >= f64::from(ally.hp + ally.temp_hp);
            if !likely_downed {
                continue;
            }
            let restored = amount.min(f64::from(ally.max_hp - ally.hp));
            if best.map_or(true, |(b, c)| restored > b || (restored == b && ally.id < c.id)) {
                best = Some((restored, ally));
            }
        }
        let (restored, ally) = best?;
        let mut targets = vec![ally.id.clone()];
        let mut survival = restored;
        for (more, a) in spill(&targets, cap.saturating_sub(1)) {
            targets.push(a.id.clone());
            survival += more;
        }
        let mut reason = format!("heals {} below {:.0}% HP and likely downed before its next turn, restoring {restored:.1}", ally.id, self.constants.heal_threshold * 100.0);
        if cap > 1 {
            reason = format!("{}: {reason}", fill_note(&ability.id, &targets, cap));
        }
        Some(Plan {
            kind: PlanKind::Heal,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: vec![],
            picks: vec![],
            expected_damage: 0.0,
            control: 0.0,
            survival,
            score: w.survival * survival,
            reason,
            resource,
            area: None,
            choice: None,
            disengage: None,
            zone_moves: Vec::new(),
        })
    }

    /// Threat a downed ally would carry once back up, measured as if it could act.
    pub(super) fn revived_threat(&self, ally: &Combatant) -> f64 {
        let mut up = ally.clone();
        up.end_state = EndState::Active;
        up.hp = up.hp.max(1);
        self.threat_parts_fresh(&up).total
    }

    pub(super) fn heal_amount(&self, block: &StatBlock, effects: &[Effect]) -> f64 {
        effects
            .iter()
            .map(|e| match e {
                Effect::Heal(h) => h.dice.as_deref().map_or(0.0, dice_mean) + f64::from(h.modifier),
                Effect::Cast(cast) => query::bound_cast_effects(block, &self.book, cast).map_or(0.0, |(fx, _)| self.heal_amount(block, &fx)),
                Effect::Area(area) => self.heal_amount(block, std::slice::from_ref(&*area.effect)),
                _ => 0.0,
            })
            .sum()
    }
}
