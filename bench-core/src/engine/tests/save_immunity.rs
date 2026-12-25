//! `immunity_after_success` on stat block abilities (ADR 0005).
use super::*;
use crate::encounter::SaveImmunity;
use crate::rules_vintage::RulesVintage;
use crate::tactics::{choose, PolicyConstants, Section};

fn save(dc: i32) -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "wis", "dc": dc, "half_on_success": false, "no_damage_on_success": true,
        "immunity_after_success": true, "damage": [], "on_failure": [{"condition": {"condition": "frightened", "duration": "until_end_of_source_next_turn"}}]}})
}

fn glare(id: &str, dc: i32) -> crate::stat_block::AbilityEntry {
    ability(id, vec![fx(save(dc))], None)
}

fn bite(id: &str, dc: i32) -> crate::stat_block::AbilityEntry {
    ability(id, vec![fx(serde_json::json!({"attack": {"modifier": 100, "reach": 5, "target_count": 1, "damage": [{"dice": "1d1", "modifier": 3, "type": "piercing"}], "on_hit": [save(dc)]}}))], None)
}

/// `mummy1` and `mummy2` share `actions`, against the `mage` and the `pc`.
fn crypt(actions: Vec<crate::stat_block::AbilityEntry>) -> EncounterState {
    let mage = test_stat_block("mage", "Mage", 500, 1);
    let mut state = crate::testing::arena(mage, 500, &[("mummy1", "Mummy"), ("mummy2", "Mummy")], vec![pc_block("pc", 500)]);
    for snapshot in state.stat_blocks.iter_mut().filter(|s| s.id.starts_with("mummy")) {
        snapshot.stat_block.actions = actions.clone();
    }
    state.settings.rules_vintage = RulesVintage::CURRENT;
    turn(&mut state, "mummy1");
    state
}

fn turn(state: &mut EncounterState, who: &str) {
    state.active_turn = Some(who.into());
    let i = combatant_index(state, who);
    state.combatants[i].action_economy = Default::default();
}

fn use_on(state: &mut EncounterState, who: &str, action: &str, targets: &[&str]) -> Vec<EngineEvent> {
    turn(state, who);
    act(state, who, action, targets).unwrap()
}

fn refused(state: &mut EncounterState, who: &str, action: &str, target: &str) -> String {
    turn(state, who);
    let ids = vec![target.to_string()];
    crate::engine::check_action_targets(state, who, action, None, &ids).unwrap_err()
}

fn saves(events: &[EngineEvent]) -> usize {
    events.iter().filter(|e| e.kind == "save").count()
}

fn records(state: &EncounterState) -> Vec<(&str, &str, &str)> {
    state.aura_immunities.iter().map(|i| (i.creature.as_str(), i.bearer.as_str(), i.trait_id.as_str())).collect()
}

#[test]
fn a_success_bars_that_creature_from_that_monsters_ability_only() {
    let mut state = crypt(vec![glare("glare", 1), glare("stare", 1)]);
    use_on(&mut state, "mummy1", "glare", &["pc"]);
    assert_eq!(records(&state), [("pc", "mummy1", "glare")]);
    let again = use_on(&mut state, "mummy1", "glare", &["pc", "mage"]);
    assert_eq!((saves(&again), again.iter().filter(|e| e.kind == "no_effect").count()), (1, 1));
    assert!(refused(&mut state, "mummy1", "glare", "pc").contains("pc is immune"));
    assert_eq!(saves(&use_on(&mut state, "mummy1", "stare", &["pc"])), 1);
    assert_eq!(saves(&use_on(&mut state, "mummy2", "glare", &["pc"])), 1);
}

#[test]
fn a_failure_records_nothing_and_a_later_repeat_save_success_records_nothing() {
    let mut entry = serde_json::to_value(save(30)).unwrap();
    entry["saving_throw"]["on_failure"] = serde_json::json!([{"condition": {"condition": "frightened", "duration": {"until_save": {"ability": "wis", "dc": 1}}}}]);
    let mut state = crypt(vec![ability("glare", vec![fx(entry)], None)]);
    use_on(&mut state, "mummy1", "glare", &["pc"]);
    turn(&mut state, "pc");
    step_events(&mut state, StepRequest::end_turn()).unwrap();
    assert!(state.combatants[combatant_index(&state, "pc")].conditions.is_empty());
    assert_eq!(records(&state), []);
}

#[test]
fn a_save_written_at_the_step_before_records_nothing() {
    let mut state = crypt(vec![glare("glare", 1)]);
    state.settings.rules_vintage = RulesVintage::SaveImmunity.before();
    use_on(&mut state, "mummy1", "glare", &["pc"]);
    assert_eq!(saves(&use_on(&mut state, "mummy1", "glare", &["pc"])), 1);
    assert_eq!(records(&state), []);
}

#[test]
fn a_multiattack_step_and_the_ability_alone_share_a_record() {
    let both = ability("both", vec![fx(serde_json::json!({"multiattack": {"steps": [{"action": {"action_id": "glare", "count": 1}}]}}))], None);
    let mut state = crypt(vec![both, glare("glare", 1)]);
    use_on(&mut state, "mummy1", "both", &["pc"]);
    assert_eq!(records(&state), [("pc", "mummy1", "glare")]);
    assert_eq!(saves(&use_on(&mut state, "mummy1", "both", &["pc"])), 0);
    assert!(refused(&mut state, "mummy1", "glare", "pc").contains("immune"));
}

#[test]
fn an_area_skips_its_immune_creature_and_is_not_refused() {
    let wail = ability("wail", vec![fx(serde_json::json!({"area": {"area": {"emanation": {"radius": 30}}, "origin": "self_", "effect": save(1)}}))], None);
    let mut state = crypt(vec![wail]);
    use_on(&mut state, "mummy1", "wail", &["pc"]);
    let ids = vec!["pc".to_string()];
    crate::engine::check_action_targets(&state, "mummy1", "wail", None, &ids).unwrap();
    let events = use_on(&mut state, "mummy1", "wail", &["pc", "mage"]);
    assert_eq!(saves(&events), 1);
}

#[test]
fn an_on_hit_save_is_skipped_but_the_attack_damage_lands() {
    let mut state = crypt(vec![bite("bite", 1)]);
    use_on(&mut state, "mummy1", "bite", &["pc"]);
    let before = hp(&state, "pc");
    let events = use_on(&mut state, "mummy1", "bite", &["pc"]);
    assert_eq!((saves(&events), records(&state).len()), (0, 1));
    assert!(hp(&state, "pc") < before);
}

#[test]
fn an_opportunity_attacks_on_hit_save_records_against_that_attack() {
    let mut state = crypt(vec![bite("bite", 1)]);
    crate::testing::engage(&mut state, "pc", "mummy1");
    turn(&mut state, "pc");
    let taken = [OpportunityAttack { reactor_id: "mummy1".into(), attack_id: Some("bite".into()) }];
    crate::testing::move_step(&mut state, "pc", None, RangeBand::Far, 35, &taken, &[]).unwrap();
    assert_eq!(records(&state), [("pc", "mummy1", "bite")]);
}

#[test]
fn a_bonus_action_a_reaction_and_a_legendary_action_record_their_own_ability() {
    let mut state = crypt(vec![]);
    let block = &mut state.stat_blocks.iter_mut().find(|s| s.id == "mummy1").unwrap().stat_block;
    block.bonus_actions = vec![glare("bonus", 1)];
    block.reactions = vec![glare("react", 1)];
    block.legendary_actions = vec![glare("legend", 1)];
    block.legendary_uses_per_round = 3;
    use_on(&mut state, "mummy1", "bonus", &["pc"]);
    use_on(&mut state, "mummy1", "react", &["pc"]);
    turn(&mut state, "pc");
    let legendary = vec![LegendaryUse { holder_id: "mummy1".into(), action_id: "legend".into(), target_ids: vec!["pc".into()] }];
    step_events(&mut state, StepRequest::EndTurn { legendary: legendary.clone() }).unwrap();
    assert_eq!(records(&state), [("pc", "mummy1", "bonus"), ("pc", "mummy1", "react"), ("pc", "mummy1", "legend")]);
    turn(&mut state, "pc");
    let refusal = step_events(&mut state, StepRequest::EndTurn { legendary }).unwrap_err();
    assert!(refusal.to_string().contains("immune"), "{refusal}");
}

#[test]
fn an_ability_that_casts_keeps_its_own_id_for_the_save_after_the_cast() {
    let gaze = ability("gaze", vec![fx(serde_json::json!({"cast": {"spell_id": "shield", "slot_level": 1, "upcast": false}})), fx(save(1))], None);
    let mut state = crypt(vec![gaze]);
    use_on(&mut state, "mummy1", "gaze", &["pc"]);
    assert_eq!(records(&state), [("pc", "mummy1", "gaze")]);
}

#[test]
fn a_shield_between_the_roll_and_the_on_hit_save_leaves_the_save_with_the_attack() {
    let on_hit = fx(save(1));
    let mut base = ogre_on_caster(|roll, _| roll == 20);
    base.settings.rules_vintage = RulesVintage::CURRENT;
    for snapshot in &mut base.stat_blocks {
        for entry in snapshot.stat_block.actions.iter_mut().filter(|a| a.id == "greatclub") {
            let Effect::Attack(attack) = &mut entry.effects[0] else { panic!("attack") };
            attack.on_hit = vec![on_hit.clone()];
        }
    }
    for answers in [vec![ReactionAnswer::Take("shield".into())], vec![]] {
        let waits = answers.is_empty();
        let mut state = answering(&base, answers);
        act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
        if waits {
            assert!(state.reactions.waiting.is_some());
            state = answering(&base, vec![ReactionAnswer::Take("shield".into())]);
            act(&mut state, "ogre", "greatclub", &[CASTER]).unwrap();
        }
        assert_eq!(records(&state), [(CASTER, "ogre", "greatclub")]);
        assert_eq!(state.resolving, None);
    }
}

#[test]
fn the_planner_turns_to_a_creature_that_is_not_immune() {
    let mut entry = save(15);
    entry["saving_throw"]["damage"] = serde_json::json!([{"dice": "2d6", "type": "psychic", "modifier": 0}]);
    let mut state = crypt(vec![ability("glare", vec![fx(entry)], None)]);
    let pick = |state: &EncounterState| choose(state, "mummy1", Section::Action, &PolicyConstants::default()).map(|p| p.targets);
    let first = pick(&state).unwrap().remove(0);
    state.aura_immunities.push(SaveImmunity { creature: first.clone(), bearer: "mummy1".into(), trait_id: "glare".into() });
    let other = if first == "pc" { "mage" } else { "pc" };
    assert_eq!(pick(&state).unwrap(), [other]);
    state.aura_immunities.push(SaveImmunity { creature: other.into(), bearer: "mummy1".into(), trait_id: "glare".into() });
    assert_eq!(pick(&state), None);
}

#[test]
fn only_one_direct_area_or_on_hit_save_of_an_ability_may_grant_immunity() {
    let marked = save(10);
    let plain = |key: &str, inner: serde_json::Value| {
        let mut outer = save(10);
        outer["saving_throw"]["immunity_after_success"] = false.into();
        outer["saving_throw"][key] = serde_json::json!([inner]);
        outer
    };
    let check = |effects: Vec<serde_json::Value>| Effect::check_ability_immunity(&effects.into_iter().map(fx).collect::<Vec<_>>());
    check(vec![marked.clone()]).unwrap();
    check(vec![serde_json::json!({"area": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "effect": marked}})]).unwrap();
    let attack = |on_hit: Vec<serde_json::Value>| serde_json::json!({"attack": {"modifier": 1, "reach": 5, "target_count": 1, "damage": [], "on_hit": on_hit}});
    check(vec![attack(vec![marked.clone()])]).unwrap();
    assert!(check(vec![marked.clone(), marked.clone()]).is_err());
    assert!(check(vec![attack(vec![marked.clone()]), marked.clone()]).is_err());
    assert!(check(vec![plain("on_failure", marked.clone())]).is_err());
    assert!(check(vec![attack(vec![plain("on_failure", marked.clone())])]).is_err());
    assert!(check(vec![serde_json::json!({"choose_one": {"options": [{"id": "a", "name": "A", "effects": [marked]}, {"id": "b", "name": "B", "effects": []}]}})]).is_err());
    for modifier_list in ["on_end", "on_turn_start"] {
        let modifier = serde_json::json!({"timed_modifier": {"target": "armor_class", "change": {"add": 1}, "duration": {"rounds": 1}, "bearer": "target", modifier_list: [marked]}});
        assert!(check(vec![modifier]).is_err(), "{modifier_list}");
    }
    assert!(check(vec![serde_json::json!({"hit_point_bands": {"bands": [{"max": 10, "effects": [marked]}]}})]).is_err());
}

#[test]
fn a_stat_block_loads_the_key_on_an_action_and_refuses_it_on_a_trait() {
    let block = |list: &str| {
        let mut block = serde_json::to_value(test_stat_block("mummy", "Mummy", 10, 10)).unwrap();
        block[list] = serde_json::json!([serde_json::to_value(glare("glare", 10)).unwrap()]);
        serde_json::from_value::<StatBlock>(block)
    };
    for list in ["actions", "bonus_actions", "reactions", "legendary_actions"] {
        block(list).unwrap();
    }
    assert!(block("traits").unwrap_err().to_string().contains("immunity_after_success"));
}
