use super::*;
use crate::rules_vintage::RulesVintage;
use crate::summon::{Summon, SummonCommand};
use serde_json::json;

fn entry(id: &str) -> crate::stat_block::AbilityEntry {
    serde_json::from_value(json!({"id": id, "name": "Own Dodge", "kind": "modeled", "effects": []})).unwrap()
}

/// An ogre facing a druid and its commandless `wolf`, on the ogre's turn.
fn field(command: SummonCommand, wolf: impl FnOnce(&mut StatBlock)) -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("druid", "Druid", 30, 12), test_stat_block("ogre", "Ogre", 59, 11)],
        vec![test_combatant("ogre", "ogre", 59, "enemy"), test_combatant("druid", "druid", 30, "ally")],
    );
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state.initiative_order = vec!["ogre".into(), "druid".into()];
    state.initiative_rolls = HashMap::from([("ogre".into(), 15), ("druid".into(), 12)]);
    let mut block = test_stat_block("wolf", "Wolf", 11, 13);
    wolf(&mut block);
    let summon = Summon { count: json!(1), command, stat_block: serde_json::to_value(block).unwrap(), spell_id: "conjure".into(), pre_cast: false };
    cast_effect(&mut state, "druid", Effect::Summon(summon), &[]).unwrap();
    state.active_turn = Some("ogre".into());
    state
}

fn dodge(state: &mut EncounterState, actor: &str, extra: bool) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(state, StepRequest::Action { actor_id: actor.into(), action_id: "dodge".into(), target_ids: vec![], slot_level: None, extra, choice: None })
}

fn combatant<'a>(state: &'a EncounterState, id: &str) -> &'a Combatant {
    state.combatants.iter().find(|c| c.id == id).unwrap()
}

fn economy(state: &EncounterState, id: &str) -> ActionEconomy {
    combatant(state, id).action_economy.clone()
}

fn attack_on(state: &EncounterState, attacker: &str, target: &str) -> RollDisposition {
    let attack = Attack { modifier: 0, reach: Some(5), range: None, target_count: 1, damage: vec![], on_hit: vec![] };
    disposition(state, combatant(state, attacker), combatant(state, target), &attack)
}

fn next_turn(state: &mut EncounterState) {
    finish_turn(state).unwrap();
    start_next_turn(state).unwrap();
}

fn grant_extra_action(state: &mut EncounterState, bearer: &str, only: Vec<ExtraActionUse>) {
    state.active_modifiers.push(borne(bearer, "druid", None, ModifierTarget::ExtraAction { only }, ModifierChange::None));
}

#[test]
fn any_creature_may_dodge_and_keeps_the_benefit_until_its_next_turn() {
    let mut state = field(SummonCommand::Free, |_| {});
    dodge(&mut state, "ogre", false).unwrap();
    assert!(economy(&state, "ogre").action_used);
    assert_eq!(attack_on(&state, "druid", "ogre"), RollDisposition::Disadvantage);
    assert_eq!(save_disposition(&state, combatant(&state, "ogre"), Ability::Dex, false), RollDisposition::Advantage);
    let err = dodge(&mut state, "ogre", false).unwrap_err().to_string();
    assert!(err.contains("action already used: ogre is Dodging"), "{err}");

    next_turn(&mut state);
    assert_eq!(attack_on(&state, "druid", "ogre"), RollDisposition::Disadvantage, "the druid's turn");
    next_turn(&mut state);
    next_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("ogre"));
    assert_eq!(attack_on(&state, "druid", "ogre"), RollDisposition::Normal);
}

#[test]
fn an_uncommanded_summons_dodge_ends_at_its_next_turn_even_a_skipped_one() {
    for skipped in [false, true] {
        let mut state = field(SummonCommand::BonusAction, |_| {});
        state.active_turn = Some("wolf".into());
        dodge(&mut state, "wolf", false).unwrap();
        assert_eq!(attack_on(&state, "ogre", "wolf"), RollDisposition::Disadvantage);
        if skipped {
            let wolf = state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap();
            wolf.end_state = EndState::Unconscious;
            wolf.hp = 0;
        }
        while state.active_turn.as_deref() != Some("druid") {
            next_turn(&mut state);
        }
        next_turn(&mut state);
        assert!(!economy(&state, "wolf").dodging, "skipped: {skipped}");
    }
}

#[test]
fn a_dodge_is_refused_off_turn_and_to_a_creature_that_cannot_act_and_noted_at_speed_0() {
    let mut state = field(SummonCommand::Free, |_| {});
    let err = dodge(&mut state, "druid", false).unwrap_err().to_string();
    assert!(err.contains("not the active combatant"), "{err}");

    let mut held = state.clone();
    held.active_modifiers.push(borne("ogre", "druid", None, ModifierTarget::Actions, ModifierChange::None));
    assert!(dodge(&mut held, "ogre", false).is_err());

    let mut down = state.clone();
    down.combatants[0].hp = 0;
    down.combatants[0].end_state = EndState::Unconscious;
    assert!(dodge(&mut down, "ogre", false).is_err());

    state.active_modifiers.push(borne("ogre", "druid", None, ModifierTarget::Speed, ModifierChange::Set(0)));
    let events = dodge(&mut state, "ogre", false).unwrap();
    assert!(events.iter().any(|e| e.message.contains("no effect while its Speed is 0")), "{events:?}");
    assert!(economy(&state, "ogre").dodging);
}

#[test]
fn a_stat_blocks_own_dodge_wins_except_for_an_uncommanded_summon() {
    let mut state = field(SummonCommand::BonusAction, |wolf| wolf.actions.push(entry("dodge")));
    state.active_turn = Some("wolf".into());
    dodge(&mut state, "wolf", false).unwrap();
    assert!(economy(&state, "wolf").dodging);

    let mut state = field(SummonCommand::Free, |wolf| wolf.actions.push(entry("dodge")));
    state.active_turn = Some("wolf".into());
    dodge(&mut state, "wolf", false).unwrap();
    let wolf = economy(&state, "wolf");
    assert!(wolf.action_used && !wolf.dodging);
}

#[test]
fn an_extra_dodge_needs_an_extra_action_open_to_any_use() {
    let mut state = field(SummonCommand::Free, |_| {});
    let err = dodge(&mut state, "ogre", true).unwrap_err().to_string();
    assert!(err.contains("has no extra action"), "{err}");

    let mut limited = state.clone();
    grant_extra_action(&mut limited, "ogre", vec![ExtraActionUse::OneAttack, ExtraActionUse::Disengage]);
    let err = dodge(&mut limited, "ogre", true).unwrap_err().to_string();
    assert!(err.contains("allows only one_attack, disengage"), "{err}");

    grant_extra_action(&mut state, "ogre", vec![]);
    let events = dodge(&mut state, "ogre", true).unwrap();
    assert!(events.iter().any(|e| e.kind == "extra_action"), "{events:?}");
    let ogre = economy(&state, "ogre");
    assert!(ogre.dodging && ogre.extra_action_used && !ogre.action_used);
}

#[test]
fn below_the_dodge_vintage_only_an_uncommanded_summon_dodges_and_only_spends_its_action() {
    for extra in [false, true] {
        let mut state = field(SummonCommand::BonusAction, |_| {});
        state.settings.rules_vintage = RulesVintage::Departures;
        state.active_turn = Some("wolf".into());
        let mut expected = state.clone();
        expected.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().action_economy.action_used = true;
        dodge(&mut state, "wolf", extra).unwrap();
        assert_eq!(state.game_hash(), expected.game_hash(), "extra: {extra}");
    }
    let mut state = field(SummonCommand::Free, |_| {});
    state.settings.rules_vintage = RulesVintage::Departures;
    let err = dodge(&mut state, "ogre", false).unwrap_err().to_string();
    assert!(err.contains("action dodge not found"), "{err}");
}
