//! How many target ids a cast takes, and which creatures its type limit rules out. Shared by `bench action`, the cast card and the policy.

use super::*;
use crate::rules_vintage::RulesVintage;
use crate::spell::DelayedEffect;
use crate::stat_block::AbilityEntry;
use crate::effect::ZoneOrigin;

/// How many target ids a cast takes on `bench action`; `max` is `None` when any number past `min` is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TargetCount {
    pub min: u32,
    pub max: Option<u32>,
}

impl TargetCount {
    /// A capped spell takes 1 to its cap. Otherwise it is read from the effects: an attack or an area with a `target_count` resolves
    /// against the first that many ids, any other effect on targets against every id, temporary HP
    /// with no target lands on the caster, and an effect on the caster alone takes none.
    pub fn of(cast: &ResolvedCast) -> Self {
        if let Some(max) = cast.target_cap {
            return Self { min: 1, max: Some(max) };
        }
        let (mut needs, mut open, mut cap) = (false, false, 0);
        let options = cast.effects.iter().flat_map(|e| match e {
            Effect::ChooseOne(c) => c.options.iter().flat_map(|o| &o.effects).collect(),
            e => vec![e],
        });
        for effect in options {
            match effect {
                Effect::Attack(a) => {
                    needs = true;
                    cap = cap.max(a.target_count.max(1));
                }
                Effect::Area(a) => {
                    needs = true;
                    match a.target_count {
                        Some(n) => cap = cap.max(n.max(1)),
                        None => open = true,
                    }
                }
                Effect::Zone(z) if z.origin == ZoneOrigin::TargetPoint => {
                    needs = true;
                    open = true;
                }
                Effect::SavingThrow(_) | Effect::Damage(_) | Effect::Condition(_) | Effect::Heal(_) | Effect::ForcedMove(_) | Effect::CounterSpell(_) | Effect::HitPointBands(_) => {
                    needs = true;
                    open = true;
                }
                Effect::TimedModifier(m) if m.bearer.is_target() && !matches!(m.duration, Duration::TriggeringAttack) => {
                    needs = true;
                    open = true;
                }
                Effect::Teleport(t) if !t.subject.is_actor() => {
                    needs = true;
                    open = true;
                }
                Effect::TempHp(_) | Effect::MoveThenAttack(_) | Effect::Multiattack(_) | Effect::UseAction(_) | Effect::Cast(_) => open = true,
                _ => {}
            }
        }
        Self { min: u32::from(needs), max: (!open).then_some(cap) }
    }

    /// The count for a cast: from its effects, or from its delayed effects when the effects
    /// themselves take no target, since a delayed effect needs a creature to bear it.
    pub fn for_cast(cast: &ResolvedCast, delayed: &[DelayedEffect]) -> Self {
        let count = Self::of(cast);
        if count.max != Some(0) || delayed.is_empty() {
            return count;
        }
        Self::of(&ResolvedCast { effects: delayed.iter().map(|d| d.effect.clone()).collect(), target_cap: None })
    }

    pub fn accepts(&self, given: usize) -> bool {
        given >= self.min as usize && self.max.map_or(true, |max| given <= max as usize)
    }
}

impl std::fmt::Display for TargetCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.min, self.max) {
            (_, Some(0)) => write!(f, "takes no target ids"),
            (_, Some(1)) => write!(f, "takes 1 target id"),
            (min, Some(max)) => write!(f, "takes {min} to {max} target ids"),
            (min, None) => write!(f, "takes {min} or more target ids"),
        }
    }
}

/// The refusal `bench action` gives when its target ids don't fit a spell the action casts. The
/// count comes from [`TargetCount::of`] over [`cast_effects`], as on the cast card. Anything
/// else wrong with the action is left for the engine to report.
pub fn check_action_targets(state: &EncounterState, actor_id: &str, action_id: &str, slot: Option<u8>, target_ids: &[String]) -> Result<(), String> {
    let Some(actor) = state.combatants.iter().find(|c| c.id == actor_id) else { return Ok(()) };
    let Some(block) = block_of(state, actor) else { return Ok(()) };
    if slot.is_some() && block.class.is_none() {
        return Ok(());
    }
    let Some(action) = sections(block).find(|a| a.id == action_id) else { return Ok(()) };
    check_target_requirement(state, actor_id, action, target_ids)?;
    let given = target_ids.len();
    let Ok(book) = state.spell_book() else { return Ok(()) };
    for effect in &action.effects {
        let Effect::Cast(cast) = effect else { continue };
        let Some(spell) = book.get(&cast.spell_id) else { continue };
        let mut cast = cast.clone();
        if spell.level > 0 && slot.is_some() {
            cast.slot_level = slot;
        }
        let Ok(level) = cast_level(spell, &cast) else { continue };
        let Ok(resolved) = cast_effects(spell, level, Some(block)) else { continue };
        let delayed = match state.settings.rules_vintage >= RulesVintage::DelayedEffects {
            true => cast_delayed(spell, level, Some(block)).unwrap_or_default(),
            false => Vec::new(),
        };
        let count = TargetCount::for_cast(&resolved, &delayed);
        if !count.accepts(given) {
            return Err(format!("{action_id} casts {} at level {level}, which {count}; {given} given", spell.id));
        }
    }
    Ok(())
}

/// The refusal `bench action` and a direct legendary action give when every effect of the actor's
/// own ability is a save that needs a condition and no named target has it. Sight and range are not
/// checked, as for other actions.
pub fn check_target_requirement(state: &EncounterState, actor_id: &str, ability: &AbilityEntry, target_ids: &[String]) -> Result<(), String> {
    let requirements: Option<Vec<_>> = ability.effects.iter().map(|e| match e {
        Effect::SavingThrow(save) => save.target_has.as_ref(),
        _ => None,
    }).collect();
    let Some(requirements) = requirements.filter(|r| !r.is_empty()) else { return Ok(()) };
    let targets: Vec<&Combatant> = target_ids.iter().filter_map(|id| state.combatants.iter().find(|c| c.id == *id)).collect();
    if targets.len() < target_ids.len() || targets.is_empty() || targets.iter().any(|t| requirements.iter().any(|r| meets_requirement(t, actor_id, r))) {
        return Ok(());
    }
    let mut needed: Vec<String> = requirements
        .iter()
        .map(|r| format!("{}{}", r.conditions(), if r.from_actor { format!(" because of {actor_id}") } else { String::new() }))
        .collect();
    needed.dedup();
    Err(format!(
        "{} needs a target that is {}, and {} is not; `bench override` can record the condition",
        ability.id,
        needed.join(", or "),
        target_ids.join(", ")
    ))
}

/// [`check_target_requirement`] for each legendary action an end-turn declares.
pub fn check_legendary_targets(state: &EncounterState, uses: &[LegendaryUse]) -> Result<(), String> {
    for u in uses {
        let holder = state.combatants.iter().find(|c| c.id == u.holder_id);
        let action = holder.and_then(|c| block_of(state, c)).and_then(|b| b.legendary_actions.iter().find(|a| a.id == u.action_id));
        if let Some(action) = action {
            check_target_requirement(state, &u.holder_id, action, &u.target_ids)?;
        }
    }
    Ok(())
}

/// Whether a creature-type limit rules a creature of `creature_type` out of `effects`: there are
/// effects, and every one is a saving throw whose `creature_type_gate` leaves the type out, so the
/// engine skips the cast on it. Any other effect still reaches the creature.
pub fn rules_out(effects: &[Effect], creature_type: &str) -> bool {
    !effects.is_empty() && effects.iter().all(|e| matches!(e, Effect::SavingThrow(save) if !save.reaches(creature_type)))
}

pub(crate) fn block_of<'a>(state: &'a EncounterState, c: &Combatant) -> Option<&'a StatBlock> {
    state.stat_blocks.iter().find(|s| s.id == c.stat_block_id).map(|s| &s.stat_block)
}

pub(crate) fn sections(block: &StatBlock) -> impl Iterator<Item = &AbilityEntry> {
    block.actions.iter().chain(&block.bonus_actions).chain(&block.reactions)
}
