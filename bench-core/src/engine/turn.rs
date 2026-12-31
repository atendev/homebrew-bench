//! Turn lifecycle: initiative, turn start and end, recharge, death saves, legendary actions and prompt answers.

use super::*;
use crate::effect::TickAt;
use crate::rules_vintage::RulesVintage;

/// Roll initiative and initialize the first turn. PC d20s go through the
/// player dice like every other PC roll, so `pc_dice = ask` prompts for them.
pub fn roll_initiative(
    state: &mut EncounterState,
    options: InitiativeOptions,
) -> Result<Vec<EngineEvent>, EngineError> {
    let (rolls, entered, notes) = on_stream_ok(state, |state, stream| {
        let mut rolls: HashMap<String, i32> = HashMap::new();
        let mut grouped_rolls: HashMap<String, (u32, bool)> = HashMap::new();
        let mut entered: HashMap<String, bool> = HashMap::new();
        let mut notes: HashMap<String, String> = HashMap::new();
        let entrants = state
            .combatants
            .iter()
            .map(|c| Ok((c.id.clone(), c.stat_block_id.clone(), stat_block(state, c)?.initiative)))
            .collect::<Result<Vec<_>, EngineError>>()?;
        for (id, block_id, bonus) in entrants {
            let sources = initiative_sources(state, &state.combatants[index_of(state, &id)?]);
            let disposition = initiative_disposition(&sources, options.surprised.contains(&id));
            notes.insert(id.clone(), disposition_note(disposition, sources));
            let (d20, marked) = match grouped_rolls.get(&block_id) {
                Some(shared) if !options.individual => *shared,
                _ => {
                    let first = stream.roll_die(20);
                    let first = player_roll(state, &id, 20, first);
                    let d20 = match disposition {
                        RollDisposition::Normal => first,
                        kept => {
                            let second = stream.roll_die(20);
                            let second = player_roll_in(state, &id, 20, second, false);
                            if kept == RollDisposition::Advantage { first.max(second) } else { first.min(second) }
                        }
                    };
                    let shared = (d20, state.player_dice.all_entered_since(&id));
                    grouped_rolls.insert(block_id, shared);
                    shared
                }
            };
            entered.insert(id.clone(), marked);
            rolls.insert(id, d20 as i32 + bonus);
        }
        Ok((rolls, entered, notes))
    })?;
    state.initiative_order = initiative_order(state, &rolls, !options.individual);
    state.initiative_rolls = rolls.clone();
    state.active_turn = state.initiative_order.first().cloned();
    if state.round == 0 {
        state.round = 1;
    }
    let mut events: Vec<EngineEvent> = state
        .initiative_order
        .iter()
        .map(|id| EngineEvent {
            kind: "initiative".into(),
            message: format!("{id} rolled {}{}", rolls[id], notes[id]),
            actor_id: Some(id.clone()),
            target_id: None,
            roll: None,
            total: rolls.get(id).copied(),
            damage: None,
            player_dice: entered[id],
            ..Default::default()
        })
        .collect();
    let order = state.initiative_order.clone();
    zone::raise_auras(state, &order, &mut events)?;
    Ok(events)
}

pub(super) fn initiative_order(state: &EncounterState, rolls: &HashMap<String, i32>, grouped: bool) -> Vec<String> {
    let mut ids = state.combatants.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    ids.sort_by_key(|id| {
        let c = state.combatants.iter().find(|c| &c.id == id).expect("id from combatants");
        let group = if grouped { c.stat_block_id.as_str() } else { id.as_str() };
        (-(rolls[id]), group.to_string(), id.clone())
    });
    ids
}

pub(super) fn end_turn_events(state: &mut EncounterState, legendary: &[LegendaryUse]) -> Result<Vec<EngineEvent>, EngineError> {
    behavior::refuse_end_turn(state)?;
    if legendary.is_empty() {
        let mut events = finish_turn(state)?;
        events.extend(start_next_turn(state)?);
        return Ok(events);
    }
    let mut work = state.clone();
    let mut events = finish_turn(&mut work)?;
    events.extend(legendary_window(&mut work, legendary)?);
    events.extend(start_next_turn(&mut work)?);
    *state = work;
    Ok(events)
}

/// Where in the turn a feature hook is called. Each point sits at one place in the generic turn code;
/// a hook acts on the points it cares about and ignores the rest.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TurnPoint {
    /// End of turn, before anything else for the bearer ends.
    EndOpen,
    /// End of turn, before the bearer's own effects expire.
    EndFire,
    /// End of turn, after durations ticked: the bearer's end-of-turn saves.
    EndResolve,
    /// End of turn, after expired modifiers fired.
    EndClose,
    /// Start of the next turn, before the walk to the next creature.
    StartPrepare,
    /// The round counter just advanced.
    StartNewRound,
    /// A slot passed, with `round_durations` counting; `subject` is its creature.
    StartSlot,
    /// Every slot the walk passed is counted; sets `fired` when a hook felled the next creature.
    StartSettle,
    /// The next creature's turn is skipped.
    StartSkipped,
    /// The next creature's turn begins: its start-of-turn saves.
    StartBegin,
    /// The next creature's turn begins: effects that fire on it.
    StartFire,
}

/// What a hook is told and what it hands back.
pub(super) struct TurnCtx<'a> {
    pub subject: &'a str,
    pub passed: &'a [String],
    pub new_round: bool,
    /// Set by a hook whose effects felled a creature.
    pub fired: bool,
    /// Modifiers that ended, for the caller to fire.
    pub ended: Vec<ActiveModifier>,
}

impl<'a> TurnCtx<'a> {
    fn new(subject: &'a str) -> Self {
        Self { subject, passed: &[], new_round: false, fired: false, ended: Vec::new() }
    }
}

type TurnHook = fn(&mut EncounterState, TurnPoint, &mut TurnCtx, &mut Vec<EngineEvent>) -> Result<(), EngineError>;

/// Feature hooks for the end of a turn, in the order they run at every point.
const ON_TURN_END: [TurnHook; 6] = [summoned::on_turn_end, grapple::on_turn_end, zone::on_turn_end, repeat::on_turn_end, repeat_save::on_turn_end, delayed::on_turn_end];

/// Feature hooks for the start of a turn, in the order they run at every point.
const ON_TURN_START: [TurnHook; 5] = [turn_start::on_turn_start, grapple::on_turn_start, zone::on_turn_start, repeat_save::on_turn_start, delayed::on_turn_start];

fn run_hooks(hooks: &[TurnHook], state: &mut EncounterState, point: TurnPoint, ctx: &mut TurnCtx, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    for hook in hooks {
        hook(state, point, ctx, events)?;
    }
    Ok(())
}

/// The first half of an end-turn: end-of-turn effects for the active creature.
/// The active turn stays set, so the legendary window that follows knows whose
/// turn ended. Call [`start_next_turn`] after it.
pub fn finish_turn(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let current = state.active_turn.clone().ok_or_else(|| EngineError::Invalid("encounter has no active turn".into()))?;
    let mut events = vec![event("end_turn", format!("{current} ends its turn"), &current, &current)];
    if let Ok(i) = index_of(state, &current) {
        state.combatants[i].action_economy.disengaged = false;
    }
    let mut ctx = TurnCtx::new(&current);
    run_hooks(&ON_TURN_END, state, TurnPoint::EndOpen, &mut ctx, &mut events)?;
    run_hooks(&ON_TURN_END, state, TurnPoint::EndFire, &mut ctx, &mut events)?;
    let mut ended = end_of_turn(state, &current, &mut events);
    ended.extend(decrement_durations(state, &mut events));
    ctx.ended = ended;
    run_hooks(&ON_TURN_END, state, TurnPoint::EndResolve, &mut ctx, &mut events)?;
    drop_unheld_modifiers(state);
    fire_ended(state, std::mem::take(&mut ctx.ended), &mut events)?;
    run_hooks(&ON_TURN_END, state, TurnPoint::EndClose, &mut ctx, &mut events)?;
    state.rolled.clear();
    grapple::release(state, &mut events);
    Ok(events)
}

pub(super) fn legendary_window(state: &mut EncounterState, uses: &[LegendaryUse]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut scratch = state.clone();
    for u in uses {
        for target in &u.target_ids {
            index_of(state, target)?;
        }
        spend_legendary(&mut scratch, &u.holder_id, &u.action_id)?;
    }
    let mut events = Vec::new();
    let mut lost: Vec<&str> = Vec::new();
    for u in uses {
        if lost.contains(&u.holder_id.as_str()) {
            continue;
        }
        if !can_act(&state.combatants[index_of(state, &u.holder_id)?]) {
            events.push(event(
                "legendary_lost",
                format!("{} can no longer act and loses its remaining legendary actions", u.holder_id),
                &u.holder_id,
                &u.holder_id,
            ));
            lost.push(&u.holder_id);
            continue;
        }
        let prompting = !state.player_dice.missing.is_empty() || state.reactions.waiting.is_some();
        let holder = &state.combatants[index_of(state, &u.holder_id)?];
        let action = stat_block(state, holder)?.legendary_actions.iter().find(|a| a.id == u.action_id);
        if let Some(action) = action.filter(|_| !prompting) {
            check_target_requirement(state, &u.holder_id, action, &u.target_ids).map_err(EngineError::Invalid)?;
            sight::refuse_unseen(state, index_of(state, &u.holder_id)?, action, &action.effects, None, &u.target_ids)?;
        }
        events.extend(use_legendary_action(state, &u.holder_id, &u.action_id, &u.target_ids)?);
    }
    Ok(events)
}

/// The second half of an end-turn: pass over creatures that are down, advance
/// the round when the order wraps, and run start-of-turn effects for the next
/// creature.
pub fn start_next_turn(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = turn_to_next(state)?;
    grapple::release(state, &mut events);
    Ok(events)
}

fn turn_to_next(state: &mut EncounterState) -> Result<Vec<EngineEvent>, EngineError> {
    let current = state.active_turn.clone().ok_or_else(|| EngineError::Invalid("encounter has no active turn".into()))?;
    let mut events = Vec::new();
    state.turn_behavior = None;
    let mut ctx = TurnCtx::new(&current);
    run_hooks(&ON_TURN_START, state, TurnPoint::StartPrepare, &mut ctx, &mut events)?;
    let current_index = state.initiative_order.iter().position(|id| id == &current).unwrap_or(0);
    let order_len = state.initiative_order.len().max(1);
    let mut next_index = (current_index + 1) % order_len;
    let mut wrapped = false;
    let mut passed: Vec<String> = Vec::new();
    let mut stopped = false;
    for _ in 0..order_len {
        if let Some(id) = &state.initiative_order.get(next_index).cloned() {
            if let Ok(i) = index_of(state, id) {
                let dying_turn = state.settings.rules_vintage >= RulesVintage::DeathSaveTurns
                    && state.combatants[i].end_state == EndState::Unconscious
                    && stat_block(state, &state.combatants[i])?.dying;
                match state.combatants[i].end_state {
                    EndState::Unconscious if dying_turn => {}
                    EndState::Dead | EndState::Unconscious | EndState::Stable | EndState::Vanished => {
                        events.push(event("forfeit", format!("{id} is skipped"), id, id));
                        grapple::tick(state, TickAt::OwnTurnStart, id, &mut events)?;
                        passed.push(id.clone());
                        next_index = (next_index + 1) % order_len;
                        if next_index == 0 { wrapped = true; }
                        continue;
                    }
                    EndState::Active => {}
                }
            }
        }
        stopped = true;
        break;
    }
    let skipped = passed.len();
    if stopped {
        passed.extend(state.initiative_order.get(next_index).cloned());
    }
    let new_round = next_index <= current_index && (current_index != next_index || wrapped);
    if new_round {
        state.round += 1;
        run_hooks(&ON_TURN_START, state, TurnPoint::StartNewRound, &mut ctx, &mut events)?;
        let ended = expire_long_durations(state, &mut events);
        fire_ended(state, ended, &mut events)?;
    }
    // The last slot is the creature about to act when the walk stopped; it only converts at its
    // turn start. The slots before it belong to creatures too hurt to act and pass whole.
    let mut ended = Vec::new();
    for (slot, id) in passed.iter().enumerate() {
        if state.settings.rules_vintage >= RulesVintage::RoundDurations {
            ended.extend(tick_source_rounds(state, id, &mut events));
            let mut slot_ctx = TurnCtx::new(id);
            run_hooks(&ON_TURN_START, state, TurnPoint::StartSlot, &mut slot_ctx, &mut events)?;
        }
        if slot < skipped {
            // A skipped turn still starts, so a forced Dodge ends with it.
            if let Ok(i) = index_of(state, id) {
                state.combatants[i].action_economy.dodging = false;
            }
            ended.extend(end_source_turn(state, id, true, &mut events));
        }
    }
    fire_ended(state, ended, &mut events)?;
    let mut settle = TurnCtx { passed: &passed, new_round, ..TurnCtx::new(&current) };
    run_hooks(&ON_TURN_START, state, TurnPoint::StartSettle, &mut settle, &mut events)?;
    let fired = settle.fired;
    state.active_turn = state.initiative_order.get(next_index).cloned();
    if let Some(next) = state.active_turn.clone() {
        let felled = fired && index_of(state, &next).is_ok_and(|i| state.combatants[i].end_state != EndState::Active);
        if felled && state.combatants.iter().any(|c| c.end_state == EndState::Active) {
            events.push(event("forfeit", format!("{next} is skipped"), &next, &next));
            grapple::tick(state, TickAt::OwnTurnStart, &next, &mut events)?;
            let ended = end_source_turn(state, &next, true, &mut events);
            fire_ended(state, ended, &mut events)?;
            run_hooks(&ON_TURN_START, state, TurnPoint::StartSkipped, &mut TurnCtx::new(&next), &mut events)?;
            events.extend(start_next_turn(state)?);
            return Ok(events);
        }
        if let Ok(i) = index_of(state, &next) {
            if stopped && state.settings.rules_vintage >= RulesVintage::DeathSaveTurns && state.combatants[i].end_state == EndState::Unconscious {
                roll_death_saves(state, &next, &mut events)?;
                if state.combatants[i].end_state != EndState::Active {
                    grapple::tick(state, TickAt::OwnTurnStart, &next, &mut events)?;
                    events.push(event("forfeit", format!("{next} is skipped"), &next, &next));
                    let ended = end_source_turn(state, &next, true, &mut events);
                    fire_ended(state, ended, &mut events)?;
                    run_hooks(&ON_TURN_START, state, TurnPoint::StartSkipped, &mut TurnCtx::new(&next), &mut events)?;
                    events.extend(start_next_turn(state)?);
                    return Ok(events);
                }
            }
            state.combatants[i].action_economy = ActionEconomy::default();
            let had_table = behavior::holds_table(state, &next);
            let ended = start_of_turn(state, &next, &mut events);
            fire_ended(state, ended, &mut events)?;
            reset_cooldowns(state, &next);
            roll_recharge(state, &next, &mut events)?;
            if state.settings.rules_vintage < RulesVintage::DeathSaveTurns {
                roll_death_saves(state, &next, &mut events)?;
            }
            let mut begin = TurnCtx::new(&next);
            run_hooks(&ON_TURN_START, state, TurnPoint::StartBegin, &mut begin, &mut events)?;
            fire_ended(state, std::mem::take(&mut begin.ended), &mut events)?;
            run_hooks(&ON_TURN_START, state, TurnPoint::StartFire, &mut begin, &mut events)?;
            behavior::roll_turn(state, &next, had_table, &mut events)?;
        }
        events.push(event("start_turn", format!("{next} starts its turn"), &next, &next));
    }
    Ok(events)
}

pub(super) fn roll_recharge(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, combatant_id)?;
    let block = stat_block(state, &state.combatants[i])?;
    let abilities: Vec<(String, String, Option<Usage>)> = block.actions.iter()
        .chain(block.traits.iter())
        .chain(block.bonus_actions.iter())
        .chain(block.reactions.iter())
        .chain(block.legendary_actions.iter())
        .map(|a| (a.id.clone(), a.name.clone(), a.usage.clone()))
        .collect();
    on_stream_ok(state, |state, stream| {
        let mut recharged_groups = HashMap::<String, bool>::new();
        for (id, name, usage) in abilities {
            if let Some(Usage::Recharge { dice, group }) = usage {
                let group_key = group.clone().unwrap_or_else(|| id.clone());
                if recharged_groups.contains_key(&group_key) {
                    continue;
                }
                let minimum = recharge_minimum(&dice)
                    .ok_or_else(|| EngineError::Illegal(format!("recharge dice '{dice}' on {name} is not 'N-6' or 'N'")))?;
                let recharged = stream.roll_die(6) >= minimum;
                recharged_groups.insert(group_key.clone(), recharged);
                if recharged {
                    let key = format!("{combatant_id}:{group_key}");
                    if let Some(count) = state.combatants[i].resources.get_mut(&key) {
                        *count = 1;
                    }
                    events.push(event("recharge", format!("{combatant_id} recharges {}", name), combatant_id, combatant_id));
                }
            }
        }
        Ok(())
    })
}

pub(super) fn roll_death_saves(state: &mut EncounterState, combatant_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let i = index_of(state, combatant_id)?;
    if state.combatants[i].end_state != EndState::Unconscious {
        return Ok(());
    }
    if !stat_block(state, &state.combatants[i])?.dying {
        return Ok(());
    }
    // A death save is tied to no ability, so only no-ability save modifiers reach it. Dice
    // always do (ticket 093); flat bonuses only with `flat_save_bonuses`, so older saves
    // refold unchanged.
    let all_saves = |t: &ModifierTarget| matches!(t, ModifierTarget::SavingThrows { ability: None });
    let (roll, die, die_note) = on_stream_ok(state, |state, stream| {
        let roll = stream.roll_die(20);
        let roll = player_roll(state, combatant_id, 20, roll);
        let (die, die_note) = bonus_dice(state, stream, combatant_id, all_saves)?;
        Ok((roll, die, die_note))
    })?;
    let marked = state.player_dice.all_entered_since(combatant_id);
    let flat = if state.settings.rules_vintage >= RulesVintage::FlatSaveBonuses { added(state, combatant_id, all_saves) } else { 0 };
    let total = roll as i32 + die + flat;
    let message = if roll == 20 {
        state.combatants[i].hp = 1;
        state.combatants[i].end_state = EndState::Active;
        state.combatants[i].death_saves = DeathSaves::default();
        format!("{combatant_id} rolls a natural 20 and regains consciousness{die_note}")
    } else if roll == 1 {
        state.combatants[i].death_saves.failures += 2;
        format!("{combatant_id} rolls a natural 1: two failures{die_note}")
    } else if total >= 10 {
        state.combatants[i].death_saves.successes += 1;
        format!("{combatant_id} succeeds a death save{die_note}")
    } else {
        state.combatants[i].death_saves.failures += 1;
        format!("{combatant_id} fails a death save{die_note}")
    };
    let total = (!die_note.is_empty() || flat != 0).then_some(total);
    events.push(EngineEvent { roll: Some(roll), total, player_dice: marked, ..event("death_save", message, combatant_id, combatant_id) });
    if state.combatants[i].death_saves.successes >= 3 {
        state.combatants[i].end_state = EndState::Stable;
        state.combatants[i].death_saves = DeathSaves::default();
        events.push(event("stabilize", format!("{combatant_id} stabilizes"), combatant_id, combatant_id));
    } else if state.combatants[i].death_saves.failures >= 3 {
        state.combatants[i].end_state = EndState::Dead;
        events.push(event("dies", format!("{combatant_id} dies"), combatant_id, combatant_id));
        on_stream_ok(state, |state, stream| vanish_summons(state, stream, combatant_id, None, events))?;
    }
    Ok(())
}

pub(super) fn reset_cooldowns(state: &mut EncounterState, combatant_id: &str) {
    let i = match index_of(state, combatant_id) {
        Ok(i) => i,
        Err(_) => return,
    };
    let Ok(block) = stat_block(state, &state.combatants[i]) else { return };
    let keys: Vec<String> = block
        .actions
        .iter()
        .chain(&block.bonus_actions)
        .chain(&block.reactions)
        .chain(&block.legendary_actions)
        .filter(|a| matches!(a.usage, Some(Usage::CooldownUntilNextTurn)))
        .map(|a| format!("{combatant_id}:{}", a.id))
        .collect();
    for key in keys {
        state.combatants[i].resources.insert(key, 1);
    }
    state.combatants[i].resources.remove(&format!("{combatant_id}:legendary"));
}

/// The legendary uses `holder_id` has left for the window that follows the
/// active turn, or why it can take none. This is the one eligibility rule for
/// live declarations, the batch policy and `digest.legendary`. The creature
/// whose turn is ending is refused; the one whose turn comes next is not,
/// because its budget only resets when its turn starts.
pub fn legendary_uses_left(state: &EncounterState, holder_id: &str) -> Result<u32, String> {
    let c = state.combatants.iter().find(|c| c.id == holder_id).ok_or_else(|| format!("{holder_id} is not in the encounter"))?;
    let block = stat_block(state, c).map_err(|e| e.to_string())?;
    if block.legendary_uses_per_round == 0 || block.legendary_actions.is_empty() {
        return Err(format!("{holder_id} has no legendary actions"));
    }
    if state.active_turn.as_deref() == Some(holder_id) {
        return Err(format!("{holder_id} is the creature whose turn is ending"));
    }
    if !can_act(c) {
        return Err(format!("{holder_id} cannot act"));
    }
    let used = c.resources.get(&format!("{holder_id}:legendary")).copied().unwrap_or(0).max(0) as u32;
    if used >= block.legendary_uses_per_round {
        return Err(format!("{holder_id} has no legendary actions left this round"));
    }
    Ok(block.legendary_uses_per_round - used)
}

/// Every creature that may take a legendary action when the active turn ends,
/// in combatant order.
pub fn legendary_holders(state: &EncounterState) -> Vec<LegendaryHolder> {
    state
        .combatants
        .iter()
        .filter_map(|c| {
            let uses_left = legendary_uses_left(state, &c.id).ok()?;
            let block = stat_block(state, c).ok()?;
            let ready_actions = block
                .legendary_actions
                .iter()
                .filter(|a| ability_ready(state, &c.id, a))
                .map(|a| a.id.clone())
                .collect();
            Some(LegendaryHolder { id: c.id.clone(), uses_left, ready_actions })
        })
        .collect()
}

pub(super) fn spend_legendary(
    state: &mut EncounterState,
    holder_id: &str,
    action_id: &str,
) -> Result<(crate::stat_block::AbilityEntry, u32, u32), EngineError> {
    let i = index_of(state, holder_id)?;
    let uses_left = legendary_uses_left(state, holder_id)
        .map_err(|why| EngineError::Illegal(format!("{holder_id} cannot take a legendary action: {why}")))?;
    let (action, budget) = {
        let block = stat_block(state, &state.combatants[i])?;
        let action = block.legendary_actions.iter().find(|a| a.id == action_id).cloned()
            .ok_or_else(|| EngineError::NotFound(format!("legendary action {action_id} not found")))?;
        (action, block.legendary_uses_per_round)
    };
    if let Some(usage) = &action.usage {
        spend_usage(state, i, action_id, usage)?;
    }
    let used = budget - uses_left + 1;
    state.combatants[i].resources.insert(format!("{holder_id}:legendary"), used as i32);
    Ok((action, used, budget))
}

fn legendary_charm_refusal(state: &EncounterState, holder_id: &str, action_id: &str, target_ids: &[String]) -> Result<Option<EngineEvent>, EngineError> {
    let i = index_of(state, holder_id)?;
    match stat_block(state, &state.combatants[i])?.legendary_actions.iter().find(|a| a.id == action_id) {
        Some(action) => charm::refusal(state, i, &action.effects, None, target_ids),
        None => Ok(None),
    }
}

/// Spend one legendary action in the window after the active turn ends. Every
/// legendary action costs one use, and its own usage (recharge, cooldown, uses
/// per day) is spent too.
pub fn use_legendary_action(
    state: &mut EncounterState,
    holder_id: &str,
    action_id: &str,
    target_ids: &[String],
) -> Result<Vec<EngineEvent>, EngineError> {
    let assumption = legendary_charm_refusal(state, holder_id, action_id, target_ids)?;
    let (action, used, budget) = spend_legendary(state, holder_id, action_id)?;
    let mut events = vec![event(
        "legendary",
        format!("LEGENDARY ACTION {holder_id}: {} ({used} of {budget})", action.name),
        holder_id,
        holder_id,
    )];
    events.extend(assumption);
    let magic = Magic::of(&action);
    let unseen = sight::unseen_targets(state, index_of(state, holder_id)?, target_ids);
    let was_unseen = std::mem::replace(&mut state.unseen_at_start, unseen);
    let resolved = on_stream_ok(state, |state, stream| {
        in_ability(state, holder_id, action_id, magic, |state| {
            for effect in action.effects {
                resolve_effect(state, stream, holder_id, effect, target_ids, &mut events)?;
            }
            Ok(())
        })
    });
    state.unseen_at_start = was_unseen;
    resolved?;
    Ok(events)
}

pub(super) fn respond(state: &mut EncounterState, values: Vec<u32>, accept: bool) -> Result<Vec<EngineEvent>, EngineError> {
    let prompt = state.pending.take().ok_or_else(|| EngineError::Invalid("no pending prompt".into()))?;
    if !accept {
        return Ok(vec![event("prompt_declined", prompt.message, &prompt.actor_id, &prompt.actor_id)]);
    }
    if let Some(sides) = prompt.sides {
        if values.iter().any(|v| *v == 0 || *v > sides) || values.len() < prompt.remaining as usize {
            state.pending = Some(prompt);
            return Err(EngineError::Invalid("prompt die face is outside its range".into()));
        }
    }
    Ok(vec![event("prompt_answered", format!("{} answered", prompt.id), &prompt.actor_id, &prompt.actor_id)])
}
