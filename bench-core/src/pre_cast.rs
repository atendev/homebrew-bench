//! A long spell cast just before initiative, so its lasting effects start at round 1 (ADR 0024).

use serde::{Deserialize, Serialize};

use crate::cast_card::TargetCount;
use crate::effect::{Duration, Effect, ModifierBearer, ModifierChange, ModifierTarget, TimedModifier};
use crate::encounter::EncounterState;
use crate::engine::{self, EngineError, EngineEvent, ResolvedCast};
use crate::spell::{CastingTime, SpellEffect};
use crate::stat_block::Condition;
use crate::tactics::{self, PolicyConstants};

/// One spell a party member casts before every fight of a batch.
#[derive(Debug, Clone)]
pub struct PreCast {
    /// Stat block id of the party member who casts.
    pub caster_block: String,
    pub spell_id: String,
    /// `None` casts at the spell's own level.
    pub slot_level: Option<u8>,
}

/// Whether a pre-cast of `spell` at `level` leaves anything on the caster's side at round 1.
/// A heal does not count. An entry whose effects cannot be scaled to `level` reads as lasting,
/// so the cast raises the real error.
pub fn lasts(spell: &SpellEffect, level: u8) -> bool {
    let Ok(cast) = engine::cast_effects(spell, level, None) else { return true };
    let clause = spell.is_homebrew() && (!spell.agent_clauses.is_empty() || (spell.upcast_clause.is_some() && level > spell.level));
    clause || carried(cast.effects).iter().any(|e| !matches!(inner(e), Effect::Heal(_)))
}

/// Casts `spell_id` from `caster_id`'s slot before the first turn, onto the caster's own side.
/// A self-only entry lands on the caster, an area entry on the whole side, and any other entry
/// on up to its target count (1 with none), best bearer first.
pub fn cast(
    state: &mut EncounterState,
    caster_id: &str,
    spell_id: &str,
    slot_level: Option<u8>,
    constants: &PolicyConstants,
) -> Result<Vec<EngineEvent>, EngineError> {
    let (spell, level, resolved) = ready(state, caster_id, spell_id, slot_level)?;
    let targets = targets(state, constants, caster_id, &resolved.effects, resolved.target_cap);
    engine::pre_cast_spell(state, caster_id, &spell, level, resolved.effects, &targets)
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
pub(crate) fn at_start(state: &mut EncounterState, declarations: &[Declaration]) -> Result<Vec<EngineEvent>, EngineError> {
    let mut events = Vec::new();
    for d in declarations {
        events.extend(declared(state, d)?);
    }
    if !declarations.is_empty() {
        events.extend(engine::open_first_turn(state)?);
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
    if spell.is_homebrew() && level > spell.level && spell.scaling.is_empty() && spell.upcast_clause.is_none() {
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
    let self_only = !resolved.effects.is_empty()
        && resolved.effects.iter().all(|e| match e {
            Effect::TimedModifier(m) => m.bearer == ModifierBearer::Actor,
            Effect::Zone(z) => z.origin == crate::effect::ZoneOrigin::Self_,
            _ => false,
        });
    let targets = if self_only {
        if !targets.is_empty() {
            return Err(refuse("it affects only its caster, so name no target".into()));
        }
        vec![caster.clone()]
    } else {
        let count = TargetCount::of(&resolved);
        let count = TargetCount { min: u32::from(!resolved.effects.is_empty()), max: count.max.filter(|&max| max > 0) };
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
    let mut events = vec![engine::event("pre_cast", format!("{caster} pre-casts {spell_id} before initiative"), caster, caster)];
    events.extend(engine::pre_cast_spell(state, caster, &spell, level, resolved.effects, &targets)?);
    Ok(events)
}

/// The spell, the slot level and the cast at it, with only the effects a pre-cast carries.
fn ready(state: &EncounterState, caster_id: &str, spell_id: &str, slot_level: Option<u8>) -> Result<(SpellEffect, u8, ResolvedCast), EngineError> {
    let spell = state
        .spell_book()
        .map_err(|e| EngineError::Invalid(e.into()))?
        .get(spell_id)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(format!("spell {spell_id} not found")))?;
    if !spell.choice_ids().is_empty() {
        return Err(EngineError::Illegal(format!("{spell_id} holds a choose_one, and a pre-cast names no option")));
    }
    let level = engine::cast_level(&spell, &crate::effect::Cast { spell_id: spell_id.into(), slot_level, upcast: false })?;
    let block = state
        .combatants
        .iter()
        .find(|c| c.id == caster_id)
        .and_then(|c| state.stat_blocks.iter().find(|s| s.id == c.stat_block_id))
        .ok_or_else(|| EngineError::NotFound(format!("combatant {caster_id} not found")))?;
    let mut resolved = engine::cast_effects(&spell, level, Some(&block.stat_block))?;
    resolved.effects = carried(std::mem::take(&mut resolved.effects));
    Ok((spell, level, resolved))
}

fn targets(state: &EncounterState, constants: &PolicyConstants, caster_id: &str, effects: &[Effect], cap: Option<u32>) -> Vec<String> {
    if effects.iter().all(|e| matches!(e, Effect::TimedModifier(m) if m.bearer == ModifierBearer::Actor)) {
        return vec![caster_id.to_string()];
    }
    let borne: Vec<&TimedModifier> = effects
        .iter()
        .filter_map(|e| match inner(e) {
            Effect::TimedModifier(m) if m.bearer == ModifierBearer::Target => Some(m),
            _ => None,
        })
        .collect();
    let mut ranked = tactics::rank_buff_bearers(state, constants, caster_id, &borne);
    if !effects.iter().any(|e| matches!(e, Effect::Area(_) | Effect::Zone(_))) {
        ranked.truncate(cap.unwrap_or(1) as usize);
    }
    ranked
}

fn inner(effect: &Effect) -> &Effect {
    match effect {
        Effect::Area(a) => inner(&a.effect),
        Effect::Zone(z) => inner(&z.effect),
        other => other,
    }
}

/// The effects that go onto the caster's side. A harmful modifier on a target goes only with a
/// buff in the same entry, as its drawback.
fn carried(effects: Vec<Effect>) -> Vec<Effect> {
    let buff = effects.iter().any(|e| match inner(e) {
        Effect::TempHp(_) => true,
        Effect::TimedModifier(m) => stays(&m.duration) && m.bearer == ModifierBearer::Target && !harmful(m),
        _ => false,
    });
    effects
        .into_iter()
        .filter(|e| match inner(e) {
            Effect::TempHp(_) | Effect::Heal(_) => true,
            Effect::TimedModifier(m) => stays(&m.duration) && (m.bearer == ModifierBearer::Actor || buff || !harmful(m)),
            Effect::Condition(c) => stays(&c.duration) && c.condition == Condition::Invisible,
            _ => false,
        })
        .collect()
}

fn stays(duration: &Duration) -> bool {
    !matches!(duration, Duration::Instant | Duration::TriggeringAttack | Duration::UntilEndOfTurn | Duration::Rounds(0))
}

fn harmful(m: &TimedModifier) -> bool {
    match &m.change {
        ModifierChange::Add(n) => *n < 0,
        ModifierChange::SubtractDice(_) | ModifierChange::Disadvantage | ModifierChange::Halve => true,
        ModifierChange::Set(n) => *n == 0 && m.target == ModifierTarget::Speed,
        ModifierChange::None => matches!(m.target, ModifierTarget::Reactions | ModifierTarget::Actions) || matches!(m.target, ModifierTarget::ExtraDamage { from: crate::effect::RiderFrom::Source, .. }),
        ModifierChange::Double | ModifierChange::Advantage | ModifierChange::AddDice(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::Lighting;
    use crate::encounter::{PcDice, RangeBand, PARTY_SIDE};
    use crate::live::{self, Entrant, StartSpec};
    use serde_json::{json, Value};

    fn entry(extra: Value) -> SpellEffect {
        let mut entry = json!({
            "id": "ward", "name": "Ward", "source": "homebrew", "pasted_source": "pasted", "level": 2,
            "casting_time": "long", "concentration": false, "effects": [],
        });
        for (k, v) in extra.as_object().unwrap() {
            entry[k] = v.clone();
        }
        SpellEffect::parse(entry).unwrap()
    }

    fn ac(add: i32, duration: Value, bearer: &str) -> Value {
        json!({"timed_modifier": {"target": "armor_class", "change": {"add": add}, "duration": duration, "bearer": bearer}})
    }

    fn lasting(effects: Value) -> bool {
        lasts(&entry(json!({ "effects": effects })), 2)
    }

    #[test]
    fn only_what_stays_on_the_casters_side_lasts() {
        let temp_hp = json!({"temp_hp": {"dice": "1d4", "modifier": 4}});
        let area = |inner: Value| json!({"area": {"area": {"sphere": {"radius": 30}}, "origin": "target_point", "effect": inner}});
        assert!(lasting(json!([temp_hp])));
        assert!(lasting(json!([ac(2, json!({"hours": 8}), "target")])));
        assert!(lasting(json!([area(ac(2, json!({"hours": 8}), "target"))])));
        assert!(lasting(json!([ac(-2, json!({"hours": 8}), "self")])), "a modifier on the caster always carries");
        assert!(lasting(json!([{"condition": {"condition": "invisible", "duration": {"hours": 1}}}])));
        assert!(!lasting(json!([{"heal": {"modifier": 10}}])));
        assert!(!lasting(json!([ac(-2, json!({"hours": 8}), "target")])), "an enemy debuff has no enemy to land on");
        assert!(lasting(json!([ac(-2, json!({"hours": 8}), "target"), ac(2, json!({"hours": 8}), "target")])), "a buff keeps its drawback");
        assert!(!lasting(json!([{"condition": {"condition": "frightened", "duration": {"hours": 1}}}])));
        assert!(!lasting(json!([ac(2, json!("instant"), "target"), ac(2, json!({"rounds": 0}), "target")])));
        assert!(!lasting(json!([])));
        assert!(lasts(&entry(json!({"agent_clauses": ["The party cannot be surprised."]})), 2));
        let upcast = entry(json!({"upcast_clause": "One more day."}));
        assert!(!lasts(&upcast, 2));
        assert!(lasts(&upcast, 3));
    }

    fn declare(spell: &SpellEffect, pc_dice: PcDice, pre_casts: &[&str]) -> Result<(EncounterState, live::Outcome), live::LiveError> {
        let mut spec = spec(spell, 7);
        spec.pc_dice = pc_dice;
        spec.pre_casts = pre_casts.iter().map(|d| d.parse().unwrap()).collect();
        live::start(spec)
    }

    fn names(spell: &SpellEffect) -> (String, String, String) {
        let (_, caster, side) = start(spell, 7);
        let ally = side.iter().find(|id| **id != caster).unwrap().clone();
        let ogre = "ogre".to_string();
        (caster, ally, ogre)
    }

    fn refusal(spell: &SpellEffect, pre_casts: &[&str]) -> String {
        match declare(spell, PcDice::Engine, pre_casts) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("{pre_casts:?} was accepted"),
        }
    }

    #[test]
    fn a_spell_with_a_choice_cannot_be_pre_cast() {
        let option = |id: &str| json!({"id": id, "effects": [ac(2, json!({"hours": 8}), "self")]});
        let spell = entry(json!({"effects": [{"choose_one": {"options": [option("a"), option("b")]}}]}));
        let (caster, ..) = names(&spell);
        let err = refusal(&spell, &[&format!("{caster}:ward")]);
        assert!(err.contains("ward holds a choose_one, and a pre-cast names no option"), "{err}");
    }

    #[test]
    fn a_declaration_is_parsed_or_refused() {
        let full: Declaration = "cleric:ward@3:a,b".parse().unwrap();
        assert_eq!(full, Declaration { caster: "cleric".into(), spell_id: "ward".into(), slot_level: Some(3), targets: vec!["a".into(), "b".into()] });
        assert_eq!("mage:ward".parse::<Declaration>().unwrap(), Declaration { caster: "mage".into(), spell_id: "ward".into(), slot_level: None, targets: vec![] });
        for bad in ["cleric", "cleric:", ":ward", "cleric:ward@x", "cleric:ward:", "cleric:ward:a,", "cleric:ward:a:b"] {
            assert!(bad.parse::<Declaration>().unwrap_err().contains("<caster>:<spell>"), "{bad}");
        }
    }

    #[test]
    fn a_declared_pre_cast_is_up_at_round_one_on_the_named_allies_and_replays() {
        let ward = entry(json!({"concentration": true, "target_count": 2, "effects": [ac(2, json!({"hours": 8}), "target")], "agent_clauses": ["The party cannot be surprised."]}));
        let (caster, ally, _) = names(&ward);
        let (state, outcome) = declare(&ward, PcDice::Engine, &[&format!("{caster}:ward:{ally},{caster}")]).unwrap();
        let mut expected = vec![ally.clone(), caster.clone()];
        expected.sort();
        assert_eq!(bearers(&state), expected);
        let c = state.combatants.iter().find(|c| c.id == caster).unwrap();
        assert_eq!((c.concentration.as_deref(), state.round), (Some("ward"), 1));
        let slots = |s: &EncounterState| s.combatants.iter().find(|c| c.id == caster).unwrap().resources.clone();
        assert_ne!(slots(&state), slots(&start(&ward, 7).0), "a slot is spent");
        let log = serde_json::to_string(&state.log).unwrap();
        assert!(log.contains("pre-casts ward before initiative") && log.contains("The party cannot be surprised."), "{log}");
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
        assert!(live::replay(&state).matches);
    }

    #[test]
    fn a_declaration_the_fight_cannot_honour_is_refused() {
        let ward = entry(json!({"concentration": true, "target_count": 1, "effects": [ac(2, json!({"hours": 8}), "target")]}));
        let (caster, ally, ogre) = names(&ward);
        let on = |tail: &str| format!("{caster}:ward{tail}");
        assert!(refusal(&ward, &["nobody:ward"]).contains("nobody"));
        assert!(refusal(&ward, &[&format!("{caster}:no-such-spell")]).contains("no-such-spell not found"));
        assert!(refusal(&ward, &[&on("")]).contains("takes 1 target id"));
        assert!(refusal(&ward, &[&on(&format!(":{ally},{caster}"))]).contains("takes 1 target id"));
        assert!(refusal(&ward, &[&on(&format!(":{ogre}"))]).contains("is not on"));
        assert!(refusal(&ward, &[&on(&format!("@3:{ally}"))]).contains("no upcast rule"));
        assert!(refusal(&ward, &[&on(&format!("@1:{ally}"))]).contains("level"));
        assert!(refusal(&ward, &[&on(&format!(":{ally}")), &on(&format!(":{caster}"))]).contains("already concentrates on ward"));
        let open = entry(json!({"effects": [ac(2, json!({"hours": 8}), "target")]}));
        assert!(refusal(&open, &[&on(&format!(":{ally},{ally}"))]).contains("named twice"));
        let quick = entry(json!({"casting_time": "action", "effects": [ac(2, json!({"hours": 8}), "target")]}));
        assert!(refusal(&quick, &[&on(&format!(":{ally}"))]).contains("only a long spell"));
    }

    #[test]
    fn a_self_entry_needs_no_target_and_a_monster_declares_the_same_way() {
        let skin = entry(json!({"effects": [ac(2, json!({"hours": 8}), "self")]}));
        let (caster, ally, _) = names(&skin);
        let (state, _) = declare(&skin, PcDice::Engine, &[&format!("{caster}:ward"), "ogre:ward"]).unwrap();
        let mut expected = vec![caster.clone(), "ogre".to_string()];
        expected.sort();
        assert_eq!(bearers(&state), expected);
        assert!(refusal(&skin, &[&format!("{caster}:ward:{ally}")]).contains("only its caster"));
        assert!(refusal(&skin, &[&format!("{caster}:ward:{caster}")]).contains("only its caster"));
    }

    #[test]
    fn an_entry_that_carries_no_effect_needs_no_target() {
        let omen = entry(json!({"target_count": 1, "effects": [], "agent_clauses": ["The party cannot be surprised."]}));
        let (caster, ally, ogre) = names(&omen);
        for tail in ["", &format!(":{ally}")] {
            let (state, _) = declare(&omen, PcDice::Engine, &[&format!("{caster}:ward{tail}")]).unwrap();
            assert!(serde_json::to_string(&state.log).unwrap().contains("The party cannot be surprised."), "{tail}");
            assert!(live::replay(&state).matches);
        }
        assert!(refusal(&omen, &[&format!("{caster}:ward:{ally},{caster}")]).contains("1 target id"));
        assert!(refusal(&omen, &[&format!("{caster}:ward:{ogre}")]).contains("is not on"));
    }

    #[test]
    fn a_pre_cast_that_leaves_nothing_warns() {
        let heal = entry(json!({"effects": [{"heal": {"modifier": 10}}]}));
        let (caster, ally, _) = names(&heal);
        let (_, outcome) = declare(&heal, PcDice::Engine, &[&format!("{caster}:ward:{ally}")]).unwrap();
        assert!(outcome.warnings.iter().any(|w| w.contains("nothing it does lasts")), "{:?}", outcome.warnings);
    }

    #[test]
    fn pc_dice_ask_prompts_for_the_pre_casts_dice() {
        let vigor = entry(json!({"effects": [{"temp_hp": {"dice": "3d4"}}]}));
        let (caster, ally, _) = names(&vigor);
        let cast = format!("{caster}:ward:{ally}");
        let (mut state, _) = declare(&vigor, PcDice::Ask, &[&cast]).unwrap();
        let mut asked = Vec::new();
        for _ in 0..12 {
            let Some(pending) = state.pending.clone() else { break };
            let values = vec![1; pending.remaining as usize];
            asked.push(pending.message);
            live::execute(&mut state, live::Command::Respond { values, decline: false, take: None }).unwrap();
        }
        assert!(asked.iter().any(|p| p.contains("d4")), "{asked:?}");
        assert_eq!(state.combatants.iter().find(|c| c.id == ally).unwrap().temp_hp, 3, "the entered faces are used");
        assert!(live::replay(&state).matches);
    }

    #[test]
    fn pc_dice_ask_still_refuses_a_bad_pre_cast_at_start() {
        let vigor = entry(json!({"effects": [{"temp_hp": {"dice": "3d4"}}]}));
        let (caster, ally, _) = names(&vigor);
        let good = format!("{caster}:ward:{ally}");
        for (bad, why) in [(format!("{caster}:ward:ogre"), "not on"), (format!("{caster}:nope"), "not found")] {
            let Err(error) = declare(&vigor, PcDice::Ask, &[&good, &bad]) else { panic!("{bad} was accepted") };
            assert!(error.to_string().contains(why), "{error}");
        }
    }

    #[test]
    fn a_party_member_with_no_spell_slots_pre_casts_no_leveled_spell() {
        let spell = entry(json!({"effects": [ac(2, json!({"hours": 8}), "self")]}));
        let (state, _, side) = start(&spell, 7);
        let slotless = side
            .iter()
            .find(|id| {
                let c = state.combatants.iter().find(|c| &c.id == *id).unwrap();
                state.stat_blocks.iter().any(|s| s.id == c.stat_block_id && s.stat_block.spell_slots.is_none())
            })
            .expect("the standard party has a member with no spell slots");
        assert!(refusal(&spell, &[&format!("{slotless}:ward")]).contains("no spell slots"));
    }

    fn spec(spell: &SpellEffect, seed: u64) -> StartSpec {
        let party = crate::batch::standard_party().unwrap();
        let entrants = party[&5]
            .iter()
            .map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near })
            .chain([Entrant {
                stat_block: serde_json::from_str(crate::embedded::fixture_json("ogre").unwrap()).unwrap(),
                side: "monsters".into(),
                band: RangeBand::Near,
            }])
            .collect();
        StartSpec {
            id: "pre-cast".into(),
            origin_directory: String::new(),
            entrants,
            seed,
            surprised: vec![],
            individual_initiative: true,
            pc_dice: PcDice::Engine,
            lighting: Lighting::Unspecified,
            reaction_windows: true,
            spell_cast_windows: true,
            teleport_near: true,
            long_durations: true,
            round_durations: true,
            flat_save_bonuses: true,
            repeat_saves: true,
            end_of_turn_repeat_saves: true,
            delayed_effects: true,
            homebrew_spells: vec![spell.clone()],
            pre_casts: vec![],
        }
    }

    fn start(spell: &SpellEffect, seed: u64) -> (EncounterState, String, Vec<String>) {
        let party = crate::batch::standard_party().unwrap();
        let (state, _) = live::start(spec(spell, seed)).unwrap();
        let caster_block = party[&5].iter().find(|b| crate::spell_panel::is_caster(b)).unwrap().id.clone();
        let caster = state.combatants.iter().find(|c| c.stat_block_id == caster_block).unwrap().id.clone();
        let mut side: Vec<String> = state.combatants.iter().filter(|c| c.side_id == PARTY_SIDE).map(|c| c.id.clone()).collect();
        side.sort();
        (state, caster, side)
    }

    fn bearers(state: &EncounterState) -> Vec<String> {
        let mut ids: Vec<String> = state.active_modifiers.iter().filter_map(|m| m.bearer().map(str::to_string)).collect();
        ids.sort();
        ids
    }

    fn pre_cast(state: &mut EncounterState, caster: &str) -> Vec<EngineEvent> {
        cast(state, caster, "ward", None, &PolicyConstants::default()).unwrap()
    }

    #[test]
    fn a_pre_cast_spends_the_slot_holds_concentration_and_covers_up_to_its_cap() {
        let spell = entry(json!({"concentration": true, "target_count": 2, "effects": [ac(2, json!("concentration"), "target")]}));
        let (mut state, caster, _) = start(&spell, 1);
        let events = pre_cast(&mut state, &caster);
        assert_eq!((events[0].kind.as_str(), events[0].message.clone()), ("cast", format!("{caster} casts ward")));
        let c = state.combatants.iter().find(|c| c.id == caster).unwrap();
        assert_eq!(c.concentration.as_deref(), Some("ward"));
        assert_eq!(c.resources.get(&format!("{caster}:slot:2")), Some(&1));
        assert!(!c.action_economy.action_used);
        assert_eq!(bearers(&state).len(), 2);
    }

    #[test]
    fn a_self_entry_stays_on_the_caster_an_area_covers_the_side_and_no_cap_takes_one() {
        let hours = json!({"hours": 8});
        let (mut state, caster, _) = start(&entry(json!({"effects": [ac(2, hours.clone(), "self")]})), 1);
        pre_cast(&mut state, &caster);
        assert_eq!(bearers(&state), [caster.clone()]);

        let area = json!({"area": {"area": {"sphere": {"radius": 30}}, "origin": "target_point", "effect": ac(2, hours.clone(), "target")}});
        let (mut state, caster, side) = start(&entry(json!({"effects": [area]})), 1);
        pre_cast(&mut state, &caster);
        assert_eq!(bearers(&state), side);

        let (mut state, caster, _) = start(&entry(json!({"effects": [ac(2, hours, "target")]})), 1);
        pre_cast(&mut state, &caster);
        assert_eq!(bearers(&state).len(), 1);
    }

    #[test]
    fn equal_bearers_fill_from_the_caster_so_temp_hp_reaches_allies_only_under_a_cap() {
        let temp_hp = json!([{"temp_hp": {"dice": "1d4", "modifier": 4}}]);
        let holders = |state: &EncounterState| {
            let mut ids: Vec<String> = state.combatants.iter().filter(|c| c.temp_hp > 0).map(|c| c.id.clone()).collect();
            ids.sort();
            ids
        };
        let (mut state, caster, _) = start(&entry(json!({"effects": temp_hp.clone()})), 1);
        pre_cast(&mut state, &caster);
        assert_eq!(holders(&state), [caster.clone()]);

        let (mut state, caster, side) = start(&entry(json!({"target_count": 3, "effects": temp_hp})), 1);
        pre_cast(&mut state, &caster);
        let mut expected: Vec<String> = side.iter().filter(|id| **id != caster).take(2).cloned().chain([caster.clone()]).collect();
        expected.sort();
        assert_eq!(holders(&state), expected);
    }

    #[test]
    fn a_round_duration_ends_at_the_casters_nth_turn_start_wherever_it_sits_in_the_order() {
        let spell = entry(json!({"effects": [ac(2, json!({"rounds": 2}), "self")]}));
        let (mut first, mut later) = (false, false);
        for seed in 0..40 {
            let (mut state, caster, _) = start(&spell, seed);
            let opens = state.active_turn.as_deref() == Some(caster.as_str());
            if if opens { first } else { later } {
                continue;
            }
            pre_cast(&mut state, &caster);
            engine::open_first_turn(&mut state).unwrap();
            let mut turns = usize::from(opens);
            while turns < 2 {
                assert!(!state.active_modifiers.is_empty(), "gone before turn start {}", turns + 1);
                engine::finish_turn(&mut state).unwrap();
                engine::start_next_turn(&mut state).unwrap();
                turns += usize::from(state.active_turn.as_deref() == Some(caster.as_str()));
            }
            assert!(state.active_modifiers.is_empty(), "still up at the second turn start (caster first: {opens})");
            if opens { first = true } else { later = true }
        }
        assert!(first && later, "the seeds must put the caster both first and later");
    }
}
