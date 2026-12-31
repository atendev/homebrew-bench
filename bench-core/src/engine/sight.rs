//! The must-see rule (ADR 0017): whether a creature may use something whose text asks it to see.

use super::rolls::{blind_to_all, counts_as_unconscious, Blind};
use super::*;
use crate::effect::{Cast, ChoiceOption, MultiattackStep, MustSee, TargetSight, Teleport};
use crate::rules_vintage::RulesVintage;
use crate::spell::SpellBook;
use crate::stat_block::AbilityEntry;
use std::collections::VecDeque;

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

/// Why `actor` can't see each of `target_ids` it can't, said once per creature. Naming itself,
/// it only has to be able to see at all.
fn unseen_reasons(state: &EncounterState, actor: &Combatant, target_ids: &[&str]) -> Vec<String> {
    target_ids
        .iter()
        .enumerate()
        .filter(|&(i, id)| !target_ids[..i].contains(id))
        .filter_map(|(_, &id)| {
            if id == actor.id {
                return blind_reason(state, actor);
            }
            state.combatants.iter().find(|c| c.id == id).and_then(|t| unseen_reason(state, actor, t))
        })
        .collect()
}

/// Why `actor` can't use `ability`, running `effects` with `choice` on `target_ids`, for what it
/// can't see.
/// A creature that names itself only has to be able to see at all. An ability that does nothing
/// but sight teleports needs that too, and a Multiattack needs one step it can use. `None` below
/// the `SightTargeting` vintage.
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
    let all_targets: Vec<&str> = target_ids.clone().into_iter().collect();
    let mut need = Need::default();
    need.key(ability.must_see);
    need.walk(block, book, effects, choice, 0);
    if need.targets {
        let reasons = unseen_reasons(state, actor, &all_targets);
        if !reasons.is_empty() {
            return Some(reasons.join("; "));
        }
    }
    blind
        .filter(|_| need.at_all || (need.sight_teleport && !need.anything_else))
        .or_else(|| Steps { state, actor, block, book, choice, target_ids: all_targets }.none_usable(effects))
}

/// The Multiattack half of the rule, from the `SightSteps` vintage: each step is judged alone.
pub(crate) struct Steps<'a> {
    pub(crate) state: &'a EncounterState,
    pub(crate) actor: &'a Combatant,
    pub(crate) block: &'a StatBlock,
    pub(crate) book: &'a SpellBook<'a>,
    pub(crate) choice: Option<&'a str>,
    pub(crate) target_ids: Vec<&'a str>,
}

impl Steps<'_> {
    fn refusal(&self, action_id: &str, cast: Option<&Cast>) -> Option<String> {
        step_refusal(self.state, self.actor, self.block, self.book, action_id, cast, self.choice, self.target_ids.iter().copied())
    }

    fn option(&self, option: &ChoiceOption) -> Option<String> {
        self.refusal(&option.action_id, option.cast.as_ref())
    }

    pub(crate) fn usable(&self, step: &MultiattackStep) -> bool {
        match step {
            MultiattackStep::Action { action_id, cast, .. } => self.refusal(action_id, cast.as_ref()).is_none(),
            MultiattackStep::Choice { options, .. } => options.iter().any(|o| self.option(o).is_none()),
            MultiattackStep::Alternatives { sets } => sets.iter().flatten().any(|s| self.usable(s)),
        }
    }

    /// Whether every step can be used, with picks that avoid what can't.
    pub(crate) fn clear(&self, step: &MultiattackStep) -> bool {
        match step {
            MultiattackStep::Action { .. } => self.usable(step),
            MultiattackStep::Choice { options, pick } => options.iter().filter(|o| self.option(o).is_none()).count() >= (*pick as usize).min(options.len()),
            MultiattackStep::Alternatives { sets } => sets.iter().any(|set| set.iter().all(|s| self.clear(s))),
        }
    }

    fn first_refusal(&self, step: &MultiattackStep) -> Option<String> {
        match step {
            MultiattackStep::Action { action_id, cast, .. } => self.refusal(action_id, cast.as_ref()),
            MultiattackStep::Choice { options, .. } => options.iter().find_map(|o| self.option(o)),
            MultiattackStep::Alternatives { sets } => sets.iter().flatten().find_map(|s| self.first_refusal(s)),
        }
    }

    /// Why the Multiattack in `effects` has no step the actor can use, when it does nothing else.
    fn none_usable(&self, effects: &[Effect]) -> Option<String> {
        if self.state.settings.rules_vintage < RulesVintage::SightSteps {
            return None;
        }
        let steps: Vec<&MultiattackStep> = effects
            .iter()
            .map(|e| match e {
                Effect::Multiattack(multi) => Some(&multi.steps),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect();
        if steps.is_empty() || steps.iter().any(|s| self.usable(s)) {
            return None;
        }
        blind_reason(self.state, self.actor).or_else(|| {
            let unseen = unseen_reasons(self.state, self.actor, &self.target_ids);
            (!unseen.is_empty()).then(|| unseen.join("; "))
        })
    }

    /// Refuses a picked option or set that can't be used while another can, naming it.
    fn refuse_picks(&self, steps: &[MultiattackStep], picks: &mut VecDeque<Vec<usize>>) -> Result<(), String> {
        for step in steps {
            match step {
                MultiattackStep::Action { .. } => {}
                MultiattackStep::Choice { options, pick } => {
                    let chosen = chosen_options(picks, options.len(), *pick);
                    let spare = options.iter().enumerate().any(|(i, o)| !chosen.contains(&i) && self.option(o).is_none());
                    if !spare {
                        continue;
                    }
                    for option in chosen.iter().map(|&i| &options[i]) {
                        if let Some(reason) = self.option(option) {
                            let name = option.cast.as_ref().map_or(option.action_id.as_str(), |c| c.spell_id.as_str());
                            return Err(format!("its {name} step needs sight: {reason}; pick another option"));
                        }
                    }
                }
                MultiattackStep::Alternatives { sets } => {
                    let index = chosen_set(picks);
                    let Some(set) = sets.get(index) else { continue };
                    let others: Vec<&Vec<MultiattackStep>> = sets.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, s)| s).collect();
                    let better = !set.iter().all(|s| self.clear(s)) && others.iter().any(|o| o.iter().all(|s| self.clear(s)))
                        || !set.iter().any(|s| self.usable(s)) && others.iter().any(|o| o.iter().any(|s| self.usable(s)));
                    if better {
                        let reason = set.iter().find_map(|s| self.first_refusal(s)).unwrap_or_default();
                        return Err(format!("its alternative {} needs sight: {reason}; pick another one", index + 1));
                    }
                    self.refuse_picks(set, picks)?;
                }
            }
        }
        Ok(())
    }
}

/// The options a `Choice` step takes: the next picks, or the first `pick` without any.
pub(super) fn chosen_options(picks: &mut VecDeque<Vec<usize>>, options: usize, pick: u32) -> Vec<usize> {
    let pick = (pick as usize).min(options);
    match picks.pop_front() {
        Some(indexes) => indexes.into_iter().filter(|i| *i < options).take(pick).collect(),
        None => (0..pick).collect(),
    }
}

/// The set an `Alternatives` step takes: the next pick, or the first.
pub(super) fn chosen_set(picks: &mut VecDeque<Vec<usize>>) -> usize {
    picks.pop_front().and_then(|v| v.first().copied()).unwrap_or(0)
}

/// Why `actor` can't use one Multiattack slot on `target_ids`: the action it names, with the spell
/// it casts. `None` below the `SightSteps` vintage.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_refusal<'t>(
    state: &EncounterState,
    actor: &Combatant,
    block: &StatBlock,
    book: &SpellBook,
    action_id: &str,
    cast: Option<&Cast>,
    choice: Option<&str>,
    target_ids: impl IntoIterator<Item = &'t str> + Clone,
) -> Option<String> {
    if state.settings.rules_vintage < RulesVintage::SightSteps {
        return None;
    }
    let action = block.actions.iter().find(|a| a.id == action_id)?;
    let cast_effects = cast.map(|c| [Effect::Cast(c.clone())]);
    let effects = cast_effects.as_ref().map_or(action.effects.as_slice(), |e| e.as_slice());
    sight_refusal(state, actor, block, book, action, effects, choice, target_ids)
}

/// Who one use of a slot runs on: every target, or those left once sight was lost midway.
pub(super) enum StepSight {
    Seen(Vec<String>),
    Lost { kept: Vec<String>, dropped: Vec<String> },
    Skipped(String),
}

pub(super) fn step_sight(state: &EncounterState, actor_index: usize, action_id: &str, cast: Option<&Cast>, target_ids: &[String]) -> Result<StepSight, EngineError> {
    let actor = &state.combatants[actor_index];
    let block = stat_block(state, actor)?;
    let book = book_of(state)?;
    let refusal = |ids: &[String]| step_refusal(state, actor, block, &book, action_id, cast, state.choice.as_deref(), ids.iter().map(String::as_str));
    let Some(reason) = refusal(target_ids) else { return Ok(StepSight::Seen(target_ids.to_vec())) };
    let (kept, dropped): (Vec<String>, Vec<String>) = target_ids.iter().cloned().partition(|id| refusal(std::slice::from_ref(id)).is_none());
    if kept.is_empty() || dropped.iter().any(|id| state.unseen_at_start.contains(id)) {
        return Ok(StepSight::Skipped(reason));
    }
    Ok(StepSight::Lost { kept, dropped })
}

/// The targets `actor` can't see as its action begins.
pub(super) fn unseen_targets(state: &EncounterState, actor_index: usize, target_ids: &[String]) -> Vec<String> {
    let actor = &state.combatants[actor_index];
    let unseen = |id: &&String| state.combatants.iter().find(|c| c.id == **id).is_some_and(|t| t.id != actor.id && unseen_reason(state, actor, t).is_some());
    target_ids.iter().filter(unseen).cloned().collect()
}

/// Whether a reaction window leaves `ability` out: its user can't see what it needs, the target
/// being the creature that triggered it (ADR 0019).
pub(super) fn reaction_unseen(state: &EncounterState, reactor: &Combatant, block: &StatBlock, ability: &AbilityEntry, source_id: &str) -> bool {
    state.settings.rules_vintage >= RulesVintage::SightSteps
        && book_of(state).is_ok_and(|book| sight_refusal(state, reactor, block, &book, ability, &ability.effects, None, [source_id]).is_some())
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
    let book = book_of(state)?;
    if let Some(reason) = sight_refusal(state, actor, block, &book, ability, effects, choice, targets.clone()) {
        return Err(EngineError::Illegal(format!("{} needs sight: {reason}", ability.id)));
    }
    if state.settings.rules_vintage < RulesVintage::SightSteps {
        return Ok(());
    }
    let steps = Steps { state, actor, block, book: &book, choice, target_ids: targets.collect() };
    let mut picks = state.player_dice.picks.clone();
    for effect in effects {
        if let Effect::Multiattack(multi) = effect {
            steps.refuse_picks(&multi.steps, &mut picks).map_err(|why| EngineError::Illegal(format!("{}: {why}", ability.id)))?;
        }
    }
    Ok(())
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
