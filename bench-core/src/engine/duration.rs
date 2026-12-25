//! Modifier and condition durations: ticking, expiring, and firing `on_end` effects.

use super::*;
use crate::rules_vintage::RulesVintage;

/// End what lasted only for the attack against `target_id` (Parry's AC).
pub(super) fn end_triggering_attack(state: &mut EncounterState, stream: &mut Stream, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    let ends = |d: &Duration, source: &Option<String>| matches!(d, Duration::TriggeringAttack) && source.as_deref() == Some(target_id);
    let ended = take_modifiers(state, |m| ends(&m.remaining, &m.source));
    for c in &mut state.combatants {
        c.conditions.retain(|x| !ends(&x.duration, &x.source));
    }
    fire_on_end(state, stream, ended, events)
}

pub(super) fn take_modifiers(state: &mut EncounterState, ends: impl Fn(&ActiveModifier) -> bool) -> Vec<ActiveModifier> {
    let (ended, kept) = std::mem::take(&mut state.active_modifiers).into_iter().partition(|m| ends(m));
    state.active_modifiers = kept;
    ended
}

pub(super) fn fire_on_end(state: &mut EncounterState, stream: &mut Stream, ended: Vec<ActiveModifier>, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    for m in ended {
        let Some(bearer) = m.bearer().map(str::to_string) else { continue };
        if m.on_end.is_empty() || index_of(state, &bearer).is_err() {
            continue;
        }
        let source = m.source.clone().unwrap_or_else(|| bearer.clone());
        let what = m.source_ability.as_deref().unwrap_or("a timed modifier");
        events.push(event("modifier_end", format!("{what} ends on {bearer}"), &source, &bearer));
        let magic = stored_magic(m.magical, m.source_spell.as_deref());
        in_magic(state, magic, |state| {
            m.on_end.into_iter().try_for_each(|effect| resolve_effect(state, stream, &source, effect, std::slice::from_ref(&bearer), events))
        })?;
    }
    Ok(())
}

/// [`fire_on_end`] on the encounter stream.
pub(super) fn fire_ended(state: &mut EncounterState, ended: Vec<ActiveModifier>, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    if ended.iter().any(|m| !m.on_end.is_empty()) {
        on_stream_ok(state, |state, stream| fire_on_end(state, stream, ended, events))?;
    }
    Ok(())
}

pub(super) fn end_of_turn(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let mut ended = take_modifiers(state, |m| matches!(m.remaining, Duration::UntilEndOfTurn) && m.bearer() == Some(bearer));
    for _ in &ended {
        events.push(event("modifier_expire", format!("a timed modifier on {bearer} expired"), bearer, bearer));
    }
    if let Ok(i) = index_of(state, bearer) {
        let combatant = &mut state.combatants[i];
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| matches!(c.duration, Duration::UntilEndOfTurn));
        combatant.conditions = kept;
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), bearer, bearer));
        }
    }
    ended.extend(end_source_turn(state, bearer, false, events));
    ended
}

/// Ends what is anchored to `source`'s turn: an `until_end_of_source_turn` modifier or
/// condition whose source is `source`. With `passing` (the slot of a downed source is
/// skipped), an `until_end_of_source_next_turn` one ends as well, since the source's next turn
/// is that slot.
pub(super) fn end_source_turn(state: &mut EncounterState, source: &str, passing: bool, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let ends = |d: &Duration, s: Option<&str>| {
        s == Some(source) && (matches!(d, Duration::UntilEndOfSourceTurn) || passing && matches!(d, Duration::UntilEndOfSourceNextTurn))
    };
    let mut ended = take_modifiers(state, |m| ends(&m.remaining, m.source.as_deref()));
    for _ in &ended {
        events.push(event("modifier_expire", "a timed modifier expired".into(), source, source));
    }
    for combatant in &mut state.combatants {
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| ends(&c.duration, c.source.as_deref()));
        combatant.conditions = kept;
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    if passing {
        ended.extend(end_at_turn_start(state, source, events));
    }
    ended
}

/// Ends the `until_start_of_next_turn` modifiers and conditions on `bearer`, whose turn starts or
/// whose slot is skipped.
fn end_at_turn_start(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let ended = take_modifiers(state, |m| matches!(m.remaining, Duration::UntilStartOfNextTurn) && m.bearer() == Some(bearer));
    for _ in &ended {
        events.push(event("modifier_expire", format!("a timed modifier on {bearer} expired"), bearer, bearer));
    }
    let Ok(i) = index_of(state, bearer) else { return ended };
    let combatant = &mut state.combatants[i];
    let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| matches!(c.duration, Duration::UntilStartOfNextTurn));
    combatant.conditions = kept;
    if gone.is_empty() {
        return ended;
    }
    for condition in gone {
        events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), bearer, bearer));
    }
    drop_unheld_modifiers(state);
    ended
}

pub(super) fn start_of_turn(state: &mut EncounterState, bearer: &str, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    delayed::start_of_turn(state, bearer);
    let next = |d: &mut Duration| {
        if matches!(d, Duration::UntilEndOfNextTurn) {
            *d = Duration::UntilEndOfTurn;
        }
    };
    for m in state.active_modifiers.iter_mut().filter(|m| m.bearer() == Some(bearer)) {
        next(&mut m.remaining);
    }
    if let Ok(i) = index_of(state, bearer) {
        state.combatants[i].conditions.iter_mut().for_each(|c| next(&mut c.duration));
    }
    let source_next = |d: &mut Duration| {
        if matches!(d, Duration::UntilEndOfSourceNextTurn) {
            *d = Duration::UntilEndOfSourceTurn;
        }
    };
    for m in state.active_modifiers.iter_mut().filter(|m| m.source.as_deref() == Some(bearer)) {
        source_next(&mut m.remaining);
    }
    for c in state.combatants.iter_mut().flat_map(|c| c.conditions.iter_mut()).filter(|c| c.source.as_deref() == Some(bearer)) {
        source_next(&mut c.duration);
    }
    end_at_turn_start(state, bearer, events)
}

/// Counts a timed duration down one step and says whether it still runs. Rounds wait for their
/// source's turn when `by_source`, and minutes, hours and days wait when `long`.
fn counts_down(duration: &mut Duration, by_source: bool, long: bool) -> bool {
    match duration {
        Duration::Rounds(_) if by_source => true,
        Duration::Minutes(_) | Duration::Hours(_) | Duration::Days(_) if long => true,
        Duration::Rounds(n) | Duration::Minutes(n) | Duration::Hours(n) | Duration::Days(n) => {
            *n = n.saturating_sub(1);
            *n > 0
        }
        Duration::Concentration | Duration::Instant | Duration::Permanent | Duration::UntilSave { .. } | Duration::TriggeringAttack | Duration::UntilEndOfNextTurn | Duration::UntilEndOfTurn | Duration::UntilStartOfNextTurn | Duration::UntilEndOfSourceNextTurn | Duration::UntilEndOfSourceTurn => true,
    }
}

pub(super) fn decrement_durations(state: &mut EncounterState, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let long = state.settings.rules_vintage >= RulesVintage::LongDurations;
    let by_source = state.settings.rules_vintage >= RulesVintage::RoundDurations;
    let mut ended = Vec::new();
    state.active_modifiers.retain_mut(|modifier| {
        let keep = counts_down(&mut modifier.remaining, by_source, long);
        if !keep {
            events.push(event("modifier_expire", "a timed modifier expired".into(), "engine", "engine"));
            ended.push(modifier.clone());
        }
        keep
    });
    // Decrement condition durations on each combatant
    for combatant in &mut state.combatants {
        let mut expired = Vec::new();
        for (idx, condition) in combatant.conditions.iter_mut().enumerate() {
            let keep = counts_down(&mut condition.duration, by_source, long);
            if !keep {
                expired.push(idx);
            }
        }
        for idx in expired.into_iter().rev() {
            let condition = combatant.conditions.remove(idx);
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended.extend(expire_long_durations(state, events));
    ended
}

pub(super) fn round_length(duration: &Duration) -> Option<u32> {
    match duration {
        Duration::Minutes(n) => Some(n.saturating_mul(10)),
        Duration::Hours(n) => Some(n.saturating_mul(600)),
        Duration::Days(n) => Some(n.saturating_mul(14_400)),
        _ => None,
    }
}

pub(super) fn expire_long_durations(state: &mut EncounterState, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let mut ended = Vec::new();
    let long = state.settings.rules_vintage >= RulesVintage::LongDurations;
    let by_round = state.settings.rules_vintage >= RulesVintage::RoundDurations;
    let round = state.round;
    let order = &state.initiative_order;
    // A `rounds` duration with a source in the initiative order counts that source's turns
    // instead (see `tick_source_rounds`); without one it runs on the round clock. The two
    // source-anchored turn durations do the same with no setting: a source in the order ends
    // them at its turn end (see `end_source_turn`), and any other runs one round.
    // An `until_start_of_next_turn` duration counts on its bearer's turn, and runs one round on a
    // bearer outside the order.
    let lapsed = |duration: &Duration, started: u32, source: Option<&str>, bearer: Option<&str>| {
        let sourceless = source.is_none_or(|s| !order.iter().any(|id| id == s));
        let length = match duration {
            Duration::UntilEndOfSourceNextTurn | Duration::UntilEndOfSourceTurn => sourceless.then_some(1),
            Duration::Rounds(n) if by_round => sourceless.then_some(*n),
            Duration::UntilStartOfNextTurn => bearer.is_some_and(|b| !order.iter().any(|id| id == b)).then_some(1),
            _ if long => round_length(duration),
            _ => None,
        };
        length.is_some_and(|len| round >= started.saturating_add(len))
    };
    state.active_modifiers.retain(|modifier| {
        let keep = !lapsed(&modifier.remaining, modifier.started_round, modifier.source.as_deref(), modifier.bearer());
        if !keep {
            events.push(event("modifier_expire", "a timed modifier expired".into(), "engine", "engine"));
            ended.push(modifier.clone());
        }
        keep
    });
    for combatant in &mut state.combatants {
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| lapsed(&c.duration, c.started_round, c.source.as_deref(), Some(&combatant.id)));
        combatant.conditions = kept;
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended
}

/// From the `RoundDurations` rules vintage on, a `rounds` modifier or condition loses one each time its
/// source's initiative slot comes up and ends at 0 (ADR 0005). Sourceless ones, and ones whose
/// source is not in the order, are left to `expire_long_durations`. Each tick also moves
/// `started_round` on by one, so `started_round + n` stays the round the effect was applied
/// plus its original length, and a source that leaves the order does not shorten it.
pub(super) fn tick_source_rounds(state: &mut EncounterState, source: &str, events: &mut Vec<EngineEvent>) -> Vec<ActiveModifier> {
    let mut ended = Vec::new();
    state.active_modifiers.retain_mut(|modifier| {
        let Duration::Rounds(n) = &mut modifier.remaining else { return true };
        if modifier.source.as_deref() != Some(source) {
            return true;
        }
        *n = n.saturating_sub(1);
        modifier.started_round = modifier.started_round.saturating_add(1);
        let keep = *n > 0;
        if !keep {
            events.push(event("modifier_expire", "a timed modifier expired".into(), "engine", "engine"));
            ended.push(modifier.clone());
        }
        keep
    });
    for combatant in &mut state.combatants {
        let (gone, kept) = std::mem::take(&mut combatant.conditions).into_iter().partition::<Vec<_>, _>(|c| {
            c.source.as_deref() == Some(source) && matches!(c.duration, Duration::Rounds(n) if n <= 1)
        });
        combatant.conditions = kept;
        for condition in &mut combatant.conditions {
            if let (Duration::Rounds(n), Some(s)) = (&mut condition.duration, condition.source.as_deref()) {
                if s == source {
                    *n -= 1;
                    condition.started_round = condition.started_round.saturating_add(1);
                }
            }
        }
        for condition in gone {
            events.push(event("condition_expire", format!("{} loses {}", combatant.name, format!("{:?}", condition.condition).to_lowercase()), &combatant.id, &combatant.id));
        }
    }
    ended
}
