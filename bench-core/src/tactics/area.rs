use super::*;

/// The creatures an area cast catches: the opponents in rank order up to the size class's count, then the
/// allies in melee with them, and what each side's share is worth.
pub(super) struct AreaPick<'c> {
    pub enemies: Vec<&'c Combatant>,
    pub caught: Vec<&'c Combatant>,
    pub full: Value,
    pub harm: Value,
    pub tight: Value,
    /// The top opponent alone beats the full pick once the allies it would catch are counted against it.
    pub spares_allies: bool,
    /// The opponent an area placed on one creature takes.
    pub first: &'c Combatant,
    /// The wake cost of the opponents in `full` and of `first` alone.
    pub full_wake: f64,
    pub tight_wake: f64,
}

impl<'a> Ctx<'a> {
    /// The pick `area_plan` scores and `zone_repick` re-runs each turn. `ranked` holds the opponents best first;
    /// those `wake` charges are taken after the rest.
    /// `no_allies` skips the allies; `ally_ok` screens each one; `order` sets which of those the count keeps.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn area_pick<'c>(
        &'c self,
        actor: &Combatant,
        ranked: &[&'c Combatant],
        count: usize,
        no_allies: bool,
        ally_ok: impl Fn(&Combatant) -> bool,
        order: impl FnOnce(Vec<&'c Combatant>) -> Vec<&'c Combatant>,
        per_target: &dyn Fn(&Combatant) -> Value,
        wake: &dyn Fn(&Combatant) -> f64,
    ) -> AreaPick<'c> {
        let mut ranked = ranked.to_vec();
        ranked.sort_by_cached_key(|t| wake(t) > 0.0);
        let first = ranked[0];
        let free_first = self.only_held_left(actor);
        let cost = |t: &Combatant| if free_first && t.id == first.id { 0.0 } else { wake(t) };
        let enemies: Vec<&Combatant> = ranked.iter().take(count).copied().collect();
        let caught: Vec<&Combatant> = if no_allies {
            vec![]
        } else {
            let allies = self
                .allies(actor)
                .filter(|a| a.id != actor.id && a.end_state == EndState::Active && ally_ok(a))
                .filter(|a| enemies.iter().any(|e| self.band(a, e) == RangeBand::Engaged))
                .collect();
            order(allies).into_iter().take(count.saturating_sub(enemies.len()).max(usize::from(enemies.len() > 1))).collect()
        };
        let sum = |list: &[&Combatant]| {
            list.iter().fold(Value::default(), |mut acc, t| {
                acc.add(per_target(t));
                acc
            })
        };
        let (full, harm) = (sum(&enemies), sum(&caught));
        let tight = per_target(first);
        let (full_wake, tight_wake) = (enemies.iter().map(|t| cost(t)).sum::<f64>(), cost(first));
        let spares_allies = tight.total_damage() + tight.control - tight_wake > full.total_damage() + full.control - full_wake - harm.total_damage() - harm.control
            && (!caught.is_empty() || full_wake > 0.0);
        AreaPick { enemies, caught, full, harm, tight, spares_allies, first, full_wake, tight_wake }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn area_plan(
        &self,
        actor: &Combatant,
        block: &StatBlock,
        ability: &AbilityEntry,
        section: Section,
        resource: Option<String>,
        area: &Area,
        effect: &Effect,
        spares_chosen: bool,
        from_prose: bool,
        footing: Footing,
    ) -> Option<Plan> {
        let footing = Footing { ability: Some(&ability.id), magic: Magic::of(ability), ..footing };
        let class = area_class(area);
        let count = self.constants.area_counts.of(class);
        let uncapped = |t: &Combatant| {
            let mut v = self.effect_value(actor, block, effect, t, 0, footing).0;
            for e in &ability.effects {
                if let Effect::Cast(c) = e {
                    v.add(self.delayed_value(actor, block, c, t, 0, footing));
                }
            }
            v
        };
        let per_target = |t: &Combatant| uncapped(t).capped(hit_points(t));
        let wake = |t: &Combatant| {
            self.wake_cost(actor, block, std::slice::from_ref(effect), t, footing, || drops(uncapped(t), t) && !self.ward_holds(block, ability, t))
        };
        let immediate = |t: &Combatant| per_target(t).total_damage();
        let barred = self.target_barred(actor, block, ability);
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        ranked.retain(|t| !barred(t));
        if ranked.is_empty() {
            return None;
        }
        let AreaPick { enemies, caught: caught_allies, full, harm, tight, spares_allies, first, full_wake, tight_wake } = self.area_pick(
            actor,
            &ranked,
            count,
            class == AreaClass::Small || spares_chosen,
            |a| !barred(a),
            |caught| caught,
            &per_target,
            &wake,
        );
        let wasted = count.saturating_sub(enemies.len() + caught_allies.len());
        let (value, wakes, harm_damage, targets, area_note) = if spares_allies {
            let spared = if caught_allies.is_empty() { "held creatures" } else { "allies" };
            (tight, tight_wake, 0.0, vec![first.id.clone()], format!("{} area placed on {} alone to spare {spared} (1 target assumed)", class_word(class), first.id))
        } else {
            let mut ids: Vec<String> = enemies.iter().map(|c| c.id.clone()).collect();
            ids.extend(caught_allies.iter().map(|c| c.id.clone()));
            let note = format!(
                "{} area, {count} targets assumed ({} opponents, {} allies, {wasted} wasted)",
                class_word(class),
                enemies.len(),
                caught_allies.len()
            );
            (full, full_wake, harm.total_damage() + harm.control, ids, note)
        };
        let area_note = if from_prose { format!("{area_note}; shape read from the ability text") } else { area_note };
        let w = &self.constants.weights;
        let survival = -harm_damage;
        let control = value.control - wakes;
        let score = w.score(value.total_damage(), control, survival, if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 });
        Some(Plan {
            kind: PlanKind::Strike,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: vec![],
            picks: vec![],
            expected_damage: value.total_damage(),
            control,
            survival,
            score,
            reason: format!(
                "area effect, expected damage {:.1}, control {:.1}, ally harm {harm_damage:.1}{}",
                value.total_damage(),
                value.control,
                if wakes > 0.0 { format!(", wake cost {wakes:.1}") } else { String::new() }
            ),
            resource,
            area: Some(area_note),
            choice: None,
            disengage: None,
            zone_moves: Vec::new(),
        })
    }
}

/// The roster a movable zone takes when the cast's area pick runs again at the start of its caster's turn (ADR 0025):
/// the same opponent-first pick an area cast makes (opponents by threat and the zone effect's expected damage, up to the
/// area's size-class count, then the allies in melee with them unless the zone spares the caster's side), with a tie in
/// the ranking keeping the creature already on the roster. `None` when the zone, its caster or its spell is gone.
pub fn zone_repick(state: &EncounterState, zone_id: &str, constants: &PolicyConstants) -> Option<Vec<String>> {
    let ctx = Ctx::new(state, constants, None);
    let zone = state.zones.iter().find(|z| z.id == zone_id)?;
    let actor = ctx.combatant(&zone.source)?;
    let block = ctx.block(actor)?;
    let effect = &*zone.zone.effect;
    let class = area_class(&zone.zone.area);
    let count = constants.area_counts.of(class);
    let footing = Footing { magic: Magic::Spell, ..Footing::default() };
    let uncapped = |t: &Combatant| ctx.one_turn(|| ctx.effect_value(actor, block, effect, t, 0, footing).0);
    let per_target = |t: &Combatant| uncapped(t).capped(hit_points(t));
    let wake = |t: &Combatant| ctx.zone_wake(actor, block, effect, t, &uncapped);
    let immediate = |t: &Combatant| per_target(t).total_damage();
    let current = &zone.members;
    if zone.zone.spares == Some(ZoneSpares::Opponents) {
        // An ally-only zone's roster is the caster's side; the planner for ally zones is a later ticket, so it keeps what stands.
        return Some(current.clone());
    }
    let ranked = ctx.ranked_opponents_keeping(actor, Some(&immediate), current);
    if ranked.is_empty() {
        return Some(vec![]);
    }
    let AreaPick { enemies, caught, spares_allies, first, .. } = ctx.area_pick(
        actor,
        &ranked,
        count,
        class == AreaClass::Small || zone.zone.spares.is_some(),
        |_| true,
        |mut allies| {
            allies.sort_by_key(|a| !current.contains(&a.id));
            allies
        },
        &per_target,
        &wake,
    );
    if spares_allies {
        return Some(vec![first.id.clone()]);
    }
    Some(enemies.iter().chain(caught.iter()).map(|c| c.id.clone()).collect())
}
