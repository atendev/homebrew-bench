use super::*;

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
    // (combatant id, whether it prices the move)
    let others: Vec<(String, bool)> = match target_id {
        Some(id) => vec![(id.to_string(), true)],
        None if band == RangeBand::Engaged => {
            return Err(EngineError::Illegal("an untargeted move cannot engage; pass --target".into()));
        }
        None => state
            .combatants
            .iter()
            .filter(|c| c.id != actor_id)
            .map(|c| (c.id.clone(), c.end_state == EndState::Active))
            .collect(),
    };
    let cost = others
        .iter()
        .filter(|(_, counts)| *counts)
        .map(|(id, _)| band_change_cost(state.combatants[i].ranges.get(id).copied().unwrap_or(RangeBand::Engaged), band))
        .max()
        .unwrap_or(0);
    if feet < cost {
        return Err(EngineError::Illegal(format!("movement requires {cost} feet")));
    }
    let provoked: Vec<String> = if band == RangeBand::Engaged {
        vec![]
    } else {
        others
            .iter()
            .map(|(id, _)| id.clone())
            .filter(|id| state.combatants[i].engagement.contains(id))
            .collect()
    };
    let mut attacks = opportunity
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
        .collect::<Result<Vec<_>, EngineError>>()?;
    let mut attacking: Vec<String> = opportunity.iter().map(|oa| oa.reactor_id.clone()).collect();
    let mut reasons = Vec::new();
    let mut held: Vec<String> = Vec::new();
    if state.settings.reaction_windows {
        let open: Vec<String> = provoked.iter().filter(|id| !attacking.contains(id) && !declined.contains(id)).cloned().collect();
        for window in opportunity_windows(state, i, &open) {
            let logged = reasons.len();
            match ask(state, window.clone(), &mut reasons) {
                None => return Ok(vec![]),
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
    }

    let mut events = reasons;
    let stopped = on_stream_ok(state, |state, stream| {
        for (r, attack) in attacks {
            let reactor_id = state.combatants[r].id.clone();
            if let Some(usage) = &attack.usage {
                let spent = spend_usage(state, r, &attack.id, usage);
                blame_reaction(state, &reactor_id, &attack.id, spent)?;
            }
            events.push(event("reaction", format!("OPPORTUNITY ATTACK {reactor_id} on {actor_id} (reaction)"), &reactor_id, actor_id));
            for effect in attack.effects {
                let resolved = resolve_effect(state, stream, &reactor_id, effect, &[actor_id.to_string()], &mut events);
                blame_reaction(state, &reactor_id, &attack.id, resolved)?;
            }
            state.combatants[r].action_economy.reaction_used = true;
            if !can_act(&state.combatants[i]) {
                return Ok(true);
            }
        }
        Ok(false)
    })?;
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
    zone::after_change_own(state, &[actor_id], &touched, &mut events)?;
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
    Ok(events)
}

pub(super) fn band_change_cost(current: RangeBand, band: RangeBand) -> u32 {
    match (current, band) {
        (RangeBand::Engaged, RangeBand::Engaged)
        | (RangeBand::Near, RangeBand::Near)
        | (RangeBand::Far, RangeBand::Far) => 0,
        (RangeBand::Engaged, RangeBand::Near) | (RangeBand::Near, RangeBand::Engaged) => 5,
        (RangeBand::Near, RangeBand::Far) | (RangeBand::Far, RangeBand::Near) => 30,
        (RangeBand::Engaged, RangeBand::Far) | (RangeBand::Far, RangeBand::Engaged) => 35,
    }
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
