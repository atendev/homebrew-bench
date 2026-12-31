//! A long spell cast just before initiative, so its lasting effects start at round 1 (ADR 0024).

use crate::effect::{Effect, ModifierBearer, TimedModifier};
use crate::encounter::EncounterState;
use crate::engine::pre_cast::{inner, ready};
use crate::engine::{self, EngineError, EngineEvent};
use crate::tactics::{self, PolicyConstants};

pub use crate::engine::{lasts, Declaration};

/// One spell a party member casts before every fight of a batch.
#[derive(Debug, Clone)]
pub struct PreCast {
    /// Stat block id of the party member who casts.
    pub caster_block: String,
    pub spell_id: String,
    /// `None` casts at the spell's own level.
    pub slot_level: Option<u8>,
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

fn targets(state: &EncounterState, constants: &PolicyConstants, caster_id: &str, effects: &[Effect], cap: Option<u32>) -> Vec<String> {
    if effects.iter().all(|e| matches!(e, Effect::Summon(_)) || matches!(e, Effect::TimedModifier(m) if m.bearer == ModifierBearer::Actor)) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounter::{Combatant, EncounterSettings, EndState, PcDice, RangeBand, PARTY_SIDE};
    use crate::testing::{biting_drake, hp};
    use crate::spell::SpellEffect;
    use crate::live::{self, Entrant, StartSpec};
    use crate::rules_vintage::RulesVintage;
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
        lasts(RulesVintage::CURRENT, &entry(json!({ "effects": effects })), 2)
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
        assert!(lasts(RulesVintage::CURRENT, &entry(json!({"agent_clauses": ["The party cannot be surprised."]})), 2));
        let upcast = entry(json!({"upcast_clause": "One more day."}));
        assert!(!lasts(RulesVintage::CURRENT, &upcast, 2));
        assert!(lasts(RulesVintage::CURRENT, &upcast, 3));
    }

    fn declare(spell: &SpellEffect, pc_dice: PcDice, pre_casts: &[&str]) -> Result<(EncounterState, live::Outcome), live::LiveError> {
        let mut spec = spec(spell, 7);
        spec.settings.pc_dice = pc_dice;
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
    fn a_pre_cast_that_grants_advantage_on_checks_rerolls_its_bearers_initiative() {
        let grant = json!({"timed_modifier": {"target": {"ability_checks": {"ability": null}}, "change": "advantage", "duration": {"hours": 8}, "source_ability": "ward"}});
        let ward = entry(json!({"target_count": 1, "effects": [grant]}));
        let (caster, ally, _) = names(&ward);
        let (state, _) = declare(&ward, PcDice::Engine, &[&format!("{caster}:ward:{ally}")]).unwrap();
        let log = serde_json::to_string(&state.log).unwrap();
        let again = format!("{ally} rolled {} (Advantage: ward)", state.initiative_rolls[&ally]);
        assert!(log.contains(&again), "{log}");
        assert!(state.initiative_rolls[&ally] >= start(&ward, 7).0.initiative_rolls[&ally]);
        assert_eq!(state.active_turn.as_ref(), state.initiative_order.first());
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
    fn a_summon_that_grows_with_cast_level_is_declared_at_a_higher_slot() {
        let brood = entry(json!({"effects": [crate::testing::drake_summon(json!({"calc": "cast_level"}), json!(10))]}));
        let (caster, ..) = names(&brood);
        let (state, _) = declare(&brood, PcDice::Engine, &[&format!("{caster}:ward@3")]).unwrap();
        assert_eq!(summons(&state).len(), 3);
    }

    fn summons(state: &EncounterState) -> Vec<&Combatant> {
        state.combatants.iter().filter(|c| c.summon.is_some() && c.end_state != EndState::Vanished).collect()
    }

    fn brood(command: &str, extra: Value) -> SpellEffect {
        let mut brood = json!({"effects": [biting_drake(command)]});
        brood.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        entry(brood)
    }

    /// Ends turns until `id` is active, still in round 1.
    fn turn_of(state: &mut EncounterState, id: &str) {
        for _ in 0..state.initiative_order.len() {
            if state.active_turn.as_deref() == Some(id) {
                break;
            }
            live::execute(state, live::Command::end_turn()).unwrap();
        }
        assert_eq!((state.active_turn.as_deref(), state.round), (Some(id), 1));
    }

    fn act(state: &mut EncounterState, actor: &str, action: &str, targets: &[&str]) {
        let targets = targets.iter().map(|t| t.to_string()).collect();
        live::execute(state, live::Command::Action { actor: actor.into(), action: action.into(), targets, slot: None, extra: false, choose: None }).unwrap();
    }

    #[test]
    fn a_pre_cast_summon_follows_its_caster_and_attacks_in_round_one() {
        let spell = brood("free", json!({}));
        let (caster, _, ogre) = names(&spell);
        let (mut state, outcome) = declare(&spell, PcDice::Engine, &[&format!("{caster}:ward")]).unwrap();
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
        let at = state.initiative_order.iter().position(|id| *id == caster).unwrap();
        assert_eq!(state.initiative_order[at + 1], "drake");
        let before = hp(&state, &ogre);
        turn_of(&mut state, "drake");
        act(&mut state, "drake", "bite", &[&ogre]);
        assert!(hp(&state, &ogre) < before);
        assert!(live::replay(&state).matches);
    }

    #[test]
    fn a_bonus_action_summon_starts_uncommanded_and_its_caster_commands_it_in_round_one() {
        let spell = brood("bonus_action", json!({}));
        let (caster, _, ogre) = names(&spell);
        let (mut state, _) = declare(&spell, PcDice::Engine, &[&format!("{caster}:ward")]).unwrap();
        assert!(summons(&state)[0].summon.as_ref().is_some_and(|l| !l.commanded));
        turn_of(&mut state, &caster);
        act(&mut state, &caster, "command", &[]);
        live::execute(&mut state, live::Command::end_turn()).unwrap();
        act(&mut state, "drake", "bite", &[&ogre]);
    }

    #[test]
    fn a_pre_cast_summon_starts_at_its_casters_range_from_each_enemy_on_both_sides() {
        let spell = brood("free", json!({}));
        let (caster, _, ogre) = names(&spell);
        let mut spec = spec(&spell, 7);
        spec.entrants.last_mut().unwrap().band = RangeBand::Far;
        spec.pre_casts = [format!("{caster}:ward"), format!("{ogre}:ward")].iter().map(|d| d.parse().unwrap()).collect();
        let (state, _) = live::start(spec).unwrap();
        let range = |a: &str, b: &str| state.combatants.iter().find(|c| c.id == a).unwrap().ranges[b];
        assert_eq!(range(&caster, &ogre), RangeBand::Far);
        for (a, b) in [("drake", ogre.as_str()), ("drake-2", caster.as_str()), ("drake", "drake-2")] {
            assert_eq!((range(a, b), range(b, a)), (RangeBand::Far, RangeBand::Far), "{a} and {b}");
        }
        assert!(live::replay(&state).matches);
    }

    #[test]
    fn a_pre_cast_summon_vanishes_when_concentration_ends() {
        let spell = brood("free", json!({"concentration": true}));
        let (caster, ..) = names(&spell);
        let (mut state, _) = declare(&spell, PcDice::Engine, &[&format!("{caster}:ward")]).unwrap();
        assert_eq!(summons(&state).len(), 1);
        let lose = live::Command::Override { path: format!("{caster}.conditions"), value: Some(json!(["stunned"])), reason: "test".into(), rule: None, standing: false };
        live::execute(&mut state, lose).unwrap();
        assert!(summons(&state).is_empty());
    }

    #[test]
    fn a_summon_takes_no_target_and_a_mix_counts_only_its_buffs() {
        for effects in [json!([biting_drake("free")]), json!([biting_drake("free"), ac(2, json!({"hours": 8}), "self")])] {
            let spell = entry(json!({ "effects": effects }));
            let (caster, ally, _) = names(&spell);
            let (state, _) = declare(&spell, PcDice::Engine, &[&format!("{caster}:ward")]).unwrap();
            assert_eq!(summons(&state).len(), 1);
            assert!(refusal(&spell, &[&format!("{caster}:ward:{ally}")]).contains("only its caster"));
        }
        let mixed = entry(json!({"target_count": 1, "effects": [biting_drake("free"), ac(2, json!({"hours": 8}), "target")]}));
        let (caster, ally, _) = names(&mixed);
        let (state, _) = declare(&mixed, PcDice::Engine, &[&format!("{caster}:ward:{ally}")]).unwrap();
        assert_eq!((summons(&state).len(), bearers(&state)), (1, vec![ally.clone()]));
        assert!(refusal(&mixed, &[&format!("{caster}:ward")]).contains("takes 1 target id"));
    }

    #[test]
    fn a_later_declaration_buffs_a_summoned_creature() {
        let spell = brood("free", json!({}));
        let mut ward = entry(json!({"effects": [ac(2, json!({"hours": 8}), "target")]}));
        ward.id = "guard".into();
        let (caster, ..) = names(&spell);
        let mut spec = spec(&spell, 7);
        spec.homebrew_spells.push(ward);
        spec.pre_casts = [format!("{caster}:ward"), format!("{caster}:guard:drake")].iter().map(|d| d.parse().unwrap()).collect();
        let (state, _) = live::start(spec).unwrap();
        assert_eq!(bearers(&state), ["drake"]);
    }

    #[test]
    fn a_summon_a_pre_cast_would_drop_is_refused() {
        let area = json!({"area": {"area": {"sphere": {"radius": 30}}, "origin": "target_point", "effect": biting_drake("free")}});
        let on_hit = json!({"attack": {"damage": [], "modifier": 0, "reach": 5, "target_count": 1, "on_hit": [biting_drake("free")]}});
        let dropped = json!({"timed_modifier": {"target": "armor_class", "change": {"add": -2}, "duration": {"hours": 8}, "bearer": "target", "on_end": [biting_drake("free")]}});
        for nested in [area, on_hit, dropped] {
            let spell = entry(json!({"effects": [nested]}));
            assert!(lasts(RulesVintage::CURRENT, &spell, 2), "so a batch reaches the refusal");
            let (caster, ..) = names(&spell);
            let err = refusal(&spell, &[&format!("{caster}:ward")]);
            assert!(err.contains("ward holds a summon a pre-cast cannot make"), "{err}");
        }
    }

    #[test]
    fn a_summon_at_the_end_of_a_carried_modifier_is_accepted_and_fires_later() {
        let later = json!({"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": {"hours": 8}, "bearer": "self", "on_end": [biting_drake("free")]}});
        let spell = entry(json!({"effects": [later]}));
        let (caster, ..) = names(&spell);
        let (state, _) = declare(&spell, PcDice::Engine, &[&format!("{caster}:ward")]).unwrap();
        assert!(summons(&state).is_empty());
    }

    #[test]
    fn a_save_from_before_summons_were_pre_cast_keeps_its_targets_and_makes_no_creature() {
        let spell = brood("free", json!({}));
        let (caster, ally, _) = names(&spell);
        let mut spec = spec(&spell, 7);
        spec.settings.rules_vintage = RulesVintage::PreCastSummons.before();
        spec.pre_casts = vec![format!("{caster}:ward:{ally}").parse().unwrap()];
        let (state, outcome) = live::start(spec).unwrap();
        assert!(summons(&state).is_empty());
        assert!(outcome.warnings.iter().any(|w| w.contains("nothing it does lasts")), "{:?}", outcome.warnings);
        let loaded: EncounterState = serde_json::from_value(serde_json::to_value(&state).unwrap()).unwrap();
        assert!(live::replay(&loaded).matches);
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
                stat_block: crate::testing::fixture("ogre"),
                side: crate::batch::MONSTER_SIDE.into(),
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
            settings: EncounterSettings::current(),
            homebrew_spells: vec![spell.clone()],
            pre_casts: vec![],
            batch: None,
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
