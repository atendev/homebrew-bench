use super::{run_engine, Applied, Held, LiveError};
use crate::encounter::{add_snapshot, new_combatant, side, EncounterState, RangeBand};
use crate::engine::{self, StepRequest};
use crate::log::LogLine;
use crate::rng::Stream;
use crate::rules_vintage::RulesVintage;
use crate::stat_block::StatBlock;

pub(super) fn add_combatant(
    state: &mut EncounterState,
    block: &StatBlock,
    side_id: &str,
    band: Option<RangeBand>,
    engaged_with: Option<&str>,
    face: Option<u32>,
) -> Result<Applied, LiveError> {
    if band.is_some() && engaged_with.is_some() {
        return Err(LiveError::Invalid("give either a band or --engaged-with, not both".into()));
    }
    if band == Some(RangeBand::Engaged) {
        return Err(LiveError::Invalid("use --engaged-with <id> to add a combatant in melee".into()));
    }
    if let Some(other) = engaged_with {
        let target = state
            .combatants
            .iter()
            .find(|c| c.id == other)
            .ok_or_else(|| LiveError::NotFound(format!("combatant {other} not found")))?;
        if target.side_id == side_id {
            return Err(LiveError::Invalid(format!("{other} is on the same side")));
        }
    }
    add_snapshot(&mut state.stat_blocks, block).map_err(LiveError::Invalid)?;
    let taken = |id: &str| state.combatants.iter().any(|c| c.id == id);
    let (id, name) = if !taken(&block.id) && !taken(&format!("{}-1", block.id)) {
        (block.id.clone(), block.name.clone())
    } else {
        let n = (2..).find(|n| !taken(&format!("{}-{n}", block.id))).expect("free id");
        (format!("{}-{n}", block.id), format!("{} {n}", block.name))
    };
    if !state.sides.iter().any(|s| s.id == side_id) {
        state.sides.push(side(side_id));
    }
    let mut combatant = new_combatant(id.clone(), name.clone(), block, side_id);
    let band = band.unwrap_or(RangeBand::Near);
    let opponents: Vec<String> = state
        .combatants
        .iter()
        .filter(|c| c.side_id != side_id)
        .map(|c| c.id.clone())
        .collect();
    for other in &opponents {
        let here = match engaged_with {
            Some(e) if e == other => RangeBand::Engaged,
            Some(_) => RangeBand::Near,
            None => band,
        };
        combatant.ranges.insert(other.clone(), here);
        if let Some(o) = state.combatants.iter_mut().find(|c| &c.id == other) {
            o.ranges.insert(id.clone(), here);
            if here == RangeBand::Engaged {
                o.engagement.push(id.clone());
                combatant.engagement.push(other.clone());
            }
        }
    }

    let mut stream = Stream::from_state(state.rng.clone());
    let (natural, note) = engine::joining_initiative(state, &mut stream, &combatant, face);
    state.rng = stream.state();
    let total = natural as i32 + block.initiative;
    let slot = state
        .initiative_order
        .iter()
        .position(|other| state.initiative_rolls.get(other).copied().unwrap_or(i32::MIN) < total)
        .unwrap_or(state.initiative_order.len());
    state.initiative_order.insert(slot, id.clone());
    state.initiative_rolls.insert(id.clone(), total);
    state.combatants.push(combatant);

    let position = match engaged_with {
        Some(other) => format!("engaged with {other}"),
        None => band.word().into(),
    };
    let mut applied = Applied::line(
        "add",
        Some(&id),
        LogLine::same(format!(
            "ADD {id} ({name}) joins {side_id}, initiative {total}{note}, {position}{}",
            if face.is_some() { " (player dice)" } else { "" }
        )),
    );
    applied.items[0].0.player_dice = face.is_some();
    applied.items[0].0.roll = Some(natural);
    applied.items[0].0.total = Some(total);
    let raised = engine::raise_auras(state, std::slice::from_ref(&id))?;
    applied.push_events(state, raised);
    if let Some(other) = engaged_with {
        let changed = engine::zone_engagement_changed(state, &[id.as_str(), other])?;
        applied.push_events(state, changed);
    }
    Ok(applied)
}

pub(super) fn atomically(
    state: &mut EncounterState,
    f: impl FnOnce(&mut EncounterState) -> Result<Applied, LiveError>,
) -> Result<Applied, LiveError> {
    let mut next = state.clone();
    let applied = f(&mut next)?;
    *state = next;
    Ok(applied)
}

pub(super) fn remove_combatant(state: &mut EncounterState, id: &str, reason: &str) -> Result<Applied, LiveError> {
    if !state.combatants.iter().any(|c| c.id == id) {
        return Err(LiveError::NotFound(format!("combatant {id} not found")));
    }
    let mut applied = Applied::line("remove", Some(id), LogLine::same(format!("REMOVE {id} (reason: {reason})")));
    state.pending_delayed.retain(|p| p.bearer != id);
    if state.active_turn.as_deref() == Some(id) && state.initiative_order.len() > 1 {
        // A held remove reruns whole, so its turn end must share the remove's dice and answers.
        if state.settings.rules_vintage < RulesVintage::RemoveWindows {
            let turn = run_engine(state, Held { engine_fills_rest: true, ..Held::new(StepRequest::end_turn()) })?;
            applied.items.extend(turn.items);
        } else {
            let events = engine::step_events(state, StepRequest::end_turn())?;
            applied.push_events(state, events);
        }
    }
    let ended = engine::end_concentration_on_leaving(state, &[id.to_string()])?;
    applied.push_events(state, ended);
    state.combatants.retain(|c| c.id != id);
    forget_combatant(state, id);
    let mut released = Vec::new();
    engine::release_grapples(state, &mut released);
    applied.push_events(state, released);
    Ok(applied)
}

pub(super) fn forget_combatant(state: &mut EncounterState, id: &str) {
    state.initiative_order.retain(|c| c != id);
    state.initiative_rolls.remove(id);
    state.pending_delayed.retain(|p| p.bearer != id);
    state.aura_immunities.retain(|i| i.creature != id && i.bearer != id);
    for c in &mut state.combatants {
        c.engagement.retain(|e| e != id);
        c.ranges.remove(id);
    }
    if state.active_turn.as_deref() == Some(id) {
        state.active_turn = None;
    }
}
