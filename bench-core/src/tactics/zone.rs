use super::*;
use crate::engine;
use crate::spell::RepeatCost;

/// The id a granted move goes by in a plan.
const ZONE_MOVE_ABILITY_ID: &str = "zone-move";

/// The zones of `source` it may move now by spending the action of `section`.
fn granted_zones<'a>(state: &'a EncounterState, source: &str, section: Section) -> Vec<&'a crate::encounter::ZoneInstance> {
    let cost = match section {
        Section::Action => RepeatCost::Action,
        Section::Bonus => RepeatCost::BonusAction,
        Section::Extra | Section::Legendary => return Vec::new(),
    };
    state.zones.iter().filter(|z| z.source == source && z.armed && engine::move_cost(&z.zone) == Some(cost)).collect()
}
use crate::engine::can_move;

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
                    && self.block(actor).is_some_and(|b| !save_skips(save, SaveSource::new(self.state, &zone.source, None), actor, &b.creature_type)) =>
            {
                let magic = query::zone_magic(self.state, zone);
                // As the engine reads it: a source that left the fight gives no Advantage.
                match self.combatant(&zone.source) {
                    Some(source) => self.first_save_success(source, save, actor, magic),
                    None => self.save_success(actor, save.ability, save.dc, magic),
                }
            }
            effect if lands(effect) => 0.0,
            _ => 1.0,
        }
    }

    /// The wake cost of one firing of a zone's `effect` on `target`, `value` what that firing is worth there.
    pub(super) fn zone_wake(&self, actor: &Combatant, block: &StatBlock, effect: &Effect, target: &Combatant, value: &dyn Fn(&Combatant) -> Value) -> f64 {
        let footing = Footing { magic: Magic::Spell, ..Footing::default() };
        // A ward takes the one damage event a firing lands.
        let dropped = || drops(value(target), target) && self.state.ward_on(&target.id).is_none();
        self.wake_cost(actor, block, std::slice::from_ref(effect), target, footing, dropped)
    }

    /// Plan for a cast of zones (ADR 0028): per zone, the `appear` value, the creatures it acts on at the cast,
    /// plus the net value of its other moments over the buff horizon, weighted by the chance concentration
    /// holds. A member's own turn moments fire once per member per round; `appear` and the caster-turn moments
    /// once per caster turn of the spell, across all the cast's zones. Placed zones share the roster the area
    /// pick takes for the first zone with `appear`. An aura reads its members from engagement once a melee
    /// has formed, from the size class with the horizon less one round of closing while the bearer stands
    /// `near`, and as nothing at `far`.
    pub(super) fn zone_plan(&self, actor: &Combatant, block: &StatBlock, ability: &AbilityEntry, section: Section, resource: Option<String>, zones: &[ZoneEffect], concentration: bool, spell_id: &str) -> Option<Plan> {
        let held = |z: &&crate::encounter::ZoneInstance| z.source == actor.id;
        if self.state.zones.iter().filter(held).any(|z| z.spell_id == spell_id || (concentration && z.concentration)) {
            return None;
        }
        let h = f64::from(BUFF_HORIZON).min(self.rounds_left(actor));
        let k = if concentration { self.concentration_keep(actor) } else { 1.0 };
        let placed = zones.iter().filter(|z| z.origin == ZoneOrigin::TargetPoint);
        let roster = match placed.clone().find(|z| z.on.contains(&ZoneMoment::Appear)).or_else(|| placed.clone().next()) {
            Some(z) => Some(self.one_turn(|| self.area_plan(actor, block, ability, section, None, &z.area, &z.effect, false, false, Footing::default()))?),
            None => None,
        };
        let mut taken = Vec::new();
        let (mut total, mut total_harm, mut firings) = (Value::default(), 0.0, 0.0);
        let mut once = Value::default();
        let mut aura_note = None;
        let free_first = self.only_held_left(actor);
        let mut first = roster.as_ref().and_then(|p| p.targets.first().cloned());
        let (mut charged, mut wakes): (Vec<&str>, f64) = (Vec::new(), 0.0);
        for zone in zones {
            let uncapped = |t: &Combatant| {
                self.one_turn(|| self.effect_value(actor, block, &zone.effect, t, 0, Footing { magic: Magic::Spell, ..Footing::default() }).0)
            };
            let per_target = |t: &Combatant| uncapped(t).capped(hit_points(t));
            let wake = |t: &Combatant| self.zone_wake(actor, block, &zone.effect, t, &uncapped);
            let (mut foes, mut allies, closing, aura): (Vec<&Combatant>, Vec<&Combatant>, bool, Option<&str>) = match zone.origin {
                ZoneOrigin::TargetPoint => {
                    let ids = roster.as_ref().map_or(&[][..], |p| &p.targets);
                    let (f, a) = ids.iter().filter_map(|id| self.combatant(id)).partition(|c: &&Combatant| c.side_id != actor.side_id);
                    (f, a, false, None)
                }
                ZoneOrigin::Self_ => {
                    let (foes, allies, closing, why) = self.aura_members(actor, zone, &per_target, &wake);
                    (foes, allies, closing, Some(why))
                }
            };
            if let Some(n) = zone.pick {
                foes.sort_by_key(|c| self.state.initiative_rank(&c.id));
                foes.truncate(n as usize);
                allies.clear();
            }
            aura_note = aura.map(|why| format!("{why}, {} opponents, {} allies", foes.len(), allies.len()));
            let sum = |list: &[&Combatant]| list.iter().fold(Value::default(), |mut acc, t| {
                acc.add(per_target(t));
                acc
            });
            let parts = if zone.wall {
                let stuck = |list: &[&Combatant]| sum(&list.iter().copied().filter(|c| !can_move(self.state, c)).collect::<Vec<_>>());
                let (appear, turn_ends) = wall_firings(zone, h, k, &mut taken);
                vec![(sum(&foes), sum(&allies), appear), (stuck(&foes), stuck(&allies), turn_ends)]
            } else {
                vec![(sum(&foes), sum(&allies), zone_firings(zone, h, k, closing, &mut taken))]
            };
            once = parts[0].0;
            // A wall's later firings reach only a member that cannot step out.
            let reaches = |t: &Combatant| parts.iter().enumerate().any(|(i, p)| p.2 > 0.0 && !(zone.wall && i == 1 && can_move(self.state, t)));
            for &foe in &foes {
                let first = first.get_or_insert_with(|| foe.id.clone());
                if charged.contains(&foe.id.as_str()) || !reaches(foe) || (free_first && *first == foe.id) {
                    continue;
                }
                let cost = wake(foe);
                if cost > 0.0 {
                    charged.push(&foe.id);
                    wakes += cost;
                }
            }
            for (full, harm, n) in parts {
                total.damage += full.total_damage() * n;
                total.control += full.control * n;
                total_harm += (harm.total_damage() + harm.control) * n;
                firings += n;
            }
        }
        total.control -= wakes;
        let (targets, note) = match roster {
            Some(pick) => (pick.targets, pick.area.unwrap_or_default()),
            None => (Vec::new(), aura_note.unwrap_or_default()),
        };
        let value = if zones.len() == 1 {
            format!(
                "per firing {:.1} damage {:.1} control {:.1} ally harm; {firings:.2} firings",
                once.total_damage(),
                once.control,
                if firings > 0.0 { total_harm / firings } else { 0.0 }
            )
        } else {
            format!("{:.1} damage {:.1} control {total_harm:.1} ally harm from {} zones", total.damage, total.control, zones.len())
        };
        let w = &self.constants.weights;
        let (damage, control, survival) = (total.damage, total.control, -total_harm);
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
                "zone, {note}; {value} over {h:.2} rounds at keep {k:.2}{}",
                if wakes > 0.0 { format!(", wake cost {wakes:.1} once") } else { String::new() }
            ),
            resource,
            area: None,
            choice: None,
            disengage: None,
            zone_moves: Vec::new(),
        })
    }

    /// Spending a granted move (ADR 0025): what the move fires, `enter` on the creatures it adds and `moved_into` on
    /// the one it rams, plus the change in the zones' per-round value over the rounds a repeat counts. `None` for a
    /// caster with no armed move of this section. A move that changes no roster and rams nobody is worth nothing.
    pub(super) fn zone_move_plan(&self, actor: &Combatant, block: &StatBlock, section: Section) -> Option<Plan> {
        let zones = granted_zones(self.state, &actor.id, section);
        let spell_id = zones.first()?.spell_id.clone();
        let rounds = self.repeat_rounds(actor);
        let (mut damage, mut control, mut harm) = (0.0, 0.0, 0.0);
        let mut targets: Vec<String> = Vec::new();
        let mut zone_moves = Vec::new();
        for instance in zones {
            let zone = &instance.zone;
            let picked = zone_repick(self.state, &instance.id, self.constants)?;
            zone_moves.push((instance.id.clone(), picked.clone()));
            let uncapped = |t: &Combatant| {
                self.one_turn(|| self.effect_value(actor, block, &zone.effect, t, 0, Footing { magic: Magic::Spell, ..Footing::default() }).0)
            };
            let added: Vec<&String> = picked.iter().filter(|p| !instance.members.contains(p)).collect();
            let unchanged = added.is_empty() && instance.members.iter().all(|m| picked.contains(m));
            let on = |m| zone.on.contains(&m);
            let rammed = engine::rammed_by(self.state, instance, &picked).filter(|_| on(ZoneMoment::MovedInto));
            if unchanged && !on(ZoneMoment::MovedInto) {
                continue;
            }
            let mut fired: Vec<&String> = if on(ZoneMoment::Enter) { added } else { Vec::new() };
            if let Some(id) = rammed.as_ref().filter(|id| !fired.contains(id)) {
                fired.push(id);
            }
            let mut add = |id: &str, times: f64, wakes: bool| {
                let Some(t) = self.combatant(id) else { return };
                let value = uncapped(t).capped(hit_points(t));
                if t.side_id == actor.side_id {
                    harm += (value.total_damage() + value.control) * times;
                    return;
                }
                damage += value.total_damage() * times;
                control += value.control * times;
                if wakes {
                    control -= self.zone_wake(actor, block, &zone.effect, t, &uncapped);
                }
            };
            for id in fired {
                add(id, 1.0, true);
            }
            let member_turn = on(ZoneMoment::StartTurn) || on(ZoneMoment::EndTurn);
            let caster_turn = on(ZoneMoment::SourceStartTurn) || on(ZoneMoment::SourceEndTurn);
            let per_round = f64::from(u8::from(member_turn) + u8::from(caster_turn)) * rounds;
            for id in &picked {
                add(id, per_round, false);
            }
            for id in &instance.members {
                add(id, -per_round, false);
            }
            targets.extend(picked);
        }
        let w = &self.constants.weights;
        let survival = -harm;
        Some(Plan {
            kind: PlanKind::ZoneMove,
            actor_id: actor.id.clone(),
            section,
            action_id: ZONE_MOVE_ABILITY_ID.into(),
            targets,
            movement: Vec::new(),
            picks: Vec::new(),
            expected_damage: damage,
            control,
            survival,
            score: w.score(damage, control, survival, 0.0),
            reason: format!("moves {spell_id} over {rounds:.2} rounds"),
            resource: None,
            area: None,
            choice: None,
            disengage: None,
            zone_moves,
        })
    }

    /// The opponents and allies an aura is read to hold, whether they still have to close, and why.
    fn aura_members(&self, actor: &Combatant, zone: &ZoneEffect, per_target: &dyn Fn(&Combatant) -> Value, wake: &dyn Fn(&Combatant) -> f64) -> (Vec<&Combatant>, Vec<&Combatant>, bool, &'static str) {
        let (engaged, fill) = query::aura_reading(self.state, &actor.id, zone);
        let spared = crate::engine::aura_spared(self.state, &actor.id, &zone.effect).expect("a planning actor has a stat block and a spell book");
        let read: Vec<&Combatant> = engaged.iter().chain(fill.iter()).filter(|id| !spared.contains(id)).filter_map(|id| self.combatant(id)).collect();
        if !read.is_empty() {
            let (foes, allies) = read.into_iter().partition(|c| c.side_id != actor.side_id);
            return (foes, allies, false, "read from engagement");
        }
        if !self.opponents(actor).any(|o| o.end_state == EndState::Active && self.band(actor, o) == RangeBand::Near) {
            return (vec![], vec![], false, "bearer at far: no members");
        }
        let immediate = |t: &Combatant| per_target(t).total_damage();
        let mut ranked = self.ranked_opponents(actor, Some(&immediate));
        ranked.sort_by_cached_key(|t| wake(t) > 0.0);
        ranked.truncate(self.constants.area_counts.of(area_class(&zone.area)));
        (ranked, vec![], true, "projected: the size class closes in, one round of closing")
    }
}

/// The expected firings of a wall on each member: the cast's `appear`, and the turn ends of a member that cannot
/// step out. `enter` is never counted, since a batch member does not walk into a wall.
fn wall_firings(zone: &ZoneEffect, h: f64, k: f64, taken: &mut Vec<u32>) -> (f64, f64) {
    let appear = if zone.on.contains(&ZoneMoment::Appear) && !taken.contains(&1) {
        taken.push(1);
        1.0
    } else {
        0.0
    };
    let turn_ends = if zone.on.contains(&ZoneMoment::EndTurn) { weighted_rounds(h, k, false) } else { 0.0 };
    (appear, turn_ends)
}

/// How many times `zone` is expected to act on each member within `h` rounds, the cast turn counting as 1, at
/// per-round concentration keep `k`. `taken` holds the caster turns an earlier zone of the cast already fires
/// on, since a spell acts on a creature once a turn. A `closing` aura has no members on the cast turn.
fn zone_firings(zone: &ZoneEffect, h: f64, k: f64, closing: bool, taken: &mut Vec<u32>) -> f64 {
    use ZoneMoment::{Appear, EndTurn, Enter, SourceEndTurn, SourceStartTurn, StartTurn};
    let on = |m| zone.on.contains(&m);
    let mut n = 0.0;
    if on(StartTurn) || on(EndTurn) {
        let (rounds, lag) = if closing { ((h - 1.0).max(0.0), k) } else { (h, 1.0) };
        n += lag * weighted_rounds(rounds, k, false);
    }
    if on(Enter) && closing {
        n += k;
    }
    for turn in 1..=(h.ceil() as u32).max(1) {
        let named = zone.turns.is_empty() || zone.turns.contains(&turn);
        let fires = (turn == 1 && on(Appear)) || (named && (on(SourceEndTurn) || (turn > 1 && on(SourceStartTurn))));
        if !fires || (closing && turn == 1) || taken.contains(&turn) {
            continue;
        }
        taken.push(turn);
        let share = if turn == 1 && on(Appear) { 1.0 } else { (h - f64::from(turn - 1)).clamp(0.0, 1.0) };
        n += k.powi(turn as i32 - 1) * share;
    }
    n
}
