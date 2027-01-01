//! The behavior table a modifier puts on a creature (Confusion): the roll at its turn start and
//! what the rolled behavior then forbids.

use super::*;
use crate::effect::{Behavior, BehaviorRow};
use crate::encounter::{ActiveModifier, TurnBehavior};
use crate::stat_block::AbilityEntry;

/// What the actor is trying to do with its turn, for the behavior table to judge.
pub(super) enum Doing<'a> {
    Ability { action: &'a AbilityEntry, section: ActionSection, targets: &'a [String] },
    /// Disengage, Dodge, Escape or commanding summons.
    Other,
}

fn table_of<'a>(state: &'a EncounterState, bearer: &'a str) -> Option<(&'a ActiveModifier, u32, &'a [BehaviorRow])> {
    state.modifiers_on(bearer).find_map(|m| match &m.target {
        ModifierTarget::BehaviorTable { die, rows } => Some((m, *die, rows.as_slice())),
        _ => None,
    })
}

/// The behavior `actor_id` must follow now: what it rolled at this turn's start, while the
/// modifier that holds the table still stands.
pub fn turn_behavior<'a>(state: &'a EncounterState, actor_id: &str) -> Option<&'a TurnBehavior> {
    state.turn_behavior.as_ref().filter(|t| {
        t.bearer == actor_id
            && t.row.is_some()
            && state.modifiers_on(actor_id).any(|m| {
                matches!(m.target, ModifierTarget::BehaviorTable { .. }) && m.source == t.source && m.source_ability == t.source_ability
            })
    })
}

fn behavior_of(state: &EncounterState, actor_id: &str) -> Option<Behavior> {
    turn_behavior(state, actor_id).and_then(|t| t.row).map(|r| r.behavior)
}

/// Whether the rolled behavior takes `actor_id`'s actions and bonus actions away.
pub(super) fn takes_actions_away(state: &EncounterState, actor_id: &str) -> bool {
    matches!(behavior_of(state, actor_id), Some(Behavior::Nothing | Behavior::MoveAway))
}

/// Whether `action` is the one melee attack at one creature that `attack_random` allows.
pub fn is_single_melee_attack(action: &AbilityEntry) -> bool {
    matches!(action.effects.as_slice(), [Effect::Attack(a)] if a.target_count == 1 && !a.is_ranged(true))
}

fn refused(actor_id: &str, row: &str, why: &str) -> EngineError {
    EngineError::Illegal(format!("{actor_id} rolled {row} on its behavior table: {why}"))
}

/// Refuses what the rolled behavior doesn't allow as an action, Bonus Action or extra action.
pub(super) fn refuse(state: &EncounterState, actor_id: &str, doing: Doing) -> Result<(), EngineError> {
    match behavior_of(state, actor_id) {
        None | Some(Behavior::Normal) => Ok(()),
        Some(Behavior::Nothing) => Err(refused(actor_id, "nothing", "it can't take actions or bonus actions")),
        Some(Behavior::MoveAway) => Err(refused(actor_id, "move_away", "it can't take actions or bonus actions")),
        Some(Behavior::AttackRandom) => {
            let only = |why: String| refused(actor_id, "attack_random", &why);
            let Some(drawn) = turn_behavior(state, actor_id).and_then(|t| t.target.as_deref()) else {
                return Err(only("no creature is in reach, so it takes no action".into()));
            };
            let allowed = matches!(doing, Doing::Ability { action, section: ActionSection::Action, targets } if is_single_melee_attack(action) && targets == [drawn.to_string()]);
            if !allowed {
                return Err(only(format!("it can only make one melee attack against {drawn}")));
            }
            let economy = &state.combatants[index_of(state, actor_id)?].action_economy;
            if economy.action_used || economy.extra_action_used {
                return Err(only("it has already made its one attack".into()));
            }
            Ok(())
        }
    }
}

/// Whether the rolled behavior's move only breaks `actor_id`'s engagements, keeping every other band.
pub(super) fn only_leaves_engagements(state: &EncounterState, actor_id: &str) -> bool {
    behavior_of(state, actor_id) == Some(Behavior::MoveAway)
}

/// Refuses a move the rolled behavior doesn't allow. `move_away` takes one untargeted move to
/// near by an engaged bearer with a Speed above 0.
pub(super) fn refuse_move(state: &EncounterState, i: usize, target_id: Option<&str>, band: RangeBand) -> Result<(), EngineError> {
    let actor = &state.combatants[i];
    match behavior_of(state, &actor.id) {
        None | Some(Behavior::Normal) => Ok(()),
        Some(Behavior::Nothing) => Err(refused(&actor.id, "nothing", "it can't move")),
        Some(Behavior::AttackRandom) => Err(refused(&actor.id, "attack_random", "it can't move")),
        Some(Behavior::MoveAway) if target_id.is_none() && band == RangeBand::Near && must_leave(state, &actor.id) => Ok(()),
        Some(Behavior::MoveAway) => Err(refused(
            &actor.id,
            "move_away",
            "its only move is to near with no target, while it is engaged and its Speed is above 0",
        )),
    }
}

/// Whether `actor_id` can make the move `move_away` asks for: engaged, with a Speed above 0.
pub(crate) fn must_leave(state: &EncounterState, actor_id: &str) -> bool {
    state
        .combatants
        .iter()
        .any(|c| c.id == actor_id && !c.engagement.is_empty() && !rolls::speed_is_zero(state, c))
}

/// Refuses an end-turn while the bearer still owes the move or the attack it rolled.
pub(super) fn refuse_end_turn(state: &EncounterState) -> Result<(), EngineError> {
    let Some(actor_id) = state.active_turn.as_deref() else { return Ok(()) };
    let i = index_of(state, actor_id)?;
    if !can_act(&state.combatants[i]) {
        return Ok(());
    }
    match behavior_of(state, actor_id) {
        Some(Behavior::MoveAway) if must_leave(state, actor_id) => Err(refused(actor_id, "move_away", "it must move to near before its turn ends")),
        Some(Behavior::AttackRandom) if owes_attack(state, i)? => {
            let drawn = turn_behavior(state, actor_id).and_then(|t| t.target.as_deref()).unwrap_or_default();
            Err(refused(actor_id, "attack_random", &format!("it must attack {drawn} before its turn ends")))
        }
        _ => Ok(()),
    }
}

/// Whether the drawn target can still be attacked and the bearer has a melee attack to make.
fn owes_attack(state: &EncounterState, i: usize) -> Result<bool, EngineError> {
    let actor = &state.combatants[i];
    let economy = &actor.action_economy;
    let in_reach = turn_behavior(state, &actor.id)
        .and_then(|t| t.target.as_ref())
        .is_some_and(|t| actor.engagement.contains(t) && !charm::bars(state, &actor.id, t));
    if !in_reach || economy.action_used || economy.extra_action_used || no_actions(state, &actor.id) || refuse_uncommanded(actor).is_err() {
        return Ok(false);
    }
    let block = stat_block(state, actor)?;
    Ok(block.actions.iter().any(|a| is_single_melee_attack(a) && ability_ready(state, &actor.id, a)))
}

/// Rolls `bearer`'s behavior table as its turn starts, after every other turn-start roll.
/// `had_table` says it held one before its start-of-turn saves. The table die takes its place in
/// the stream whatever face is in effect, and that face decides whether the target draw follows.
pub(super) fn roll_turn(state: &mut EncounterState, bearer: &str, had_table: bool, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let unset = |note: &str| TurnBehavior {
        bearer: bearer.to_string(),
        source: None,
        source_ability: None,
        die: None,
        row: None,
        target: None,
        note: Some(note.to_string()),
    };
    let Some((modifier, die, rows)) = table_of(state, bearer) else {
        if had_table {
            state.turn_behavior = Some(unset("the effect ended before the roll"));
        }
        return Ok(());
    };
    let i = index_of(state, bearer)?;
    if !can_act(&state.combatants[i]) {
        state.turn_behavior = Some(unset("it cannot act"));
        return Ok(());
    }
    let (source, source_ability, rows) = (modifier.source.clone(), modifier.source_ability.clone(), rows.to_vec());
    let face = on_stream_ok(state, |state, stream| {
        let drawn = stream.roll_die(die);
        Ok(player_roll(state, bearer, die, drawn))
    })?;
    let player_dice = state.player_dice.all_entered_since(bearer);
    let row = *rows.iter().find(|r| (r.from..=r.to).contains(&face)).ok_or_else(|| EngineError::Invalid(format!("no behavior table row holds {face}")))?;
    let mut set = TurnBehavior { source, source_ability, die: Some(face), row: Some(row), note: None, ..unset("") };
    if row.behavior == Behavior::AttackRandom {
        let in_reach = reachable_foes(state, i);
        if in_reach.is_empty() {
            set.note = Some("no creature is engaged with it".into());
        } else {
            let pick = on_stream_ok(state, |_, stream| Ok(stream.roll_die(in_reach.len() as u32)))?;
            set.target = Some(in_reach[pick as usize - 1].clone());
        }
    }
    let ability = set.source_ability.as_deref().unwrap_or("a behavior table");
    let behavior = serde_json::to_value(row.behavior).expect("a behavior serializes");
    let at = set.target.as_ref().map(|t| format!(" against {t}")).unwrap_or_default();
    let message = format!("{bearer} rolls {face} on {ability}: {}{at}", behavior.as_str().expect("a behavior is a string"));
    events.push(EngineEvent { roll: Some(face), player_dice, ..event("behavior", message, bearer, set.target.as_deref().unwrap_or(bearer)) });
    state.turn_behavior = Some(set);
    Ok(())
}

/// The opponents engaged with the bearer, in combatant order. Allies are never drawn.
fn reachable_foes(state: &EncounterState, i: usize) -> Vec<String> {
    let actor = &state.combatants[i];
    let charmers = charm::charmers(state, actor);
    let side = state.acting_side(actor);
    state
        .combatants
        .iter()
        .filter(|c| c.id != actor.id && c.side_id != side && actor.engagement.contains(&c.id) && !charmers.contains(&c.id.as_str()))
        .filter(|c| !matches!(c.end_state, EndState::Dead | EndState::Vanished))
        .map(|c| c.id.clone())
        .collect()
}

/// Whether `bearer` holds a behavior table.
pub(super) fn holds_table(state: &EncounterState, bearer: &str) -> bool {
    table_of(state, bearer).is_some()
}
