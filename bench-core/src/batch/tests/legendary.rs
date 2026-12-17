use super::*;

#[test]
fn legendary_actions_spend_in_other_turns() {
    let mut monster = fixture("ogre");
    let mut tail = monster.actions[0].clone();
    tail.id = "tail".into();
    tail.name = "Tail".into();
    monster.legendary_actions.push(tail);
    monster.legendary_uses_per_round = 1;
    let s = spec(monster, vec![5], 1);
    let fight = replay_fight(&s, fight_index(5, 0, 1)).unwrap();
    let log = fight.log.unwrap();
    assert!(log.contains("legendary action: tail"), "{log}");
    assert!(log.contains("LEGENDARY ACTION ogre: Tail (1 of 1)"), "{log}");
}

#[test]
fn the_creature_up_next_spends_before_its_budget_resets() {
    let mut monster = fixture("ogre");
    let mut tail = monster.actions[0].clone();
    tail.id = "tail".into();
    tail.name = "Tail".into();
    monster.legendary_actions.push(tail);
    monster.legendary_uses_per_round = 1;
    let s = spec(monster, vec![5], 1);
    let mut entrants = vec![Entrant { stat_block: s.monster.clone(), side: MONSTER_SIDE.into(), band: RangeBand::Near }];
    entrants.extend(s.party[&5].iter().map(|pc| Entrant { stat_block: pc.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near }));
    let (mut state, _) = live::start(StartSpec {
        id: "t".into(),
        origin_directory: String::new(),
        entrants,
        seed: 3,
        surprised: vec![],
        individual_initiative: true,
        pc_dice: PcDice::Engine,
        lighting: Lighting::Unspecified,
        reaction_windows: false,
        spell_cast_windows: false,
        teleport_near: false,
        long_durations: false,
        round_durations: false,
        flat_save_bonuses: false,
        repeat_saves: false,
        end_of_turn_repeat_saves: false,
        delayed_effects: false,
        homebrew_spells: vec![],
        pre_casts: vec![],
    })
    .unwrap();
    let ogre = state.combatants.iter().find(|c| c.side_id != PARTY_SIDE).unwrap().id.clone();
    let before = state.initiative_order.iter().position(|id| id == &ogre).unwrap();
    let len = state.initiative_order.len();
    state.active_turn = Some(state.initiative_order[(before + len - 1) % len].clone());
    let party: Vec<String> = state.combatants.iter().filter(|c| c.side_id == PARTY_SIDE).map(|c| c.id.clone()).collect();
    for c in state.combatants.iter_mut() {
        let others: Vec<String> = if c.id == ogre { party.clone() } else { vec![ogre.clone()] };
        for other in others {
            c.ranges.insert(other.clone(), RangeBand::Engaged);
            c.engagement.push(other);
        }
    }
    let mut log = Log::new(true);
    let mut damage = 0;
    end_turn(&mut state, &PolicyConstants::default(), &mut log, &mut damage).unwrap();
    let log = log.finish().unwrap();
    assert!(log.contains("LEGENDARY ACTION"), "{log}");
    assert_eq!(state.active_turn.as_deref(), Some(ogre.as_str()));
    let ogre = state.combatants.iter().find(|c| c.id == ogre).unwrap();
    assert!(!ogre.resources.keys().any(|k| k.ends_with(":legendary")), "the spend came before the reset: {:?}", ogre.resources);
}

