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
}

impl<'a> Ctx<'a> {
    /// The pick `area_plan` scores and `zone_repick` re-runs each turn. `ranked` holds the opponents best first.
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
    ) -> AreaPick<'c> {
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
        let tight = per_target(ranked[0]);
        let spares_allies = tight.total_damage() + tight.control > full.total_damage() + full.control - harm.total_damage() - harm.control && !caught.is_empty();
        AreaPick { enemies, caught, full, harm, tight, spares_allies }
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
        let per_target = |t: &Combatant| {
            let mut v = self.effect_value(actor, block, effect, t, 0, footing).0;
            for e in &ability.effects {
                if let Effect::Cast(c) = e {
                    v.add(self.delayed_value(actor, block, c, t, 0, footing));
                }
            }
            v = v.capped(hit_points(t));
            v
        };
        let immediate = |t: &Combatant| per_target(t).total_damage();
        let barred = self.target_barred(actor, block, ability);
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        ranked.retain(|t| !barred(t));
        if ranked.is_empty() {
            return None;
        }
        let AreaPick { enemies, caught: caught_allies, full, harm, tight, spares_allies } = self.area_pick(
            actor,
            &ranked,
            count,
            class == AreaClass::Small || spares_chosen,
            |a| !barred(a),
            |caught| caught,
            &per_target,
        );
        let wasted = count.saturating_sub(enemies.len() + caught_allies.len());
        let (value, harm_damage, targets, area_note) = if spares_allies {
            (tight, 0.0, vec![ranked[0].id.clone()], format!("{} area placed on {} alone to spare allies (1 target assumed)", class_word(class), ranked[0].id))
        } else {
            let mut ids: Vec<String> = enemies.iter().map(|c| c.id.clone()).collect();
            ids.extend(caught_allies.iter().map(|c| c.id.clone()));
            let note = format!(
                "{} area, {count} targets assumed ({} opponents, {} allies, {wasted} wasted)",
                class_word(class),
                enemies.len(),
                caught_allies.len()
            );
            (full, harm.total_damage() + harm.control, ids, note)
        };
        let area_note = if from_prose { format!("{area_note}; shape read from the ability text") } else { area_note };
        let w = &self.constants.weights;
        let survival = -harm_damage;
        let score = w.score(value.total_damage(), value.control, survival, if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 });
        Some(Plan {
            kind: PlanKind::Strike,
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: vec![],
            picks: vec![],
            expected_damage: value.total_damage(),
            control: value.control,
            survival,
            score,
            reason: format!("area effect, expected damage {:.1}, control {:.1}, ally harm {harm_damage:.1}", value.total_damage(), value.control),
            resource,
            area: Some(area_note),
            choice: None,
            disengage: None,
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
    let per_target = |t: &Combatant| {
        let mut v = ctx.one_turn(|| ctx.effect_value(actor, block, effect, t, 0, Footing { magic: Magic::Spell, ..Footing::default() }).0);
        v = v.capped(hit_points(t));
        v
    };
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
    let AreaPick { enemies, caught, spares_allies, .. } = ctx.area_pick(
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
    );
    if spares_allies {
        return Some(vec![ranked[0].id.clone()]);
    }
    Some(enemies.iter().chain(caught.iter()).map(|c| c.id.clone()).collect())
}
