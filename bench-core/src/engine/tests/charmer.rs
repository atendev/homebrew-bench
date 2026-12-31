use super::*;
use crate::rules_vintage::RulesVintage;
use crate::tactics::{choose, zone_repick, PolicyConstants, Section};
use crate::effect::ReactionTrigger;
use crate::testing::homebrew_spell;
use serde_json::{json, Value};

fn attack() -> Value {
    json!({"attack": {"modifier": 20, "reach": 5, "target_count": 1, "damage": [{"dice": "1d4", "type": "slashing"}]}})
}

fn save(on_failure: Value) -> Value {
    json!({"saving_throw": {"ability": "wis", "dc": 30, "damage": [], "half_on_success": false, "no_damage_on_success": false, "on_failure": on_failure}})
}

fn entry(id: &str, effects: Vec<Value>) -> crate::stat_block::AbilityEntry {
    ability(id, effects.into_iter().map(fx).collect(), None)
}

/// `a` (ally) has `actions` and is Charmed by each of `sources`; `b` and `c` are enemies and `d`
/// is its own ally. All stand engaged.
fn charmed(sources: &[Option<&str>], actions: Vec<crate::stat_block::AbilityEntry>) -> EncounterState {
    let mut blocks = ["a", "b", "c", "d"].map(|id| test_stat_block(id, id, 40, 10)).to_vec();
    blocks[0].actions = actions;
    let fighter = |id: &str, hp, side| test_combatant(id, id, hp, side);
    let mut state = test_encounter(blocks, vec![fighter("a", 40, "ally"), fighter("b", 40, "enemy"), fighter("c", 40, "enemy"), fighter("d", 40, "ally")]);
    let ids = ["a", "b", "c", "d"];
    for (i, c) in state.combatants.iter_mut().enumerate() {
        c.engagement = ids.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, id)| id.to_string()).collect();
    }
    state.settings.rules_vintage = RulesVintage::CharmerBan;
    state.combatants[0].conditions = sources.iter().map(|s| sourced(Condition::Charmed, *s)).collect();
    state
}

fn refused(state: &mut EncounterState, action: &str, targets: &[&str]) -> String {
    let before = serde_json::to_value(&*state).unwrap();
    let error = act(state, "a", action, targets).unwrap_err().to_string();
    assert_eq!(serde_json::to_value(&*state).unwrap(), before, "a refused use changes nothing");
    error
}

#[test]
fn every_harmful_kind_of_use_is_refused_at_the_charmer_and_taken_at_another() {
    let condition = |c: &str| json!({"condition": {"condition": c, "duration": {"rounds": 1}}});
    let harmful = [
        attack(),
        save(json!([])),
        json!({"damage": {"dice": "1d4", "type": "fire"}}),
        json!({"hit_point_bands": {"bands": [{"max": 100, "effects": ["dies"]}]}}),
        json!("dies"),
        json!("drop_to_zero"),
        json!({"vanishes": {}}),
        json!({"grapple": {"escape_dc": 10}}),
        json!({"counter_spell": {"dc": 10}}),
        json!("break_concentration"),
        json!({"forced_move": {"feet": 10, "direction": "away"}}),
        json!("forced_dodge"),
        condition("prone"),
        json!({"timed_modifier": {"bearer": "target", "target": {"extra_damage": {"dice": "1d6", "type": "necrotic", "from": "source"}}, "change": "none", "duration": {"rounds": 1}}}),
    ];
    for effect in harmful {
        let mut state = charmed(&[Some("b")], vec![entry("use", vec![effect.clone()])]);
        let error = refused(&mut state, "use", &["b"]);
        assert!(error.contains("Charmed by b") && error.contains("override"), "{effect}: {error}");
        let block = &state.stat_blocks[0].stat_block;
        assert!(crate::engine::charm_harms(RulesVintage::CURRENT, block, &state.spell_book().unwrap(), &block.actions[0].effects), "{effect}");
    }
    for effect in [json!({"heal": {"modifier": 3}}), condition("invisible"), json!({"temp_hp": {"dice": "1d4"}})] {
        let mut state = charmed(&[Some("b")], vec![entry("use", vec![effect.clone()])]);
        act(&mut state, "a", "use", &["b"]).unwrap_or_else(|e| panic!("{effect}: {e}"));
    }
    let mut state = charmed(&[Some("b")], vec![entry("use", vec![attack()])]);
    act(&mut state, "a", "use", &["c"]).unwrap();
}

#[test]
fn harm_nested_in_a_cast_a_multiattack_step_a_choice_or_a_delay_is_found() {
    let delayed = homebrew_spell("late", 0, "action", json!({
        "effects": [{"heal": {"modifier": 1}}],
        "delayed": [{"delay": "until_end_of_next_turn", "trigger": "always", "effect": {"damage": {"dice": "1d4", "magical": true, "type": "fire"}}}],
    }));
    let actions = vec![
        entry("cast", vec![json!({"cast": {"spell_id": "zap", "upcast": false}})]),
        entry("late", vec![json!({"cast": {"spell_id": "late", "upcast": false}})]),
        entry("bite", vec![attack()]),
        entry("multi", vec![json!({"multiattack": {"steps": [{"action": {"action_id": "bite", "count": 2}}]}})]),
        entry("either", vec![json!({"choose_one": {"options": [{"id": "hurt", "effects": [attack()]}, {"id": "mend", "effects": [{"heal": {"modifier": 1}}]}]}})]),
    ];
    let mut state = charmed(&[Some("b")], actions);
    state.homebrew_spells = vec![homebrew_spell("zap", 0, "action", json!({})), delayed];
    for action in ["cast", "late", "multi"] {
        assert!(refused(&mut state, action, &["b"]).contains("Charmed by b"), "{action}");
    }
    let choose = |state: &mut EncounterState, option: &str| {
        step_events(state, StepRequest::Action { actor_id: "a".into(), action_id: "either".into(), target_ids: vec!["b".into()], slot_level: None, extra: false, choice: Some(option.into()) })
    };
    assert!(choose(&mut state, "hurt").unwrap_err().to_string().contains("Charmed by b"));
    choose(&mut state, "mend").unwrap();
}

#[test]
fn every_charmer_is_protected_and_an_unrecorded_one_bars_nothing() {
    let mut state = charmed(&[Some("b"), Some("c")], vec![entry("bite", vec![attack()])]);
    assert!(refused(&mut state, "bite", &["b"]).contains("Charmed by b"));
    assert!(refused(&mut state, "bite", &["c"]).contains("Charmed by c"));
    let mut state = charmed(&[None], vec![entry("bite", vec![attack()])]);
    let events = act(&mut state, "a", "bite", &["b"]).unwrap();
    assert!(events.iter().any(|e| e.message == "ASSUMPTION a is Charmed with no source recorded, so no target is barred"), "{events:?}");
}

#[test]
fn an_older_save_still_attacks_its_charmer() {
    let mut state = charmed(&[Some("b")], vec![entry("bite", vec![attack()])]);
    state.settings.rules_vintage = RulesVintage::CharmerBan.before();
    act(&mut state, "a", "bite", &["b"]).unwrap();
}

#[test]
fn an_area_refused_in_live_says_when_to_leave_the_charmer_out() {
    let mut burn = save(json!([]));
    burn["saving_throw"]["damage"] = json!([{"dice": "2d6", "type": "fire"}]);
    let area = json!({"area": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "effect": burn}});
    let mut state = charmed(&[Some("b")], vec![entry("blast", vec![area])]);
    let error = refused(&mut state, "blast", &["c", "b"]);
    assert!(error.contains("placed clear of it"), "{error}");
    let plan = choose(&state, "a", Section::Action, &PolicyConstants::default()).expect("the blast still hits c");
    assert!(plan.targets.contains(&"c".to_string()) && !plan.targets.contains(&"b".to_string()), "{plan:?}");
}

#[test]
fn a_planned_attack_passes_over_the_charmer_and_a_lone_charmer_gets_none() {
    let mut state = charmed(&[Some("b")], vec![entry("bite", vec![attack()])]);
    let plan = choose(&state, "a", Section::Action, &PolicyConstants::default()).expect("a plan against c");
    assert_eq!(plan.targets, ["c"]);
    state.combatants[2].end_state = EndState::Dead;
    assert!(choose(&state, "a", Section::Action, &PolicyConstants::default()).is_none());
}

#[test]
fn a_running_zone_keeps_its_charmer_and_never_adds_it() {
    let zap = homebrew_spell("cloud", 0, "action", json!({
        "effects": [{"zone": {"origin": "target_point", "area": {"sphere": {"radius": 20}}, "on": ["source_start_turn"], "effect": save(json!([])), "movable": true}}],
        "concentration": true,
    }));
    let mut state = charmed(&[], vec![entry("cloud", vec![json!({"cast": {"spell_id": "cloud", "upcast": false}})])]);
    state.homebrew_spells = vec![zap];
    act(&mut state, "a", "cloud", &["b"]).unwrap();
    state.combatants[0].conditions = vec![sourced(Condition::Charmed, Some("b"))];
    let zone = state.zones[0].id.clone();
    assert!(zone_repick(&state, &zone, &PolicyConstants::default()).unwrap().contains(&"b".to_string()));
    let mut running = state.clone();
    let events: Vec<EngineEvent> = (0..4).flat_map(|_| step_events(&mut running, StepRequest::end_turn()).unwrap()).collect();
    assert!(events.iter().any(|e| e.kind == "save" && e.target_id.as_deref() == Some("b")), "{events:?}");
    let mut again = state.clone();
    again.combatants[0].action_economy.action_used = false;
    again.zones.clear();
    assert!(refused(&mut again, "cloud", &["b"]).contains("placed clear of it"));
    state.zones[0].members = vec!["c".into()];
    assert!(!zone_repick(&state, &zone, &PolicyConstants::default()).unwrap().contains(&"b".to_string()));
}

#[test]
fn no_opportunity_attack_opens_against_the_charmer() {
    let state = charmed(&[Some("b")], vec![entry("bite", vec![attack()])]);
    assert!(!crate::engine::opportunity_eligible(&state, "a", "b"));
    assert!(crate::engine::opportunity_eligible(&state, "a", "c"));
}

#[test]
fn a_reaction_that_harms_the_charmer_is_refused_and_a_self_ward_is_not() {
    let ward = json!({"timed_modifier": {"bearer": "self", "target": "armor_class", "change": {"add": 5}, "duration": {"rounds": 1}}});
    let state = charmed(&[Some("b")], vec![]);
    let allowed = |effect: Value| crate::engine::reaction_refusal(&state, "a", &entry("react", vec![effect]), &["b".into()]).is_ok();
    assert!(!allowed(json!({"counter_spell": {"dc": 10}})));
    assert!(!allowed(save(json!([]))));
    assert!(allowed(ward));
}

#[test]
fn neither_a_spell_cast_window_nor_a_hit_window_offers_harm_at_the_charmer() {
    let reaction = |id: &str, trigger: Value, effect: Value| {
        let mut reaction = entry(id, vec![effect]);
        reaction.trigger = Some(serde_json::from_value::<ReactionTrigger>(trigger).unwrap());
        reaction
    };
    let ward = json!({"timed_modifier": {"bearer": "self", "target": "armor_class", "change": {"add": 5}, "duration": {"rounds": 1}}});
    let mut state = charmed(&[Some("b")], vec![]);
    let cast = json!({"spell_cast": {"caster": "enemy", "within_feet": 60}});
    let hit = json!({"hit_by_attack_roll": {"attack": "any"}});
    state.stat_blocks[0].stat_block.reactions =
        vec![reaction("counter", cast, json!({"counter_spell": {"dc": 10}})), reaction("rebuke", hit.clone(), save(json!([]))), reaction("ward", hit, ward)];
    let attack: crate::effect::Attack = serde_json::from_value(attack()["attack"].clone()).unwrap();
    let offered = |attacker: usize| {
        let id = state.combatants[attacker].id.clone();
        let casts = crate::engine::reaction::spell_cast_windows(&state, attacker, "zap", 0, &[], None);
        let trigger = WindowTrigger::Hit { attacker_id: id, total: 20, ac: 10, critical: false };
        let hit = crate::engine::reaction::hit_window(&state, 0, &attack, trigger);
        casts.into_iter().chain(hit).flat_map(|w| w.options).map(|o| o.id).collect::<Vec<_>>()
    };
    assert_eq!(offered(1), ["ward"]);
    assert_eq!(offered(2), ["counter", "rebuke", "ward"]);
}

#[test]
fn a_legendary_action_at_the_charmer_is_refused_before_a_use_is_spent() {
    let mut state = legendary_encounter();
    state.settings.rules_vintage = RulesVintage::CharmerBan;
    state.combatants[1].conditions = vec![sourced(Condition::Charmed, Some("pc"))];
    let before = serde_json::to_value(&state).unwrap();
    let error = end_turn_with(&mut state, vec![lu("dragon", "tail", &["pc"])]).unwrap_err().to_string();
    assert!(error.contains("Charmed by pc"), "{error}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
    end_turn_with(&mut state, vec![lu("dragon", "tail", &["knight"])]).unwrap();
}

#[test]
fn a_downed_creature_takes_no_more_attacks_when_only_the_charmer_is_left() {
    let mut state = charmed(&[Some("b")], vec![entry("bite", vec![attack()]), entry("multi", vec![json!({"multiattack": {"steps": [{"action": {"action_id": "bite", "count": 3}}]}})])]);
    state.player_dice.retarget_downed = true;
    state.combatants[2].hp = 1;
    let events = act(&mut state, "a", "multi", &["c"]).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "attack").count(), 1, "{events:?}");
    assert_eq!(events.iter().filter(|e| e.message == "a is Charmed by b, so its attack on it is skipped").count(), 2, "{events:?}");
}

#[test]
fn a_creature_charmed_partway_through_a_multiattack_skips_the_rest() {
    let spines = json!({"multiattack": {"steps": [{"action": {"action_id": "bite", "count": 2}}, {"action": {"action_id": "glare", "count": 1}}]}});
    let mut state = charmed(&[], vec![entry("bite", vec![attack()]), entry("glare", vec![save(json!([]))]), entry("multi", vec![spines])]);
    let mut rebuke = entry("beguile", vec![save(json!([{"condition": {"condition": "charmed", "duration": {"rounds": 1}}}]))]);
    rebuke.trigger = Some(serde_json::from_value::<ReactionTrigger>(json!({"hit_by_attack_roll": {"attack": "any"}})).unwrap());
    state.stat_blocks[1].stat_block.reactions = vec![rebuke];
    state.settings.pc_dice = crate::encounter::PcDice::Ask;
    state.stat_blocks[0].stat_block.class = Some("fighter".into());
    state.player_dice.faces = [15, 2, 3, 15, 2].into();
    let mut state = answering(&state, vec![ReactionAnswer::Take("beguile".into())]);
    let events = act(&mut state, "a", "multi", &["b"]).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "attack").count(), 1, "{events:?}");
    assert_eq!(events.iter().filter(|e| e.message.contains("skipped")).count(), 2, "{events:?}");
    assert_eq!(state.player_dice.faces, [15, 2], "a skipped attack draws none of the entered dice");
}

#[test]
fn a_drawn_attack_never_falls_on_the_charmer() {
    let table = ModifierTarget::BehaviorTable { die: 1, rows: vec![crate::effect::BehaviorRow { from: 1, to: 1, behavior: crate::effect::Behavior::AttackRandom }] };
    let confused = |sources: &[Option<&str>]| {
        let mut state = charmed(sources, vec![entry("bite", vec![attack()])]);
        state.active_modifiers.push(dice("a", "confusion", table.clone(), ModifierChange::None));
        state
    };
    for seed in 0..8 {
        let mut state = confused(&[Some("b")]);
        state.rng.cursor = seed;
        crate::engine::behavior::roll_turn(&mut state, "a", false, &mut Vec::new()).unwrap();
        assert_eq!(state.turn_behavior.as_ref().unwrap().target.as_deref(), Some("c"));
    }
    let mut state = confused(&[]);
    crate::engine::behavior::roll_turn(&mut state, "a", false, &mut Vec::new()).unwrap();
    let drawn = state.turn_behavior.as_ref().unwrap().target.clone().unwrap();
    assert!(step_events(&mut state.clone(), StepRequest::EndTurn { legendary: vec![] }).is_err(), "it owes the attack");
    state.combatants[0].conditions = vec![sourced(Condition::Charmed, Some(&drawn))];
    step_events(&mut state, StepRequest::EndTurn { legendary: vec![] }).unwrap();
}

#[test]
fn a_new_harmful_aura_leaves_its_bearers_charmer_out_for_good() {
    let guard = homebrew_spell("guard", 0, "action", json!({
        "effects": [{"zone": {"origin": "self_", "area": {"emanation": {"radius": 15}}, "on": ["end_turn"], "spares": "chosen", "effect": save(json!([{"condition": {"condition": "prone", "duration": {"rounds": 1}}}]))}}],
        "concentration": true,
    }));
    let mut state = charmed(&[Some("b")], vec![entry("guard", vec![json!({"cast": {"spell_id": "guard", "upcast": false}})])]);
    state.homebrew_spells = vec![guard];
    let mut planned = state.clone();
    act(&mut state, "a", "guard", &[]).unwrap();
    let roster = |s: &EncounterState| s.zones[0].members.iter().chain(&s.zones[0].fill).cloned().collect::<Vec<_>>();
    assert!(roster(&state).contains(&"c".into()) && !roster(&state).contains(&"b".into()), "{:?}", roster(&state));
    step_events(&mut state, StepRequest::Move { actor_id: "a".into(), band: RangeBand::Near, target_id: Some("d".into()), feet: 30, opportunity: vec![], declined: vec![] }).unwrap();
    assert!(!roster(&state).contains(&"b".into()), "a move reads the aura again: {:?}", roster(&state));

    planned.combatants[2].end_state = EndState::Dead;
    assert!(choose(&planned, "a", Section::Action, &PolicyConstants::default()).is_none(), "an aura that only the charmer stands in is not worth casting");
}
