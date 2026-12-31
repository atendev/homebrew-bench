//! The ability checks the engine rolls: escape checks and Initiative.

use super::*;
use crate::effect::Escape;
use crate::rules_vintage::RulesVintage;

/// The chance a d20 plus `modifier` meets `dc`, without Advantage or Disadvantage.
pub(crate) fn check_success(modifier: i32, dc: i32) -> f64 {
    f64::from((21 - dc + modifier).clamp(0, 20)) / 20.0
}

/// Every Advantage and Disadvantage source on an `ability` check by `combatant`. Empty below the
/// `CheckModifiers` vintage.
fn check_sources(state: &EncounterState, combatant: &Combatant, ability: Ability) -> Vec<(RollDisposition, String)> {
    if state.settings.rules_vintage < RulesVintage::CheckModifiers {
        return vec![];
    }
    let mut sources = lighting_sources(state, combatant, Roll::Check(ability));
    if combatant.conditions.iter().any(|i| i.condition == Condition::Poisoned) {
        sources.push((RollDisposition::Disadvantage, "poisoned".into()));
    }
    sources.extend(timed_sources(state, combatant, Roll::Check(ability)));
    sources
}

/// How one escape check is rolled.
pub(crate) struct EscapeRoll {
    pub modifier: i32,
    pub dc: i32,
    pub disposition: RollDisposition,
    sources: Vec<(RollDisposition, String)>,
}

impl EscapeRoll {
    pub fn chance(&self) -> f64 {
        let once = check_success(self.modifier, self.dc);
        match self.disposition {
            RollDisposition::Advantage => 1.0 - (1.0 - once) * (1.0 - once),
            RollDisposition::Disadvantage => once * once,
            RollDisposition::Normal => once,
        }
    }

    pub(super) fn note(&self) -> String {
        disposition_note(self.disposition, self.sources.clone())
    }
}

/// The roll `combatant` makes to escape. `best` takes the check with the higher chance, then the
/// higher modifier.
pub(crate) fn escape_roll(state: &EncounterState, combatant: &Combatant, block: &StatBlock, escape: &Escape) -> EscapeRoll {
    let dc = escape_dc(escape);
    let roll = |check: EscapeCheck| {
        let ability = match check {
            EscapeCheck::IntelligenceInvestigation => Ability::Int,
            EscapeCheck::DexterityAcrobatics => Ability::Dex,
            EscapeCheck::StrengthAthletics | EscapeCheck::Best => Ability::Str,
        };
        let mut sources = check_sources(state, combatant, ability);
        if escape.disadvantage {
            sources.push((RollDisposition::Disadvantage, "the escape".into()));
        }
        let disposition = combined_disposition(sources.iter().map(|(d, _)| *d));
        EscapeRoll { modifier: escape_modifier(block, check), dc, disposition, sources }
    };
    if escape.check != EscapeCheck::Best {
        return roll(escape.check);
    }
    let (athletics, acrobatics) = (roll(EscapeCheck::StrengthAthletics), roll(EscapeCheck::DexterityAcrobatics));
    if (acrobatics.chance(), acrobatics.modifier) > (athletics.chance(), athletics.modifier) {
        acrobatics
    } else {
        athletics
    }
}

/// The sources on `combatant`'s Initiative, a Dexterity check. Surprise is not among them.
pub(super) fn initiative_sources(state: &EncounterState, combatant: &Combatant) -> Vec<(RollDisposition, String)> {
    check_sources(state, combatant, Ability::Dex)
}

pub(super) fn initiative_disposition(sources: &[(RollDisposition, String)], surprised: bool) -> RollDisposition {
    let surprise = surprised.then_some(RollDisposition::Disadvantage);
    combined_disposition(sources.iter().map(|(d, _)| *d).chain(surprise))
}

/// The Initiative die and event note of a creature joining mid-fight (`bench add`). An entered
/// `face` is the player's kept die, so it stands whatever the disposition.
pub(crate) fn joining_initiative(state: &EncounterState, stream: &mut Stream, combatant: &Combatant, face: Option<u32>) -> (u32, String) {
    let sources = initiative_sources(state, combatant);
    let disposition = initiative_disposition(&sources, false);
    let first = stream.roll_die(20);
    let drawn = match disposition {
        RollDisposition::Normal => first,
        RollDisposition::Advantage => first.max(stream.roll_die(20)),
        RollDisposition::Disadvantage => first.min(stream.roll_die(20)),
    };
    match face {
        Some(face) => (face, String::new()),
        None => (drawn, disposition_note(disposition, sources)),
    }
}

/// Each combatant's Initiative disposition as things stand, for [`reroll_initiative`].
pub(crate) fn initiative_dispositions(state: &EncounterState, surprised: &[String]) -> Vec<(String, RollDisposition)> {
    state
        .combatants
        .iter()
        .map(|c| (c.id.clone(), initiative_disposition(&initiative_sources(state, c), surprised.contains(&c.id))))
        .collect()
}

/// A pre-cast is up before Initiative but lands after the order is rolled (ADR 0024). This rolls
/// again for each creature whose disposition differs from `before` and moves it, with its summons,
/// to its new place in the order. A cancelled Disadvantage takes a fresh straight roll, which is
/// distributed as the discarded first die was.
pub(crate) fn reroll_initiative(state: &mut EncounterState, before: &[(String, RollDisposition)], surprised: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = vec![];
    for (id, old) in before {
        let combatant = &state.combatants[index_of(state, id)?];
        if combatant.summon.is_some() {
            continue;
        }
        let sources = initiative_sources(state, combatant);
        let new = initiative_disposition(&sources, surprised.contains(id));
        if new == *old {
            continue;
        }
        let bonus = stat_block(state, combatant)?.initiative;
        let kept = (state.initiative_rolls[id] - bonus) as u32;
        let (d20, marked) = on_stream_ok(state, |state, stream| {
            let drawn = stream.roll_die(20);
            let second = player_roll(state, id, 20, drawn);
            let d20 = match new {
                RollDisposition::Advantage => kept.max(second),
                RollDisposition::Disadvantage => kept.min(second),
                RollDisposition::Normal => second,
            };
            Ok((d20, state.player_dice.all_entered_since(id)))
        })?;
        let total = d20 as i32 + bonus;
        move_in_order(state, id, total);
        let message = format!("{id} rolled {total}{}", disposition_note(new, sources));
        events.push(EngineEvent { total: Some(total), player_dice: marked, ..event("initiative", message, id, id) });
    }
    if !events.is_empty() {
        state.active_turn = state.initiative_order.first().cloned();
    }
    Ok(events)
}

fn move_in_order(state: &mut EncounterState, id: &str, total: i32) {
    let summons: Vec<&str> = state.combatants.iter().filter(|c| c.summon.as_ref().is_some_and(|s| s.summoner == id)).map(|c| c.id.as_str()).collect();
    let (moved, mut order): (Vec<String>, Vec<String>) =
        std::mem::take(&mut state.initiative_order).into_iter().partition(|other| other == id || summons.contains(&other.as_str()));
    for member in &moved {
        state.initiative_rolls.insert(member.clone(), total);
    }
    let at = order.iter().position(|other| state.initiative_rolls[other] < total).unwrap_or(order.len());
    order.splice(at..at, moved);
    state.initiative_order = order;
}
