use super::*;

/// A strike on one target: what it is worth there and how the actor gets to use it.
struct Approach<'t> {
    target: &'t Combatant,
    value: Value,
    /// The kill test, read before `value` was capped.
    drops_now: bool,
    wake: f64,
    picks: Vec<Vec<usize>>,
    movement: Vec<Movement>,
    penalty: f64,
    disengaged: Option<(DisengageBy, f64, f64)>,
    spent: u32,
    stepped_out: bool,
}

impl<'a> Ctx<'a> {
    /// The plan for `ability`, less what a concentration cast would dismiss: the summons the
    /// actor holds through its current concentration are lost value (ADR 0012, ticket 092).
    pub(super) fn plan_for(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let mut plan = self.plan_for_inner(actor, block, ability, section)?;
        self.adjust_for_summons(actor, block, ability, &mut plan);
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
        let book = SpellBook::new(&homebrew).unwrap_or_else(|_| SpellBook::homebrew_only(&homebrew)).as_of(self.book.vintage());
        let mut variant = Ctx { book, ..Ctx::new(self.state, self.constants, self.section) };
        variant.threat_nesting.set(self.threat_nesting.get());
        variant.turns.set(self.turns.get());
        variant.action_targets.clone_from(&self.action_targets);
        variant.plan_written(actor, &block, &ability, section)
    }

    fn plan_written(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        if self.unseen(actor, block, ability, []) {
            return None;
        }
        self.plan_sighted(actor, block, ability, section)
            .filter(|p| !self.unseen(actor, block, ability, p.targets.iter().map(String::as_str)))
    }

    fn plan_sighted(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<Plan> {
        let resource = usage_word(block, &self.book, ability);
        if self.breaks_own_concentration(actor, block, ability) || only_disengages(&ability.effects) {
            return None;
        }
        if let Some(summons) = top_summons(block, &self.book, &ability.effects) {
            return self.summon_plan(actor, block, ability, section, resource, &summons);
        }
        if let Some((zones, concentration, spell_id)) = top_zones(block, &self.book, &ability.effects) {
            return self.zone_plan(actor, block, ability, section, resource, &zones, concentration, &spell_id);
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
        let own = self.bearer_value(&BuffOutlook::new(Scored { actor, magic: Magic::of(ability) }), actor, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Actor));
        if let Some(a) = area_of(block, &self.book, &ability.effects) {
            let chosen = a.spares == Some(ZoneSpares::Chosen);
            return self.area_plan(actor, block, ability, section, resource, &a.area, &a.effect, chosen, false, Footing::for_plan(ability, section));
        }
        if let Some((area, effect)) = prose_area(ability) {
            return self.area_plan(actor, block, ability, section, resource, &area, &effect, false, true, Footing::default());
        }
        self.strike_plan(actor, block, ability, section, resource, &own)
    }

    fn strike_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, own: &BearerValue) -> Option<Plan> {
        let repeating = ability.id == query::REPEAT_ABILITY_ID;
        let melee = !repeating && needs_engaged(block, &self.book, &ability.effects, 0);
        let ranged = !repeating && has_ranged_attack(block, &self.book, &ability.effects, 0);
        let cast = Footing::for_plan(ability, section);
        let immediate = |t: &Combatant| self.ability_value(actor, block, ability, t, 0, cast).0.total_damage();
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        let barred = self.target_barred(actor, block, ability);
        ranked.retain(|t| !barred(t) && !(melee && crate::engine::fear_bars(self.state, actor, &t.id, RangeBand::Engaged)));
        let approach = |target| self.approach(actor, block, ability, section, target, melee, ranged);
        ranked.sort_by_cached_key(|&t| self.holds_damage_ended(t) && approach(t).is_some_and(|a| a.wake > 0.0));
        let plan_on = |approach, over| self.strike_on(actor, block, ability, section, resource.clone(), own, &ranked, approach, over);
        let free_first = self.only_held_left(actor);
        let mut usable = ranked.iter().enumerate().filter_map(|(i, &target)| Some((i, self.worth_waking(approach(target)?, free_first)?)));
        let (at, top) = usable.next()?;
        // A ward takes the band's `dies` or `drop_to_zero`, however many other damage events the use lands.
        let band_kills = |a: &Approach| a.value.band_kill && self.state.ward_on(&a.target.id).is_none();
        // Most uses hold no kill band, so this spares them planning every other target.
        if band_kills(&top) || !holds_kill_band(block, &self.book, &ability.effects) {
            return Some(plan_on(top, None));
        }
        let mut kill: Option<(f64, Approach)> = None;
        let floor = self.danger_removed(&top);
        for &target in &ranked[at + 1..] {
            let Some(candidate) = approach(target).filter(|a| band_kills(a)).and_then(|a| self.worth_waking(a, free_first)) else { continue };
            let removed = self.danger_removed(&candidate);
            if removed > kill.as_ref().map_or(floor, |k| k.0) {
                kill = Some((removed, candidate));
            }
        }
        let Some((_, kill)) = kill else { return Some(plan_on(top, None)) };
        let top_target = top.target;
        let passed_over = plan_on(top, None).score;
        let mut plan = plan_on(kill, Some(top_target));
        // Scores count damage, so a kill on few Hit Points could lose the use to a weaker action.
        plan.score = plan.score.max(passed_over);
        Some(plan)
    }

    /// `approach` as the first target of a plan, `None` when waking its target costs all it is worth.
    fn worth_waking<'t>(&self, mut approach: Approach<'t>, free: bool) -> Option<Approach<'t>> {
        if free {
            approach.wake = 0.0;
        }
        let value = &approach.value;
        let nets = self.constants.weights.score(value.damage, value.control - approach.wake, value.survival, 0.0);
        (approach.wake == 0.0 || nets > 0.0).then_some(approach)
    }

    /// The danger one use removes from the target it was planned on.
    fn danger_removed(&self, approach: &Approach) -> f64 {
        let threat = self.threat(approach.target);
        (threat * approach.value.damage / hit_points(approach.target) + approach.value.control).min(threat)
    }

    /// How `actor` would use `ability` on `target`, or `None` when it can't.
    #[allow(clippy::too_many_arguments)]
    fn approach<'t>(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, target: &'t Combatant, melee: bool, ranged: bool) -> Option<Approach<'t>> {
        let cast = Footing::for_plan(ability, section);
        let band = self.band(actor, target);
        let mut movement = Vec::new();
        let mut penalty = 0.0;
        let mut disengaged: Option<(DisengageBy, f64, f64)> = None;
        let (mut spent, mut stepped_out) = (0, false);
        if melee && band != RangeBand::Engaged {
            let cost = band.cost_to(RangeBand::Engaged);
            if self.movement_left(actor) < cost || section == Section::Legendary {
                return None;
            }
            movement.push(Movement { target_id: target.id.clone(), band: RangeBand::Engaged, feet: self.movement_left(actor) });
            spent = cost;
        }
        let engaged_foes: Vec<&Combatant> = self
            .opponents(actor)
            .filter(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Engaged)
            .collect();
        let footing = Footing { moves: if movement.is_empty() { Moves::Stays } else { Moves::In }, ..cast };
        let (mut value, mut picks) = self.ability_value(actor, block, ability, target, 0, footing);
        if ranged && !melee && !engaged_foes.is_empty() && section != Section::Legendary {
            let cost = 5 * engaged_foes.len() as u32;
            if self.movement_left(actor) >= cost {
                let (stepped, stepped_picks) = self.ability_value(actor, block, ability, target, 0, Footing { moves: Moves::Out, ..cast });
                let oa = self.step_out_penalty(actor, &engaged_foes);
                let w = &self.constants.weights;
                let disengage = if oa > 0.0 { self.disengage_option(actor).filter(|(_, cost)| *cost < w.survival * oa) } else { None };
                let paid = disengage.as_ref().map_or(oa, |(_, cost)| cost / w.survival);
                let trapped = crate::engine::moves_refused(self.state, &actor.id, &ability.effects, &stepped_picks, &target.id, cost, true);
                if !trapped && stepped.worth() - paid > value.worth() {
                    (spent, stepped_out) = (cost, true);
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
        let refused = |t: &Combatant| crate::engine::moves_refused(self.state, &actor.id, &ability.effects, &picks, &t.id, spent, stepped_out);
        if refused(target) {
            return None;
        }
        let drops_now = drops(value, target);
        let footing = Footing { moves: if stepped_out { Moves::Out } else { footing.moves }, ..footing };
        let wake = self.wake_cost(actor, block, &ability.effects, target, footing, || drops_now && !self.ward_holds(block, ability, target));
        let value = value.capped(hit_points(target));
        Some(Approach { target, value, drops_now, wake, picks, movement, penalty, disengaged, spent, stepped_out })
    }

    /// The plan for `ability` on the approached target, its other targets filled from `ranked`.
    #[allow(clippy::too_many_arguments)]
    fn strike_on(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, own: &BearerValue, ranked: &[&Combatant], approach: Approach, over: Option<&Combatant>) -> Plan {
        let Approach { target, value, drops_now, wake, picks, movement, penalty, disengaged, spent, stepped_out } = approach;
        let cast = Footing::for_plan(ability, section);
        let refused = |t: &Combatant| crate::engine::moves_refused(self.state, &actor.id, &ability.effects, &picks, &t.id, spent, stepped_out);
        let kill = if drops_now && !self.ward_holds(block, ability, target) { self.threat(target) } else { 0.0 };
        let survival = kill - penalty + value.survival + own.survival;
        let w = &self.constants.weights;
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let disengage_cost = disengaged.as_ref().map_or(0.0, |d| d.2);
        let score = w.score(value.damage + own.damage, value.control - wake, survival, cost) - disengage_cost;
        let lead = match over {
            None => format!("top-priority target {} (threat {:.1})", target.id, self.threat(target)),
            Some(top) => format!("kills {} (threat {:.1}) over higher threat {} (threat {:.1})", target.id, self.threat(target), top.id, self.threat(top)),
        };
        let mut reason = format!("{lead}, expected damage {:.1}", value.damage);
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
        let mut wakes = wake;
        let mut targets = vec![target.id.clone()];
        let cap = fill_cap(block, &self.book, ability);
        let (mut damage, mut control, mut survival, mut score) = (value.damage, value.control - wake, survival, score);
        for extra in ranked.iter().filter(|o| o.id != target.id) {
            if targets.len() >= cap {
                break;
            }
            if refused(extra) {
                continue;
            }
            let (v, _) = self.ability_value(actor, block, ability, extra, 0, cast);
            let hit = v.total_damage().min(hit_points(extra));
            let dropped = drops(v, extra) && !self.ward_holds(block, ability, extra);
            let kill = if dropped { self.threat(extra) } else { 0.0 };
            let wake = self.wake_cost(actor, block, &ability.effects, extra, Footing { ability: Some(&ability.id), ..cast }, || dropped);
            if hit + v.control + v.survival <= 0.0 || (wake > 0.0 && w.score(hit, v.control - wake, v.survival, 0.0) <= 0.0) {
                continue;
            }
            targets.push(extra.id.clone());
            damage += hit;
            wakes += wake;
            control += v.control - wake;
            survival += kill + v.survival;
            score += w.expected_damage * hit + w.control * (v.control - wake) + w.survival * (kill + v.survival);
        }
        if wakes > 0.0 {
            reason.push_str(&format!(", wake cost {wakes:.1}"));
        }
        if cap > 1 {
            reason = format!("{}: {reason}", fill_note(&ability.id, &targets, cap));
        }
        Plan {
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
            zone_moves: Vec::new(),
        }
    }

    /// Whether a ward on `target` keeps one use of `ability` from dropping it: a ward is spent by
    /// one damage event, so only a use that lands several, as a Multiattack does, or one that
    /// removes the target anyway, can get past it.
    pub(super) fn ward_holds(&self, block: &StatBlock, ability: &AbilityEntry, target: &Combatant) -> bool {
        if self.state.ward_on(&target.id).is_none() {
            return false;
        }
        let landed: Vec<Effect> = through_casts(block, &self.book, &ability.effects, CAST_DEPTH)
            .filter_map(|reached| match reached.look {
                Look::Effect(effect) => Some(effect.into_owned()),
                _ => None,
            })
            .collect();
        let events: usize = landed
            .iter()
            .map(|effect| match effect {
                Effect::Multiattack(_) => 2,
                Effect::Attack(_) | Effect::Damage(_) | Effect::SavingThrow(_) | Effect::MoveThenAttack(_) | Effect::UseAction(_) => 1,
                _ => 0,
            })
            .sum();
        events < 2 && !self.removes(&landed, target)
    }
}
