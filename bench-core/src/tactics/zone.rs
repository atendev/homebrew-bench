use super::*;

impl<'a> Ctx<'a> {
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
                let pick = self.area_plan(actor, block, ability, section, None, &zone.area, &zone.effect, false)?;
                let note = pick.area.clone().unwrap_or_default();
                (Value { damage: pick.expected_damage, control: pick.control, ..Default::default() }, -pick.survival, pick.targets, false, note)
            }
            ZoneOrigin::Self_ => {
                let (engaged, fill) = engine::aura_reading(self.state, &actor.id, zone);
                let read: Vec<&Combatant> = engaged.iter().chain(fill.iter()).filter_map(|id| self.combatant(id)).collect();
                let (mut foes, allies, closing, note): (Vec<&Combatant>, Vec<&Combatant>, bool, String) = if !read.is_empty() {
                    let (f, a) = read.into_iter().partition(|c| c.side_id != actor.side_id);
                    (f, a, false, "read from engagement".into())
                } else if self.opponents(actor).any(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Near) {
                    let class = area_class(&zone.area);
                    let count = match class {
                        AreaClass::Small => self.constants.area_counts.small,
                        AreaClass::Medium => self.constants.area_counts.medium,
                        AreaClass::Large => self.constants.area_counts.large,
                    } as usize;
                    let immediate = |t: &Combatant| per_target(t).damage;
                    let mut ranked = self.ranked_opponents(actor, Some(&immediate));
                    ranked.truncate(count);
                    (ranked, vec![], true, "projected: the size class closes in, one round of closing".into())
                } else {
                    (vec![], vec![], false, "bearer at far: no members".into())
                };
                if let Some(n) = zone.pick {
                    foes.sort_by_key(|c| self.state.initiative_order.iter().position(|i| *i == c.id).unwrap_or(usize::MAX));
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
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control,
            survival,
            score: w.expected_damage * damage + w.control * control + w.survival * survival - w.resource_cost * cost,
            reason: format!(
                "zone, {note}; per firing {:.1} damage {:.1} control {harm:.1} ally harm; {n:.2} firings over {h:.2} rounds at keep {k:.2}",
                once.damage, once.control
            ),
            resource,
            area: None,
            disengage: None,
        })
    }
}
