use super::*;
use crate::rules_vintage::RulesVintage;

pub(super) fn move_combatant(
    state: &mut EncounterState,
    actor_id: &str,
    target_id: Option<&str>,
    band: RangeBand,
    feet: u32,
    opportunity: &[OpportunityAttack],
    declined: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let i = index_of(state, actor_id)?;
    behavior::refuse_move(state, i, target_id, band)?;
    let (others, cost) = price_move(state, i, actor_id, target_id, band, feet)?;
    let unsourced = fear_approach(state, i, others.iter().map(|(id, _)| id.as_str()), band)?;
    let provoked = provoked_reactors(state, i, band, &others);
    let mut attacks = checked_opportunity_attacks(state, i, opportunity, &provoked)?;
    let mut attacking: Vec<String> = opportunity.iter().map(|oa| oa.reactor_id.clone()).collect();
    let mut reasons = Vec::new();
    let mut held: Vec<String> = Vec::new();
    if state.settings.rules_vintage >= RulesVintage::ReactionWindows {
        match ask_opportunity_windows(state, i, &provoked, declined, &mut attacking, &mut attacks, &mut reasons)? {
            Some(unanswered) => held = unanswered,
            None => return Ok(vec![]),
        }
    }

    let mut events = reasons;
    events.extend(unsourced);
    let stopped = run_opportunity_attacks(state, i, actor_id, attacks, &mut events)?;
    if stopped {
        events.push(event("move_stopped", format!("{actor_id} does not finish its move"), actor_id, actor_id));
        return Ok(events);
    }

    state.combatants[i].action_economy.movement_used_feet += cost;
    events.push(event("movement", format!("{actor_id} moves to {}", format!("{band:?}").to_lowercase()), actor_id, target_id.unwrap_or(actor_id)));
    for (other, _) in &others {
        set_band(state, i, actor_id, other, band)?;
    }
    let touched: Vec<&str> = std::iter::once(actor_id).chain(others.iter().map(|(id, _)| id.as_str())).collect();
    let came = grapple::carry(state, actor_id)?;
    let movers: Vec<&str> = std::iter::once(actor_id).chain(came.iter().map(String::as_str)).collect();
    let touched: Vec<&str> = touched.into_iter().chain(came.iter().map(String::as_str)).collect();
    zone::after_change_own(state, &movers, &touched, &mut events)?;
    announce_open_opportunities(state, i, actor_id, &provoked, &attacking, declined, &held, &mut events)?;
    Ok(events)
}

/// The band between two combatants as a willing move reads it: an engagement on either side is
/// engaged, and a missing or leftover engaged band is near.
pub(crate) fn band_between(a: &Combatant, b: &Combatant) -> RangeBand {
    if a.engagement.contains(&b.id) || b.engagement.contains(&a.id) {
        return RangeBand::Engaged;
    }
    match a.ranges.get(&b.id).or_else(|| b.ranges.get(&a.id)) {
        Some(RangeBand::Engaged) | None => RangeBand::Near,
        Some(band) => *band,
    }
}

fn closes(state: &EncounterState, mover: &Combatant, other: &str, band: RangeBand) -> bool {
    state.combatants.iter().any(|c| c.id == other && band < band_between(mover, c))
}

/// From the `FearApproach` rules vintage, whether `mover` is Frightened of `other` and a willing
/// move to `band` from it would bring it closer. The engine and the batch policy both ask this.
pub(crate) fn fear_bars(state: &EncounterState, mover: &Combatant, other: &str, band: RangeBand) -> bool {
    fears(state, mover, other) && closes(state, mover, other, band)
}

/// Whether the fear rule applies to `mover` against `other`, wherever the two stand.
pub(super) fn fears(state: &EncounterState, mover: &Combatant, other: &str) -> bool {
    state.settings.rules_vintage >= RulesVintage::FearApproach
        && mover.conditions.iter().any(|c| c.condition == Condition::Frightened && c.source.as_deref() == Some(other))
}

/// Refuses a move that closes on a source of the mover's fear. Otherwise returns the note for a
/// move that closes on anyone while a Frightened instance names no source.
pub(super) fn fear_approach<'a>(
    state: &EncounterState,
    i: usize,
    mut others: impl Iterator<Item = &'a str> + Clone,
    band: RangeBand,
) -> Result<Option<EngineEvent>, EngineError> {
    let mover = &state.combatants[i];
    if let Some(source) = others.clone().find(|other| fear_bars(state, mover, other, band)) {
        return Err(EngineError::Illegal(format!(
            "{} is Frightened of {source} and can't willingly move closer to it; move toward someone else with --target <other id>, and set a move against its will with bench override",
            mover.id
        )));
    }
    let unsourced = state.settings.rules_vintage >= RulesVintage::FearApproach
        && mover.conditions.iter().any(|c| c.condition == Condition::Frightened && c.source.is_none());
    Ok((unsourced && others.any(|other| closes(state, mover, other, band))).then(|| {
        event("assumption", format!("ASSUMPTION {} is Frightened with no source recorded, so no move is barred", mover.id), &mover.id, &mover.id)
    }))
}

/// The other combatants a move reaches and what it costs: the greatest band change among those that price it.
fn price_move(
    state: &EncounterState,
    i: usize,
    actor_id: &str,
    target_id: Option<&str>,
    band: RangeBand,
    feet: u32,
) -> Result<(Vec<(String, bool)>, u32), EngineError> {
    // A carried creature comes along, so only a move that closes on it changes their band.
    let comes_along: Vec<String> = grapple::carried(state, actor_id).into_iter().map(|(held, _)| held).collect();
    // (combatant id, whether it prices the move)
    let mut others: Vec<(String, bool)> = match target_id {
        Some(id) => vec![(id.to_string(), true)],
        None if band == RangeBand::Engaged => {
            return Err(EngineError::Illegal("an untargeted move cannot engage; pass --target".into()));
        }
        None => {
            let leaving = behavior::only_leaves_engagements(state, actor_id);
            state
                .combatants
                .iter()
                .filter(|c| c.id != actor_id && (!leaving || state.combatants[i].engagement.contains(&c.id)))
                .map(|c| (c.id.clone(), c.end_state == EndState::Active))
                .collect()
        }
    };
    others.retain(|(id, _)| !comes_along.contains(id) || closes(state, &state.combatants[i], id, band));
    let cost = others
        .iter()
        .filter(|(_, counts)| *counts)
        .map(|(id, _)| state.combatants[i].ranges.get(id).copied().unwrap_or(RangeBand::Engaged).cost_to(band))
        .max()
        .unwrap_or(0);
    if feet < cost {
        return Err(EngineError::Illegal(format!("movement requires {cost} feet")));
    }
    Ok((others, cost))
}

/// The combatants the mover is engaged with that its move leaves behind.
fn provoked_reactors(state: &EncounterState, i: usize, band: RangeBand, others: &[(String, bool)]) -> Vec<String> {
    if band == RangeBand::Engaged {
        vec![]
    } else {
        others
            .iter()
            .map(|(id, _)| id.clone())
            .filter(|id| state.combatants[i].engagement.contains(id))
            .collect()
    }
}

/// The named Opportunity Attacks, each checked against the provoked reactors, in the order named.
fn checked_opportunity_attacks(
    state: &EncounterState,
    i: usize,
    opportunity: &[OpportunityAttack],
    provoked: &[String],
) -> Result<Vec<(usize, crate::stat_block::AbilityEntry)>, EngineError> {
    opportunity
        .iter()
        .enumerate()
        .map(|(n, oa)| {
            if opportunity[..n].iter().any(|earlier| earlier.reactor_id == oa.reactor_id) {
                return Err(EngineError::Invalid(format!("{} is named twice", oa.reactor_id)));
            }
            let r = index_of(state, &oa.reactor_id)?;
            if !provoked.contains(&oa.reactor_id) {
                return Err(EngineError::Illegal(format!(
                    "{} cannot make an Opportunity Attack: this move does not leave its reach",
                    oa.reactor_id
                )));
            }
            opportunity_eligibility(state, r, i).map_err(|why| {
                EngineError::Illegal(format!("{} cannot make an Opportunity Attack: {}", oa.reactor_id, why.reason()))
            })?;
            let attack = opportunity_attack_action(stat_block(state, &state.combatants[r])?, oa.attack_id.as_deref())
                .map_err(|why| EngineError::Illegal(format!("{} cannot make an Opportunity Attack: {why}", oa.reactor_id)))?;
            if let Some(usage) = &attack.usage {
                can_spend(state, r, &attack.id, usage)?;
            }
            Ok((r, attack))
        })
        .collect()
}

/// Asks each open reaction window. `None` means a window went unanswered and the move waits; otherwise
/// the reactors that passed with a reason logged.
fn ask_opportunity_windows(
    state: &mut EncounterState,
    i: usize,
    provoked: &[String],
    declined: &[String],
    attacking: &mut Vec<String>,
    attacks: &mut Vec<(usize, crate::stat_block::AbilityEntry)>,
    reasons: &mut Vec<EngineEvent>,
) -> Result<Option<Vec<String>>, EngineError> {
    let mut held: Vec<String> = Vec::new();
    let open: Vec<String> = provoked.iter().filter(|id| !attacking.contains(id) && !declined.contains(id)).cloned().collect();
    for window in opportunity_windows(state, i, &open) {
        let logged = reasons.len();
        match ask(state, window.clone(), reasons) {
            None => return Ok(None),
            Some(ReactionAnswer::Pass) if reasons.len() > logged => held.push(window.reactor_id),
            Some(ReactionAnswer::Pass) => {}
            Some(ReactionAnswer::Take(id)) => {
                let reactor_id = window.reactor_id;
                if window.options.iter().all(|o| o.id != id) {
                    return Err(EngineError::Invalid(format!("{reactor_id} has no Opportunity Attack {id}")));
                }
                let r = index_of(state, &reactor_id)?;
                let attack = opportunity_attack_action(stat_block(state, &state.combatants[r])?, Some(&id))
                    .map_err(|why| EngineError::Illegal(format!("{reactor_id} cannot make an Opportunity Attack: {why}")))?;
                attacks.push((r, attack));
                attacking.push(reactor_id);
            }
        }
    }
    Ok(Some(held))
}

/// Resolves the Opportunity Attacks in order. True when the mover could no longer act and its move stops.
fn run_opportunity_attacks(
    state: &mut EncounterState,
    i: usize,
    actor_id: &str,
    attacks: Vec<(usize, crate::stat_block::AbilityEntry)>,
    events: &mut Vec<EngineEvent>,
) -> Result<bool, EngineError> {
    let stopped = on_stream_ok(state, |state, stream| {
        for (r, attack) in attacks {
            let reactor_id = state.combatants[r].id.clone();
            if let Some(usage) = &attack.usage {
                let spent = spend_usage(state, r, &attack.id, usage);
                blame_reaction(state, &reactor_id, &attack.id, spent)?;
            }
            events.push(event("reaction", format!("OPPORTUNITY ATTACK {reactor_id} on {actor_id} (reaction)"), &reactor_id, actor_id));
            let resolved = in_ability(state, &reactor_id, &attack.id, Magic::of(&attack), |state| {
                attack.effects.into_iter().try_for_each(|effect| resolve_effect(state, stream, &reactor_id, effect, &[actor_id.to_string()], events))
            });
            blame_reaction(state, &reactor_id, &attack.id, resolved)?;
            state.combatants[r].action_economy.reaction_used = true;
            if !can_act(&state.combatants[i]) {
                return Ok(true);
            }
        }
        Ok(false)
    })?;
    Ok(stopped)
}

/// Notes each provoked reactor that may still make an Opportunity Attack, or why it cannot.
#[allow(clippy::too_many_arguments)]
fn announce_open_opportunities(
    state: &EncounterState,
    i: usize,
    actor_id: &str,
    provoked: &[String],
    attacking: &[String],
    declined: &[String],
    held: &[String],
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    for reactor_id in provoked.iter().filter(|id| !attacking.contains(id) && !declined.contains(id) && !held.contains(id)) {
        let r = index_of(state, reactor_id)?;
        match opportunity_eligibility(state, r, i) {
            Ok(()) => events.push(event(
                "opportunity_attack",
                format!("{reactor_id} may use an Opportunity Attack on {actor_id}"),
                reactor_id,
                actor_id,
            )),
            Err(Ineligible::Unseen(why)) => events.push(event(
                "assumption",
                format!("ASSUMPTION {why}, so it makes no Opportunity Attack on {actor_id}"),
                reactor_id,
                actor_id,
            )),
            Err(Ineligible::Rule(_)) => {}
        }
    }
    Ok(())
}

pub(super) fn set_band(
    state: &mut EncounterState,
    i: usize,
    actor_id: &str,
    target_id: &str,
    band: RangeBand,
) -> Result<(), EngineError> {
    state.combatants[i].ranges.insert(target_id.into(), band);
    if let Ok(j) = index_of(state, target_id) {
        state.combatants[j].ranges.insert(actor_id.into(), band);
    }
    if band == RangeBand::Engaged {
        if !state.combatants[i].engagement.contains(&target_id.to_string()) {
            state.combatants[i].engagement.push(target_id.into());
        }
        let j = index_of(state, target_id)?;
        if !state.combatants[j].engagement.contains(&actor_id.to_string()) {
            state.combatants[j].engagement.push(actor_id.into());
        }
    } else {
        state.combatants[i].engagement.retain(|id| id != target_id);
        if let Ok(j) = index_of(state, target_id) {
            state.combatants[j].engagement.retain(|id| id != actor_id);
        }
    }
    Ok(())
}

pub(super) fn apply_forced_move(
    state: &mut EncounterState,
    actor_id: &str,
    target_id: &str,
    feet: u32,
    direction: &str,
    events: &mut Vec<EngineEvent>,
) -> Result<(), EngineError> {
    let i = index_of(state, target_id)?;
    if feet >= 5 {
        // Only clear engagement between the source and target
        state.combatants[i].engagement.retain(|id| id != actor_id);
        if let Ok(j) = index_of(state, actor_id) {
            state.combatants[j].engagement.retain(|id| id != target_id);
        }
    }
    let is_pull = direction.eq_ignore_ascii_case("pull");
    // Only modify the range band between source and target
    if let Some(band) = state.combatants[i].ranges.get_mut(actor_id) {
        if feet >= 35 {
            if is_pull && *band == RangeBand::Far {
                *band = RangeBand::Engaged;
            } else if !is_pull && *band == RangeBand::Engaged {
                *band = RangeBand::Far;
            }
        } else if !is_pull && *band == RangeBand::Engaged {
            *band = RangeBand::Near;
        }
    }
    // Mirror the range band on the source
    if let Ok(j) = index_of(state, actor_id) {
        if let Some(source_band) = state.combatants[j].ranges.get(target_id).copied() {
            let new_band = if is_pull && feet >= 35 {
                if source_band == RangeBand::Far { RangeBand::Engaged } else { source_band }
            } else if !is_pull && feet >= 35 {
                if source_band == RangeBand::Engaged { RangeBand::Far } else { source_band }
            } else if !is_pull && feet >= 5 {
                if source_band == RangeBand::Engaged { RangeBand::Near } else { source_band }
            } else {
                source_band
            };
            state.combatants[j].ranges.insert(target_id.into(), new_band);
        }
    }
    if is_pull && feet >= 35 {
        if let Some(band) = state.combatants[i].ranges.get(actor_id) {
            if *band == RangeBand::Engaged {
                if !state.combatants[i].engagement.contains(&actor_id.to_string()) {
                    state.combatants[i].engagement.push(actor_id.into());
                }
                if let Ok(j) = index_of(state, actor_id) {
                    if !state.combatants[j].engagement.contains(&target_id.to_string()) {
                        state.combatants[j].engagement.push(target_id.into());
                    }
                }
            }
        }
    }
    events.push(event("forced_move", format!("{target_id} is moved {feet} feet"), target_id, target_id));
    Ok(())
}

/// With the `teleport_near` rule, a teleporting combatant leaves every engagement at `Near` range
/// instead of the band it held.
pub(super) fn near_after_teleport(state: &mut EncounterState, i: usize, subject: &str) {
    if state.settings.rules_vintage < RulesVintage::TeleportNear {
        return;
    }
    let mut freed = state.combatants[i].engagement.clone();
    freed.extend(state.combatants.iter().filter(|c| c.engagement.iter().any(|e| e == subject)).map(|c| c.id.clone()));
    for other in freed {
        if let Some(band) = state.combatants[i].ranges.get_mut(&other) {
            *band = RangeBand::Near;
        }
        if let Some(band) = state.combatants.iter_mut().find(|c| c.id == other).and_then(|c| c.ranges.get_mut(subject)) {
            *band = RangeBand::Near;
        }
    }
}
