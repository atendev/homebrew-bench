use super::*;
use crate::effect::{Lighting, MustSee};
use crate::testing::homebrew_spell;

/// A level 1 spell that damages every target, under the given `must_see`.
fn zap(id: &str, must_see: Option<&str>) -> crate::spell::SpellEffect {
    let mut extra = serde_json::json!({"effects": [{"damage": {"dice": "1d4", "type": "force"}}]});
    if let Some(value) = must_see {
        extra["must_see"] = value.into();
    }
    homebrew_spell(id, 1, "action", extra)
}

fn blink() -> crate::spell::SpellEffect {
    homebrew_spell("blink", 1, "action", serde_json::json!({"effects": [{"teleport": {"range": 30, "destination": "a space you can see", "needs_sight": true}}]}))
}

/// The mage, with one action casting each spell, and two goblins.
fn duel(spells: Vec<crate::spell::SpellEffect>) -> EncounterState {
    let mut mage = caster_block(5);
    mage.spell_slots = Some(vec![4, 3, 2]);
    for spell in &spells {
        mage.actions.push(ability(&spell.id, vec![Effect::Cast(cast(&spell.id, None))], None));
    }
    let mut state = test_encounter(
        vec![mage, test_stat_block("orc", "orc", 40, 10)],
        vec![test_combatant("mage", "mage", 30, "ally"), test_combatant("orc", "orc", 40, "enemy"), test_combatant("orc-2", "orc", 40, "enemy")],
    );
    state.settings.rules_vintage = RulesVintage::CURRENT;
    state.homebrew_spells = spells;
    state
}

fn give(state: &mut EncounterState, id: &str, condition: Condition) {
    let held = ConditionInstance { magic: Default::default(), condition, duration: Duration::Rounds(10), source: None, ends_on_damage: false, started_round: 0, source_ability: None, zone: None, escape: None, grapple: None };
    state.combatants.iter_mut().find(|c| c.id == id).unwrap().conditions.push(held);
}

fn refusal(state: &mut EncounterState, action: &str, targets: &[&str]) -> Option<String> {
    act(&mut state.clone(), "mage", action, targets).err().map(|e| e.to_string())
}

#[test]
fn each_value_reads_blinded_invisible_and_darkness_with_and_without_blindsight() {
    #[derive(Debug, Clone, Copy)]
    enum Cause {
        Blinded,
        Invisible,
        Darkness,
    }
    use Cause::*;
    for (key, cause, refused_without_blindsight) in [
        (Some("target"), Blinded, true),
        (Some("target"), Invisible, true),
        (Some("target"), Darkness, true),
        (Some("point"), Blinded, true),
        (Some("point"), Invisible, false),
        (Some("point"), Darkness, true),
        (Some("nothing"), Blinded, false),
        (Some("nothing"), Invisible, false),
        (Some("nothing"), Darkness, false),
        (None, Blinded, false),
        (None, Invisible, false),
        (None, Darkness, false),
    ] {
        for blindsight in [false, true] {
            let mut state = duel(vec![zap("zap", key)]);
            state.stat_blocks[0].stat_block.senses.blindsight = blindsight.then_some(10);
            match cause {
                Blinded => give(&mut state, "mage", Condition::Blinded),
                Invisible => give(&mut state, "orc", Condition::Invisible),
                Darkness => state.settings.lighting = Lighting::Darkness,
            }
            let refused = refusal(&mut state, "zap", &["orc"]);
            assert_eq!(refused.is_some(), refused_without_blindsight && !blindsight, "{key:?} {cause:?} blindsight {blindsight}: {refused:?}");
        }
    }
}

#[test]
fn a_creature_that_names_itself_only_has_to_be_able_to_see() {
    let mut blinded = duel(vec![zap("zap", Some("target"))]);
    give(&mut blinded, "mage", Condition::Blinded);
    assert!(refusal(&mut blinded, "zap", &["mage"]).unwrap().contains("mage is blinded and cannot see"));
    let mut invisible = duel(vec![zap("zap", Some("target"))]);
    give(&mut invisible, "mage", Condition::Invisible);
    assert_eq!(refusal(&mut invisible, "zap", &["mage"]), None);
}

#[test]
fn a_refusal_names_every_unseen_target_and_spends_nothing() {
    let mut state = duel(vec![zap("zap", Some("target"))]);
    state.stat_blocks[0].stat_block.actions[0].usage = Some(Usage::PerDay { uses: 1, group: None });
    give(&mut state, "orc", Condition::Invisible);
    let before = serde_json::to_value(&state.combatants).unwrap();
    let message = act(&mut state, "mage", "zap", &["orc-2", "orc"]).unwrap_err().to_string();
    assert!(message.contains("mage cannot see orc, who is invisible"), "{message}");
    assert!(!message.contains("cannot see orc-2"), "{message}");
    assert_eq!(serde_json::to_value(&state.combatants).unwrap(), before);
    give(&mut state, "orc-2", Condition::Invisible);
    let message = act(&mut state, "mage", "zap", &["orc-2", "orc"]).unwrap_err().to_string();
    assert!(message.contains("cannot see orc-2, who") && message.contains("cannot see orc, who"), "{message}");
}

#[test]
fn a_stat_block_ability_has_its_own_key_and_keeps_its_spells() {
    for (own, spell) in [(Some(MustSee::Target), None), (None, Some("target")), (Some(MustSee::Nothing), Some("target"))] {
        let mut state = duel(vec![zap("zap", spell)]);
        state.stat_blocks[0].stat_block.actions[0].must_see = own;
        give(&mut state, "mage", Condition::Blinded);
        assert!(refusal(&mut state, "zap", &["orc"]).is_some(), "{own:?} {spell:?}");
    }
}

#[test]
fn a_repeat_reads_the_entrys_key_again() {
    let ray = homebrew_spell("ray", 1, "action", serde_json::json!({
        "concentration": true, "repeat": "action", "must_see": "target", "target_count": 1,
        "effects": [{"attack": {"modifier": 0, "target_count": 1, "damage": [{"dice": "1d6", "type": "fire"}]}}],
    }));
    let mut state = duel(vec![ray]);
    act(&mut state, "mage", "ray", &["orc"]).unwrap();
    end_turn_of(&mut state, "mage").unwrap();
    state.active_turn = Some("mage".into());
    state.combatants[0].action_economy.action_used = false;
    give(&mut state, "mage", Condition::Blinded);
    let message = act(&mut state, "mage", "repeat", &["orc"]).unwrap_err().to_string();
    assert!(message.contains("mage is blinded and cannot see orc"), "{message}");
    assert!(!state.combatants[0].action_economy.action_used);
}

#[test]
fn a_teleport_alone_is_refused_and_a_riding_one_is_skipped() {
    let mut state = duel(vec![blink()]);
    give(&mut state, "mage", Condition::Blinded);
    assert!(refusal(&mut state, "blink", &[]).unwrap().contains("blinded"));

    let mut actions = state.stat_blocks[0].stat_block.actions.clone();
    actions[0].effects.insert(0, fx(serde_json::json!({"damage": {"dice": "1d4", "type": "force"}})));
    state.stat_blocks[0].stat_block.actions = actions;
    let events = act(&mut state, "mage", "blink", &["orc"]).unwrap();
    assert!(events.iter().any(|e| e.kind == "no_effect" && e.message.ends_with("so the teleport is skipped")), "{events:?}");
    assert!(!events.iter().any(|e| e.kind == "teleport"));
}

#[test]
fn a_cast_is_judged_by_the_option_it_names() {
    let teleport = serde_json::json!({"teleport": {"range": 30, "destination": "a space you can see", "needs_sight": true}});
    let hurt = serde_json::json!({"damage": {"dice": "1d4", "type": "force"}});
    let either = homebrew_spell("either", 1, "action", serde_json::json!({"effects": [{"choose_one": {"options": [
        {"id": "leave", "effects": [teleport]}, {"id": "stay", "effects": [hurt]},
    ]}}]}));
    let mut state = duel(vec![either]);
    give(&mut state, "mage", Condition::Blinded);
    let choose = |state: &EncounterState, choice: &str| {
        let request = StepRequest::Action { actor_id: "mage".into(), action_id: "either".into(), target_ids: vec!["orc".into()], slot_level: None, extra: false, choice: Some(choice.into()) };
        step_events(&mut state.clone(), request).err().map(|e| e.to_string())
    };
    assert!(choose(&state, "leave").unwrap().contains("mage is blinded and cannot see"));
    assert_eq!(choose(&state, "stay"), None);
}

#[test]
fn a_teleport_with_a_delayed_effect_beside_it_is_skipped_not_refused() {
    let mut spell = blink();
    spell.delayed = vec![serde_json::from_value(serde_json::json!({"delay": "instant", "trigger": "always", "effect": {"damage": {"dice": "1d4", "type": "force"}}})).unwrap()];
    let mut state = duel(vec![spell]);
    give(&mut state, "mage", Condition::Blinded);
    assert_eq!(refusal(&mut state, "blink", &["orc"]), None);
}

#[test]
fn a_legendary_action_is_refused_before_its_use_is_spent() {
    let mut state = legendary_encounter();
    state.settings.rules_vintage = RulesVintage::CURRENT;
    let dragon = state.stat_blocks.iter_mut().find(|s| s.id == "dragon").unwrap();
    dragon.stat_block.legendary_actions[0].must_see = Some(MustSee::Target);
    let id = dragon.stat_block.legendary_actions[0].id.clone();
    give(&mut state, "dragon", Condition::Blinded);
    let uses = vec![LegendaryUse { holder_id: "dragon".into(), action_id: id, target_ids: vec!["pc".into()] }];
    let before = state.clone();
    assert!(refused(&mut state, uses).contains("dragon is blinded and cannot see pc"));
    assert_eq!(serde_json::to_value(&state.combatants).unwrap(), serde_json::to_value(&before.combatants).unwrap());
}

#[test]
fn a_save_from_before_the_rule_still_takes_a_blinded_cast() {
    let mut state = duel(vec![zap("zap", Some("target"))]);
    state.settings.rules_vintage = RulesVintage::SightTargeting.before();
    give(&mut state, "mage", Condition::Blinded);
    let reloaded: crate::encounter::EncounterSettings = serde_json::from_value(serde_json::to_value(state.settings).unwrap()).unwrap();
    assert_eq!(reloaded.rules_vintage, RulesVintage::PreCastSummons);
    assert_eq!(refusal(&mut state, "zap", &["orc"]), None);
}

#[test]
fn the_policy_leaves_out_what_its_actor_cannot_see() {
    use crate::tactics::{choose, PolicyConstants, Section};
    let plan = |state: &EncounterState| choose(state, "mage", Section::Action, &PolicyConstants::default());

    let mut state = duel(vec![zap("zap", Some("target"))]);
    give(&mut state, "orc", Condition::Invisible);
    assert_eq!(plan(&state).unwrap().targets, ["orc-2"]);

    let mut blinded = duel(vec![zap("zap", Some("target")), zap("burst", Some("point")), blink()]);
    give(&mut blinded, "mage", Condition::Blinded);
    assert!(plan(&blinded).is_none(), "{:?}", plan(&blinded));
    let mut staff = smash(5, "1d8", 3);
    staff.id = "staff".into();
    blinded.stat_blocks[0].stat_block.actions.push(staff);
    blinded.combatants[0].ranges.insert("orc".into(), RangeBand::Engaged);
    blinded.combatants[1].ranges.insert("mage".into(), RangeBand::Engaged);
    assert_eq!(plan(&blinded).unwrap().action_id, "staff");
}

#[test]
fn the_loader_refuses_a_sight_teleport_said_twice() {
    let effects = serde_json::json!([{"teleport": {"range": 30, "destination": "a space you can see", "needs_sight": true}}]);
    let mut entry = serde_json::to_value(blink()).unwrap();
    entry["must_see"] = "point".into();
    assert!(crate::spell::SpellEffect::parse(entry.clone()).unwrap_err().contains("say the same thing twice"));
    entry["must_see"] = "target".into();
    assert!(crate::spell::SpellEffect::parse(entry).is_ok());

    let mut block = serde_json::to_value(test_stat_block("imp", "Imp", 10, 10)).unwrap();
    block["actions"] = serde_json::json!([{"id": "step", "name": "Step", "kind": "modeled", "must_see": "point", "effects": effects}]);
    assert!(serde_json::from_value::<StatBlock>(block).unwrap_err().to_string().contains("say the same thing twice"));
}

#[test]
fn the_cast_card_says_what_the_caster_must_see() {
    let card = |spell: &crate::spell::SpellEffect| crate::cast_card::card(RulesVintage::CURRENT, spell, None, None).unwrap().text;
    assert!(card(&zap("zap", Some("target"))).contains("must see every creature it targets"));
    assert!(card(&zap("zap", Some("point"))).contains("must be able to see"));
    assert!(card(&blink()).contains("the teleport needs a caster that can see"));
    assert!(!card(&zap("zap", Some("nothing"))).contains("Sight:"));
}
