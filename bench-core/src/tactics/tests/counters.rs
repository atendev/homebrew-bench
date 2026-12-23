use super::*;

fn held_reserve(state: &EncounterState) -> f64 {
    let window = opportunity_window("brute", "archer", &["claw"]);
    number_after(&decide_reaction(state, &window, &PolicyConstants::default()).1, "reserve ")
}

fn effects_of(state: &EncounterState, reactor: &str, reaction: &str) -> f64 {
    let mut window = window_of(&[reaction], "fireball", 3);
    window.reactor_id = reactor.into();
    number_after(&decide_reaction(state, &window, &PolicyConstants::default()).1, "effects ")
}

#[test]
fn hit_windows_take_the_cheapest_reaction_that_stops_the_hit() {
    let mut state = skirmish();
    let brute = snapshot(&mut state, "brute");
    brute.reactions.push(ac_reaction("ward", 5, "any"));
    brute.reactions.push(ac_reaction("parry", 2, "any"));
    brute.reactions[0].usage = Some(Usage::PerDay { uses: 1, group: None });
    let hit = |total: i32, critical: bool| ReactionWindow {
        reactor_id: "brute".into(),
        trigger: WindowTrigger::Hit { attacker_id: "archer".into(), total, ac: 12, critical },
        options: ["ward", "parry"].iter().map(|id| crate::engine::ReactionOption { id: id.to_string(), name: id.to_string() }).collect(),
    };
    let decide = |w: &ReactionWindow| decide_reaction(&state, w, &PolicyConstants::default());
    let (answer, reason) = decide(&hit(13, false));
    assert_eq!(answer, ReactionAnswer::Take("parry".into()));
    assert!(reason.contains("13 vs AC 12+2"), "{reason}");
    assert_eq!(decide(&hit(15, false)).0, ReactionAnswer::Take("ward".into()));
    let (answer, reason) = decide(&hit(17, false));
    assert_eq!(answer, ReactionAnswer::Pass);
    assert!(reason.contains("17 vs AC 12+5"), "{reason}");
    assert_eq!(decide(&hit(13, true)).0, ReactionAnswer::Pass);
}

#[test]
fn a_counter_is_priced_by_the_chance_it_lands_and_the_costs_are_not() {
    let mut state = countering();
    set_counter_dc(&mut state, 14);
    snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
    combatant(&mut state, "brute").hp = 8;
    let window = counter_window("fireball", 3, "brute");
    let mut constants = PolicyConstants::default();
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    let free = Price::of(&reason);
    free.check(&reason);
    assert!(close(free.value, 8.0) && close(free.chance, 0.65), "the cast's damage and the DC 14 landing chance: {reason}");
    assert!(close(free.cost, 0.0), "{reason}");
    constants.weights.resource_cost = 6.0;
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
    let costly = Price::of(&reason);
    costly.check(&reason);
    assert!(close(costly.cost, 6.0), "the usage cost is charged in full, not by the chance: {reason}");
    assert!(close(costly.expected, free.expected) && close(costly.chance, free.chance), "the cost does not change the landing chance: {reason}");
}

#[test]
fn a_counter_lands_only_as_often_as_the_engine_will_roll_it() {
    let reason = |state: &EncounterState| decide_reaction(state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()).1;
    let mut state = countering();
    set_counter_dc(&mut state, 14);
    combatant(&mut state, "brute").hp = 8;
    snapshot(&mut state, "archer").saving_throws.insert(crate::stat_block::Ability::Con, 5);
    assert!(close(Price::of(&reason(&state)).chance, 0.40), "{}", reason(&state));
    snapshot(&mut state, "brute").reactions[0].effects = vec![Effect::CounterSpell(crate::effect::CounterSpell { dc: 20 })];
    assert!(close(Price::of(&reason(&state)).chance, 0.70), "{}", reason(&state));
    snapshot(&mut state, "brute").reactions[0].effects = vec![];
    let impossible = Price::of(&reason(&state));
    impossible.check(&reason(&state));
    assert!(!impossible.take && close(impossible.chance, 0.0), "a counter with no strength never lands: {}", reason(&state));
}

#[test]
fn a_counter_stops_at_what_the_cast_can_deal_and_logs_why() {
    let mut state = countering();
    combatant(&mut state, "brute").hp = 5;
    let (answer, reason) = decide_reaction(&state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    let price = Price::of(&reason);
    price.check(&reason);
    assert!(close(price.value, 5.0) && close(price.chance, 1.0), "the cast is worth no more than the 5 hit points the brute has: {reason}");
}

#[test]
fn a_counter_must_beat_the_reserve_and_its_usage_cost() {
    let mut state = countering();
    snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
    let window = counter_window("fireball", 3, "brute");
    let mut constants = PolicyConstants::default();
    constants.weights.resource_cost = 100.0;
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Pass);
    assert!(reason.starts_with("brute: holds its reaction against archer's fireball (expected "), "{reason}");
    assert!(reason.ends_with("<= reserve 0.0 + use 0.0 + cost 100.0)"), "{reason}");
    constants.weights.resource_cost = 1.0;
    assert_eq!(decide_reaction(&state, &window, &constants).0, ReactionAnswer::Take("counter".into()));
}

#[test]
fn a_held_shield_is_the_reserve_a_counter_must_beat() {
    let mut state = countering();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("ward", 5, "any"));
    let held = held_reserve(&state);
    assert!(held > 1.0, "{held}");
    let window = counter_window("fireball", 3, "brute");
    let constants = PolicyConstants::default();
    combatant(&mut state, "brute").hp = 1;
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
    let price = Price::of(&reason);
    price.check(&reason);
    assert!(close(price.value, 1.0) && close(price.reserve, held), "the reserve is the held Shield's worth {held}: {reason}");
    combatant(&mut state, "brute").hp = held.ceil() as i32 + 1;
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    let price = Price::of(&reason);
    price.check(&reason);
    assert!(price.take && close(price.reserve, held), "{reason}");
}

#[test]
fn a_counter_pays_the_reserve_again_when_it_leaves_the_shared_pool_short() {
    let state = shared_pool(1);
    let held = held_reserve(&state);
    assert!(held > 1.0, "{held}");
    assert_eq!(use_term(&state), format!("{held:.1}"));
    let reason = decide_reaction(&state, &counter_window("fireball", 3, "brute"), &PolicyConstants::default()).1;
    assert!(reason.contains(&format!("reserve {held:.1} + use {held:.1} + cost 0.0")), "{reason}");
    // The counter leaves 2 uses and the fight has about 5.9 rounds left.
    let mut state = shared_pool(3);
    assert_eq!(use_term(&state), format!("{held:.1}"));
    // Spent uses count: one left before the counter, none after.
    state.combatants[1].resources.insert("brute:pm".into(), 2);
    assert_eq!(use_term(&state), format!("{held:.1}"));
}

#[test]
fn a_counter_pays_no_use_cost_when_the_shared_pool_outlasts_the_fight() {
    assert_eq!(use_term(&shared_pool(30)), "0.0");
    let enough = (1..=30).find(|&uses| use_term(&shared_pool(uses)) == "0.0").unwrap();
    assert!((3..=8).contains(&enough), "{enough}");
    assert_ne!(use_term(&shared_pool(enough - 1)), "0.0");
    assert!((enough..=30).all(|uses| use_term(&shared_pool(uses)) == "0.0"));
}

#[test]
fn an_unlimited_counter_and_a_counter_only_pool_pay_no_use_cost() {
    let mut state = countering();
    snapshot(&mut state, "brute").reactions.push(ac_reaction("ward", 5, "any"));
    assert_eq!(use_term(&state), "0.0");
    let mut state = countering();
    snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 1, group: Some("pm".into()) });
    assert_eq!(use_term(&state), "0.0");
    let mut state = shared_pool(1);
    snapshot(&mut state, "brute").reactions[1].usage = Some(Usage::PerDay { uses: 1, group: Some("other".into()) });
    assert_eq!(use_term(&state), "0.0");
    let mut state = shared_pool(1);
    snapshot(&mut state, "brute").reactions[1] = {
        let mut ward = ac_reaction("ward", 0, "any");
        ward.usage = Some(Usage::PerDay { uses: 1, group: Some("pm".into()) });
        ward
    };
    assert_eq!(use_term(&state), "0.0", "a pool shared with a reaction that has no reserve is a counter-only pool");
}

#[test]
fn a_lone_casters_rounds_left_come_from_the_opposing_side() {
    let mut state = shared_pool(2);
    snapshot(&mut state, "brute").actions.clear();
    assert_ne!(use_term(&state), "0.0");
    combatant(&mut state, "brute").hp = 1;
    assert_eq!(use_term(&state), "0.0");
}

#[test]
fn a_counter_values_a_casts_delayed_effects_only_with_the_setting_on() {
    let mut state = countering();
    set_counter_dc(&mut state, 14);
    let expected = |state: &EncounterState| {
        let reason = decide_reaction(state, &counter_window("acid-arrow", 2, "brute"), &PolicyConstants::default()).1;
        let at = reason.find("(expected ").unwrap_or_else(|| panic!("{reason}")) + "(expected ".len();
        reason[at..].split_whitespace().next().unwrap().parse::<f64>().unwrap()
    };
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::DelayedEffects.gate(false);
    let without = expected(&state);
    state.settings.rules_vintage = crate::rules_vintage::RulesVintage::DelayedEffects.gate(true);
    let with = expected(&state);
    assert!(with > without, "{with} vs {without}");
}

#[test]
fn a_cast_worth_nothing_is_never_countered() {
    let state = countering();
    let (answer, reason) = decide_reaction(&state, &counter_window("misty-step", 2, "archer"), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Pass);
    assert!(reason.contains("misty-step") && reason.contains("no damage, healing, control or buff"), "{reason}");
}

#[test]
fn a_damage_only_reaction_is_taken_when_its_effects_beat_the_costs_and_held_when_not() {
    let mut state = skirmish();
    let mut shot = fire_at("shot", "6d6");
    limited_pool(&mut shot);
    snapshot(&mut state, "brute").reactions.push(shot);
    let effects = effects_of(&state, "brute", "shot");
    assert!(effects > 0.0, "{effects}");
    let window = window_of(&["shot"], "fireball", 3);
    let mut constants = PolicyConstants::default();
    constants.weights.resource_cost = 0.0;
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Take("shot".into()), "{reason}");
    assert!(reason.contains(&format!("+ effects {effects:.1}")), "{reason}");
    assert!(reason.contains("× 0.00 + effects"), "a reaction that counters nothing lands no counter: {reason}");
    constants.weights.resource_cost = effects + 1.0;
    let (answer, reason) = decide_reaction(&state, &window, &constants);
    assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
    assert!(reason.contains(&format!("<= reserve 0.0 + use 0.0 + cost {:.1})", effects + 1.0)), "{reason}");
    let mut with_ward = state.clone();
    snapshot(&mut with_ward, "brute").reactions.push(ac_reaction("ward", 5, "any"));
    let held = held_reserve(&with_ward);
    constants.weights.resource_cost = 0.0;
    assert!(held > 0.0, "the ward must set a reserve: {held}");
    let expected = if effects > held { ReactionAnswer::Take("shot".into()) } else { ReactionAnswer::Pass };
    assert_eq!(decide_reaction(&with_ward, &window, &constants).0, expected, "effects {effects:.1} vs reserve {held:.1}");
}

#[test]
fn a_cheaper_rider_no_longer_hides_a_counterspell() {
    let mut state = countering();
    snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
    snapshot(&mut state, "brute").reactions.push(fire_at("nick", "1d4"));
    let rider = effects_of(&state, "brute", "nick");
    let mut constants = PolicyConstants::default();
    constants.weights.resource_cost = 0.0;
    let (answer, reason) = decide_reaction(&state, &window_of(&["counter", "nick"], "fireball", 3), &constants);
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "the unlimited rider (effects {rider:.1}) is the cheaper key: {reason}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["nick", "counter"], "fireball", 3), &constants);
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
}

#[test]
fn a_counterspell_with_a_damage_rider_adds_the_riders_value() {
    let mut state = countering();
    combatant(&mut state, "brute").hp = 8;
    let plain = decide_reaction(&state, &window_of(&["counter"], "fireball", 3), &PolicyConstants::default()).1;
    assert!(plain.contains("= 8.0 × 1.00 + effects 0.0 >"), "{plain}");
    let rider = fire_at("rider", "6d6").effects;
    snapshot(&mut state, "brute").reactions[0].effects.extend(rider);
    let effects = effects_of(&state, "brute", "counter");
    assert!(effects > 0.0, "{effects}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["counter"], "fireball", 3), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    let price = Price::of(&reason);
    price.check(&reason);
    assert!(close(price.value, 8.0) && close(price.chance, 1.0) && (price.effects - effects).abs() < 0.06, "{reason}");
}

#[test]
fn a_reaction_with_effects_is_priced_against_a_cast_worth_nothing_and_a_pure_counter_holds() {
    let mut state = countering();
    snapshot(&mut state, "brute").reactions.push(fire_at("shot", "6d6"));
    let (answer, reason) = decide_reaction(&state, &window_of(&["shot"], "misty-step", 2), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("shot".into()), "{reason}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["counter"], "misty-step", 2), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
    assert!(reason.contains("no damage, healing, control or buff to deny"), "{reason}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["counter", "shot"], "misty-step", 2), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("shot".into()), "{reason}");
}

#[test]
fn equal_net_counters_keep_the_cheapest_key() {
    let mut state = countering();
    let mut twin = state.stat_blocks.iter().find(|s| s.id == "brute").unwrap().stat_block.reactions[0].clone();
    twin.id = "twin".into();
    twin.name = "Twin".into();
    limited_pool(&mut twin);
    snapshot(&mut state, "brute").reactions.push(twin);
    let mut constants = PolicyConstants::default();
    constants.weights.resource_cost = 0.0;
    combatant(&mut state, "brute").hp = 8;
    for options in [["counter", "twin"], ["twin", "counter"]] {
        let (answer, reason) = decide_reaction(&state, &window_of(&options, "fireball", 3), &constants);
        assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
    }
    snapshot(&mut state, "brute").reactions[0].usage = Some(Usage::PerDay { uses: 3, group: None });
    for options in [["counter", "twin"], ["twin", "counter"]] {
        let (answer, reason) = decide_reaction(&state, &window_of(&options, "fireball", 3), &constants);
        assert_eq!(answer, ReactionAnswer::Take(options[0].into()), "equal keys fall to the first offered: {reason}");
    }
}

#[test]
fn a_limited_non_counter_reaction_pays_the_cost_and_the_use() {
    let mut state = skirmish();
    let brute = snapshot(&mut state, "brute");
    let pool = || Some(Usage::PerDay { uses: 1, group: Some("pm".into()) });
    let mut ward = ac_reaction("ward", 5, "any");
    ward.usage = pool();
    let mut shot = fire_at("shot", "6d6");
    shot.usage = pool();
    brute.reactions.push(ward);
    brute.reactions.push(shot);
    let held = held_reserve(&state);
    assert!(held > 1.0, "{held}");
    let cost = PolicyConstants::default().weights.resource_cost;
    let effects = effects_of(&state, "brute", "shot");
    let (answer, reason) = decide_reaction(&state, &window_of(&["shot"], "fireball", 3), &PolicyConstants::default());
    let paid = held + held + cost;
    let (cmp, expected) = if effects > paid { (">", ReactionAnswer::Take("shot".into())) } else { ("<=", ReactionAnswer::Pass) };
    assert_eq!(answer, expected, "effects {effects:.1} vs reserve + use + cost {paid:.1}: {reason}");
    assert!(reason.contains(&format!("{cmp} reserve {held:.1} + use {held:.1} + cost {cost:.1})")), "{reason}");
    let mut cheap = PolicyConstants::default();
    cheap.weights.resource_cost = 0.0;
    let (_, free) = decide_reaction(&state, &window_of(&["shot"], "fireball", 3), &cheap);
    assert!(free.contains(&format!("reserve {held:.1} + use {held:.1} + cost 0.0)")), "the cost term moves with the constant: {free}");
}

#[test]
fn a_reactions_timed_modifier_scores_for_the_reactor_and_never_helps_the_caster() {
    let mut state = skirmish();
    let modifier = |bearer: &str, add: i32| entry(serde_json::json!({"id": "mod", "name": "Mod", "kind": "modeled", "trigger": spell_trigger(),
        "effects": [{"timed_modifier": {"bearer": bearer, "change": {"add": add}, "duration": {"rounds": 2},
            "source_ability": "mod", "target": {"armor_class": null}}}]}));
    let score = |state: &mut EncounterState, reaction: AbilityEntry| {
        snapshot(state, "brute").reactions.retain(|r| r.id != "mod");
        snapshot(state, "brute").reactions.push(reaction);
        effects_of(state, "brute", "mod")
    };
    let own = score(&mut state, modifier("self", 3));
    assert!(own > 0.0, "an AC bonus on the reactor is worth something: {own}");
    let debuff = score(&mut state, modifier("target", -2));
    assert!(debuff > 0.0, "an AC penalty on the casting enemy is worth something: {debuff}");
    let buff = score(&mut state, modifier("target", 2));
    assert_eq!(buff, 0.0, "an AC bonus on the casting enemy is worth nothing, never a gain: {buff}");
}

#[test]
fn a_cast_reactions_bound_effects_score_against_the_caster() {
    let mut state = skirmish();
    let burn = entry(serde_json::json!({"id": "burn", "name": "Burn", "kind": "modeled", "trigger": spell_trigger(),
        "effects": [{"cast": {"spell_id": "fireball", "slot_level": 3, "upcast": false}}]}));
    snapshot(&mut state, "brute").reactions.push(burn);
    set_counter_dc(&mut state, 14);
    let effects = effects_of(&state, "brute", "burn");
    assert!(effects > 0.0, "{effects}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["burn"], "fireball", 3), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("burn".into()), "{reason}");
    assert!(reason.contains(&format!("+ effects {effects:.1}")), "{reason}");
    let weak = effects_of(&{
        let mut weak = state.clone();
        combatant(&mut weak, "archer").hp = 1;
        weak
    }, "brute", "burn");
    assert!(weak < effects, "damage stops at the caster's hit points: {weak} vs {effects}");
}

#[test]
fn a_heal_reaction_scores_on_the_caster_and_is_not_taken() {
    let mut state = skirmish();
    combatant(&mut state, "archer").hp = 5;
    let mend = entry(serde_json::json!({"id": "mend", "name": "Mend", "kind": "modeled", "trigger": spell_trigger(),
        "effects": [{"heal": {"dice": "4d8", "spellcasting_modifier": false}}]}));
    snapshot(&mut state, "brute").reactions.push(mend);
    let effects = effects_of(&state, "brute", "mend");
    assert!(effects < 0.0, "healing the casting enemy counts against the reactor: {effects}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["mend"], "fireball", 3), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
}

#[test]
fn a_reaction_the_engine_refuses_is_never_taken() {
    let mut state = countering();
    let charge = entry(serde_json::json!({"id": "charge", "name": "Charge", "kind": "modeled", "trigger": spell_trigger(),
        "effects": [{"move_then_attack": {"move_feet": 60, "attack_id": "claw"}}]}));
    snapshot(&mut state, "brute").reactions.push(charge);
    let (answer, reason) = decide_reaction(&state, &window_of(&["charge"], "fireball", 3), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Pass, "{reason}");
    assert!(reason.contains("no offered reaction the engine would resolve"), "{reason}");
    let (answer, reason) = decide_reaction(&state, &window_of(&["charge", "counter"], "fireball", 3), &PolicyConstants::default());
    assert_eq!(answer, ReactionAnswer::Take("counter".into()), "{reason}");
}
