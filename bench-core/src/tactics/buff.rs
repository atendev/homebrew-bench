use super::*;

impl<'a> Ctx<'a> {
    /// The ability that granted the actor's extra action, such as `haste`.
    pub(super) fn extra_action_source(&self, actor: &Combatant) -> Option<String> {
        self.state.modifiers_on(&actor.id).filter(|m| matches!(m.target, ModifierTarget::ExtraAction { .. })).find_map(|m| m.source_ability.clone())
    }

    /// A plan for an ability whose effects are all teleports of the actor. It targets nobody and
    /// is worth the Opportunity Attacks the actor avoids.
    pub(super) fn teleport_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>) -> Plan {
        let avoided = self.teleport_value(actor, Footing::default());
        let w = &self.constants.weights;
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let mut reason = "teleports".to_string();
        if avoided > 0.0 {
            reason.push_str(&format!(" clear of {avoided:.1} opportunity damage"));
        }
        Plan {
            kind: PlanKind::Teleport,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets: Vec::new(),
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: 0.0,
            control: 0.0,
            survival: avoided,
            score: w.score(0.0, 0.0, avoided, cost),
            reason,
            resource,
            area: None,
            choice: None,
            disengage: None,
            zone_moves: Vec::new(),
        }
    }

    /// A plan for an ability whose effects are all timed modifiers. `self` modifiers are valued
    /// on the actor; `target` ones on the actor, a living ally, or a living opponent on which a
    /// harmful change scores, whichever scores best (ties to the actor, then allies, then
    /// opponents, each by lower id), and the plan targets that bearer. A ward's ties go to the
    /// higher threat first.
    pub(super) fn modifier_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, modifiers: &[TimedModifier]) -> Option<Plan> {
        let targeted = modifiers.iter().any(|m| m.bearer == ModifierBearer::Target);
        let barred = self.target_barred(actor, block, ability);
        let living = |list: Vec<&'a Combatant>| {
            let mut list: Vec<&Combatant> = list.into_iter().filter(|c| c.id != actor.id && c.end_state == EndState::Active && !barred(c)).collect();
            list.sort_by(|a, b| a.id.cmp(&b.id));
            list
        };
        let (allies, opponents) = if targeted { (living(self.allies(actor).collect()), living(self.opponents(actor).collect())) } else { (vec![], vec![]) };
        let outlook = BuffOutlook { action_cast: Footing::for_plan(ability, section).action_cast, ..BuffOutlook::new(Scored { actor, magic: Magic::of(ability) }) };
        let on = |bearer: &Combatant| self.bearer_value(&outlook, bearer, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Target));
        let mut candidates: Vec<(&Combatant, BearerValue)> = std::iter::once(actor).filter(|c| !targeted || !barred(c)).chain(allies).map(|c| (c, on(c))).collect();
        candidates.extend(opponents.into_iter().map(|c| (c, on(c))).filter(|(_, v)| v.damage + v.control + v.survival > 0.0));
        if modifiers.iter().any(|m| m.target == ModifierTarget::DeathWard) {
            candidates.sort_by(|a, b| self.threat(b.0).total_cmp(&self.threat(a.0)));
        }
        let own = self.bearer_value(&outlook, actor, modifiers.iter().filter(|m| m.bearer == ModifierBearer::Actor));
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let mut ranked: Vec<(f64, &Combatant, BearerValue)> = candidates.into_iter().map(|(c, v)| (self.buff_score(&v), c, v)).collect();
        let mut first: Option<usize> = None;
        for (i, (s, _, _)) in ranked.iter().enumerate() {
            if first.map_or(true, |n| *s > ranked[n].0 + 1e-9) {
                first = Some(i);
            }
        }
        let (_, bearer, mut value) = ranked.remove(first?);
        value.add(&own);
        let mut score = self.constants.weights.score(value.damage, value.control, value.survival, cost);
        let mut targets = vec![bearer.id.clone()];
        let cap = if targeted { fill_cap(block, &self.book, ability) } else { 1 };
        while targets.len() < cap {
            let mut next: Option<usize> = None;
            for (i, (s, _, _)) in ranked.iter().enumerate() {
                if next.map_or(true, |n| *s > ranked[n].0 + 1e-9) {
                    next = Some(i);
                }
            }
            let Some(n) = next else { break };
            let (extra_score, extra, extra_value) = ranked.remove(n);
            if extra_score <= 1e-9 {
                break;
            }
            targets.push(extra.id.clone());
            score += extra_score;
            value.damage += extra_value.damage;
            value.control += extra_value.control;
            value.survival += extra_value.survival;
        }
        let mut notes = value.notes.clone();
        if value.extra_action > 0.0 {
            notes.push(format!("extra action {:.1}", value.extra_action));
        }
        if let Some((rounds, h, k)) = value.horizon {
            notes.push(format!("{rounds:.1} of {h:.1} rounds at keep {k:.2}"));
        }
        if value.lethargy > 0.0 {
            notes.push(format!("lethargy -{:.1}", value.lethargy));
        }
        Some(Plan {
            kind: PlanKind::Modifier,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            movement: vec![],
            picks: vec![],
            expected_damage: value.damage,
            control: value.control,
            survival: value.survival,
            score,
            reason: if cap > 1 {
                format!("{} ({})", fill_note(&ability.id, &targets, cap), notes.join(", "))
            } else {
                format!("{} on {} ({})", ability.id, bearer.id, notes.join(", "))
            },
            targets: if targeted { targets } else { vec![] },
            resource,
            area: None,
            choice: None,
            disengage: None,
            zone_moves: Vec::new(),
        })
    }
}

/// The caster's standing side by what the target-borne `modifiers` are worth on each over the
/// buff horizon, best first; ties go to the caster, then to the lower id. A ward's ties go to the
/// higher threat first.
pub(crate) fn rank_buff_bearers(state: &EncounterState, constants: &PolicyConstants, caster_id: &str, modifiers: &[&TimedModifier]) -> Vec<String> {
    let ctx = Ctx::new(state, constants, None);
    let Some(caster) = state.combatants.iter().find(|c| c.id == caster_id) else { return vec![] };
    let mut allies: Vec<&Combatant> = ctx.allies(caster).filter(|c| c.id != caster.id && c.end_state == EndState::Active).collect();
    allies.sort_by(|a, b| a.id.cmp(&b.id));
    let outlook = BuffOutlook::new(Scored { actor: caster, magic: Magic::Spell });
    let mut bearers: Vec<&Combatant> = std::iter::once(caster).chain(allies).collect();
    if modifiers.iter().any(|m| m.target == ModifierTarget::DeathWard) {
        bearers.sort_by(|a, b| ctx.threat(b).total_cmp(&ctx.threat(a)));
    }
    let mut scored: Vec<(f64, &str)> = bearers
        .into_iter()
        .map(|bearer| (ctx.buff_score(&ctx.bearer_value(&outlook, bearer, modifiers.iter().copied())), bearer.id.as_str()))
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, id)| id.to_string()).collect()
}
