use super::*;

impl<'a> Ctx<'a> {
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
        from_prose: bool,
    ) -> Option<Plan> {
        let class = area_class(area);
        let counts = &self.constants.area_counts;
        let count = match class {
            AreaClass::Small => counts.small,
            AreaClass::Medium => counts.medium,
            AreaClass::Large => counts.large,
        } as usize;
        let per_target = |t: &Combatant| {
            let mut v = self.effect_value(actor, block, effect, t, 0, Footing::default()).0;
            for e in &ability.effects {
                if let Effect::Cast(c) = e {
                    v.add(self.delayed_value(actor, block, c, t, 0, Footing::default()));
                }
            }
            v.damage = v.damage.min(hit_points(t));
            v
        };
        let immediate = |t: &Combatant| per_target(t).damage;
        let barred = self.type_barred(block, ability);
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        ranked.retain(|t| !barred(t));
        if ranked.is_empty() {
            return None;
        }
        let enemies: Vec<&Combatant> = ranked.iter().take(count).copied().collect();
        let caught_allies: Vec<&Combatant> = if class == AreaClass::Small {
            vec![]
        } else {
            self.allies(actor)
                .filter(|a| a.id != actor.id && a.end_state == EndState::Active && !barred(a))
                .filter(|a| enemies.iter().any(|e| self.band(a, e) == RangeBand::Engaged))
                .take(count.saturating_sub(enemies.len()).max(if enemies.len() > 1 { 1 } else { 0 }))
                .collect()
        };
        let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
            acc.add(per_target(t));
            acc
        });
        let full = sum(&enemies);
        let harm = sum(&caught_allies);
        let full_net = full.damage + full.control - harm.damage - harm.control;
        let tight = per_target(ranked[0]);
        let tight_net = tight.damage + tight.control;
        let wasted = count.saturating_sub(enemies.len() + caught_allies.len());
        let (value, harm_damage, targets, area_note) = if tight_net > full_net && !caught_allies.is_empty() {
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
            (full, harm.damage + harm.control, ids, note)
        };
        let area_note = if from_prose { format!("{area_note}; shape read from the ability text") } else { area_note };
        let w = &self.constants.weights;
        let survival = -harm_damage;
        let score = w.expected_damage * value.damage + w.control * value.control + w.survival * survival
            - w.resource_cost * if is_limited(block, &self.book, ability) { 1.0 } else { 0.0 };
        Some(Plan {
            actor_id: actor.id.clone(),
            section,
            action_id: ability.id.clone(),
            targets,
            movement: vec![],
            picks: vec![],
            expected_damage: value.damage,
            control: value.control,
            survival,
            score,
            reason: format!("area effect, expected damage {:.1}, control {:.1}, ally harm {harm_damage:.1}", value.damage, value.control),
            resource,
            area: Some(area_note),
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
    let count = match class {
        AreaClass::Small => constants.area_counts.small,
        AreaClass::Medium => constants.area_counts.medium,
        AreaClass::Large => constants.area_counts.large,
    } as usize;
    let per_target = |t: &Combatant| {
        let mut v = ctx.effect_value(actor, block, effect, t, 0, Footing::default()).0;
        v.damage = v.damage.min(hit_points(t));
        v
    };
    let immediate = |t: &Combatant| per_target(t).damage;
    let current = &zone.members;
    if zone.zone.spares == Some(ZoneSpares::Opponents) {
        // An ally-only zone's roster is the caster's side; the planner for ally zones is a later ticket, so it keeps what stands.
        return Some(current.clone());
    }
    let ranked = ctx.ranked_opponents_keeping(actor, Some(&immediate), current);
    if ranked.is_empty() {
        return Some(vec![]);
    }
    let enemies: Vec<&Combatant> = ranked.iter().take(count).copied().collect();
    let caught: Vec<&Combatant> = if class == AreaClass::Small || zone.zone.spares.is_some() {
        vec![]
    } else {
        let mut allies: Vec<&Combatant> = ctx
            .allies(actor)
            .filter(|a| a.id != actor.id && a.end_state == EndState::Active)
            .filter(|a| enemies.iter().any(|e| ctx.band(a, e) == RangeBand::Engaged))
            .collect();
        allies.sort_by_key(|a| !current.contains(&a.id));
        allies.into_iter().take(count.saturating_sub(enemies.len()).max(usize::from(enemies.len() > 1))).collect()
    };
    let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
        acc.add(per_target(t));
        acc
    });
    let (full, harm) = (sum(&enemies), sum(&caught));
    let tight = per_target(ranked[0]);
    if tight.damage + tight.control > full.damage + full.control - harm.damage - harm.control && !caught.is_empty() {
        return Some(vec![ranked[0].id.clone()]);
    }
    Some(enemies.iter().chain(caught.iter()).map(|c| c.id.clone()).collect())
}
