use super::*;

#[test]
fn standard_party_covers_every_level_in_archetype_order() {
    let party = standard_party().unwrap();
    assert_eq!(party.len(), 20);
    let ids: Vec<&str> = party[&3].iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["standard-defender-03", "standard-striker-03", "standard-healer-03", "standard-caster-03"]);
}

#[test]
fn a_group_fight_fields_every_copy_and_no_copies_is_refused() {
    let mut s = spec(fixture("ogre"), vec![3], 1);
    s.monster_copies = 3;
    let log = replay_fight(&s, fight_index(3, 0, 1)).unwrap().log.unwrap();
    let initiative = log.lines().find(|l| l.starts_with("INITIATIVE")).unwrap();
    for n in 1..=3 {
        assert!(initiative.contains(&format!("ogre-{n}")), "{initiative}");
    }
    s.monster_copies = 0;
    assert!(matches!(run_fights(&s), Err(BatchError::Invalid(_))));
}

#[test]
fn a_countered_party_cast_counts_as_a_cast_and_as_countered() {
    // Under policy v9 the Mage counters nothing from level 4 up (a counter pays the shared
    // pool's reserve), so the test fights at level 2, where it does.
    let s = spec(fixture("mage"), vec![2], 20);
    let (mut counted, mut logged) = (0, 0);
    for i in 0..s.fights {
        let result = replay_fight(&s, fight_index(2, i, s.fights)).unwrap();
        logged += result.log.as_deref().unwrap().lines().filter(|l| l.contains(" is countered by mage ")).count();
        for tally in result.party_casts.values() {
            assert!(tally.countered <= tally.casts, "{:?}", result.party_casts);
            counted += tally.countered as usize;
        }
    }
    assert!(logged > 0, "the Mage countered no party cast, so the test proves nothing");
    assert_eq!(counted, logged);
}

#[test]
fn fight_index_is_global_and_level_major() {
    assert_eq!(fight_index(1, 0, 100), 0);
    assert_eq!(fight_index(3, 7, 100), 207);
    assert_eq!(level_of(207, 100), 3);
    assert_eq!(level_of(99, 100), 1);
}

#[test]
fn a_template_draws_nothing_and_starts_like_a_fresh_build() {
    let mut s = spec(fixture("ogre"), vec![3], 1);
    s.monster_copies = 2;
    let templates = templates(&s, &s.levels, &PolicyConstants::default()).unwrap();
    assert_eq!(templates[&3].cursor(), 0, "building the template drew from the RNG");
    for index in [0, 7] {
        let seed = derive_fight_seed(s.master_seed, index);
        let id = format!("fight-{index}");
        let started = templates[&3].start(id.clone(), seed).unwrap();
        let built = encounter::build(&StartSpec { id, seed, ..start_spec(&s, &PolicyConstants::default(), 3) }).unwrap();
        assert_eq!(serde_json::to_value(&started).unwrap(), serde_json::to_value(&built).unwrap());
    }
}

#[test]
fn thread_count_changes_neither_report_nor_logs() {
    let s = spec(fixture("ogre"), vec![1, 2, 3], 5);
    let one = run_with_threads(&s, 1).unwrap();
    let four = run_with_threads(&s, 4).unwrap();
    assert_eq!(one.html, four.html);
    assert_eq!(one.logs, four.logs);
    assert_eq!(serde_json::to_string(&one.summary).unwrap(), serde_json::to_string(&four.summary).unwrap());
}

#[test]
fn batch_is_reproducible_and_replay_matches() {
    let s = spec(fixture("ogre"), vec![1, 2], 4);
    let a = run(&s).unwrap();
    let b = run(&s).unwrap();
    assert_eq!(a.html, b.html);
    assert_eq!(a.logs, b.logs);
    assert_eq!(serde_json::to_string(&a.summary).unwrap(), serde_json::to_string(&b.summary).unwrap());
    let sample = &a.summary.samples[0];
    let replay = replay_fight(&s, sample.index).unwrap();
    let (_, log) = a.logs.iter().find(|(f, _)| sample.file.ends_with(f.as_str())).unwrap();
    assert_eq!(replay.log.as_deref(), Some(log.as_str()));
    assert!(log.contains("STANDING ASSUMPTIONS") && log.contains("DECISION") && log.contains("RESULT"));
    assert_eq!(a.summary.levels.len(), 2);
    assert_eq!(a.summary.samples.len(), 3);
}

#[test]
fn batch_fights_decide_reaction_windows_and_log_why() {
    let s = spec(fixture("knight"), vec![1], 4);
    let logs: Vec<String> = (0..4).map(|i| replay_fight(&s, fight_index(1, i, 4)).unwrap().log.unwrap()).collect();
    let again: Vec<String> = (0..4).map(|i| replay_fight(&s, fight_index(1, i, 4)).unwrap().log.unwrap()).collect();
    assert_eq!(logs, again);
    let all = logs.join("\n");
    assert!(all.contains(&format!("Policy: {} v{} (", tactics::POLICY_ID, tactics::POLICY_VERSION)));
    assert!(all.contains("    knight: Parry (") || all.contains("    knight: holds its reaction ("), "no Parry window was decided");
    let html = run(&s).unwrap().html;
    assert!(html.contains("takes Shield or Parry only when it turns a hit into a miss"));
    assert!(html.contains("values a summon cast as the damage its summons deal per round over the buff horizon (soak and control unvalued)"));
    assert!(html.contains("over up to two rounds, no more than the fight is expected to last, weighted by the chance the caster keeps concentration, on the ally it helps most, "));
    assert!(html.contains("Haste's extra action as one more attack less a lost turn when lethargy is likely, a push as the melee it denies, and a teleport as the Opportunity Attacks it avoids, spends a Disengage only to step out of melee without provoking, gives other unscored effects no value, reads Advantage, Disadvantage and automatic save failures from the same sources the engine rolls with"));
    assert!(!html.contains("gives buffs"));
}

#[test]
fn a_monster_takes_a_policy_opportunity_attack_on_a_caster_stepping_out() {
    let mut rat = fixture("giant-rat");
    rat.hit_points.average = 200;
    let s = spec(rat, vec![5], 20);
    let logs: Vec<String> = (0..20).map(|i| replay_fight(&s, fight_index(5, i, 20)).unwrap().log.unwrap()).collect();
    let all = logs.join("\n");
    assert!(all.contains("    giant-rat: Opportunity Attack on standard-caster-05 (bite, expected "), "no Opportunity Attack fired");
    assert!(all.contains("OPPORTUNITY ATTACK giant-rat on standard-caster-05 (reaction)"));
    let lines: Vec<&str> = all.lines().collect();
    for pair in lines.windows(2) {
        assert!(!(pair[0].contains("holds its reaction against") && pair[1].contains("may use an Opportunity Attack")), "{pair:?}");
    }
}

#[test]
fn an_engaged_striker_shooting_the_ogre_names_the_close_combat_source() {
    let s = spec(fixture("ogre"), vec![1], 10);
    let all: String = (0..10).map(|i| replay_fight(&s, fight_index(1, i, 10)).unwrap().log.unwrap()).collect::<Vec<_>>().join("\n");
    assert!(
        all.lines().any(|l| l.trim_start().starts_with("Standard Striker (Level 1) attacks Ogre: ") && l.ends_with(" (Disadvantage: ranged attack in close combat)")),
        "no engaged striker shot"
    );
}

