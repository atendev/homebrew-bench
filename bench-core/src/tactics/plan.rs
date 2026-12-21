use super::*;

impl<'a> Ctx<'a> {
    /// The plan for `ability`, less what a concentration cast would dismiss: the summons the
    /// actor holds through its current concentration are lost value (ADR 0012, ticket 092).
    pub(super) fn plan_for(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let mut plan = self.plan_for_inner(actor, block, ability, section)?;
        let (lost, held) = self.dismissal_cost(actor, block, ability);
        if lost > 0.0 {
            plan.survival -= lost;
            plan.score -= self.constants.weights.survival * lost;
            plan.reason.push_str(&format!("; dismisses {held} (-{lost:.1})"));
        }
        if let Some((gain, spell)) = self.repeat_gain(actor, block, ability) {
            plan.score += gain;
            plan.reason.push_str(&format!("; {spell} repeats on later turns (+{gain:.1})"));
        }
        Some(plan)
    }

    /// The plan for one use of `ability`. One that reaches a `choose_one` is planned once per
    /// option and takes the best score, the option listed first on a tie.
    pub(super) fn plan_for_inner(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let reached = crate::choice::reach(block, &self.book, &ability.effects);
        if reached.count == 0 {
            return self.plan_written(actor, block, ability, section);
        }
        let mut best: Option<Plan> = None;
        for id in &reached.ids {
            if let Some(mut plan) = self.plan_option(actor, block, ability, section, &reached.spells, id) {
                if best.as_ref().is_none_or(|b| plan.score > b.score) {
                    plan.reason.push_str(&format!("; chooses {id}"));
                    plan.choice = Some(id.clone());
                    best = Some(plan);
                }
            }
        }
        best
    }

    /// Plans `ability` as the ordinary ability it is once option `id` is spliced into it, into the
    /// block's abilities and into the `spells` it casts.
    fn plan_option(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, spells: &[String], id: &str) -> Option<Plan> {
        let splice = |entry: &mut AbilityEntry| entry.effects = crate::effect::splice(&entry.effects, id);
        let mut homebrew: Vec<crate::spell::SpellEffect> = spells
            .iter()
            .filter_map(|s| self.book.get(s))
            .map(|s| crate::spell::SpellEffect { effects: crate::effect::splice(&s.effects, id), ..s.clone() })
            .collect();
        homebrew.extend_from_slice(&self.state.homebrew_spells);
        let mut block = block.clone();
        block.actions.iter_mut().chain(&mut block.bonus_actions).for_each(splice);
        let mut ability = ability.clone();
        splice(&mut ability);
        let book = SpellBook::new(&homebrew).unwrap_or_else(|_| SpellBook::homebrew_only(&homebrew));
        let variant = Ctx { book, choice_variant: true, ..Ctx::new(self.state, self.constants, self.section) };
        variant.threat_nesting.set(self.threat_nesting.get());
        variant.plan_written(actor, &block, &ability, section)
    }

    fn plan_written(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let resource = usage_word(block, &self.book, ability);
        if let Some(summons) = top_summons(block, &self.book, &ability.effects) {
            return self.summon_plan(actor, block, ability, section, resource, &summons);
        }
        if self.breaks_own_concentration(actor, block, ability) || only_disengages(&ability.effects) {
            return None;
        }
        if let Some((zone, concentration, spell_id)) = top_zone(block, &self.book, &ability.effects) {
            return self.zone_plan(actor, block, ability, section, resource, &zone, concentration, &spell_id);
        }
        if self.heals(block, &ability.effects) {
            return self.heal_plan(actor, block, ability, section, resource);
        }
        let (modifiers, only_modifiers) = top_modifiers(block, &self.book, &ability.effects);
        if !modifiers.is_empty() && only_modifiers {
            return self.modifier_plan(actor, block, ability, section, resource, &modifiers);
        }
        if only_self_teleports(block, &self.book, &ability.effects) {
            return Some(self.teleport_plan(actor, block, ability, section, resource));
        }
        let own = self.bearer_value(&BuffOutlook::new(actor), actor, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Actor));
        if let Some((area, effect)) = area_of(block, &self.book, &ability.effects) {
            return self.area_plan(actor, block, ability, section, resource, &area, &effect, false);
        }
        if let Some((area, effect)) = prose_area(ability) {
            return self.area_plan(actor, block, ability, section, resource, &area, &effect, true);
        }
        self.strike_plan(actor, block, ability, section, resource, &own)
    }

    fn strike_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, own: &BearerValue) -> Option<Plan> {
        let repeating = ability.id == engine::REPEAT_ABILITY_ID;
        let melee = !repeating && needs_engaged(block, &self.book, &ability.effects, 0);
        let ranged = !repeating && has_ranged_attack(block, &self.book, &ability.effects, 0);
        let immediate = |t: &Combatant| self.ability_value(actor, block, ability, t, 0, Footing::default()).0.damage;
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        let barred = self.type_barred(block, ability);
        ranked.retain(|t| !barred(t));
        for &target in &ranked {
            let band = self.band(actor, target);
            let mut movement = Vec::new();
            let mut penalty = 0.0;
            let mut disengaged: Option<(DisengageBy, f64, f64)> = None;
            if melee && band != RangeBand::Engaged {
                let cost = band_cost(band, RangeBand::Engaged);
                if self.movement_left(actor) < cost || section == Section::Legendary {
                    continue;
                }
                movement.push(Movement { target_id: target.id.clone(), band: RangeBand::Engaged, feet: self.movement_left(actor) });
            }
            let engaged_foes: Vec<&Combatant> = self
                .opponents(actor)
                .filter(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Engaged)
                .collect();
            let footing = Footing { moves: if movement.is_empty() { Moves::Stays } else { Moves::In } };
            let (mut value, mut picks) = self.ability_value(actor, block, ability, target, 0, footing);
            if ranged && !melee && !engaged_foes.is_empty() && section != Section::Legendary {
                let cost = 5 * engaged_foes.len() as u32;
                if self.movement_left(actor) >= cost {
                    let (stepped, stepped_picks) = self.ability_value(actor, block, ability, target, 0, Footing::STEPPED_OUT);
                    let oa = self.step_out_penalty(actor, &engaged_foes);
                    let w = &self.constants.weights;
                    let disengage = if oa > 0.0 { self.disengage_option(actor).filter(|(_, cost)| *cost < w.survival * oa) } else { None };
                    let paid = disengage.as_ref().map_or(oa, |(_, cost)| cost / w.survival);
                    if stepped.worth() - paid > value.worth() {
                        value = stepped;
                        picks = stepped_picks;
                        match disengage {
                            Some((by, cost)) => disengaged = Some((by, oa, cost)),
                            None => penalty = oa,
                        }
                        let left = self.movement_left(actor);
                        movement = engaged_foes
                            .iter()
                            .map(|o| Movement { target_id: o.id.clone(), band: RangeBand::Near, feet: left })
                            .collect();
                    }
                }
            }
            value.damage = value.damage.min(hit_points(target));
            let kill = if value.damage >= hit_points(target) { self.threat(target) } else { 0.0 };
            let survival = kill - penalty + value.survival + own.survival;
            let w = &self.constants.weights;
            let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
            let disengage_cost = disengaged.as_ref().map_or(0.0, |d| d.2);
            let score = w.score(value.damage + own.damage, value.control, survival, cost) - disengage_cost;
            let mut reason = format!(
                "top-priority target {} (threat {:.1}), expected damage {:.1}",
                target.id,
                self.threat(target),
                value.damage
            );
            if value.control > 0.0 {
                reason.push_str(&format!(", control {:.1}", value.control));
            }
            if kill > 0.0 {
                reason.push_str(", likely drops it");
            }
            if penalty > 0.0 {
                reason.push_str(&format!(", steps out of melee despite {penalty:.1} opportunity damage"));
            }
            if let Some((by, avoided, _)) = &disengaged {
                let name = match by {
                    DisengageBy::Bonus(id) => id.clone(),
                    DisengageBy::Extra => self.extra_action_source(actor).map_or_else(|| "its extra action".into(), |source| format!("{source}'s extra action")),
                };
                reason.push_str(&format!(", steps out of melee, {name} avoids {avoided:.1} opportunity damage"));
            }
            if value.survival > 0.0 {
                reason.push_str(&format!(", teleports clear of {:.1} opportunity damage", value.survival));
            }
            let mut targets = vec![target.id.clone()];
            let cap = fill_cap(block, &self.book, ability);
            let (mut damage, mut control, mut survival, mut score) = (value.damage, value.control, survival, score);
            for extra in ranked.iter().filter(|o| o.id != target.id) {
                if targets.len() >= cap {
                    break;
                }
                let (v, _) = self.ability_value(actor, block, ability, extra, 0, Footing::default());
                let hit = v.damage.min(hit_points(extra));
                let kill = if hit >= hit_points(extra) { self.threat(extra) } else { 0.0 };
                if hit + v.control + v.survival <= 0.0 {
                    continue;
                }
                targets.push(extra.id.clone());
                damage += hit;
                control += v.control;
                survival += kill + v.survival;
                score += w.expected_damage * hit + w.control * v.control + w.survival * (kill + v.survival);
            }
            if cap > 1 {
                reason = format!("{}: {reason}", fill_note(&ability.id, &targets, cap));
            }
            return Some(Plan {
                kind: PlanKind::Strike,
                actor_id: actor.id.clone(),
                section,
                action_id: ability.id.clone(),
                targets,
                movement,
                picks,
                expected_damage: damage,
                control,
                survival,
                score,
                reason,
                resource,
                area: None,
                choice: None,
                disengage: disengaged.map(|d| d.0),
            });
        }
        None
    }
}
