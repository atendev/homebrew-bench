//! Feature hooks for actions, casts, hits and damage. Each list is fixed and runs in the order the
//! engine's generic paths used to run the same steps inline (ticket 068); a feature is named here and
//! in its own module, nowhere in the generic functions.

use super::*;

/// What a cast hands each effect hook.
pub(super) struct CastCtx<'a> {
    pub actor_id: &'a str,
    pub spell: &'a crate::spell::SpellEffect,
    pub level: u8,
    pub cast: u32,
    pub target_ids: &'a [String],
}

impl<'a> CastCtx<'a> {
    pub(super) fn new(state: &EncounterState, actor_id: &'a str, spell: &'a crate::spell::SpellEffect, level: u8, target_ids: &'a [String]) -> Self {
        CastCtx { actor_id, spell, level, cast: zone::next_cast(state), target_ids }
    }
}

/// What a hit that lands hands each hit hook.
pub(super) struct HitCtx<'a> {
    pub actor: &'a Combatant,
    pub target: &'a Combatant,
    pub target_index: usize,
    pub attack: &'a Attack,
    pub natural: u32,
    pub total: i32,
    pub base_ac: i32,
    pub ac: i32,
    pub critical: bool,
}

/// What a hit point loss hands each damage hook.
pub(super) struct DamageCtx<'a> {
    pub i: usize,
    pub target_id: &'a str,
    /// The damage taken, temporary Hit Points included.
    pub amount: i32,
    /// What temporary Hit Points did not soak.
    pub remaining: i32,
    pub drops: bool,
    pub source_id: Option<&'a str>,
}

type InterceptHook = fn(&mut EncounterState, &str, &str, &[String], bool) -> Result<Option<Vec<EngineEvent>>, EngineError>;
type GrantHook = fn(&EncounterState, &str, &str) -> Option<(crate::stat_block::AbilityEntry, action::ActionSection)>;
type GrantCheckHook = fn(&EncounterState, usize, &str, &str, &[String]) -> Result<Option<String>, EngineError>;
type BeginHook = fn(&str, &Option<String>, &mut Vec<EngineEvent>);
type CommittedHook = fn(&mut EncounterState, usize, &crate::spell::SpellEffect, u8);
type CastEffectHook = fn(&mut EncounterState, &mut Stream, &CastCtx, Effect, &mut Vec<EngineEvent>) -> Result<Option<Effect>, EngineError>;
type HitHook = fn(&mut EncounterState, &mut Stream, &HitCtx, &mut bool, &mut Vec<EngineEvent>) -> Result<(), EngineError>;
type DamageHook = fn(&mut EncounterState, &mut Stream, &DamageCtx, &mut Vec<EngineEvent>) -> Result<bool, EngineError>;
type BrokenHook = fn(&mut EncounterState, usize);
type DiesHook = fn(&mut EncounterState, &mut Stream, usize, &str, &mut Vec<EngineEvent>) -> Result<bool, EngineError>;
type PreCastHook = fn(&mut EncounterState, usize);

/// Actions a feature answers whole before the stat block is read.
const INTERCEPT_ACTION: [InterceptHook; 1] = [summoned::summon_action];
/// Actions a feature grants that no stat block lists.
const GRANTED_ACTION: [GrantHook; 1] = [repeat::granted_action];
/// Refusals a granted action meets, and the spell it casts.
const ON_GRANTED_ACTION: [GrantCheckHook; 1] = [repeat::on_granted_action];
/// Log lines a granted action opens with.
const ON_ACTION_BEGIN: [BeginHook; 1] = [repeat::on_action_begin];
/// A cast has been paid for and its concentration begun.
const ON_CAST_COMMITTED: [CommittedHook; 1] = [repeat::on_cast_committed];
/// Each effect of a cast, before it resolves: a hook may consume it or hand back a changed one.
const ON_CAST_EFFECT: [CastEffectHook; 2] = [zone::on_cast_effect, summoned::on_cast_effect];
/// A hit has been rolled and may be taken back.
const ON_HIT: [HitHook; 1] = [reaction::reconsider_hit];
/// Hit points were lost. A hook that returns true has finished the target.
const ON_DAMAGE: [DamageHook; 3] = [concentration::on_damage, repeat_save::roll_on_damage, summoned::on_damage];
/// A combatant's concentration is breaking.
const ON_CONCENTRATION_BROKEN: [BrokenHook; 1] = [repeat::on_concentration_broken];
/// A combatant has been set to 0 hit points by a `dies` effect. A hook that returns true has finished the target.
const ON_DIES_OUTRIGHT: [DiesHook; 1] = [summoned::on_dies_outright];
/// A pre-fight cast has been committed.
const ON_PRE_CAST: [PreCastHook; 2] = [repeat::on_pre_cast, zone::on_pre_cast];

pub(super) fn intercept_action(state: &mut EncounterState, actor_id: &str, action_id: &str, target_ids: &[String], extra: bool) -> Result<Option<Vec<EngineEvent>>, EngineError> {
    for hook in INTERCEPT_ACTION {
        if let Some(events) = hook(state, actor_id, action_id, target_ids, extra)? {
            return Ok(Some(events));
        }
    }
    Ok(None)
}

pub(super) fn granted_action(state: &EncounterState, actor_id: &str, action_id: &str) -> Option<(crate::stat_block::AbilityEntry, action::ActionSection)> {
    GRANTED_ACTION.iter().find_map(|hook| hook(state, actor_id, action_id))
}

pub(super) fn on_granted_action(state: &EncounterState, actor_index: usize, actor_id: &str, action_id: &str, target_ids: &[String]) -> Result<Option<String>, EngineError> {
    for hook in ON_GRANTED_ACTION {
        if let Some(spell_id) = hook(state, actor_index, actor_id, action_id, target_ids)? {
            return Ok(Some(spell_id));
        }
    }
    Ok(None)
}

pub(super) fn on_action_begin(actor_id: &str, casting: &Option<String>, events: &mut Vec<EngineEvent>) {
    for hook in ON_ACTION_BEGIN {
        hook(actor_id, casting, events);
    }
}

pub(super) fn on_cast_committed(state: &mut EncounterState, actor_index: usize, spell: &crate::spell::SpellEffect, level: u8) {
    for hook in ON_CAST_COMMITTED {
        hook(state, actor_index, spell, level);
    }
}

/// Runs the effect through every hook; `None` means a hook consumed it.
pub(super) fn on_cast_effect(state: &mut EncounterState, stream: &mut Stream, ctx: &CastCtx, effect: Effect, events: &mut Vec<EngineEvent>) -> Result<Option<Effect>, EngineError> {
    let mut effect = effect;
    for hook in ON_CAST_EFFECT {
        match hook(state, stream, ctx, effect, events)? {
            Some(next) => effect = next,
            None => return Ok(None),
        }
    }
    Ok(Some(effect))
}

pub(super) fn on_hit(state: &mut EncounterState, stream: &mut Stream, ctx: &HitCtx, hit: &mut bool, events: &mut Vec<EngineEvent>) -> Result<(), EngineError> {
    for hook in ON_HIT {
        hook(state, stream, ctx, hit, events)?;
    }
    Ok(())
}

/// True when a hook has finished the target and the generic path stops.
pub(super) fn on_damage(state: &mut EncounterState, stream: &mut Stream, ctx: &DamageCtx, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    for hook in ON_DAMAGE {
        if hook(state, stream, ctx, events)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn on_concentration_broken(state: &mut EncounterState, i: usize) {
    for hook in ON_CONCENTRATION_BROKEN {
        hook(state, i);
    }
}

/// True when a hook has finished the target and the generic path stops.
pub(super) fn on_dies_outright(state: &mut EncounterState, stream: &mut Stream, i: usize, target_id: &str, events: &mut Vec<EngineEvent>) -> Result<bool, EngineError> {
    for hook in ON_DIES_OUTRIGHT {
        if hook(state, stream, i, target_id, events)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn on_pre_cast(state: &mut EncounterState, i: usize) {
    for hook in ON_PRE_CAST {
        hook(state, i);
    }
}
