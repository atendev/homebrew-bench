//! When a use with a kill band switches to a lower threat it can kill (ticket 226).
use super::*;
use serde_json::{json, Value as Json};

fn slaying_bow(dc: i32, kill: &str, also_on_failure: Vec<Json>, also_otherwise: Vec<Json>) -> AbilityEntry {
    let mut otherwise = vec![json!({"damage": {"dice": "12d8", "type": "radiant"}})];
    otherwise.extend(also_otherwise);
    let mut on_failure = vec![json!({"hit_point_bands": {"bands": [{"max": 100, "effects": [kill]}], "otherwise": otherwise}})];
    on_failure.extend(also_on_failure);
    entry(json!({"id": "bow", "name": "bow", "kind": "modeled", "effects": [{"saving_throw": {"ability": "dex", "dc": dc,
        "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": on_failure}}]}))
}

fn bow() -> AbilityEntry {
    slaying_bow(30, "dies", vec![], vec![])
}

fn stun() -> Json {
    json!({"condition": {"condition": "stunned", "duration": {"rounds": 2}}})
}

/// Enemy `a` (threat 29.2) and enemy `b`, whose sword is `b_sword`, against an ogre that holds `actions`.
fn duel(b_sword: &str, hp: [i32; 2], actions: Vec<AbilityEntry>) -> EncounterState {
    let mut state = claw_duel(["6d12", b_sword], hp);
    snapshot(&mut state, "ogre").actions = actions;
    state
}

fn bow_at(b_sword: &str, hp: [i32; 2]) -> Plan {
    choose_action(&duel(b_sword, hp, vec![bow()]), "ogre")
}

fn warded(mut state: EncounterState, bearer: &str) -> EncounterState {
    state.active_modifiers.push(serde_json::from_value(json!({"target": "death_ward", "change": "none", "remaining": {"hours": 8},
        "source": bearer, "bearer": bearer, "source_ability": "death-ward", "started_round": 1}))
    .unwrap());
    state
}

#[test]
fn a_band_kill_wins_when_it_removes_more_danger_than_damaging_the_top_threat() {
    assert_eq!(bow_at("1d4", [250, 90]).targets, ["a"]);
    assert_eq!(bow_at("1d12", [250, 90]).targets, ["a"]);
    assert_eq!(bow_at("2d12", [250, 90]).targets, ["b"]);
    let plan = bow_at("4d12", [250, 90]);
    assert_eq!(plan.targets, ["b"]);
    assert!(plan.reason.contains("kills b") && plan.reason.contains("over higher threat a"), "{}", plan.reason);
}

#[test]
fn a_save_that_can_be_passed_scales_the_kill() {
    let plan = choose_action(&duel("4d12", [250, 90], vec![slaying_bow(11, "dies", vec![], vec![])]), "ogre");
    assert_eq!(plan.targets, ["b"]);
    assert!(plan.expected_damage > 0.0 && plan.expected_damage < 90.0, "{}", plan.expected_damage);
}

#[test]
fn a_warded_target_is_no_candidate() {
    let state = warded(duel("4d12", [250, 90], vec![bow()]), "b");
    assert_eq!(choose_action(&state, "ogre").targets, ["a"]);
}

#[test]
fn a_warded_top_threat_in_the_band_is_not_kept_over_an_unwarded_kill() {
    let state = warded(duel("4d12", [90, 90], vec![bow()]), "a");
    assert_eq!(choose_action(&state, "ogre").targets, ["b"]);
}

#[test]
fn a_killable_top_threat_is_kept() {
    assert_eq!(bow_at("4d12", [90, 90]).targets, ["a"]);
}

#[test]
fn a_drop_to_zero_band_counts() {
    let state = duel("4d12", [250, 90], vec![slaying_bow(30, "drop_to_zero", vec![], vec![])]);
    assert_eq!(choose_action(&state, "ogre").targets, ["b"]);
}

#[test]
fn control_counts_toward_the_danger_removed() {
    let state = duel("4d12", [250, 90], vec![slaying_bow(30, "dies", vec![], vec![stun()])]);
    assert_eq!(choose_action(&state, "ogre").targets, ["a"]);
}

/// `b`'s drop and the Restrained on it would add up to 1.5 times its threat.
#[test]
fn the_danger_removed_stops_at_the_targets_threat() {
    let restrain = json!({"condition": {"condition": "restrained", "duration": {"rounds": 2}}});
    let state = duel("4d12", [250, 90], vec![slaying_bow(30, "drop_to_zero", vec![restrain], vec![])]);
    assert_eq!(choose_action(&state, "ogre").targets, ["a"]);
}

#[test]
fn a_switch_to_a_low_hit_point_enemy_keeps_the_use_over_a_weaker_action() {
    let smash = melee("smash", 5, "10d6");
    let state = duel("4d12", [250, 1], vec![bow(), smash]);
    let plan = choose_action(&state, "ogre");
    assert_eq!((plan.action_id.as_str(), plan.targets), ("bow", vec!["b".to_string()]));
    assert!(plan.expected_damage <= 1.0, "{}", plan.expected_damage);
}

#[test]
fn a_multiattack_whose_picks_kill_without_the_band_does_not_switch() {
    let multiattack = entry(json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled", "effects": [{"multiattack": {"steps": [
        {"choice": {"pick": 1, "options": [{"action_id": "claw", "count": 20}, {"action_id": "bow", "count": 1}]}}]}}]}));
    let mut state = duel("4d12", [250, 90], vec![multiattack]);
    let ogre = snapshot(&mut state, "ogre");
    ogre.bonus_actions.clear();
    ogre.actions.extend([melee("claw", 5, "2d8"), bow()]);
    let plan = choose_action(&state, "ogre");
    assert_eq!((plan.action_id.as_str(), plan.targets), ("multiattack", vec!["a".to_string()]));
}

#[test]
fn an_unreachable_killable_target_does_not_switch() {
    let axe = entry(json!({"id": "axe", "name": "axe", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "reach": 5, "target_count": 1,
        "damage": [{"dice": "1d8", "type": "slashing"}],
        "on_hit": [{"hit_point_bands": {"bands": [{"max": 100, "effects": ["dies"]}]}}]}}]}));
    let mut state = duel("4d12", [250, 90], vec![axe]);
    assert_eq!(choose_action(&state, "ogre").targets, ["b"]);
    combatant(&mut state, "ogre").ranges.insert("b".into(), RangeBand::Far);
    combatant(&mut state, "b").ranges.insert("ogre".into(), RangeBand::Far);
    assert_eq!(choose_action(&state, "ogre").targets, ["a"]);
}

#[test]
fn an_ordinary_attack_beside_a_weak_enemy_still_goes_at_the_top_threat() {
    let state = duel("4d12", [250, 5], vec![melee("claw", 5, "2d8")]);
    assert_eq!(choose_action(&state, "ogre").targets, ["a"]);
}

#[test]
fn a_target_that_saves_often_keeps_the_use_on_the_top_threat() {
    let mut state = duel("4d12", [250, 90], vec![slaying_bow(15, "dies", vec![], vec![])]);
    assert_eq!(choose_action(&state, "ogre").targets, ["b"]);
    snapshot(&mut state, "b").ability_scores.dexterity = 30;
    assert_eq!(choose_action(&state, "ogre").targets, ["a"]);
}

/// Engaged, the claws beat the disadvantaged bolt. Only after the step out does the bolt win the pick.
#[test]
fn a_kill_that_the_step_out_opens_still_switches() {
    let bolt = entry(json!({"id": "bolt", "name": "bolt", "kind": "modeled", "effects": [{"attack": {"modifier": 5, "range": [60, 120], "target_count": 1,
        "damage": [], "on_hit": [{"hit_point_bands": {"bands": [{"max": 100, "effects": ["dies"]}]}}]}}]}));
    let multiattack = entry(json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled", "effects": [{"multiattack": {"steps": [
        {"choice": {"pick": 1, "options": [{"action_id": "claw", "count": 8}, {"action_id": "bolt", "count": 1}]}}]}}]}));
    let mut state = duel("4d12", [250, 90], vec![multiattack]);
    let ogre = snapshot(&mut state, "ogre");
    ogre.actions.extend([melee("claw", 5, "2d8"), bolt]);
    ogre.bonus_actions = vec![entry(json!({"id": "slip", "name": "slip", "kind": "modeled", "effects": ["disengage"]}))];
    engage(&mut state, "ogre", "a");
    assert_eq!(choose_action(&state, "ogre").targets, ["b"]);
}
