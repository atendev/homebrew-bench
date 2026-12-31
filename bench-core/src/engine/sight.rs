//! The must-see rule (ADR 0017): whether a creature may use something whose text asks it to see.

use super::rolls::{blind_to_all, counts_as_unconscious, Blind};
use super::*;
use crate::effect::{MustSee, TargetSight, Teleport};
use crate::rules_vintage::RulesVintage;
use crate::spell::SpellBook;
use crate::stat_block::AbilityEntry;

#[derive(Default)]
struct Need {
    targets: bool,
    at_all: bool,
    sight_teleport: bool,
    anything_else: bool,
}

impl Need {
    fn key(&mut self, key: Option<MustSee>) {
        self.targets |= key == Some(MustSee::Target);
        self.at_all |= key == Some(MustSee::Point);
    }

    /// `choice` is the option a `choose_one` inside a cast spell or a used action was named.
    fn walk(&mut self, block: &StatBlock, book: &SpellBook, effects: &[Effect], choice: Option<&str>, depth: u8) {
        let spliced = choice.map(|id| crate::effect::splice(effects, id));
        for effect in spliced.as_deref().unwrap_or(effects) {
            match effect {
                Effect::Cast(cast) if depth < 4 => match book.get(&cast.spell_id) {
                    Some(spell) => {
                        self.key(spell.must_see);
                        // A delayed effect is something the teleport rides with.
                        self.anything_else |= !spell.delayed.is_empty();
                        self.walk(block, book, &spell.effects, choice, depth + 1);
                    }
                    None => self.anything_else = true,
                },
                Effect::UseAction(u) if depth < 4 => match block.actions.iter().find(|a| a.id == u.action_id) {
                    Some(action) => {
                        self.key(action.must_see);
                        self.walk(block, book, &action.effects, choice, depth + 1);
                    }
                    None => self.anything_else = true,
                },
                Effect::Teleport(t) if t.needs_sight => self.sight_teleport = true,
                _ => self.anything_else = true,
            }
        }
    }
}

fn blind_reason(state: &EncounterState, actor: &Combatant) -> Option<String> {
    Some(match blind_to_all(state, actor)? {
        Blind::Blinded => format!("{} is blinded and cannot see", actor.id),
        Blind::Darkness => format!("{} cannot see in darkness", actor.id),
    })
}

/// Why `actor` can't use `ability`, running `effects` with `choice` on `target_ids`, for what it
/// can't see.
/// A creature that names itself only has to be able to see at all. An ability that does nothing
/// but sight teleports needs that too. `None` below the `SightTargeting` vintage.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sight_refusal<'t>(
    state: &EncounterState,
    actor: &Combatant,
    block: &StatBlock,
    book: &SpellBook,
    ability: &AbilityEntry,
    effects: &[Effect],
    choice: Option<&str>,
    target_ids: impl IntoIterator<Item = &'t str> + Clone,
) -> Option<String> {
    if state.settings.rules_vintage < RulesVintage::SightTargeting {
        return None;
    }
    let find = |id: &str| state.combatants.iter().find(|c| c.id == id);
    // Nothing below can refuse without one of these, so the abilities aren't walked.
    let blind = blind_reason(state, actor);
    if blind.is_none() && !target_ids.clone().into_iter().any(|id| find(id).is_some_and(|c| c.conditions.iter().any(|x| x.condition == Condition::Invisible))) {
        return None;
    }
    let mut need = Need::default();
    need.key(ability.must_see);
    need.walk(block, book, effects, choice, 0);
    if need.targets {
        let mut named: Vec<&str> = Vec::new();
        let mut reasons: Vec<String> = Vec::new();
        for id in target_ids {
            if named.contains(&id) {
                continue;
            }
            named.push(id);
            let reason = if id == actor.id { blind.clone() } else { find(id).and_then(|t| unseen_reason(state, actor, t)) };
            reasons.extend(reason);
        }
        if !reasons.is_empty() {
            return Some(reasons.join("; "));
        }
    }
    blind.filter(|_| need.at_all || (need.sight_teleport && !need.anything_else))
}

/// Refuses an ability its user can't see to use, before anything is spent.
pub(super) fn refuse_unseen(
    state: &EncounterState,
    actor_index: usize,
    ability: &AbilityEntry,
    effects: &[Effect],
    choice: Option<&str>,
    target_ids: &[String],
) -> Result<(), EngineError> {
    let actor = &state.combatants[actor_index];
    let block = stat_block(state, actor)?;
    let targets = target_ids.iter().map(String::as_str);
    match sight_refusal(state, actor, block, &book_of(state)?, ability, effects, choice, targets) {
        Some(reason) => Err(EngineError::Illegal(format!("{} needs sight: {reason}", ability.id))),
        None => Ok(()),
    }
}

/// Why `actor` can't make `teleport`: it needs sight and the actor can't see at all.
pub(crate) fn teleport_blocked(state: &EncounterState, actor: &Combatant, teleport: &Teleport) -> Option<String> {
    let read = teleport.needs_sight && state.settings.rules_vintage >= RulesVintage::SightTargeting;
    read.then(|| blind_reason(state, actor)).flatten()
}

/// Why `target` can't see what `sight` asks of it, for a save that comes from `user` (ADR 0017).
/// An Unconscious creature sees nothing, and a creature in its own save only has to see at all.
pub(crate) fn target_blind_reason(state: &EncounterState, target: &Combatant, user: &str, sight: TargetSight) -> Option<String> {
    if counts_as_unconscious(target) {
        return Some(format!("{} is unconscious and cannot see", target.id));
    }
    if sight == TargetSight::Effect || target.id == user {
        return blind_reason(state, target);
    }
    match state.combatants.iter().find(|c| c.id == user) {
        Some(user) => unseen_reason(state, target, user),
        None => Some(format!("{} cannot see {user}, who has left the fight", target.id)),
    }
}
