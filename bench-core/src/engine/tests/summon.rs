use super::*;
use crate::summon::{Summon, SummonCommand};
use serde_json::json;

fn summon_effect(count: serde_json::Value, command: SummonCommand) -> Summon {
    let block = test_stat_block("wolf", "Wolf", 11, 13);
    Summon { count, command, stat_block: serde_json::to_value(block).unwrap(), spell_id: "conjure".into(), pre_cast: false }
}

fn party() -> EncounterState {
    let mut state = test_encounter(
        vec![test_stat_block("druid", "Druid", 30, 12), test_stat_block("ogre", "Ogre", 59, 11)],
        vec![
            test_combatant("ogre", "ogre", 59, "enemy"),
            test_combatant("druid", "druid", 30, "ally"),
            test_combatant("cleric", "druid", 30, "ally"),
        ],
    );
    state.initiative_order = vec!["ogre".into(), "druid".into(), "cleric".into()];
    state.initiative_rolls = HashMap::from([("ogre".into(), 15), ("druid".into(), 12), ("cleric".into(), 8)]);
    state
}

fn cast(state: &mut EncounterState, summon: Summon) -> Result<Vec<EngineEvent>, EngineError> {
    cast_effect(state, "druid", Effect::Summon(summon), &[])
}

#[test]
fn a_summon_joins_the_summoners_side_right_after_it_without_an_rng_draw() {
    let mut state = party();
    let rng = state.rng.clone();
    let events = cast(&mut state, summon_effect(json!(2), SummonCommand::Free)).unwrap();
    assert_eq!(state.initiative_order, ["ogre", "druid", "wolf", "wolf-2", "cleric"]);
    assert_eq!(state.rng, rng);
    assert_eq!(state.initiative_rolls["wolf"], 12);
    assert_eq!(state.initiative_rolls["wolf-2"], 12);
    let wolf = state.combatants.iter().find(|c| c.id == "wolf-2").unwrap();
    assert_eq!(wolf.side_id, "ally");
    assert_eq!(wolf.name, "Wolf 2");
    assert_eq!(wolf.summon.as_ref().unwrap().summoner, "druid");
    assert_eq!(wolf.summon.as_ref().unwrap().spell_id, "conjure");
    assert_eq!(wolf.ranges["ogre"], RangeBand::Near);
    assert!(wolf.engagement.is_empty());
    let ogre = state.combatants.iter().find(|c| c.id == "ogre").unwrap();
    assert_eq!(ogre.ranges["wolf"], RangeBand::Near);
    assert!(events.iter().any(|e| e.kind == "summon"));
}

#[test]
fn a_second_cast_goes_after_the_summoners_existing_summons() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    assert_eq!(state.initiative_order, ["ogre", "druid", "wolf", "wolf-2", "cleric"]);
}

#[test]
fn a_cast_makes_at_most_ten_and_a_count_below_one_makes_none() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(0), SummonCommand::Free)).unwrap();
    assert_eq!(state.combatants.len(), 3);
    cast(&mut state, summon_effect(json!(12), SummonCommand::Free)).unwrap();
    assert_eq!(state.combatants.len(), 13);
}

#[test]
fn an_unresolved_formula_is_refused() {
    let mut state = party();
    let err = cast(&mut state, summon_effect(json!({"calc": "cast_level"}), SummonCommand::Free)).unwrap_err();
    assert!(err.to_string().contains("spellcasting"), "{err}");
}

#[test]
fn binding_a_cast_resolves_the_formulas_at_the_cast_level() {
    let mut druid = test_stat_block("druid", "Druid", 30, 12);
    druid.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Wis, save_dc: 14, attack_bonus: 6 });
    let effect = Effect::Summon(summon_effect(json!({"calc": "cast_level - 1"}), SummonCommand::Free));
    let ctx = CastContext { save_dc: 14, attack_bonus: 6, heal_bonus: 3, dice_multiplier: 1, level: 5, proficiency_bonus: 3 };
    let Effect::Summon(bound) = bind_effect(effect, &ctx, false, crate::rules_vintage::RulesVintage::CURRENT) else { panic!("not a summon") };
    assert_eq!(bound.count, json!(4));
}

fn zone_holding(inner: Effect) -> Effect {
    serde_json::from_value(json!({"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["end_turn"], "effect": serde_json::to_value(inner).unwrap()}}))
        .unwrap()
}

fn untagged_summon() -> Effect {
    let mut summon = summon_effect(json!(1), SummonCommand::Free);
    summon.spell_id = String::new();
    Effect::Summon(summon)
}

#[test]
fn tagging_a_cast_reaches_an_area_a_zone_and_a_hit_list() {
    let area: Effect = serde_json::from_value(json!({"area": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "effect": serde_json::to_value(untagged_summon()).unwrap()}})).unwrap();
    assert!(!serde_json::to_value(&area).unwrap().to_string().contains("conjure-animals"));
    let Effect::Area(area) = super::summoned::tag_summon(area, "conjure-animals") else { panic!("not an area") };
    assert!(matches!(*area.effect, Effect::Summon(ref s) if s.spell_id == "conjure-animals"));
    let Effect::Summon(tagged) = ({
        let Effect::Zone(z) = super::summoned::tag_summon(zone_holding(untagged_summon()), "conjure-animals") else { panic!("not a zone") };
        *z.effect
    }) else { panic!("not a summon") };
    assert_eq!(tagged.spell_id, "conjure-animals", "a summon inside a zone is tagged");
}

#[test]
fn binding_a_cast_reaches_an_area_a_zone_and_a_hit_list() {
    let ctx = CastContext { save_dc: 14, attack_bonus: 6, heal_bonus: 3, dice_multiplier: 1, level: 5, proficiency_bonus: 3 };
    let calc = Effect::Summon(summon_effect(json!({"calc": "cast_level - 1"}), SummonCommand::Free));
    let Effect::Zone(z) = bind_effect(zone_holding(calc.clone()), &ctx, false, crate::rules_vintage::RulesVintage::CURRENT) else { panic!("not a zone") };
    assert!(matches!(*z.effect, Effect::Summon(ref s) if s.count == json!(4)));
    let hit_list: Effect = serde_json::from_value(json!({"attack": {"modifier": 1, "damage": [], "target_count": 1, "on_hit": [serde_json::to_value(&calc).unwrap()]}})).unwrap();
    let Effect::Attack(a) = bind_effect(hit_list, &ctx, false, crate::rules_vintage::RulesVintage::CURRENT) else { panic!("not an attack") };
    assert_eq!(a.modifier, 7);
    assert!(matches!(a.on_hit[0], Effect::Summon(ref s) if s.count == json!(4)));
}

fn hit(state: &mut EncounterState, id: &str, amount: i32) -> Vec<EngineEvent> {
    strike(state, "ogre", id, amount).unwrap()
}

fn end_of(state: &EncounterState, id: &str) -> EndState {
    state.combatants.iter().find(|c| c.id == id).unwrap().end_state
}

#[test]
fn a_summon_at_zero_hit_points_vanishes_and_never_dies_or_falls_unconscious() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    let events = hit(&mut state, "wolf", 40);
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
    assert_eq!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().hp, 0);
    assert!(events.iter().any(|e| e.kind == "vanish"));
    assert!(!events.iter().any(|e| e.kind == "dies" || e.kind == "unconscious"));
    assert_eq!(end_of(&state, "druid"), EndState::Active);
}

#[test]
fn losing_concentration_vanishes_only_the_summons_of_that_spell() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    let mut other = summon_effect(json!(1), SummonCommand::Free);
    other.spell_id = "other".into();
    other.stat_block["id"] = json!("bat");
    cast(&mut state, other).unwrap();
    state.combatants[1].concentration = Some("conjure".into());
    end_concentration(&mut state, &["druid".to_string()]).unwrap();
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
    assert_eq!(end_of(&state, "bat"), EndState::Active);
}

#[test]
fn a_dead_summoner_takes_its_summons_with_it() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(2), SummonCommand::Free)).unwrap();
    hit(&mut state, "druid", 500);
    assert_eq!(end_of(&state, "druid"), EndState::Dead);
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
    assert_eq!(end_of(&state, "wolf-2"), EndState::Vanished);
}

fn act(state: &mut EncounterState, actor: &str, action: &str) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(state, StepRequest::Action { actor_id: actor.into(), action_id: action.into(), target_ids: vec![], slot_level: None, extra: false, choice: None })
}

fn link(state: &EncounterState, id: &str) -> crate::encounter::SummonLink {
    state.combatants.iter().find(|c| c.id == id).unwrap().summon.clone().unwrap()
}

#[test]
fn an_uncommanded_summon_may_only_dodge_until_its_summoner_commands_it() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(2), SummonCommand::BonusAction)).unwrap();
    state.active_turn = Some("wolf".into());
    let err = act(&mut state, "wolf", "bite").unwrap_err();
    assert!(err.to_string().contains("command first or Dodge"), "{err}");
    act(&mut state, "wolf", "dodge").unwrap();
    assert!(state.combatants.iter().find(|c| c.id == "wolf").unwrap().action_economy.action_used);

    state.active_turn = Some("druid".into());
    let events = act(&mut state, "druid", "command").unwrap();
    assert!(events.iter().any(|e| e.kind == "command"));
    assert!(link(&state, "wolf").commanded && link(&state, "wolf-2").commanded);
    assert!(state.combatants[1].action_economy.bonus_action_used);
    assert!(act(&mut state, "druid", "command").is_err(), "the bonus action is spent");
}

#[test]
fn a_command_lasts_one_summon_turn() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::BonusAction)).unwrap();
    state.active_turn = Some("druid".into());
    act(&mut state, "druid", "command").unwrap();
    state.active_turn = Some("wolf".into());
    finish_turn(&mut state).unwrap();
    assert!(!link(&state, "wolf").commanded);
}

#[test]
fn only_a_summoner_of_commanded_summons_can_command() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    state.active_turn = Some("druid".into());
    assert!(act(&mut state, "druid", "command").is_err());
    state.active_turn = Some("cleric".into());
    assert!(act(&mut state, "cleric", "command").is_err());
}

#[test]
fn the_policy_gives_an_uncommanded_summon_no_plan_so_it_dodges() {
    use crate::tactics::{choose, PolicyConstants, Section};
    let mut state = party();
    let mut block = test_stat_block("wolf", "Wolf", 11, 13);
    block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "bite".into(),
        name: "Bite".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![serde_json::from_value(json!({"attack": {"modifier": 4, "reach": 5, "target_count": 1, "damage": [{"dice": "1d6", "type": "piercing"}]}})).unwrap()],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let summon = Summon { count: json!(1), command: SummonCommand::BonusAction, stat_block: serde_json::to_value(block).unwrap(), spell_id: "conjure".into(), pre_cast: false };
    cast(&mut state, summon).unwrap();
    let constants = PolicyConstants::default();
    assert!(choose(&state, "wolf", Section::Action, &constants).is_none());
    state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().summon.as_mut().unwrap().commanded = true;
    assert!(choose(&state, "wolf", Section::Action, &constants).is_some());
}

fn missing_dice_after_a_roll_by(state: &mut EncounterState, owner: &str) -> usize {
    state.settings.pc_dice = PcDice::Ask;
    player_roll(state, owner, 20, 7);
    state.player_dice.missing.len()
}

#[test]
fn a_party_summon_asks_the_user_for_its_dice_and_a_monster_summon_does_not() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().side_id = crate::encounter::PARTY_SIDE.into();
    assert_eq!(missing_dice_after_a_roll_by(&mut state.clone(), "wolf"), 1);

    let mut foe = test_combatant("troll", "wolf", 11, "enemy");
    foe.summon = state.combatants.iter().find(|c| c.id == "wolf").unwrap().summon.clone();
    state.combatants.push(foe);
    assert_eq!(missing_dice_after_a_roll_by(&mut state, "troll"), 0);
}

#[test]
fn a_summon_nested_under_a_save_failure_is_tagged_with_the_spell() {
    let inner = Effect::Summon(Summon { spell_id: String::new(), ..summon_effect(json!(1), SummonCommand::Free) });
    let save: Effect = serde_json::from_value(json!({"saving_throw": {
        "ability": "wis", "dc": 14, "half_on_success": false, "no_damage_on_success": false, "damage": [],
        "on_failure": [serde_json::to_value(&inner).unwrap()],
    }}))
    .unwrap();
    let Effect::SavingThrow(tagged) = tag_summon(save, "conjure") else { panic!("not a save") };
    let Effect::Summon(summon) = &tagged.on_failure[0] else { panic!("not a summon") };
    assert_eq!(summon.spell_id, "conjure");
}

#[test]
fn a_summoner_that_dies_of_death_saves_takes_its_summons_with_it() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::Free)).unwrap();
    let druid = state.combatants.iter_mut().find(|c| c.id == "druid").unwrap();
    druid.end_state = EndState::Unconscious;
    druid.death_saves.failures = 2;
    state.stat_blocks.iter_mut().find(|s| s.id == "druid").unwrap().stat_block.dying = true;
    for _ in 0..40 {
        death_save_turn(&mut state, "ogre", "druid");
        if end_of(&state, "druid") == EndState::Dead {
            break;
        }
    }
    assert_eq!(end_of(&state, "druid"), EndState::Dead);
    assert_eq!(end_of(&state, "wolf"), EndState::Vanished);
}

#[test]
fn a_stat_block_with_its_own_command_action_still_resolves_it() {
    let mut state = party();
    state.stat_blocks.iter_mut().find(|s| s.id == "ogre").unwrap().stat_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "command".into(),
        name: "Command".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    state.active_turn = Some("ogre".into());
    let err = act(&mut state, "ogre", "command").err().map(|e| e.to_string()).unwrap_or_default();
    assert!(!err.contains("no summons to command"), "{err}");
    state.active_turn = Some("druid".into());
    let err = act(&mut state, "druid", "command").unwrap_err().to_string();
    assert!(err.contains("no summons to command"), "{err}");
}

#[test]
fn an_uncommanded_summon_may_not_disengage_or_escape_either() {
    let mut state = party();
    cast(&mut state, summon_effect(json!(1), SummonCommand::BonusAction)).unwrap();
    state.active_turn = Some("wolf".into());
    for request in [
        StepRequest::Disengage { actor_id: "wolf".into(), extra: false },
        StepRequest::Escape { actor_id: "wolf".into(), target: None },
    ] {
        let err = step_events(&mut state, request).unwrap_err().to_string();
        assert!(err.contains("command first or Dodge"), "{err}");
    }
    state.combatants.iter_mut().find(|c| c.id == "wolf").unwrap().summon.as_mut().unwrap().commanded = true;
    step_events(&mut state, StepRequest::Disengage { actor_id: "wolf".into(), extra: false }).unwrap();
}

#[test]
fn a_summon_may_take_a_reaction_on_another_combatants_turn() {
    let mut state = party();
    let mut block = test_stat_block("wolf", "Wolf", 11, 13);
    block.reactions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "snap".into(),
        name: "Snap".into(),
        desc: None,
        kind: crate::stat_block::AbilityKind::Modeled,
        effects: vec![],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let summon = Summon { count: json!(1), command: SummonCommand::BonusAction, stat_block: serde_json::to_value(block).unwrap(), spell_id: "conjure".into(), pre_cast: false };
    cast(&mut state, summon).unwrap();
    state.active_turn = Some("ogre".into());
    let err = act(&mut state, "wolf", "snap").err().map(|e| e.to_string()).unwrap_or_default();
    assert!(!err.contains("not the active combatant") && !err.contains("command first"), "{err}");
    let err = act(&mut state, "wolf", "dodge").unwrap_err().to_string();
    assert!(err.contains("not the active combatant"), "{err}");
}

#[test]
fn a_summon_with_no_hit_points_is_refused() {
    let mut state = party();
    let mut block = test_stat_block("wisp", "Wisp", 0, 13);
    block.hit_points.average = 0;
    let summon = Summon { count: json!(1), command: SummonCommand::Free, stat_block: serde_json::to_value(block).unwrap(), spell_id: "conjure".into(), pre_cast: false };
    let err = cast(&mut state, summon.clone()).unwrap_err().to_string();
    assert!(err.contains("at least 1"), "{err}");
    assert!(summon.check(Some(0)).unwrap_err().contains("at least 1"));
}

/// A druid with an ability of its own by the id `command`, as a Command caster has, holding a summon.
fn caster_with_its_own_command() -> EncounterState {
    let mut druid = test_stat_block("druid", "Druid", 30, 12);
    druid.actions.push(serde_json::from_value(json!({"id": "command", "name": "Command", "kind": "modeled",
        "effects": [{"damage": {"dice": "1d4", "type": "psychic"}}]})).unwrap());
    let mut state = party();
    state.stat_blocks = test_encounter(vec![druid, test_stat_block("ogre", "Ogre", 59, 11)], vec![]).stat_blocks;
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CURRENT;
    cast(&mut state, summon_effect(json!(1), SummonCommand::BonusAction)).unwrap();
    state.combatants[1].action_economy = Default::default();
    state.active_turn = Some("druid".into());
    state
}

fn command_ogre(state: &mut EncounterState) {
    step_events(state, StepRequest::Action { actor_id: "druid".into(), action_id: "command".into(), target_ids: vec!["ogre".into()], slot_level: None, extra: false, choice: None }).unwrap();
}

#[test]
fn a_command_at_a_target_uses_the_casters_own_ability_and_one_at_nobody_orders_its_summons() {
    let mut state = caster_with_its_own_command();
    command_ogre(&mut state);
    assert!(state.combatants[0].hp < 59);
    assert!(state.combatants[1].action_economy.action_used);
    assert!(!state.combatants[1].action_economy.bonus_action_used && !link(&state, "wolf").commanded);

    act(&mut state, "druid", "command").unwrap();
    assert!(link(&state, "wolf").commanded);
}

#[test]
fn a_save_from_before_the_command_spell_step_still_takes_it_as_the_order() {
    let mut state = caster_with_its_own_command();
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::CommandSpell.before();
    command_ogre(&mut state);
    assert!(link(&state, "wolf").commanded);
    assert_eq!(state.combatants[0].hp, 59);
}
