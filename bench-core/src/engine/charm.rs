//! A Charmed creature can't attack its charmer or aim a harmful effect at it (ADR 0017).

use super::*;
use crate::effect::{Effect, MultiattackStep, RiderFrom};
use crate::rules_vintage::RulesVintage;

/// From the `CharmerBan` rules vintage, the creatures `bearer` may not harm: every recorded source
/// of its Charmed conditions. None for a bearer that can't act, so nothing is planned around it.
pub(crate) fn charmers<'a>(state: &EncounterState, bearer: &'a Combatant) -> Vec<&'a str> {
    if state.settings.rules_vintage < RulesVintage::CharmerBan || !can_act(bearer) {
        return Vec::new();
    }
    bearer.conditions.iter().filter(|c| c.condition == Condition::Charmed).filter_map(|c| c.source.as_deref()).collect()
}

/// Whether `actor_id` may not harm `target_id`.
pub(crate) fn bars(state: &EncounterState, actor_id: &str, target_id: &str) -> bool {
    state.combatants.iter().find(|c| c.id == actor_id).is_some_and(|a| charmers(state, a).contains(&target_id))
}

/// One use of an ability, followed down to the targets its harmful parts reach.
struct Use<'a> {
    block: &'a StatBlock,
    book: &'a SpellBook<'a>,
    vintage: RulesVintage,
    picked: Option<&'a str>,
    picks: std::collections::VecDeque<Vec<usize>>,
    /// Called with the targets a harmful effect reaches, and whether an area or a zone holds it.
    harm: &'a mut dyn FnMut(&[String], bool),
}

impl Use<'_> {
    fn effects(&mut self, effects: &[Effect], targets: &[String], area: bool) {
        for effect in effects {
            self.effect(effect, targets, area);
        }
    }

    // No wildcard arm: a new effect has to say whether it harms.
    fn effect(&mut self, effect: &Effect, targets: &[String], area: bool) {
        let first = |n: u32| &targets[..targets.len().min(n.max(1) as usize)];
        match effect {
            Effect::Attack(a) => (self.harm)(first(a.target_count), area),
            Effect::SavingThrow(_)
            | Effect::Damage(_)
            | Effect::Grapple(_)
            | Effect::CounterSpell(_)
            | Effect::BreakConcentration
            | Effect::ForcedMove(_)
            | Effect::HitPointBands(_)
            | Effect::Dies
            | Effect::Vanishes(_)
            | Effect::DropToZero
            | Effect::ForcedDodge => (self.harm)(targets, area),
            Effect::Condition(c) => {
                if c.condition != Condition::Invisible {
                    (self.harm)(targets, area);
                }
            }
            // Any other modifier that lands without a save is the agent's call.
            Effect::TimedModifier(m) => {
                if m.bearer.is_target() && matches!(m.target, ModifierTarget::ExtraDamage { from: RiderFrom::Source, .. }) {
                    (self.harm)(targets, area);
                }
            }
            Effect::Area(a) => self.effect(&a.effect, a.target_count.map_or(targets, first), true),
            Effect::Zone(z) => self.effect(&z.effect, targets, true),
            Effect::ChooseOne(c) => {
                let picked = self.picked;
                for option in c.options.iter().filter(|o| picked.map_or(true, |id| o.id == id)) {
                    self.effects(&option.effects, targets, area);
                }
            }
            Effect::Multiattack(m) => self.steps(&m.steps, targets),
            Effect::MoveThenAttack(m) => self.action(&m.attack_id, targets),
            Effect::UseAction(u) => self.action(&u.action_id, targets),
            Effect::Cast(cast) => self.cast(cast, targets),
            Effect::RollModifier(_)
            | Effect::Heal(_)
            | Effect::TempHp(_)
            | Effect::Teleport(_)
            | Effect::NoProvoke
            | Effect::SeeInvisible
            | Effect::MagicResistance(_)
            | Effect::LegendaryResistance(_)
            | Effect::Disengage
            | Effect::Summon(_) => {}
        }
    }

    fn action(&mut self, action_id: &str, targets: &[String]) {
        let block = self.block;
        if let Some(action) = block.actions.iter().find(|a| a.id == action_id) {
            self.effects(&action.effects, targets, false);
        }
    }

    fn cast(&mut self, cast: &crate::effect::Cast, targets: &[String]) {
        let (book, block) = (self.book, self.block);
        let Some(spell) = book.get(&cast.spell_id) else { return };
        let Ok(level) = cast_level(spell, cast) else { return };
        if let Ok(resolved) = cast_effects(self.vintage, spell, level, Some(block)) {
            self.effects(&resolved.effects, targets, false);
        }
        if self.vintage >= RulesVintage::DelayedEffects {
            for delayed in cast_delayed(self.vintage, spell, level, Some(block)).unwrap_or_default() {
                self.effect(&delayed.effect, targets, false);
            }
        }
    }

    /// The steps the engine will run, with the picks it will take them with.
    fn steps(&mut self, steps: &[MultiattackStep], targets: &[String]) {
        for step in steps {
            match step {
                MultiattackStep::Action { action_id, cast, .. } => self.slot(action_id, cast.as_ref(), targets),
                MultiattackStep::Choice { options, pick } => {
                    let pick = (*pick).min(options.len() as u32) as usize;
                    let chosen = self.picks.pop_front().unwrap_or_else(|| (0..pick).collect());
                    for option in chosen.into_iter().take(pick).filter_map(|i| options.get(i)) {
                        self.slot(&option.action_id, option.cast.as_ref(), targets);
                    }
                }
                MultiattackStep::Alternatives { sets } => {
                    let index = self.picks.pop_front().and_then(|v| v.first().copied()).unwrap_or(0);
                    if let Some(set) = sets.get(index) {
                        self.steps(set, targets);
                    }
                }
            }
        }
    }

    fn slot(&mut self, action_id: &str, cast: Option<&crate::effect::Cast>, targets: &[String]) {
        match cast {
            Some(cast) => self.cast(cast, targets),
            None => self.action(action_id, targets),
        }
    }
}

/// Whether any part of `effects` is one a Charmed creature may not aim at its charmer.
pub(crate) fn harms(vintage: RulesVintage, block: &StatBlock, book: &SpellBook, effects: &[Effect]) -> bool {
    let mut harmful = false;
    Use { block, book, vintage, picked: None, picks: Default::default(), harm: &mut |_, _| harmful = true }.effects(effects, &[], false);
    harmful
}

/// The charmers of `actor_id` that a new aura with `effect` must leave alone, since the aura
/// follows its bearer and so can't be placed clear of them.
pub(crate) fn spared_by(state: &EncounterState, actor_id: &str, effect: &Effect) -> Result<Vec<String>, EngineError> {
    let actor = &state.combatants[index_of(state, actor_id)?];
    let charmers = charmers(state, actor);
    if charmers.is_empty() || !harms(state.settings.rules_vintage, stat_block(state, actor)?, &book_of(state)?, std::slice::from_ref(effect)) {
        return Ok(Vec::new());
    }
    Ok(charmers.into_iter().map(String::from).collect())
}

/// Refuses a use whose harmful part reaches a charmer of the actor, before anything is rolled or
/// spent. Otherwise returns the note for a harmful use while a Charmed instance names no source.
pub(super) fn refusal(
    state: &EncounterState,
    actor_index: usize,
    effects: &[Effect],
    picked: Option<&str>,
    target_ids: &[String],
) -> Result<Option<EngineEvent>, EngineError> {
    let actor = &state.combatants[actor_index];
    let charmers = charmers(state, actor);
    let unsourced = state.settings.rules_vintage >= RulesVintage::CharmerBan
        && can_act(actor)
        && actor.conditions.iter().any(|c| c.condition == Condition::Charmed && c.source.is_none());
    if charmers.is_empty() && !unsourced {
        return Ok(None);
    }
    let block = stat_block(state, actor)?;
    let book = book_of(state)?;
    let (mut harmful, mut barred) = (false, None);
    let mut harm = |reached: &[String], area: bool| {
        harmful = true;
        if barred.is_none() {
            barred = reached.iter().find(|id| charmers.contains(&id.as_str())).map(|id| (id.clone(), area));
        }
    };
    let picks = state.player_dice.picks.clone();
    Use { block, book: &book, vintage: state.settings.rules_vintage, picked, picks, harm: &mut harm }.effects(effects, target_ids, false);
    if let Some((charmer, area)) = barred {
        let area = if area { "; leave the charmer out only if the area can be placed clear of it; otherwise choose another action" } else { "" };
        return Err(EngineError::Illegal(format!(
            "{} is Charmed by {charmer} and can't attack it or target it with a harmful effect; drop {charmer} from the targets, or set it against the rule with bench override{area}",
            actor.id
        )));
    }
    Ok((unsourced && harmful).then(|| {
        event("assumption", format!("ASSUMPTION {} is Charmed with no source recorded, so no target is barred", actor.id), &actor.id, &actor.id)
    }))
}

/// The event for a part of a use skipped because its target charmed the actor partway through.
pub(super) fn skipped(actor_id: &str, charmer: &str) -> EngineEvent {
    event("no_effect", format!("{actor_id} is Charmed by {charmer}, so its attack on it is skipped"), actor_id, charmer)
}
