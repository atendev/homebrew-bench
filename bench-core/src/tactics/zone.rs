use super::*;

impl<'a> Ctx<'a> {
    /// The chance `actor` passes every zone save that could land `condition` on it again before it next acts: the
    /// zone moments of the rest of this turn, of the other casters' turns and of its own next turn start, one per
    /// spell per turn (ADR 0025). `self.state` has the escaped condition already gone. A zone that would run out
    /// before its moment is still counted.
    pub(super) fn zone_pass_chance(&self, actor: &Combatant, condition: Condition) -> f64 {
        use ZoneMoment::{EndTurn, SourceEndTurn, SourceStartTurn, StartTurn};
        let order = &self.state.initiative_order;
        let at = self.state.initiative_rank(&actor.id);
        let others = (1..order.len()).map(|n| (order[(at + n) % order.len()].as_str(), [SourceStartTurn, SourceEndTurn]));
        let turns = std::iter::once((actor.id.as_str(), [EndTurn, SourceEndTurn]))
            .chain(others)
            .chain(std::iter::once((actor.id.as_str(), [StartTurn, SourceStartTurn])));
        let mut chance = 1.0;
        for (n, (owner, moments)) in turns.enumerate() {
            let mut fired: Vec<(&str, Option<&str>)> = match n {
                0 => self.state.zone_fired.iter().filter(|f| f.creature == actor.id).map(|f| (f.spell_id.as_str(), f.bearer.as_deref())).collect(),
                _ => Vec::new(),
            };
            let owner_up = self.combatant(owner).is_some_and(|c| c.end_state == EndState::Active);
            for zone in &self.state.zones {
                let due = moments.iter().any(|m| {
                    let caster_turn = || {
                        let turn = zone.source_turn + u32::from(n > 0);
                        owner_up && zone.source == owner && (zone.zone.turns.is_empty() || zone.zone.turns.contains(&turn))
                    };
                    zone.zone.on.contains(m) && (!m.is_source() || caster_turn())
                });
                let key = (zone.spell_id.as_str(), zone.trait_aura.then_some(zone.source.as_str()));
                if !due || fired.contains(&key) || !query::acts_on(self.state, zone, &actor.id) {
                    continue;
                }
                fired.push(key);
                chance *= self.zone_resist_chance(actor, zone, condition);
            }
        }
        chance
    }

    /// The chance one firing of `zone` leaves `actor` without `condition`.
    fn zone_resist_chance(&self, actor: &Combatant, zone: &crate::encounter::ZoneInstance, condition: Condition) -> f64 {
        let lands = |effect: &Effect| matches!(effect, Effect::Condition(c) if c.condition == condition);
        match &*zone.zone.effect {
            Effect::SavingThrow(save)
                if save.on_failure.iter().any(lands)
                    && self.block(actor).is_some_and(|b| !save_skips(save, &zone.source, actor, &b.creature_type)) =>
            {
                self.save_success(actor, save.ability, save.dc)
            }
            effect if lands(effect) => 0.0,
            _ => 1.0,
        }
    }

    /// Plan for a cast whose top-level effect is a zone (ADR 0028): the `appear` value, the creatures the
    /// zone acts on at the cast, plus the net value of its other moments, one firing per member per round over
    /// the buff horizon, weighted by the chance concentration holds. A placed zone takes the cast's area pick
    /// for both. An aura reads its members from engagement once a melee has formed, from the size class with
    /// the horizon less one round of closing while the bearer stands `near`, and as nothing at `far`.
    pub(super) fn zone_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, zone: &ZoneEffect, concentration: bool, spell_id: &str) -> Option<Plan> {
        let held = |z: &&crate::encounter::ZoneInstance| z.source == actor.id;
        if self.state.zones.iter().filter(held).any(|z| z.spell_id == spell_id || (concentration && z.concentration)) {
            return None;
        }
        let own = zone.on.iter().any(|m| matches!(m, ZoneMoment::StartTurn | ZoneMoment::EndTurn));
        let source = zone.on.iter().any(|m| m.is_source());
        let appear = zone.on.contains(&ZoneMoment::Appear);
        let enter = zone.on.contains(&ZoneMoment::Enter);
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        let k = if concentration { self.concentration_keep(actor) } else { 1.0 };
        let per_target = |t: &Combatant| {
            let mut v = self.effect_value(actor, block, &zone.effect, t, 0, Footing::default()).0;
            v.damage = v.damage.min(hit_points(t));
            v
        };
        let firings = |closing: bool| {
            let rounds_h = if closing { (h - 1.0).max(0.0) } else { h };
            let lag = if closing { k } else { 1.0 };
            let mut n = 0.0;
            if appear && !closing {
                n += 1.0;
            }
            if own {
                n += lag * weighted_rounds(rounds_h, k, false);
            }
            if source {
                n += lag * weighted_rounds(rounds_h, k, true);
            }
            if enter && closing {
                n += k;
            }
            n
        };
        let (once, harm, targets, closing, note) = match zone.origin {
            ZoneOrigin::TargetPoint => {
                let pick = self.area_plan(actor, block, ability, section, None, &zone.area, &zone.effect, false, false, Footing::default())?;
                let note = pick.area.clone().unwrap_or_default();
                (Value { damage: pick.expected_damage, control: pick.control, ..Default::default() }, -pick.survival, pick.targets, false, note)
            }
            ZoneOrigin::Self_ => {
                let (engaged, fill) = query::aura_reading(self.state, &actor.id, zone);
                let read: Vec<&Combatant> = engaged.iter().chain(fill.iter()).filter_map(|id| self.combatant(id)).collect();
                let (mut foes, allies, closing, note): (Vec<&Combatant>, Vec<&Combatant>, bool, String) = if !read.is_empty() {
                    let (f, a) = read.into_iter().partition(|c| c.side_id != actor.side_id);
                    (f, a, false, "read from engagement".into())
                } else if self.opponents(actor).any(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Near) {
                    let class = area_class(&zone.area);
                    let count = self.constants.area_counts.of(class);
                    let immediate = |t: &Combatant| per_target(t).damage;
                    let mut ranked = self.ranked_opponents(actor, Some(&immediate));
                    ranked.truncate(count);
                    (ranked, vec![], true, "projected: the size class closes in, one round of closing".into())
                } else {
                    (vec![], vec![], false, "bearer at far: no members".into())
                };
                if let Some(n) = zone.pick {
                    foes.sort_by_key(|c| self.state.initiative_rank(&c.id));
                    foes.truncate(n as usize);
                }
                let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
                    acc.add(per_target(t));
                    acc
                });
                let (full, harm) = (sum(&foes), sum(&allies));
                let note = format!("{note}, {} opponents, {} allies", foes.len(), allies.len());
                (full, harm.damage + harm.control, Vec::new(), closing, note)
            }
        };
        let n = firings(closing);
        let w = &self.constants.weights;
        let (damage, control, survival) = (once.damage * n, once.control * n, -harm * n);
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        Some(Plan {
            kind: PlanKind::Zone,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control,
            survival,
            score: w.score(damage, control, survival, cost),
            reason: format!(
                "zone, {note}; per firing {:.1} damage {:.1} control {harm:.1} ally harm; {n:.2} firings over {h:.2} rounds at keep {k:.2}",
                once.damage, once.control
            ),
            resource,
            area: None,
            choice: None,
            disengage: None,
        })
    }
}
