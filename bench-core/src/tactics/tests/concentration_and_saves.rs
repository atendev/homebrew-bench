use super::*;
use crate::rules_vintage::RulesVintage;

fn buff_plan(state: &EncounterState, caster: &str, modifiers: &[TimedModifier]) -> Option<Plan> {
    let effects = modifiers.iter().map(|m| serde_json::json!({"timed_modifier": m})).collect();
    effect_plan(state, caster, "buff", effects)
}

fn own(mut modifier: TimedModifier) -> TimedModifier {
    modifier.bearer = ModifierBearer::Actor;
    modifier
}

/// The chance `caster` keeps concentration through a round, read off what a concentration buff
/// is worth against the same buff timed: they differ by the keep weights of the two rounds.
fn held(state: &EncounterState, caster: &str) -> f64 {
    let probe = |duration: serde_json::Value| {
        let modifier: TimedModifier = serde_json::from_value(serde_json::json!({"bearer": "self", "change": {"add": 2}, "duration": duration,
            "source_ability": "probe", "target": "attack_rolls"}))
        .unwrap();
        buff_plan(state, caster, &[modifier]).map_or(0.0, |plan| plan.expected_damage)
    };
    let timed = probe(serde_json::json!({"rounds": 2}));
    assert!(timed > 0.0);
    let ratio = probe(serde_json::json!({"concentration": null})) / timed;
    ((1.0 + 8.0 * ratio).sqrt() - 1.0) / 2.0
}

fn curse() -> TimedModifier {
    serde_json::from_value(serde_json::json!({"change": {"add": -2}, "duration": {"rounds": 2}, "source_ability": "curse", "target": "attack_rolls"})).unwrap()
}

fn curse_control(state: &EncounterState) -> f64 {
    buff_plan(state, "caster", &[curse()]).map_or(0.0, |plan| plan.control)
}

fn two_foes() -> EncounterState {
    let mut state = haste_fight(25, 300);
    let mut twin = block("brute2", 300, 12);
    twin.actions.push(melee("claw", 5, "2d6"));
    state.stat_blocks.push(crate::encounter::StatBlockSnapshot::from_stat_block("brute2".into(), twin));
    state.combatants.push(fighter("brute2", "monsters", 300));
    state
}

fn striker_haste(state: &EncounterState) -> f64 {
    let mut modifiers = haste_modifiers();
    modifiers.iter_mut().for_each(|m| m.on_end.clear());
    let plan = buff_plan(state, "caster", &modifiers).expect("a plan");
    assert_eq!(plan.targets, ["striker"], "{}", plan.reason);
    plan.expected_damage
}

fn in_order(state: &EncounterState, ids: &[&str]) -> EncounterState {
    let mut state = state.clone();
    state.initiative_order = ids.iter().map(|id| id.to_string()).collect();
    state
}

#[test]
fn the_rounds_left_are_the_opponents_hit_points_over_the_sides_damage() {
    let full = curse_control(&haste_fight(25, 300));
    assert!(full > 0.0);
    assert!((curse_control(&haste_fight(25, 42)) / full - 0.5).abs() < 1e-9, "the sides deal 42 a round: a 42 HP foe lasts one of the two rounds");
    assert!(curse_control(&haste_fight(25, 21)) < curse_control(&haste_fight(25, 42)));
    let mut healing = haste_fight(25, 42);
    snapshot(&mut healing, "striker").actions.push(mender("mend", 40));
    assert_eq!(curse_control(&healing), curse_control(&haste_fight(25, 42)), "healing doesn't shorten the fight");
    for id in ["caster", "striker", "decoy"] {
        snapshot(&mut healing, id).actions = vec![mender("mend", 40)];
    }
    assert!((curse_control(&healing) / full - 1.0).abs() < 1e-9, "a side that deals no damage fights the whole horizon");
}

#[test]
fn a_bearer_acts_first_when_its_turn_comes_before_any_able_opponents() {
    let state = two_foes();
    let first = striker_haste(&in_order(&state, &["caster", "striker", "decoy", "brute", "brute2"]));
    let after = striker_haste(&in_order(&state, &["caster", "brute", "striker", "decoy", "brute2"]));
    assert!(first > after, "{first} {after}");
    let mut stunned = state.clone();
    afflict(&mut stunned, "brute", Condition::Stunned);
    assert_eq!(
        striker_haste(&in_order(&stunned, &["caster", "brute", "striker", "decoy", "brute2"])),
        striker_haste(&in_order(&stunned, &["caster", "striker", "decoy", "brute", "brute2"])),
        "a stunned foe is skipped"
    );
    assert_eq!(striker_haste(&in_order(&state, &["brute", "brute2", "striker", "decoy"])), after, "an actor out of the order");
}

#[test]
fn an_opponent_aiming_elsewhere_without_saves_leaves_concentration_safe() {
    assert!((held(&vigil(false), "caster") - 1.0).abs() < 1e-9);
}

#[test]
fn each_expected_hit_on_the_caster_is_a_dc_10_constitution_save() {
    let k = held(&vigil(true), "caster");
    assert!((k - KEEP_DC_10.powf(CLAW_HITS)).abs() < 1e-9, "{k}");
}

#[test]
fn save_damage_sets_the_dc_at_half_and_can_make_the_save_hopeless() {
    let mut state = vigil(true);
    snapshot(&mut state, "brute").actions = vec![blast("blast", 53, false)];
    assert_eq!(held(&state, "caster"), 0.0, "DC 26 against Con +2");
    snapshot(&mut state, "brute").actions = vec![blast("blast", 30, false)];
    let k = held(&state, "caster");
    assert!((k - 8.0 / 20.0).abs() < 1e-9, "DC 15 against Con +2: {k}");
}

#[test]
fn save_damage_over_60_still_sets_a_dc_of_30() {
    let mut state = vigil(true);
    state.combatants.iter_mut().find(|c| c.id == "caster").unwrap().hp = 500;
    snapshot(&mut state, "caster").saving_throws.insert(crate::stat_block::Ability::Con, 20);
    snapshot(&mut state, "brute").actions = vec![blast("blast", 80, false)];
    let k = held(&state, "caster");
    assert!((k - 11.0 / 20.0).abs() < 1e-9, "DC 30 against Con +20: {k}");
}

#[test]
fn counted_damage_that_would_drop_the_caster_breaks_concentration() {
    let mut state = vigil(true);
    snapshot(&mut state, "brute").actions = vec![blast("blast", 20, false)];
    assert!(held(&state, "caster") > 0.0);
    state.combatants.iter_mut().find(|c| c.id == "caster").unwrap().hp = 20;
    assert_eq!(held(&state, "caster"), 0.0);
}

#[test]
fn an_opponent_picks_its_action_by_the_damage_counted_on_the_caster() {
    let mut state = vigil(false);
    let multiattack = entry(serde_json::json!({"id": "multiattack", "name": "Multiattack", "kind": "modeled",
        "effects": [{"multiattack": {"steps": [{"action": {"action_id": "claw", "count": 20}}]}}]}));
    snapshot(&mut state, "brute").actions = vec![multiattack, melee("claw", 5, "2d6"), blast("breath", 53, true)];
    assert_eq!(held(&state, "caster"), 0.0, "the breath catches the caster at DC 26 though the brute ranks the ally first");
}

#[test]
fn a_single_target_save_counts_only_from_an_opponent_aiming_at_the_caster() {
    let mut state = vigil(false);
    snapshot(&mut state, "brute").actions = vec![blast("bolt", 30, false)];
    assert!((held(&state, "caster") - 1.0).abs() < 1e-9);
    snapshot(&mut state, "caster").actions = vec![flat("zap", 20)];
    assert!((held(&state, "caster") - 8.0 / 20.0).abs() < 1e-9, "DC 15 against Con +2");
}

#[test]
fn advantage_on_constitution_saves_squares_the_failure_chance() {
    let mut state = vigil(true);
    state.active_modifiers.push(crate::encounter::ActiveModifier { magic: Default::default(),
        target: ModifierTarget::SavingThrows { ability: Some(crate::stat_block::Ability::Con) },
        change: ModifierChange::Advantage,
        remaining: Duration::Rounds(10),
        source: Some("caster".into()),
        bearer: Some("caster".into()),
        source_ability: Some("ward".into()),
        ends_on_damage: false,
        on_end: vec![], on_turn_start: vec![], escape: None, by_spell: false, source_spell: None,
        started_round: 0, while_condition: None,
    });
    let k = held(&state, "caster");
    let fail = 1.0 - KEEP_DC_10;
    assert!((k - (1.0 - fail * fail).powf(CLAW_HITS)).abs() < 1e-9, "{k}");
}

#[test]
fn an_attack_die_scores_as_its_mean_like_a_flat_bonus() {
    let state = haste_fight(25, 300);
    let worth = |change: serde_json::Value| buff_plan(&state, "striker", &[own(bonus(serde_json::json!("attack_rolls"), change))]).expect("a plan");
    let (die, two) = (worth(serde_json::json!({"add_dice": "1d4"})), worth(serde_json::json!({"add": 2})));
    assert!(two.expected_damage > 0.0 && (die.expected_damage / two.expected_damage - 1.25).abs() < 1e-9, "{} {}", die.reason, two.reason);
    assert!(die.reason.contains("+1d4 to attack rolls"), "{}", die.reason);
}

#[test]
fn a_positive_save_bonus_scores_in_proportion_to_the_incoming_save_damage() {
    let state = spitting_fight();
    let saving = |ability: serde_json::Value, change: serde_json::Value| buff_plan(&state, "striker", &[own(bonus(serde_json::json!({"saving_throws": {"ability": ability}}), change))]);
    let die = saving(serde_json::Value::Null, serde_json::json!({"add_dice": "1d4"})).expect("a plan");
    let two = saving(serde_json::Value::Null, serde_json::json!({"add": 2})).expect("a plan");
    assert!(two.survival > 0.0 && (die.survival / two.survival - 1.25).abs() < 1e-9, "{} {}", die.reason, two.reason);
    assert!(die.reason.contains("+1d4 on saves against ") && die.reason.contains(" save damage"), "{}", die.reason);
    for debuff in [serde_json::json!({"subtract_dice": "1d4"}), serde_json::json!({"add": -2})] {
        assert!(saving(serde_json::Value::Null, debuff).is_none());
    }
    assert!(saving(serde_json::json!("wis"), serde_json::json!({"add_dice": "1d4"})).is_none(), "a Wisdom bonus doesn't help against a Dexterity save");
}

#[test]
fn the_policy_concentration_save_chance_matches_the_engine_with_a_flat_bonus_on() {
    let mut state = vigil(true);
    state.active_modifiers.push(active("caster", serde_json::json!({"saving_throws": {"ability": null}}), serde_json::json!({"add": 3})));
    combatant(&mut state, "caster").concentration = Some("web".into());
    let policy = held(&state, "caster").powf(1.0 / CLAW_HITS);
    let mut seeds = std::collections::BTreeMap::new();
    for seed in 0..1000 {
        seeds.entry(crate::rng::Stream::from_seed(seed).roll_die(20)).or_insert(seed);
    }
    assert_eq!(seeds.len(), 20);
    let engine_chance = |flat: bool| {
        let passed = seeds.values().filter(|seed| {
            let mut fight = state.clone();
            fight.settings.rules_vintage = RulesVintage::FlatSaveBonuses.gate(flat);
            let mut events = vec![];
            engine::apply_damage(&mut fight, &mut crate::rng::Stream::from_seed(**seed), "caster", 5, Some("brute"), false, false, &mut events).unwrap();
            events.iter().any(|e| e.kind == "concentration_save" && e.message.contains("passes"))
        });
        passed.count() as f64 / 20.0
    };
    assert!((engine_chance(true) - policy).abs() < 1e-9, "{} against {policy}", engine_chance(true));
    assert!((engine_chance(false) - (policy - 0.15)).abs() < 1e-9, "{} against {policy}", engine_chance(false));
}

#[test]
fn save_and_hit_chances_read_a_die_as_its_mean() {
    let chances = |change: Option<serde_json::Value>| {
        let mut saving = vigil(true);
        let mut swinging = spitting_fight();
        snapshot(&mut swinging, "striker").actions = vec![melee("sword", 3, "2d6")];
        if let Some(change) = change {
            saving.active_modifiers.push(active("caster", serde_json::json!({"saving_throws": {"ability": null}}), change.clone()));
            swinging.active_modifiers.push(active("striker", serde_json::json!("attack_rolls"), change));
        }
        (held(&saving, "caster").powf(1.0 / CLAW_HITS), choose_action(&swinging, "striker").expected_damage)
    };
    let (save_die, hit_die) = chances(Some(serde_json::json!({"add_dice": "1d4"})));
    let (save_two, hit_two) = chances(Some(serde_json::json!({"add": 2})));
    let (save_three, hit_three) = chances(Some(serde_json::json!({"add": 3})));
    let (save_none, hit_none) = chances(None);
    assert!((save_die - (save_two + save_three) / 2.0).abs() < 1e-9, "{save_die} {save_two} {save_three}");
    assert!((hit_die - (hit_two + hit_three) / 2.0).abs() < 1e-9, "{hit_die} {hit_two} {hit_three}");
    assert!(save_two > save_none && hit_two > hit_none);
    let (save_bane, _) = chances(Some(serde_json::json!({"subtract_dice": "1d4"})));
    assert!((save_bane - (save_none - 0.125)).abs() < 1e-9, "{save_bane} {save_none}");
}

/// An adult dragon against a caster with Con +10 and a decoy it ranks first.
fn dragon_fight(id: &str) -> EncounterState {
    let dragon: StatBlock = serde_json::from_str(crate::embedded::fixture_json(id).unwrap()).unwrap();
    let mut caster = block("caster", 300, 12);
    caster.ability_scores.constitution = 30;
    let mut decoy = block("decoy", 300, 12);
    decoy.actions.push(flat("smite", 200));
    let combatants = vec![fighter(&dragon.id, "monsters", dragon.hit_points.average), fighter("caster", "party", 300), fighter("decoy", "party", 300)];
    encounter(vec![dragon, caster, decoy], combatants)
}

fn dragon_keep(state: &EncounterState) -> f64 {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    let dragon = &state.combatants[0];
    assert_eq!(ctx.ranked_opponents(dragon, None)[0].id, "decoy");
    ctx.concentration_keep(ctx.combatant("caster").unwrap())
}

#[test]
fn a_ready_breath_lowers_the_keep_of_a_caster_the_dragon_does_not_rank_first() {
    let keep = dragon_keep(&dragon_fight("adult-red-dragon"));
    assert!(keep > 0.0 && keep < 1.0, "{keep}");
}

#[test]
fn a_spent_breath_counts_nothing_against_the_keep() {
    let mut state = dragon_fight("adult-red-dragon");
    let dragon = state.combatants.iter_mut().find(|c| c.id == "adult-red-dragon").unwrap();
    dragon.resources.insert("adult-red-dragon:fire-breath".into(), 0);
    assert_eq!(dragon_keep(&state), 1.0);
}

#[test]
fn a_line_breath_lowers_the_keep_too() {
    let keep = dragon_keep(&dragon_fight("adult-blue-dragon"));
    assert!(keep > 0.0 && keep < 1.0, "{keep}");
}
