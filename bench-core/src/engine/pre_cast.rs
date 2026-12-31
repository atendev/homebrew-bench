//! The rules of a pre-cast (ADR 0024): the declaration, its start and the effects a pre-cast carries. Choosing the cast and its targets for a batch is the policy's, in `pre_cast.rs`.

use super::*;
use crate::rules_vintage::RulesVintage;
use crate::effect::{Cast, TimedModifier, ZoneOrigin};
use crate::spell::{CastingTime, SpellEffect};

/// Whether a pre-cast of `spell` at `level` leaves anything on the caster's side at round 1.
/// A heal does not count. An entry whose effects cannot be scaled to `level` reads as lasting,
/// so the cast raises the real error.
pub fn lasts(vintage: RulesVintage, spell: &SpellEffect, level: u8) -> bool {
    let Ok(cast) = cast_effects(vintage, spell, level, None) else { return true };
    if drops_a_summon(vintage, &cast.effects) {
        return true;
    }
    let clause = spell.is_homebrew() && (!spell.agent_clauses.is_empty() || (spell.upcast_clause.is_some() && level > spell.level));
    clause || carried(vintage, cast.effects).iter().any(|e| !matches!(inner(e), Effect::Heal(_)))
}

/// One `bench start --pre-cast` declaration, written `<caster>:<spell>[@<slot>][:<target>,...]`.
/// Either side declares one this way (ADR 0022).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Declaration {
    /// Combatant id of the caster.
    pub caster: String,
    pub spell_id: String,
    /// `None` casts at the spell's own level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot_level: Option<u8>,
    /// Combatant ids on the caster's side; empty only for a spell that affects its caster alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
}

impl std::str::FromStr for Declaration {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let usage = || format!("`{s}` is not a pre-cast: write <caster>:<spell>[@<slot>][:<target>,<target>]");
        let mut parts = s.split(':');
        let (Some(caster), Some(spell), targets, None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
            return Err(usage());
        };
        let (spell_id, slot_level) = match spell.split_once('@') {
            Some((id, slot)) => (id, Some(slot.parse::<u8>().map_err(|_| usage())?)),
            None => (spell, None),
        };
        let targets: Vec<String> = targets.map(|t| t.split(',').map(str::to_string).collect()).unwrap_or_default();
        if caster.is_empty() || spell_id.is_empty() || targets.iter().any(String::is_empty) {
            return Err(usage());
        }
        Ok(Self { caster: caster.into(), spell_id: spell_id.into(), slot_level, targets })
    }
}

/// Casts each declaration in order once initiative is rolled, then gives the first in the order the
/// turn start a pre-cast needs. Does nothing with no declarations.
pub(crate) fn at_start(state: &mut EncounterState, declarations: &[Declaration], surprised: &[String]) -> Result<Vec<EngineEvent>, EngineError> {
    let before = initiative_dispositions(state, surprised);
    let mut events = Vec::new();
    for d in declarations {
        events.extend(declared(state, d)?);
    }
    if !declarations.is_empty() {
        events.extend(reroll_initiative(state, &before, surprised)?);
        events.extend(open_first_turn(state)?);
    }
    Ok(events)
}

fn declared(state: &mut EncounterState, d: &Declaration) -> Result<Vec<EngineEvent>, EngineError> {
    let Declaration { caster, spell_id, slot_level, targets } = d;
    let refuse = |why: String| EngineError::Invalid(format!("--pre-cast {caster}:{spell_id}: {why}"));
    let (spell, level, resolved) = ready(state, caster, spell_id, *slot_level)?;
    if spell.casting_time != CastingTime::Long {
        return Err(refuse(format!("only a long spell is pre-cast, and its casting time is {}; cast it in the fight", spell.casting_time.as_str())));
    }
    if spell.is_homebrew() && level > spell.level && !spell.has_upcast_rule() {
        return Err(refuse(format!("the entry has no upcast rule, so a level {level} slot does nothing more than a level {} slot", spell.level)));
    }
    let find = |id: &str| state.combatants.iter().find(|c| c.id == id);
    let own = find(caster).ok_or_else(|| refuse("no such caster".into()))?;
    let slotless = state.stat_blocks.iter().any(|s| s.id == own.stat_block_id && s.stat_block.class.is_some() && s.stat_block.spell_slots.is_none());
    if level > 0 && slotless {
        return Err(refuse(format!("{caster} has no spell slots to cast it with")));
    }
    if spell.concentration {
        if let Some(held) = &own.concentration {
            return Err(refuse(format!("{caster} already concentrates on {held}")));
        }
    }
    // A summon takes no target, so only the other effects say who the cast is for.
    let borne: Vec<&Effect> = resolved.effects.iter().filter(|e| !matches!(e, Effect::Summon(_))).collect();
    let self_only = !resolved.effects.is_empty()
        && borne.iter().all(|e| match e {
            Effect::TimedModifier(m) => m.bearer == ModifierBearer::Actor,
            Effect::Zone(z) => z.origin == ZoneOrigin::Self_,
            _ => false,
        });
    let targets = if self_only {
        if !targets.is_empty() {
            return Err(refuse("it affects only its caster, so name no target".into()));
        }
        vec![caster.clone()]
    } else {
        let count = TargetCount::of(&resolved);
        let count = TargetCount { min: u32::from(!borne.is_empty()), max: count.max.filter(|&max| max > 0) };
        if !count.accepts(targets.len()) {
            return Err(refuse(format!("at level {level} it {count} on {caster}'s side; {} given", targets.len())));
        }
        for (i, id) in targets.iter().enumerate() {
            if !find(id).is_some_and(|c| c.side_id == own.side_id) {
                return Err(refuse(format!("{id} is not on {caster}'s side")));
            }
            if targets[..i].contains(id) {
                return Err(refuse(format!("{id} is named twice")));
            }
        }
        if targets.is_empty() { vec![caster.clone()] } else { targets.clone() }
    };
    let mut events = vec![event("pre_cast", format!("{caster} pre-casts {spell_id} before initiative"), caster, caster)];
    events.extend(pre_cast_spell(state, caster, &spell, level, resolved.effects, &targets)?);
    Ok(events)
}

/// The spell, the slot level and the cast at it, with only the effects a pre-cast carries.
pub(crate) fn ready(state: &EncounterState, caster_id: &str, spell_id: &str, slot_level: Option<u8>) -> Result<(SpellEffect, u8, ResolvedCast), EngineError> {
    let spell = state
        .spell_book()
        .map_err(|e| EngineError::Invalid(e.into()))?
        .get(spell_id)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(format!("spell {spell_id} not found")))?;
    if !spell.choice_ids().is_empty() {
        return Err(EngineError::Illegal(format!("{spell_id} holds a choose_one, and a pre-cast names no option")));
    }
    let level = cast_level(&spell, &Cast { spell_id: spell_id.into(), slot_level, upcast: false })?;
    let block = state
        .combatants
        .iter()
        .find(|c| c.id == caster_id)
        .and_then(|c| state.stat_blocks.iter().find(|s| s.id == c.stat_block_id))
        .ok_or_else(|| EngineError::NotFound(format!("combatant {caster_id} not found")))?;
    let mut resolved = cast_effects(state.settings.rules_vintage, &spell, level, Some(&block.stat_block))?;
    if drops_a_summon(state.settings.rules_vintage, &resolved.effects) {
        return Err(EngineError::Illegal(format!(
            "{spell_id} holds a summon a pre-cast cannot make: only one listed directly in the spell's effects, or at the end of a modifier that carries, ever happens"
        )));
    }
    resolved.effects = carried(state.settings.rules_vintage, std::mem::take(&mut resolved.effects));
    Ok((spell, level, resolved))
}

pub(crate) fn inner(effect: &Effect) -> &Effect {
    match effect {
        Effect::Area(a) => inner(&a.effect),
        Effect::Zone(z) => inner(&z.effect),
        other => other,
    }
}

/// The effects that go onto the caster's side.
fn carried(vintage: RulesVintage, effects: Vec<Effect>) -> Vec<Effect> {
    let buff = has_buff(&effects);
    effects.into_iter().filter(|e| carries(vintage, e, buff)).collect()
}

fn has_buff(effects: &[Effect]) -> bool {
    effects.iter().any(|e| match inner(e) {
        Effect::TempHp(_) => true,
        Effect::TimedModifier(m) => stays(&m.duration) && m.bearer == ModifierBearer::Target && !harmful(m),
        _ => false,
    })
}

/// A harmful modifier on a target goes only with a buff in the same entry, as its drawback. A
/// `summon` is matched on the effect itself, because `inner` looks through an area.
fn carries(vintage: RulesVintage, effect: &Effect, buff: bool) -> bool {
    if matches!(effect, Effect::Summon(_)) {
        return vintage >= RulesVintage::PreCastSummons;
    }
    match inner(effect) {
        Effect::TempHp(_) | Effect::Heal(_) => true,
        Effect::TimedModifier(m) => stays(&m.duration) && (m.bearer == ModifierBearer::Actor || buff || !harmful(m)),
        Effect::Condition(c) => stays(&c.duration) && c.condition == Condition::Invisible,
        _ => false,
    }
}

/// Whether a pre-cast would silently leave out a summon: one anywhere but directly in the effects,
/// or at the end of a modifier that carries, where it fires later.
fn drops_a_summon(vintage: RulesVintage, effects: &[Effect]) -> bool {
    if vintage < RulesVintage::PreCastSummons {
        return false;
    }
    let buff = has_buff(effects);
    effects.iter().filter(|e| e.holds_summon() && !matches!(e, Effect::Summon(_))).any(|e| match inner(e) {
        Effect::TimedModifier(m) => !carries(vintage, e, buff) || m.on_turn_start.iter().any(Effect::holds_summon),
        _ => true,
    })
}

fn stays(duration: &Duration) -> bool {
    !matches!(duration, Duration::Instant | Duration::TriggeringAttack | Duration::UntilEndOfTurn | Duration::Rounds(0))
}

fn harmful(m: &TimedModifier) -> bool {
    match &m.change {
        ModifierChange::Add(n) => *n < 0,
        ModifierChange::SubtractDice(_) | ModifierChange::Disadvantage | ModifierChange::Halve => true,
        ModifierChange::Set(n) => *n == 0 && m.target == ModifierTarget::Speed,
        ModifierChange::None => matches!(m.target, ModifierTarget::Reactions | ModifierTarget::Actions | ModifierTarget::BonusActions | ModifierTarget::BehaviorTable { .. }) || matches!(m.target, ModifierTarget::ExtraDamage { from: crate::effect::RiderFrom::Source, .. }),
        ModifierChange::Double | ModifierChange::Advantage | ModifierChange::AddDice(_) => false,
    }
}
