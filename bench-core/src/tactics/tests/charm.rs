//! The price of a Charmed condition (ADR 0012).
use super::hold::{condition, field, first_turn, lasting, repeating, save, turns, woken};
use super::wake::{blast, burst, cost, plan_of, pyre, zoning};
use super::*;
use crate::effect::{ConditionEffect, ModifierTarget};
use crate::encounter::ConditionInstance;
use serde_json::{json, Value as Json};

fn charm(ends_on_damage: bool) -> Json {
    condition("charmed", json!({"rounds": 2}), ends_on_damage)
}

/// Lands `effect`'s condition on `id`, from `source`.
fn held(state: &mut EncounterState, id: &str, source: &str, effect: Json) {
    let effect: ConditionEffect = serde_json::from_value(effect["condition"].clone()).unwrap();
    combatant(state, id).conditions.push(ConditionInstance {
        condition: effect.condition,
        duration: effect.duration,
        source: Some(source.into()),
        ends_on_damage: effect.ends_on_damage,
        started_round: 1,
        source_ability: Some(format!("{source}-charm")),
        magic: Default::default(),
        escape: None,
        zone: None,
        grapple: None,
    });
}

fn down(state: &mut EncounterState, id: &str) {
    let c = combatant(state, id);
    c.hp = 0;
    c.end_state = EndState::Unconscious;
}

/// The factor a new charm of `effect` is priced at on the ogre, over one turn.
fn price(state: &EncounterState, effect: Json) -> f64 {
    first_turn(state, "ogre", save(vec![effect]))
}

fn fights_on(state: &EncounterState, id: &str) -> bool {
    let constants = PolicyConstants::default();
    let ctx = ctx(state, &constants);
    ctx.fights_on(ctx.combatant(id).unwrap())
}

#[test]
fn a_charm_is_worth_nothing_half_the_chance_it_survives_damage_or_everything_when_alone() {
    let mut state = field(&["ogre"], true);
    assert_eq!(price(&state, charm(true)), 0.0);
    assert!(close(price(&state, charm(false)), 0.5));
    // Wisdom 10 against DC 12 fails the repeat save on 11 of 20 faces.
    let survives = price(&state, repeating("charmed", "normal"));
    assert!(close(survives, 0.5 * 0.55), "{survives}");
    down(&mut state, "ally");
    assert!(close(price(&state, charm(true)), 1.0));
    assert!(close(price(&state, charm(false)), 1.0));
}

#[test]
fn a_charm_that_takes_the_actions_keeps_the_lost_action_floor() {
    let mut effect = charm(true);
    effect["condition"]["while"] = json!([{"target": "actions", "change": "none"}]);
    let parsed: ConditionEffect = serde_json::from_value(effect["condition"].clone()).unwrap();
    assert!(parsed.while_.iter().any(|w| w.target == ModifierTarget::Actions));
    assert!(close(price(&field(&["ogre"], true), effect), NO_ACTION_FACTOR));
}

#[test]
fn a_bearer_is_alone_only_when_every_active_opponent_has_charmed_it() {
    let charmed_by = |sources: &[&str]| {
        let mut state = field(&["ogre"], true);
        for source in sources {
            held(&mut state, "ogre", source, charm(false));
        }
        state
    };
    assert!(!fights_on(&charmed_by(&["caster", "ally"]), "ogre"));
    assert!(fights_on(&charmed_by(&["ally"]), "ogre"));
    // A recorded charmer plus the caster being scored: all of it, less the half the carried charm takes.
    assert!(close(price(&charmed_by(&["ally"]), charm(true)), 0.5));

    let mut downed = charmed_by(&["caster"]);
    down(&mut downed, "ally");
    assert!(!fights_on(&downed, "ogre"));

    let mut summoned = charmed_by(&["caster", "ally"]);
    let mut wolf = fighter("ally", "party", 10);
    wolf.id = "wolf".into();
    summoned.combatants.push(wolf);
    assert!(fights_on(&summoned, "ogre"));

    let mut unseen = charmed_by(&["caster"]);
    combatant(&mut unseen, "ally").conditions.push(ConditionInstance {
        condition: Condition::Invisible,
        duration: Duration::Concentration,
        source: None,
        ends_on_damage: false,
        started_round: 1,
        source_ability: None,
        magic: Default::default(),
        escape: None,
        zone: None,
        grapple: None,
    });
    assert!(fights_on(&unseen, "ogre"));
}

#[test]
fn a_second_round_is_scaled_by_survival_only_when_alone_and_only_for_the_charm() {
    let effect = |name: &str| save(vec![woken(name)]);
    let mut state = field(&["ogre"], true);
    down(&mut state, "ally");
    assert!(close(turns(&state, "ogre", effect("charmed")), 1.0));
    assert!(close(turns(&state, "ogre", effect("stunned")), 2.0));
    // A charm that damage can't end survives for certain, so both rounds count.
    assert!(close(turns(&state, "ogre", save(vec![lasting("charmed")])), 2.0));
}

#[test]
fn a_charm_that_damage_ends_hides_no_other_factor_on_the_same_roll() {
    let state = field(&["ogre"], true);
    let frightened = first_turn(&state, "ogre", save(vec![woken("charmed"), woken("frightened")]));
    assert!(close(frightened, 0.25), "{frightened}");
    let restrained = turns(&state, "ogre", save(vec![woken("charmed"), lasting("restrained")]));
    assert!(close(restrained, turns(&state, "ogre", save(vec![lasting("restrained")]))), "{restrained}");
}

#[test]
fn a_charm_carried_beside_an_incapacitation_scores_as_before() {
    let mut state = field(&["ogre"], true);
    let before = turns(&state, "ogre", save(vec![woken("incapacitated")]));
    assert!(close(turns(&state, "ogre", save(vec![woken("charmed"), woken("incapacitated")])), before));
    down(&mut state, "ally");
    let before = turns(&state, "ogre", save(vec![woken("incapacitated")]));
    assert!(close(turns(&state, "ogre", save(vec![woken("charmed"), woken("incapacitated")])), before));
}

#[test]
fn a_charmed_target_costs_nothing_to_wake_while_others_stand() {
    let mut state = field(&["ogre", "imp"], true);
    held(&mut state, "ogre", "caster", charm(true));
    assert_eq!(cost(&state, "ally", "ogre", blast(true)), 0.0);
}

#[test]
fn an_alone_bearer_is_free_to_wake_first_but_not_while_another_enemy_can_act() {
    let ends = |foes: &[&str], ends_on_damage: bool| {
        let mut state = field(foes, true);
        held(&mut state, "ogre", "caster", charm(ends_on_damage));
        held(&mut state, "ogre", "ally", charm(ends_on_damage));
        state
    };
    let zone = pyre(json!([]), blast(true));
    let zoned = |state: EncounterState| choose_action(&zoning(state, &[&zone]), "caster").score;
    let strike = json!({"attack": {"modifier": 8, "reach": 5, "target_count": 1, "damage": [{"dice": "1d8", "type": "fire"}], "on_hit": []}});
    for effect in [strike, burst()] {
        let free = plan_of(&ends(&["ogre"], true), effect.clone()).unwrap().score;
        let lasting = plan_of(&ends(&["ogre"], false), effect.clone()).unwrap().score;
        assert!(close(free, lasting), "{free} {lasting}");
    }
    assert!(close(zoned(ends(&["ogre"], true)), zoned(ends(&["ogre"], false))));

    let state = ends(&["ogre", "imp"], true);
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    assert!(!ctx.only_held_left(ctx.combatant("caster").unwrap()));
    assert!(cost(&state, "caster", "ogre", blast(true)) > 0.0);
}

#[test]
fn threat_leaves_the_charmer_out_of_harm_but_not_of_heals() {
    let mut state = field(&["ogre"], true);
    let threat = |state: &EncounterState| {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.threat_parts(ctx.combatant("ogre").unwrap())
    };
    let free = threat(&state);
    held(&mut state, "ogre", "caster", charm(false));
    // One foe left to claw, so the average is over that one.
    assert!(close(threat(&state).damage, free.damage));
    held(&mut state, "ogre", "ally", charm(false));
    let alone = threat(&state);
    assert_eq!((alone.damage, alone.total, alone.likely), (0.0, 0.0, None));

    snapshot(&mut state, "ogre").actions.push(entry(json!({"id": "mend", "name": "mend", "kind": "modeled", "effects": [{"heal": {"dice": "4d8", "modifier": 0}}]})));
    combatant(&mut state, "ogre").hp = 50;
    let healing = threat(&state);
    assert_eq!(healing.damage, 0.0);
    assert!(healing.total > 0.0 && healing.total.is_finite(), "{}", healing.total);
}

#[test]
fn the_concentration_estimate_skips_an_area_the_ban_bars_from_the_caster() {
    let mut state = field(&["ogre"], true);
    let breath = entry(json!({"id": "breath", "name": "Breath", "kind": "modeled", "desc": "Dexterity Saving Throw: DC 15, each creature in a 20-foot Cone.", "effects": [blast(true)]}));
    snapshot(&mut state, "ogre").actions = vec![breath];
    let keep = |state: &EncounterState| {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.concentration_keep(ctx.combatant("caster").unwrap())
    };
    assert!(keep(&state) < 1.0);
    let mut charmed_by_ally = state.clone();
    held(&mut charmed_by_ally, "ogre", "ally", charm(false));
    assert!(keep(&charmed_by_ally) < 1.0);
    held(&mut state, "ogre", "caster", charm(false));
    assert!(close(keep(&state), 1.0));
}

#[test]
fn an_alone_bearer_does_not_stop_another_target_from_being_focused() {
    let mut state = field(&["ogre", "imp"], false);
    let events = |state: &EncounterState| {
        let constants = PolicyConstants::default();
        let ctx = ctx(state, &constants);
        ctx.damage_events(ctx.combatant("caster").unwrap(), ctx.combatant("ogre").unwrap())
    };
    assert_eq!(events(&state), 0.0);
    held(&mut state, "imp", "caster", charm(false));
    held(&mut state, "imp", "ally", charm(false));
    assert!(events(&state) > 0.0);
}

/// The ogre, held by `condition`s it can escape, against `a` and a `b` that may be down.
fn escaping(instances: &[(Condition, Option<u32>)], b_down: bool) -> EncounterState {
    let mut state = claw_duel(["1d8", "1d8"], [20, 20]);
    for (condition, grapple) in instances {
        afflict(&mut state, "ogre", *condition);
        let instance = combatant(&mut state, "ogre").conditions.last_mut().unwrap();
        instance.source = Some("a".into());
        instance.ends_on_damage = *condition == Condition::Charmed;
        instance.grapple = grapple.map(|id| serde_json::from_value(json!({"source": "a", "ability": format!("grab-{id}"), "hold": "engaged"})).unwrap());
    }
    bind(&mut state, "ogre", 11);
    if b_down {
        down(&mut state, "b");
    }
    state
}

fn escape(state: &EncounterState) -> Option<EscapePlan> {
    choose_escape(state, "ogre", None, &PolicyConstants::default())
}

#[test]
fn an_alone_bearer_tries_to_escape_and_one_with_other_targets_does_not() {
    let charmed = [(Condition::Charmed, None)];
    assert!(escape(&escaping(&charmed, false)).is_none());
    let tried = escape(&escaping(&charmed, true)).expect("it escapes");
    assert!(tried.reason.starts_with("escape wins back 1 "), "{}", tried.reason);
}

#[test]
fn a_grapple_with_charmed_in_it_wins_back_the_charms_price() {
    let both = [(Condition::Grappled, Some(1)), (Condition::Charmed, Some(1))];
    let tried = escape(&escaping(&both, true)).expect("it escapes");
    assert!(tried.reason.starts_with("escape wins back 1 "), "{}", tried.reason);
}

#[test]
fn a_fight_of_one_caster_against_one_charmed_creature_ends_before_the_round_cap() {
    let mut caster = block("caster", 60, 16);
    let charm = json!({"saving_throw": {"ability": "wis", "dc": 30, "damage": [], "half_on_success": false, "no_damage_on_success": false,
        "on_failure": [{"condition": {"condition": "charmed", "duration": {"hours": 1}, "ends_on_damage": true}}]}});
    caster.actions.push(entry(json!({"id": "charm", "name": "charm", "kind": "modeled", "effects": [charm]})));
    caster.actions.push(melee("dagger", 8, "1d6"));
    let mut ogre = block("ogre", 20, 10);
    ogre.actions.push(melee("claw", 8, "4d8"));
    let mut spec = crate::testing::batch_spec(ogre, vec![1], 10);
    spec.party.insert(1, vec![caster]);
    let report = crate::batch::run(&spec).unwrap();
    assert_eq!(report.summary.levels[0].stalemates, 0);
}

#[test]
fn a_second_round_is_not_scaled_while_others_stand() {
    let second = |state: &EncounterState| {
        let effect = || save(vec![repeating("charmed", "normal")]);
        turns(state, "ogre", effect()) / first_turn(state, "ogre", effect()) - 1.0
    };
    let mut state = field(&["ogre"], true);
    let others = second(&state);
    down(&mut state, "ally");
    // Wisdom 10 against DC 12 fails the repeat save on 11 of 20 faces.
    assert!(others > 0.0 && close(second(&state), others * 0.55), "{others} {}", second(&state));
}
