use super::*;
use crate::spell::RepeatCost;

impl<'a> Ctx<'a> {
    /// A summon that was not commanded takes no plan of its own: it may only Dodge.
    pub(super) fn held_back(actor: &Combatant) -> bool {
        actor.summon.as_ref().is_some_and(SummonLink::is_uncommanded)
    }

    /// The Bonus plans summons and repeats add: the command that readies held summons, and the
    /// Bonus Action repeat a spell grants.
    pub(super) fn summon_bonus_plans(&self, actor: &Combatant, block: &StatBlock) -> Vec<Plan> {
        self.command_plan(actor).into_iter().chain(self.repeat_plan(actor, block, Section::Bonus)).collect()
    }

    /// Adjusts `plan` for what its ability does to summons and repeats: less the summons a new
    /// concentration cast would dismiss, plus the value of a repeat it grants.
    pub(super) fn adjust_for_summons(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, plan: &mut Plan) {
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
    }

    /// Expected damage per round the best plan of a commanded summon deals, from `state`.
    pub(super) fn commanded_damage(state: &EncounterState, id: &str, constants: &PolicyConstants) -> f64 {
        // Callers multiply this by the summon's rounds.
        let ctx = Ctx::new(state, constants, Some(Section::Action));
        ctx.one_turn(|| chosen(&ctx, id, Section::Action)).map_or(0.0, |p| p.expected_damage)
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
        let id = "summon-preview".to_string();
        let state = query::state_with_summon(self.state, actor, &block, summon, &id)?;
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
            zone_moves: Vec::new(),
        })
    }

    /// What a new concentration cast would lose: the summons `actor` holds through its current
    /// concentration and the repeat it holds, as their expected damage per round over the buff
    /// horizon. The second value names what is lost, empty when nothing is.
    pub(super) fn dismissal_cost(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> (f64, String) {
        let casts_concentration = self.casts_concentration(block, ability);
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
        let held_repeat = query::repeat_cost(self.state, &actor.id).zip(query::repeat_ability(self.state, &actor.id));
        if let Some(per_round) = held_repeat.and_then(|(cost, repeat)| self.repeat_per_round(actor, block, &repeat, cost)) {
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

    pub(super) fn casts_concentration(&self, block: &StatBlock, ability: &AbilityEntry) -> bool {
        ability.effects.iter().any(|e| match e {
            Effect::Cast(c) => query::bound_cast_effects(block, &self.book, c).is_some_and(|(_, conc)| conc),
            _ => false,
        })
    }

    /// The best plan's score parts for one use of a repeat `ability`, with no engagement or move
    /// (the entity goes to its target). `None` with nothing worth doing.
    pub(super) fn repeat_value(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section) -> Option<f64> {
        let plan = self.plan_for_inner(actor, block, ability, section)?;
        let w = &self.constants.weights;
        Some(w.expected_damage * plan.expected_damage + w.control * plan.control + w.survival * plan.survival)
    }

    /// What a repeat adds per round. A Bonus Action repeat adds its whole value; an action repeat
    /// adds only what it beats the caster's best slot-free action by, floored at 0.
    fn repeat_per_round(&self, actor: &Combatant, block: &StatBlock, repeat: &AbilityEntry, cost: RepeatCost) -> Option<f64> {
        match cost {
            RepeatCost::BonusAction => self.one_turn(|| self.repeat_value(actor, block, repeat, Section::Bonus)),
            RepeatCost::Action => self.one_turn(|| {
                let value = self.repeat_value(actor, block, repeat, Section::Action)?;
                Some((value - self.slot_free_action(actor, block)).max(0.0))
            }),
        }
    }

    /// The score of the best action plan that spends no slot or limited use and keeps
    /// concentration, 0 with none. Computed once per planning pass.
    fn slot_free_action(&self, actor: &Combatant, block: &StatBlock) -> f64 {
        if let Some(known) = self.slot_free.borrow().get(&actor.id) {
            return *known;
        }
        let best = block
            .actions
            .iter()
            .filter(|a| !a.effects.is_empty() && query::ability_ready(self.state, &actor.id, a))
            .filter(|a| !is_limited(block, &self.book, a) && !self.casts_concentration(block, a))
            .filter_map(|a| self.plan_for_inner(actor, block, a, Section::Action))
            .map(|p| p.score)
            .fold(0.0, f64::max);
        self.slot_free.borrow_mut().insert(actor.id.clone(), best);
        best
    }

    /// The repeat a spell grants, scored as any attack or area plan is and taken when it beats
    /// every other plan of the action it costs (ADR 0030). `None` outside that section and on the
    /// cast turn.
    pub(super) fn repeat_plan(&self, actor: &Combatant, block: &StatBlock, section: Section) -> Option<Plan> {
        let grant = actor.repeat.as_ref().filter(|g| g.armed)?;
        let spends = match query::repeat_cost(self.state, &actor.id)? {
            RepeatCost::Action => Section::Action,
            RepeatCost::BonusAction => Section::Bonus,
        };
        if section != spends {
            return None;
        }
        let ability = query::repeat_ability(self.state, &actor.id)?;
        let mut plan = self.plan_for_inner(actor, block, &ability, section)?;
        plan.kind = PlanKind::Repeat;
        plan.reason = format!("repeats {}: {}", grant.spell_id, plan.reason);
        Some(plan)
    }

    /// The value a cast of a repeating spell adds: what its repeat adds per round over the buff horizon.
    pub(super) fn repeat_gain(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry) -> Option<(f64, String)> {
        let mut gain = 0.0;
        let mut spells = Vec::new();
        for effect in &ability.effects {
            let Effect::Cast(cast) = effect else { continue };
            let Some(spell) = self.book.get(&cast.spell_id) else { continue };
            let Some(cost) = spell.repeat else { continue };
            let level = query::cast_level(spell, cast).ok()?;
            let bound = query::cast_effects(self.book.vintage(), spell, level, Some(block)).ok()?.effects;
            let repeat = AbilityEntry {
                id: query::REPEAT_ABILITY_ID.into(),
                name: spell.name.clone(),
                desc: None,
                kind: crate::stat_block::AbilityKind::Modeled,
                effects: bound,
                agent_clauses: vec![],
                default_resolution: None,
                usage: None,
                must_see: spell.must_see,
                magical_effect: false,
                repeats_spell: true,
                trigger: None,
            };
            gain += self.repeat_per_round(actor, block, &repeat, cost)? * self.repeat_rounds(actor);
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
            .filter(|c| c.summon.as_ref().is_some_and(|l| l.summoner == actor.id && l.is_uncommanded()))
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
            zone_moves: Vec::new(),
        })
    }
}
