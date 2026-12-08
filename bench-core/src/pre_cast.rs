//! A long spell cast just before initiative, so its lasting effects start at round 1 (ADR 0024).

use crate::effect::{Duration, Effect, ModifierBearer, ModifierChange, ModifierTarget, TimedModifier};
use crate::encounter::EncounterState;
use crate::engine::{self, EngineError, EngineEvent};
use crate::spell::SpellEffect;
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
    let spell = state
        .spell_book()
        .map_err(|e| EngineError::Invalid(e.into()))?
        .get(spell_id)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(format!("spell {spell_id} not found")))?;
    let level = engine::cast_level(&spell, &crate::effect::Cast { spell_id: spell_id.into(), slot_level, upcast: false })?;
    let block = state
        .combatants
        .iter()
        .find(|c| c.id == caster_id)
        .and_then(|c| state.stat_blocks.iter().find(|s| s.id == c.stat_block_id))
        .ok_or_else(|| EngineError::NotFound(format!("combatant {caster_id} not found")))?;
    let resolved = engine::cast_effects(&spell, level, Some(&block.stat_block))?;
    let effects = carried(resolved.effects);
    let targets = targets(state, constants, caster_id, &effects, resolved.target_cap);
    engine::pre_cast_spell(state, caster_id, &spell, level, effects, &targets)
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
    if !effects.iter().any(|e| matches!(e, Effect::Area(_))) {
        ranked.truncate(cap.unwrap_or(1) as usize);
    }
    ranked
}

fn inner(effect: &Effect) -> &Effect {
    match effect {
        Effect::Area(a) => inner(&a.effect),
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
        ModifierChange::None => m.target == ModifierTarget::Reactions,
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

    fn start(spell: &SpellEffect, seed: u64) -> (EncounterState, String, Vec<String>) {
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
        let (state, _) = live::start(StartSpec {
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
            homebrew_spells: vec![spell.clone()],
        })
        .unwrap();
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
