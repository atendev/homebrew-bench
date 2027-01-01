//! The Charmed effects of the Sprite, Pirate, Harpy and Vampire fixtures, run from the shipped stat blocks.
use super::*;
use crate::rules_vintage::RulesVintage;
use crate::testing::fixture;
use serde_json::json;

/// `m` uses `action` against `pc`, a humanoid with AC 1, and `beast`. Both turn order and list are
/// `m`, `pc`, `beast`, and every save DC and spellcasting DC of `m` is raised so that it lands.
fn facing(monster: &str) -> EncounterState {
    let mut block = serde_json::to_value(fixture(monster)).unwrap();
    raise_dcs(&mut block);
    let monster: StatBlock = serde_json::from_value(block).unwrap();
    let mut beast = test_stat_block("beast", "Beast", 40, 1);
    beast.creature_type = "beast".into();
    let id = monster.id.clone();
    let mut state = test_encounter(
        vec![monster, test_stat_block("pc", "pc", 40, 1), beast],
        vec![test_combatant("m", &id, 40, "enemy"), test_combatant("pc", "pc", 40, "ally"), test_combatant("beast", "beast", 40, "ally")],
    );
    state.settings.rules_vintage = RulesVintage::CharmerBan;
    state.active_turn = Some("m".into());
    state
}

fn raise_dcs(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                if key == "dc" && inner.is_i64() || key == "save_dc" {
                    *inner = json!(40);
                } else {
                    raise_dcs(inner);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(raise_dcs),
        _ => {}
    }
}

fn held(state: &EncounterState, id: &str) -> Vec<(Condition, String)> {
    let c = &state.combatants[combatant_index(state, id)];
    c.conditions.iter().map(|c| (c.condition, c.source.clone().unwrap_or_default())).collect()
}

fn charmed_by_m() -> Vec<(Condition, String)> {
    vec![(Condition::Charmed, "m".into())]
}

/// Ends turns until `m`'s comes up again, checking the charm holds through the others'.
fn until_its_next_turn(state: &mut EncounterState) {
    for _ in 0..2 {
        end_turn_step(state).unwrap();
        assert_eq!(held(state, "pc"), charmed_by_m());
    }
    end_turn_step(state).unwrap();
    assert_eq!(state.active_turn.as_deref(), Some("m"));
}

#[test]
fn a_sprite_arrow_charms_until_the_sprites_next_turn() {
    let mut state = facing("sprite");
    act(&mut state, "m", "enchanting-bow", &["pc"]).unwrap();
    assert_eq!(held(&state, "pc"), charmed_by_m());
    until_its_next_turn(&mut state);
    assert_eq!(held(&state, "pc"), []);
}

#[test]
fn a_pirates_panache_charms_until_the_pirates_next_turn() {
    let mut state = facing("pirate");
    act(&mut state, "m", "enthralling-panache", &["pc"]).unwrap();
    assert_eq!(held(&state, "pc"), charmed_by_m());
    until_its_next_turn(&mut state);
    assert_eq!(held(&state, "pc"), []);
}

#[test]
fn a_harpy_song_charms_and_incapacitates_a_humanoid_until_a_repeat_save() {
    let mut state = facing("harpy");
    act(&mut state, "m", "luring-song", &["pc", "beast"]).unwrap();
    assert_eq!(held(&state, "pc"), [(Condition::Charmed, "m".into()), (Condition::Incapacitated, "m".into())]);
    assert_eq!(held(&state, "beast"), [], "only Humanoids and Giants hear it");
    // A Wisdom of 30 and a few turns are enough to pass a DC lowered to 1.
    for c in &mut state.combatants[1].conditions {
        let Duration::UntilSave { dc, .. } = &mut c.duration else { panic!("{c:?}") };
        *dc = Some(1);
    }
    end_turn_of(&mut state, "pc").unwrap();
    assert_eq!(held(&state, "pc"), [], "one save ends both");
}

#[test]
fn a_vampires_charm_casts_charm_person_in_the_forms_that_can_take_a_bonus_action() {
    for form in ["vampire-vampire", "vampire-bat"] {
        assert_eq!(fixture(form).spellcasting.unwrap().save_dc, 17, "{form}");
        let mut state = facing(form);
        act(&mut state, "m", "charm", &["pc"]).unwrap();
        assert_eq!(held(&state, "pc"), charmed_by_m(), "{form}");
        assert!(state.combatants[0].action_economy.bonus_action_used && !state.combatants[0].action_economy.action_used, "{form}");
    }
}

#[test]
fn a_vampire_in_mist_form_has_no_charm_to_cast() {
    let mist = fixture("vampire-mist");
    assert!(mist.spellcasting.is_none());
    assert!(mist.bonus_actions.iter().filter(|a| a.id == "charm").all(|a| a.effects.is_empty()));
}
