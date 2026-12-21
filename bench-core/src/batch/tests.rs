use super::*;
use crate::live;

fn fixture(id: &str) -> StatBlock {
    serde_json::from_str(crate::embedded::fixture_json(id).unwrap()).unwrap()
}

fn spec(monster: StatBlock, levels: Vec<u8>, fights: u32) -> BatchSpec {
    BatchSpec {
        monster,
        monster_copies: 1,
        party_name: "standard".into(),
        party: standard_party().unwrap(),
        levels,
        fights,
        max_rounds: DEFAULT_MAX_ROUNDS,
        master_seed: 42,
        assumptions: vec![],
        lighting: Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![],
        pre_cast: None,
    }
}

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
        pc_dice: PcDice::Engine,
        lighting: Lighting::Unspecified,
        reaction_windows: true,
        spell_cast_windows: true,
        teleport_near: true,
        long_durations: true,
        round_durations: true,
        flat_save_bonuses: true,
        repeat_saves: true,
        end_of_turn_repeat_saves: true,
        delayed_effects: true,
        homebrew_spells: vec![],
        pre_casts: vec![],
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
mod fights;
mod haste;
mod legendary;
mod lighting;
mod report;
mod summons;
mod turns;
mod warnings;
mod zones;
