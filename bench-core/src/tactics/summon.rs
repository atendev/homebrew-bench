use super::*;

impl<'a> Ctx<'a> {
    /// Expected damage per round the best plan of a commanded summon deals, from `state`.
    pub(super) fn commanded_damage(state: &EncounterState, id: &str, constants: &PolicyConstants) -> f64 {
        choose(state, id, Section::Action, constants).map_or(0.0, |p| p.expected_damage)
    }

    /// One summon of `summon` as a commanded combatant of the actor's side, Near to every
    /// opponent, and its expected damage per round. Soak, control and command costs are not valued.
    pub(super) fn summon_round_damage(&self, actor: &Combatant, summon: &crate::summon::Summon) -> Option<(f64, usize)> {
        let key = format!("{}|{}|{:?}|{}|{}", actor.id, summon.spell_id, summon.command, summon.count, summon.stat_block);
        if let Some(known) = self.summon_damage.borrow().get(&key) {
            return *known;
        }
        let found = self.summon_round_damage_uncached(actor, summon);
        self.summon_damage.borrow_mut().insert(key, found);
        found
    }

    pub(super) fn summon_round_damage_uncached(&self, actor: &Combatant, summon: &crate::summon::Summon) -> Option<(f64, usize)> {
        let count = usize::try_from(summon.count.as_u64()?).ok()?.min(10);
        let block: StatBlock = serde_json::from_value(summon.stat_block.clone()).ok()?;
        let mut state = self.state.clone();
        crate::encounter::add_snapshot(&mut state.stat_blocks, &block).ok()?;
        let id = "summon-preview".to_string();
        let mut c = crate::encounter::new_combatant(id.clone(), block.name.clone(), &block, &actor.side_id);
        c.summon = Some(crate::encounter::SummonLink { summoner: actor.id.clone(), spell_id: summon.spell_id.clone(), command: summon.command, commanded: true });
        for o in state.combatants.iter_mut().filter(|o| o.side_id != actor.side_id) {
            c.ranges.insert(o.id.clone(), RangeBand::Near);
            o.ranges.insert(id.clone(), RangeBand::Near);
        }
        let at = state.initiative_order.iter().position(|i| *i == actor.id).map_or(state.initiative_order.len(), |p| p + 1);
        state.initiative_order.insert(at, id.clone());
        state.combatants.push(c);
        Some((Self::commanded_damage(&state, &id, self.constants), count))
    }

    /// Rounds a summon's damage counts over: the buff horizon cut to the rounds the fight has
    /// left, weighted by the chance the caster keeps concentration. A summon acts right after its
    /// summoner, so its first round is safe.
    pub(super) fn summon_rounds(&self, actor: &Combatant, concentration: bool) -> (f64, f64, f64) {
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        let k = if concentration { self.concentration_keep(actor) } else { 1.0 };
        (weighted_rounds(h, k, true), h, k)
    }

    /// Plan for a cast whose effects are all summons: valued as expected damage per round over
    /// the buff horizon, assuming each summon is commanded every round (ADR 0012, ticket 092).
    pub(super) fn summon_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, summons: &(Vec<crate::summon::Summon>, bool)) -> Option<Plan> {
        let (found, concentration) = summons;
        let (rounds, h, k) = self.summon_rounds(actor, *concentration);
        let mut per_round = 0.0;
        let mut made = 0;
        for summon in found {
            let (damage, count) = self.summon_round_damage(actor, summon)?;
            per_round += damage * count as f64;
            made += count;
        }
        let damage = per_round * rounds;
        let cost = if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        let w = &self.constants.weights;
        Some(Plan {
            kind: PlanKind::Summon,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets: Vec::new(),
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control: 0.0,
            survival: 0.0,
            score: w.score(damage, 0.0, 0.0, cost),
            reason: format!("summons {made}, {per_round:.1} expected damage per round over {rounds:.2} of {h:.2} rounds at keep {k:.2}"),
            resource,
            area: None,
            choice: None,
            disengage: None,
        })
    }

    /// What a new concentration cast would lose: the summons `actor` holds through its current
    /// concentration and the repeat it holds, as their expected damage per round over the buff
    /// horizon. The second value names what is lost, empty when nothing is.
    pub(super) fn dismissal_cost(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> (f64, String) {
        let casts_concentration = ability.effects.iter().any(|e| match e {
            Effect::Cast(c) => engine::bound_cast_effects(block, &self.book, c).is_some_and(|(_, conc)| conc),
            _ => false,
        });
        let Some(spell) = actor.concentration.as_deref().filter(|_| casts_concentration) else { return (0.0, String::new()) };
        let held: Vec<&Combatant> = self
            .state
            .combatants
            .iter()
            .filter(|c| c.end_state == EndState::Active && c.summon.as_ref().is_some_and(|l| l.summoner == actor.id && l.spell_id == spell))
            .collect();
        let mut lost = 0.0;
        let mut named = Vec::new();
        if !held.is_empty() {
            let (rounds, _, _) = self.summon_rounds(actor, true);
            lost += held.iter().map(|c| self.commanded_damage_of(c)).sum::<f64>() * rounds;
            named.push(format!("{} summons", held.len()));
        }
        if let Some(per_round) = self.repeat_value(actor, block, engine::repeat_ability(self.state, &actor.id)) {
            lost += per_round * self.repeat_rounds(actor);
            named.push("its repeat".to_string());
        }
        (lost, named.join(" and "))
    }

    /// Rounds a repeat counts over: the buff horizon cut to the rounds the fight has left, weighted
    /// by the chance the caster keeps concentration. A repeat comes on a later turn, so each one
    /// has stood a round of opposition first.
    pub(super) fn repeat_rounds(&self, actor: &Combatant) -> f64 {
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        weighted_rounds(h, self.concentration_keep(actor), false)
    }

    /// The best plan's score parts for one use of a repeat `ability`, with no engagement or move
    /// (the entity goes to its target). `None` with no ability or nothing worth doing.
    pub(super) fn repeat_value(&self, actor: &Combatant, block: &StatBlock, ability: Option<AbilityEntry>) -> Option<f64> {
        let plan = self.plan_for_inner(actor, block, &ability?, Section::Bonus)?;
        let w = &self.constants.weights;
        Some(w.expected_damage * plan.expected_damage + w.control * plan.control + w.survival * plan.survival)
    }

    /// The Bonus Action a repeating spell grants, scored as any attack plan is and taken when it
    /// beats every other Bonus Action plan (ADR 0030). Not on the cast turn.
    pub(super) fn repeat_plan(&self, actor: &Combatant, block: &StatBlock) -> Option<Plan> {
        let grant = actor.repeat.as_ref().filter(|g| g.armed)?;
        let ability = engine::repeat_ability(self.state, &actor.id)?;
        let mut plan = self.plan_for_inner(actor, block, &ability, Section::Bonus)?;
        plan.kind = PlanKind::Repeat;
        plan.reason = format!("repeats {}: {}", grant.spell_id, plan.reason);
        Some(plan)
    }

    /// The value a cast of a repeating spell adds: its repeat's score per round over the buff horizon.
    pub(super) fn repeat_gain(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> Option<(f64, String)> {
        let mut gain = 0.0;
        let mut spells = Vec::new();
        for effect in &ability.effects {
            let Effect::Cast(cast) = effect else { continue };
            let Some(spell) = self.book.get(&cast.spell_id).filter(|s| s.repeat) else { continue };
            let level = engine::cast_level(spell, cast).ok()?;
            let bound = engine::cast_effects(spell, level, Some(block)).ok()?.effects;
            let repeat = AbilityEntry {
                id: engine::REPEAT_ABILITY_ID.into(),
                name: spell.name.clone(),
                desc: None,
                kind: crate::stat_block::AbilityKind::Modeled,
                effects: bound,
                agent_clauses: vec![],
                default_resolution: None,
                usage: None,
                trigger: None,
            };
            gain += self.repeat_value(actor, block, Some(repeat))? * self.repeat_rounds(actor);
            spells.push(spell.id.clone());
        }
        (gain > 0.0).then(|| (gain, spells.join(", ")))
    }

    /// `summon`'s expected damage per round if it were commanded now, on a fresh turn.
    pub(super) fn commanded_damage_of(&self, summon: &Combatant) -> f64 {
        if let Some(known) = self.commanded.borrow().get(&summon.id) {
            return *known;
        }
        let damage = self.commanded_damage_uncached(summon);
        self.commanded.borrow_mut().insert(summon.id.clone(), damage);
        damage
    }

    pub(super) fn commanded_damage_uncached(&self, summon: &Combatant) -> f64 {
        let mut state = self.state.clone();
        if let Some(c) = state.combatants.iter_mut().find(|c| c.id == summon.id) {
            if let Some(link) = c.summon.as_mut() {
                link.commanded = true;
            }
            c.action_economy = crate::encounter::ActionEconomy::default();
        }
        Self::commanded_damage(&state, &summon.id, self.constants)
    }

    /// The caster's built-in `command` Bonus Action: worth the expected damage its uncommanded
    /// summons would deal this round if commanded, against the Dodge they take if not, which the
    /// engine gives no effect (ADR 0012, ticket 092).
    pub(super) fn command_plan(&self, actor: &Combatant) -> Option<Plan> {
        let held: Vec<&Combatant> = self
            .state
            .combatants
            .iter()
            .filter(|c| c.end_state == EndState::Active)
            .filter(|c| c.summon.as_ref().is_some_and(|l| l.summoner == actor.id && l.command == crate::summon::SummonCommand::BonusAction && !l.commanded))
            .collect();
        if held.is_empty() {
            return None;
        }
        let damage: f64 = held.iter().map(|c| self.commanded_damage_of(c)).sum();
        let w = &self.constants.weights;
        Some(Plan {
            kind: PlanKind::Command,
            actor_id: actor.id.clone(),
            section: Section::Bonus,
            action_id: "command".into(),
            targets: Vec::new(),
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control: 0.0,
            survival: 0.0,
            score: w.expected_damage * damage,
            reason: format!("commands {} summons, {damage:.1} expected damage against a Dodge worth 0.0", held.len()),
            resource: None,
            area: None,
            choice: None,
            disengage: None,
        })
    }
}
