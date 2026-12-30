use super::*;
use serde_json::{json, Value};

/// A pincer that always lands `grapple` short of a natural 1.
fn pincer(id: &str, reach: u32, grapple: Value) -> crate::stat_block::AbilityEntry {
    ability(
        id,
        vec![fx(json!({"attack": {"modifier": 100, "reach": reach, "target_count": 1,
            "damage": [{"dice": "1d4", "type": "piercing"}], "on_hit": [{"grapple": grapple}]}}))],
        None,
    )
}

fn set_band(state: &mut EncounterState, a: &str, b: &str, band: RangeBand) {
    for (from, to) in [(a, b), (b, a)] {
        let c = state.combatants.iter_mut().find(|c| c.id == from).unwrap();
        c.ranges.insert(to.into(), band);
        c.engagement.retain(|id| id != to);
        if band == RangeBand::Engaged {
            c.engagement.push(to.into());
        }
    }
}

/// `crab` and `eel` carry `grapple` on a pincer against `pc`, `squire` and `page`, all engaged.
fn pit(grapple: Value, setup: impl FnOnce(&mut StatBlock)) -> EncounterState {
    let grappler = |id: &str| {
        let mut block = test_stat_block(id, id, 500, 10);
        block.actions.push(pincer("pincer", 5, grapple.clone()));
        block
    };
    let mut pc = pc_block("pc", 500);
    pc.actions.push(ability("stun", vec![fx(json!({"condition": {"condition": "stunned", "duration": "permanent"}}))], None));
    pc.actions.push(ability("fell", vec![fx(json!("drop_to_zero"))], None));
    pc.actions.push(ability("blink", vec![fx(json!({"teleport": {"range": 30, "destination": "away"}}))], None));
    pc.actions.push(ability("shove", vec![fx(json!({"forced_move": {"feet": 30, "direction": "push"}}))], None));
    setup(&mut pc);
    let mut crab = grappler("crab");
    crab.actions.push(ability("blink", vec![fx(json!({"teleport": {"range": 30, "destination": "away"}}))], None));
    let mut state = test_encounter(
        vec![pc, pc_block("squire", 500), pc_block("page", 500), crab, grappler("eel")],
        vec![
            test_combatant("pc", "pc", 500, "ally"),
            test_combatant("squire", "squire", 500, "ally"),
            test_combatant("page", "page", 500, "ally"),
            test_combatant("crab", "crab", 500, "enemy"),
            test_combatant("eel", "eel", 500, "enemy"),
        ],
    );
    for foe in ["crab", "eel"] {
        for hero in ["pc", "squire", "page"] {
            set_band(&mut state, foe, hero, RangeBand::Engaged);
        }
    }
    state
}

fn crab_pit() -> EncounterState {
    pit(json!({"escape_dc": 14}), |_| {})
}

/// Uses `action` until an attack of it is not the natural 1 that misses.
fn use_on(state: &mut EncounterState, actor: &str, action: &str, target: &str) -> Vec<EngineEvent> {
    loop {
        state.combatants.iter_mut().for_each(|c| c.action_economy = Default::default());
        state.active_turn = Some(actor.into());
        let events = act(state, actor, action, &[target]).unwrap();
        if !events.iter().any(|e| e.kind == "attack" && e.roll == Some(1)) {
            return events;
        }
    }
}

fn held(state: &EncounterState, id: &str) -> Vec<Condition> {
    state.combatants.iter().find(|c| c.id == id).unwrap().conditions.iter().map(|c| c.condition).collect()
}

fn refused_with(events: &[EngineEvent], why: &str) {
    assert!(events.iter().any(|e| e.kind == "no_effect" && e.message.contains(why)), "{events:?}");
}

#[test]
fn a_hit_grapples_and_names_the_escape_dc() {
    let mut state = crab_pit();
    let events = use_on(&mut state, "crab", "pincer", "pc");
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
    assert!(events.iter().any(|e| e.message == "pc is grappled by crab (escape DC 14)"), "{events:?}");
}

#[test]
fn a_target_a_size_too_large_takes_the_damage_and_is_not_grappled() {
    let mut state = pit(json!({"escape_dc": 14, "max_size": "small"}), |_| {});
    let events = use_on(&mut state, "crab", "pincer", "pc");
    refused_with(&events, "it is too large");
    assert!(held(&state, "pc").is_empty());
    assert!(state.combatants[0].hp < 500);
}

#[test]
fn a_third_target_is_not_held_by_an_ability_that_holds_two() {
    let mut state = pit(json!({"escape_dc": 14, "holds": 2}), |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    use_on(&mut state, "crab", "pincer", "squire");
    refused_with(&use_on(&mut state, "crab", "pincer", "page"), "holds all it can");
    assert!(held(&state, "page").is_empty());
}

#[test]
fn a_second_hit_on_a_held_target_only_deals_damage() {
    let mut state = pit(json!({"escape_dc": 14, "holds": 2}), |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    let before = state.combatants[0].hp;
    refused_with(&use_on(&mut state, "crab", "pincer", "pc"), "already holds it");
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
    assert!(state.combatants[0].hp < before);
    use_on(&mut state, "crab", "pincer", "squire");
    assert_eq!(held(&state, "squire"), [Condition::Grappled]);
}

#[test]
fn immunity_to_grappled_stops_the_grapple() {
    let mut state = pit(json!({"escape_dc": 14, "also": ["restrained"]}), |pc| pc.condition_immunities.push(Condition::Grappled));
    refused_with(&use_on(&mut state, "crab", "pincer", "pc"), "immune to Grappled");
    assert!(held(&state, "pc").is_empty());
}

#[test]
fn immunity_to_a_condition_in_also_drops_only_that_condition() {
    let mut state = pit(json!({"escape_dc": 14, "also": ["restrained"]}), |pc| pc.condition_immunities.push(Condition::Restrained));
    use_on(&mut state, "crab", "pincer", "pc");
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
}

#[test]
fn an_escape_ends_every_condition_of_its_own_grapple_and_no_other_grapplers() {
    let mut state = pit(json!({"escape_dc": 1, "also": ["restrained"]}), |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    use_on(&mut state, "eel", "pincer", "pc");
    state.combatants[0].action_economy = Default::default();
    state.active_turn = Some("pc".into());
    step_events(&mut state, StepRequest::Escape { actor_id: "pc".into(), target: None }).unwrap();
    let left: Vec<_> = state.combatants[0].conditions.iter().map(|c| (c.condition, c.source.as_deref().unwrap())).collect();
    assert_eq!(left, [(Condition::Grappled, "eel"), (Condition::Restrained, "eel")]);
}

#[test]
fn a_stunned_grappler_lets_go() {
    let mut state = crab_pit();
    use_on(&mut state, "crab", "pincer", "pc");
    let events = use_on(&mut state, "pc", "stun", "crab");
    assert!(held(&state, "pc").is_empty());
    assert!(events.iter().any(|e| e.message == "pc is no longer grappled by crab"), "{events:?}");
}

#[test]
fn a_grappler_dropped_to_zero_lets_go() {
    let mut state = crab_pit();
    use_on(&mut state, "crab", "pincer", "pc");
    use_on(&mut state, "pc", "fell", "crab");
    assert!(held(&state, "pc").is_empty());
}

#[test]
fn a_grappler_that_walks_past_the_hold_lets_go() {
    let mut state = crab_pit();
    use_on(&mut state, "crab", "pincer", "pc");
    state.active_turn = Some("crab".into());
    move_step(&mut state, "crab", Some("pc"), RangeBand::Near, 30, &[], &["pc".into(), "squire".into(), "page".into()]).unwrap();
    assert!(held(&state, "pc").is_empty());
}

#[test]
fn a_push_out_of_the_hold_ends_the_grapple() {
    let mut state = crab_pit();
    use_on(&mut state, "crab", "pincer", "pc");
    use_on(&mut state, "pc", "shove", "crab");
    assert!(held(&state, "pc").is_empty());
}

#[test]
fn a_teleport_by_either_side_ends_the_grapple_at_engaged_and_at_near() {
    for (mover, band) in [("pc", RangeBand::Engaged), ("crab", RangeBand::Engaged), ("pc", RangeBand::Near), ("crab", RangeBand::Near)] {
        let mut state = crab_pit();
        set_band(&mut state, "crab", "pc", band);
        state.stat_blocks.iter_mut().find(|s| s.id == "crab").unwrap().stat_block.actions[0] = pincer("pincer", 60, json!({"escape_dc": 14}));
        use_on(&mut state, "crab", "pincer", "pc");
        assert_eq!(held(&state, "pc"), [Condition::Grappled], "{mover} {band:?}");
        use_on(&mut state, mover, "blink", mover);
        assert!(held(&state, "pc").is_empty(), "{mover} {band:?}");
    }
}

#[test]
fn a_long_reach_holds_at_near() {
    let mut state = crab_pit();
    state.stat_blocks.iter_mut().find(|s| s.id == "crab").unwrap().stat_block.actions[0] = pincer("pincer", 30, json!({"escape_dc": 14}));
    use_on(&mut state, "crab", "pincer", "pc");
    state.active_turn = Some("crab".into());
    move_step(&mut state, "crab", Some("pc"), RangeBand::Near, 30, &[], &["pc".into(), "squire".into(), "page".into()]).unwrap();
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
}

#[test]
fn a_failed_save_lands_a_grapple_that_holds_to_the_band_it_landed_at() {
    let mut state = crab_pit();
    state.stat_blocks.iter_mut().find(|s| s.id == "crab").unwrap().stat_block.actions[0] = ability(
        "coil",
        vec![fx(json!({"saving_throw": {"ability": "str", "dc": 100, "damage": [], "half_on_success": false, "no_damage_on_success": true,
            "on_failure": [{"grapple": {"escape_dc": 14}}]}}))],
        None,
    );
    set_band(&mut state, "crab", "pc", RangeBand::Near);
    use_on(&mut state, "crab", "coil", "pc");
    assert_eq!(state.combatants[0].conditions[0].grapple.as_ref().map(|m| m.hold), Some(RangeBand::Near));
}

#[test]
fn a_multiattack_grapple_opens_a_later_step_that_needs_it() {
    let mut state = crab_pit();
    let crab = &mut state.stat_blocks.iter_mut().find(|s| s.id == "crab").unwrap().stat_block;
    crab.actions.push(ability(
        "squeeze",
        vec![fx(json!({"saving_throw": {"ability": "con", "dc": 100, "half_on_success": false, "no_damage_on_success": true, "damage": [],
            "target_has": {"any_of": ["grappled"], "from_actor": true},
            "on_failure": [{"condition": {"condition": "poisoned", "duration": "permanent"}}]}}))],
        None,
    ));
    crab.actions.push(ability("multi", vec![fx(json!({"multiattack": {"steps": [{"action": {"action_id": "pincer", "count": 1}}, {"action": {"action_id": "squeeze", "count": 1}}]}}))], None));
    use_on(&mut state, "crab", "multi", "pc");
    assert_eq!(held(&state, "pc"), [Condition::Grappled, Condition::Poisoned]);
    assert_eq!(state.combatants[0].conditions[0].grapple.as_ref().map(|m| m.ability.as_str()), Some("pincer"));
}

#[test]
fn an_escape_with_disadvantage_takes_the_lower_of_two_dice() {
    for (disadvantage, escapes) in [(false, true), (true, false)] {
        let mut state = pit(json!({"escape_dc": 10, "escape_disadvantage": disadvantage}), |_| {});
        use_on(&mut state, "crab", "pincer", "pc");
        state.combatants[0].action_economy = Default::default();
        state.active_turn = Some("pc".into());
        state.settings.pc_dice = PcDice::Ask;
        state.player_dice.faces = vec![15, 2].into();
        step_events(&mut state, StepRequest::Escape { actor_id: "pc".into(), target: None }).unwrap();
        assert_eq!(held(&state, "pc").is_empty(), escapes, "disadvantage {disadvantage}");
    }
}

#[test]
fn a_grappled_condition_with_no_mark_outlasts_its_sources_move() {
    let mut state = crab_pit();
    state.combatants[0].conditions.push(condition_from(Condition::Grappled, "crab"));
    state.active_turn = Some("crab".into());
    move_step(&mut state, "crab", Some("pc"), RangeBand::Far, 60, &[], &["pc".into(), "squire".into(), "page".into()]).unwrap();
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
}

#[test]
fn a_stat_blocks_spell_can_grapple() {
    let spell = crate::spell::SpellEffect::parse(json!({
        "id": "grasping-weed", "name": "Grasping Weed", "source": "homebrew", "pasted_source": "Grasping Weed. 1st-level conjuration...",
        "level": 1, "casting_time": "action", "concentration": false,
        "effects": [{"saving_throw": {"ability": "str", "dc": 100, "damage": [], "half_on_success": false, "no_damage_on_success": true,
            "on_failure": [{"grapple": {"escape_dc": 12}}]}}],
    }))
    .unwrap();
    let mut state = test_encounter(
        vec![slotted_caster("grasping-weed", Some(1)), test_stat_block("orc", "orc", 20, 10)],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("orc", "orc", 20, "enemy")],
    );
    state.homebrew_spells = vec![spell];
    act(&mut state, "mage", "grasping-weed", &["orc"]).unwrap();
    assert_eq!(held(&state, "orc"), [Condition::Grappled]);
}

#[test]
fn the_loader_takes_a_grapple_only_after_a_hit_or_a_failed_save() {
    let grapple = json!({"grapple": {"escape_dc": 14}});
    let attack = |on_hit: Value| fx(json!({"attack": {"modifier": 1, "target_count": 1, "damage": [], "on_hit": [on_hit]}}));
    assert_eq!(attack(grapple.clone()).check_grapples(), Ok(()));
    assert!(fx(grapple.clone()).check_grapples().is_err());
    assert!(fx(json!({"hit_point_bands": {"bands": [{"max": 10, "effects": [grapple]}]}})).check_grapples().is_err());
    for bad in [json!({"escape_dc": 0}), json!({"escape_dc": 1, "holds": 0}), json!({"escape_dc": 1, "also": ["grappled"]}), json!({"escape_dc": 1, "also": ["prone", "prone"]})] {
        assert!(attack(json!({ "grapple": bad })).check_grapples().is_err(), "{bad}");
    }
    assert!(serde_json::from_value::<Effect>(json!({"grapple": {"escape_dc": 1, "size": "large"}})).is_err());
}

#[test]
fn a_batch_turn_change_releases_a_grapple_whose_grappler_is_gone() {
    for turn in [crate::engine::turn::finish_turn, crate::engine::turn::start_next_turn] {
        let mut state = crab_pit();
        use_on(&mut state, "crab", "pincer", "pc");
        state.combatants.iter_mut().find(|c| c.id == "crab").unwrap().end_state = EndState::Dead;
        turn(&mut state).unwrap();
        assert!(held(&state, "pc").is_empty());
    }
}

fn ticking(at: &str) -> Value {
    json!({"escape_dc": 14, "each_turn": {"at": at, "damage": [{"dice": "7d1", "type": "acid"}]}})
}

fn hp(state: &EncounterState, id: &str) -> i32 {
    state.combatants.iter().find(|c| c.id == id).unwrap().hp
}

/// Ends turns for two rounds after `crab` grapples `pc`, and names each half-turn that hurt `pc`.
fn ticks(grapple: Value) -> Vec<String> {
    let mut state = pit(grapple, |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    let mut hurt = Vec::new();
    for _ in 0..10 {
        let ending = state.active_turn.clone().unwrap();
        let mut before = hp(&state, "pc");
        crate::engine::turn::finish_turn(&mut state).unwrap();
        if hp(&state, "pc") < before {
            hurt.push(format!("end {ending}"));
        }
        before = hp(&state, "pc");
        crate::engine::turn::start_next_turn(&mut state).unwrap();
        if hp(&state, "pc") < before {
            hurt.push(format!("start {}", state.active_turn.as_deref().unwrap()));
        }
    }
    hurt
}

#[test]
fn each_turn_damage_comes_at_its_own_moment() {
    assert_eq!(ticks(ticking("source_turn_end")), ["end crab", "end crab"]);
    assert_eq!(ticks(ticking("source_turn_start")), ["start crab", "start crab"]);
    assert_eq!(ticks(ticking("own_turn_start")), ["start pc", "start pc"]);
}

/// `pc` held by `crab` and then put down in `end_state` with 0 Hit Points.
fn downed(at: &str, end_state: EndState) -> EncounterState {
    let mut state = pit(ticking(at), |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    state.combatants[0].hp = 0;
    state.combatants[0].end_state = end_state;
    state
}

#[test]
fn a_tick_on_a_creature_at_zero_costs_one_death_save_failure() {
    let mut state = downed("source_turn_end", EndState::Unconscious);
    crate::engine::turn::finish_turn(&mut state).unwrap();
    assert_eq!(state.combatants[0].death_saves.failures, 1);
}

#[test]
fn a_dying_creature_takes_its_own_tick_after_its_death_save() {
    let mut state = downed("own_turn_start", EndState::Unconscious);
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::DeathSaveTurns;
    state.active_turn = Some("eel".into());
    let events = crate::engine::turn::start_next_turn(&mut state).unwrap();
    let at = |kind: &str| events.iter().position(|e| e.kind == kind && e.target_id.as_deref() == Some("pc"));
    let (save, damage) = (at("death_save").unwrap(), at("damage"));
    // A natural 20 on the death save stands it up, and the tick then lands at its turn start.
    assert!(save < damage.unwrap(), "{events:?}");
}

#[test]
fn a_stable_creature_takes_its_own_tick_and_is_dying_again() {
    let mut state = downed("own_turn_start", EndState::Stable);
    state.active_turn = Some("eel".into());
    crate::engine::turn::start_next_turn(&mut state).unwrap();
    assert_eq!(state.combatants[0].end_state, EndState::Unconscious);
    assert_eq!(state.combatants[0].death_saves.failures, 1);
}

#[test]
fn a_tick_of_two_damage_types_asks_one_concentration_save() {
    let grapple = json!({"escape_dc": 14, "each_turn": {"at": "source_turn_end",
        "damage": [{"dice": "7d1", "type": "acid"}, {"dice": "7d1", "type": "fire"}]}});
    let mut state = pit(grapple, |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    state.combatants[0].concentration = Some("bless".into());
    let events = crate::engine::turn::finish_turn(&mut state).unwrap();
    assert_eq!(events.iter().filter(|e| e.kind == "concentration_save").count(), 1, "{events:?}");
    assert!(events.iter().any(|e| e.kind == "damage" && e.damage == Some(14)), "{events:?}");
}

#[test]
fn an_escape_stops_the_damage() {
    let mut state = pit(ticking("source_turn_end"), |_| {});
    use_on(&mut state, "crab", "pincer", "pc");
    state.combatants[0].action_economy = Default::default();
    state.active_turn = Some("pc".into());
    state.settings.pc_dice = PcDice::Ask;
    state.player_dice.faces = vec![19].into();
    step_events(&mut state, StepRequest::Escape { actor_id: "pc".into(), target: None }).unwrap();
    state.active_turn = Some("crab".into());
    let before = hp(&state, "pc");
    crate::engine::turn::finish_turn(&mut state).unwrap();
    assert_eq!(hp(&state, "pc"), before);
}

fn walk(state: &mut EncounterState, mover: &str, target: Option<&str>, band: RangeBand) -> Vec<EngineEvent> {
    state.active_turn = Some(mover.into());
    state.combatants.iter_mut().for_each(|c| c.action_economy = Default::default());
    move_step(state, mover, target, band, 60, &[], &["squire".into(), "page".into()]).unwrap()
}

fn between(state: &EncounterState, a: &str, b: &str) -> RangeBand {
    let of = |id: &str| state.combatants.iter().find(|c| c.id == id).unwrap();
    crate::engine::band_between(of(a), of(b))
}

fn carrying() -> EncounterState {
    let mut state = pit(json!({"escape_dc": 14, "carries": true}), |_| {});
    for (a, b) in [("pc", "squire"), ("pc", "page")] {
        set_band(&mut state, a, b, RangeBand::Engaged);
    }
    use_on(&mut state, "crab", "pincer", "pc");
    state
}

#[test]
fn a_carried_creature_is_as_far_from_the_others_as_its_grappler() {
    let mut state = carrying();
    let events = walk(&mut state, "crab", None, RangeBand::Far);
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
    assert_eq!(between(&state, "pc", "crab"), RangeBand::Engaged);
    for other in ["squire", "page", "eel"] {
        assert_eq!(between(&state, "pc", other), RangeBand::Far, "{other}");
    }
    assert!(!events.iter().any(|e| e.kind == "opportunity_attack" && (e.actor_id.as_deref() == Some("pc") || e.target_id.as_deref() == Some("pc"))), "{events:?}");
}

#[test]
fn a_carried_creature_is_near_what_its_grappler_engages() {
    let mut state = carrying();
    set_band(&mut state, "crab", "squire", RangeBand::Far);
    walk(&mut state, "crab", Some("squire"), RangeBand::Engaged);
    assert_eq!(between(&state, "pc", "squire"), RangeBand::Near);
    assert_eq!(between(&state, "pc", "crab"), RangeBand::Engaged);
}

#[test]
fn a_pushed_grappler_takes_what_it_carries_along() {
    let mut state = carrying();
    use_on(&mut state, "pc", "shove", "crab");
    assert_eq!(held(&state, "pc"), [Condition::Grappled]);
    assert_eq!(between(&state, "pc", "crab"), RangeBand::Engaged);
}

#[test]
fn a_third_partys_push_moves_both_away_from_it() {
    let mut state = carrying();
    let shove = fx(json!({"forced_move": {"feet": 30, "direction": "push"}}));
    state.stat_blocks.iter_mut().find(|s| s.id == "squire").unwrap().stat_block.actions.push(ability("shove", vec![shove], None));
    use_on(&mut state, "squire", "shove", "crab");
    assert_eq!(between(&state, "pc", "crab"), RangeBand::Engaged);
    assert_eq!(between(&state, "pc", "squire"), RangeBand::Near);
}

#[test]
fn the_loader_checks_each_turn() {
    let take = |each_turn: Value| serde_json::from_value::<Effect>(json!({"attack": {"modifier": 1, "target_count": 1, "damage": [],
        "on_hit": [{"grapple": {"escape_dc": 1, "each_turn": each_turn}}]}}))
        .map_err(|e| e.to_string())
        .and_then(|e| e.check_grapples());
    let damage = json!([{"dice": "1d6", "type": "acid"}]);
    assert_eq!(take(json!({"at": "own_turn_start", "damage": damage})), Ok(()));
    for bad in [
        json!({"at": "turn_start", "damage": damage}),
        json!({"at": "own_turn_start"}),
        json!({"at": "own_turn_start", "damage": []}),
        json!({"at": "own_turn_start", "damage": [{"dice": "1x6", "type": "acid"}]}),
        json!({"at": "own_turn_start", "damage": damage, "dc": 1}),
    ] {
        assert!(take(bad.clone()).is_err(), "{bad}");
    }
}
