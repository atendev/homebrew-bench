use super::*;
use crate::live;

use crate::testing::{batch_spec as spec, fixture};

#[test]
fn a_batch_refuses_a_choice_reached_from_a_legendary_action() {
    let mut monster = fixture("ogre");
    monster.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Cha, save_dc: 12, attack_bonus: 4 });
    monster.legendary_actions.push(serde_json::from_value(serde_json::json!({"id": "hex", "name": "Hex", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "blindness-deafness", "slot_level": 2, "upcast": false}}]})).unwrap());
    let err = run(&spec(monster, vec![5], 1)).unwrap_err().to_string();
    assert!(err.contains("hex in legendary_actions reaches a choose_one"), "{err}");
}

#[test]
fn a_batch_refuses_to_pre_cast_a_spell_with_a_choice() {
    let option = |id: &str| serde_json::json!({"id": id, "effects": [{"timed_modifier": {"target": "armor_class", "change": {"add": 2}, "duration": {"hours": 8}, "bearer": "self"}}]});
    let spell = crate::spell::SpellEffect::parse(serde_json::json!({"id": "ward", "name": "Ward", "source": "homebrew", "pasted_source": "pasted", "level": 2,
        "casting_time": "long", "concentration": false, "effects": [{"choose_one": {"options": [option("a"), option("b")]}}]}))
    .unwrap();
    let mut spec = spec(fixture("ogre"), vec![5], 1);
    let caster = spec.party[&5].iter().find(|b| b.spell_slots.is_some()).unwrap().id.clone();
    spec.homebrew_spells = vec![spell];
    spec.pre_cast = Some(crate::pre_cast::PreCast { caster_block: caster, spell_id: "ward".into(), slot_level: None });
    let err = run(&spec).unwrap_err().to_string();
    assert!(err.contains("ward holds a choose_one, and a pre-cast names no option"), "{err}");
}

/// A fresh live fight of `monster` against the level 5 standard party.
fn level_five_fight(monster: StatBlock) -> EncounterState {
    let mut entrants = vec![Entrant { stat_block: monster, side: MONSTER_SIDE.into(), band: RangeBand::Near }];
    entrants.extend(standard_party().unwrap()[&5].iter().map(|b| Entrant { stat_block: b.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
    let start = StartSpec {
        id: "t".into(),
        origin_directory: String::new(),
        entrants,
        seed: 1,
        surprised: vec![],
        individual_initiative: true,
        settings: EncounterSettings::current(),
        homebrew_spells: vec![],
        pre_casts: vec![],
        batch: None,
    };
    live::start(start).unwrap().0
}

fn fight_with_a_summon(summoned_side: &str) -> EncounterState {
    let mut state = level_five_fight(fixture("ogre"));
    let mut summon = state.combatants.iter().find(|c| c.side_id == summoned_side).unwrap().clone();
    summon.id = "wolf".into();
    summon.name = "Wolf".into();
    summon.summon = Some(crate::encounter::SummonLink {
        summoner: summon_owner(&state, summoned_side),
        spell_id: "conjure_animals".into(),
        command: crate::summon::SummonCommand::Free,
        commanded: false,
    });
    state.combatants.push(summon);
    state
}

/// One `take_turn` of `actor` on a built state, returning the decision log. A constructed-state
/// turn is the cheap stand-in for a long simulation (ticket 078 keeps these as its exception).
fn turn_log(state: &mut EncounterState, actor: &str) -> String {
    state.active_turn = Some(actor.into());
    let mut log = Log::new(true);
    let mut damage = 0;
    take_turn(state, actor, &PolicyConstants::default(), &mut log, &mut damage);
    log.finish().unwrap()
}

/// The per-spell credit the log tallies from a stream of events.
fn tally(state: &EncounterState, events: &[EngineEvent]) -> std::collections::BTreeMap<String, CastTally> {
    let mut log = Log::new(false);
    log.tally_casts(state, events);
    log.casts
}

#[test]
fn a_spells_turn_start_damage_tallies_to_the_spell() {
    let mut state = level_five_fight(fixture("ogre"));
    let caster = summon_owner(&state, PARTY_SIDE);
    let ogre = state.combatants.iter().find(|c| c.side_id == MONSTER_SIDE).unwrap().id.clone();
    state.active_modifiers.push(serde_json::from_value(serde_json::json!({"target": "turn_start", "change": "none", "remaining": {"rounds": 10},
        "source": caster, "bearer": ogre, "by_spell": true, "source_spell": "test-curse", "on_turn_start": [{"damage": {"dice": "7d1", "type": "fire"}}]})).unwrap());
    let mut events = Vec::new();
    for _ in 0..state.combatants.len() {
        events.extend(crate::engine::finish_turn(&mut state).unwrap());
        events.extend(crate::engine::start_next_turn(&mut state).unwrap());
    }
    let casts = tally(&state, &events);
    assert_eq!((casts["test-curse"].casts, casts["test-curse"].damage), (0, 7));
}

/// The decision log of the end-of-turn step (legendary actions) on a built state.
fn end_turn_log(state: &mut EncounterState) -> String {
    let mut log = Log::new(true);
    let mut damage = 0;
    end_turn(state, &PolicyConstants::default(), &mut log, &mut damage).unwrap();
    log.finish().unwrap()
}

fn summon_owner(state: &EncounterState, side: &str) -> String {
    state.combatants.iter().find(|c| c.side_id == side).unwrap().id.clone()
}

fn set_damage_dice(entry: &mut AbilityEntry, dice: &str) {
    let Some(crate::effect::Effect::Attack(attack)) = entry.effects.first_mut() else { panic!("{} is not an attack", entry.id) };
    attack.damage[0].dice = dice.into();
    attack.modifier = 30;
}

fn failure_rows(report: &BatchReport) -> Vec<&String> {
    report.summary.warnings.iter().filter(|w| w.contains(" failed ")).collect()
}


mod assumptions;
mod control;
mod fights;
mod haste;
mod legendary;
mod lighting;
mod report;
mod summons;
mod turns;
mod warnings;
mod zones;

/// The ogre engaged with one PC, holding a table and having rolled `behavior` on it.
fn confused_ogre(behavior: &str) -> (EncounterState, String) {
    let mut state = level_five_fight(fixture("ogre"));
    let ogre = state.combatants.iter().position(|c| c.side_id == MONSTER_SIDE).unwrap();
    let pc = state.combatants.iter().position(|c| c.side_id == PARTY_SIDE).unwrap();
    let (ogre_id, pc_id) = (state.combatants[ogre].id.clone(), state.combatants[pc].id.clone());
    state.combatants[ogre].engagement.push(pc_id.clone());
    state.combatants[pc].engagement.push(ogre_id.clone());
    let row = serde_json::json!({"from": 1, "to": 10, "behavior": behavior});
    state.active_modifiers.push(
        serde_json::from_value(serde_json::json!({
            "target": {"behavior_table": {"die": 10, "rows": [row]}}, "change": "none", "remaining": "permanent",
            "bearer": ogre_id, "source": pc_id, "source_ability": "daze"
        }))
        .unwrap(),
    );
    state.turn_behavior = Some(
        serde_json::from_value(serde_json::json!({
            "bearer": ogre_id, "source": pc_id, "source_ability": "daze", "die": 5, "row": row,
            "target": (behavior == "attack_random").then_some(&pc_id)
        }))
        .unwrap(),
    );
    (state, ogre_id)
}

#[test]
fn a_turn_obeys_the_rolled_behavior() {
    let (mut state, ogre) = confused_ogre("nothing");
    let before = serde_json::to_value(&state.combatants).unwrap();
    turn_log(&mut state, &ogre);
    assert_eq!(serde_json::to_value(&state.combatants).unwrap(), before);

    let (mut state, ogre) = confused_ogre("move_away");
    turn_log(&mut state, &ogre);
    let moved = state.combatants.iter().find(|c| c.id == ogre).unwrap();
    assert!(moved.engagement.is_empty() && !moved.action_economy.action_used);

    let (mut state, ogre) = confused_ogre("move_away");
    let block = state.combatants.iter().find(|c| c.id == ogre).unwrap().stat_block_id.clone();
    state.stat_blocks.iter_mut().find(|s| s.id == block).unwrap().stat_block.speeds.get_mut("walk").unwrap().feet = 0;
    let log = turn_log(&mut state, &ogre);
    assert!(!log.contains("behavior failed"), "{log}");

    let (mut state, ogre) = confused_ogre("attack_random");
    let drawn = state.turn_behavior.clone().unwrap().target.unwrap();
    let log = turn_log(&mut state, &ogre);
    assert!(log.contains(&drawn) && !log.contains("behavior failed"), "{log}");
    assert!(state.combatants.iter().find(|c| c.id == ogre).unwrap().action_economy.action_used, "{log}");
}
