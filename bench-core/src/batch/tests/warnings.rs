use super::*;

fn failure_lines_in_every_fight(s: &BatchSpec) -> usize {
    s.levels
        .iter()
        .flat_map(|&l| (0..s.fights).map(move |i| fight_index(l, i, s.fights)))
        .map(|index| replay_fight(s, index).unwrap().log.unwrap())
        .map(|log| log.lines().filter(|l| l.contains("plan failed")).count())
        .sum()
}

#[test]
fn an_action_that_always_errors_warns_once_with_its_count() {
    let mut ogre = fixture("ogre");
    ogre.actions.retain(|a| a.id == "greatclub");
    set_damage_dice(&mut ogre.actions[0], "70");
    let s = spec(ogre, vec![1], 4);
    let report = run(&s).unwrap();
    assert_eq!(report.summary.levels[0].fights, 4);
    let warnings = failure_rows(&report);
    assert_eq!(warnings.len(), 1, "{:?}", report.summary.warnings);
    let failures = failure_lines_in_every_fight(&s);
    assert!(failures > 0);
    assert!(
        warnings[0].starts_with(&format!("Ogre: Greatclub failed {failures} times (invalid dice expression 70); ")),
        "{}",
        warnings[0]
    );
}

#[test]
fn two_errors_on_one_action_give_two_warnings() {
    let mut ogre = fixture("ogre");
    set_damage_dice(&mut ogre.actions[0], "70");
    set_damage_dice(&mut ogre.actions[1], "71");
    let multiattack: AbilityEntry = serde_json::from_value(serde_json::json!({
        "id": "multiattack", "name": "Multiattack", "kind": "modeled",
        "effects": [{"multiattack": {"steps": [{"action": {"action_id": "javelin", "count": 1}}, {"action": {"action_id": "greatclub", "count": 1}}]}}]
    }))
    .unwrap();
    ogre.actions = vec![multiattack, ogre.actions[0].clone(), ogre.actions[1].clone()];
    ogre.actions[1].kind = AbilityKind::Inert;
    ogre.actions[2].kind = AbilityKind::Inert;
    let report = run(&spec(ogre, vec![1, 2, 3], 4)).unwrap();
    let warnings = failure_rows(&report);
    for dice in ["70", "71"] {
        let wanted = "Ogre: Multiattack failed ";
        let hits = warnings.iter().filter(|w| w.starts_with(wanted) && w.contains(&format!("(invalid dice expression {dice})"))).count();
        assert_eq!(hits, 1, "{warnings:?}");
    }
}

#[test]
fn a_reaction_that_errors_is_blamed_on_its_reactor() {
    let mut ogre = fixture("ogre");
    ogre.actions.retain(|a| a.id == "greatclub");
    set_damage_dice(&mut ogre.actions[0], "70");
    let report = run(&spec(ogre, vec![3, 4], 8)).unwrap();
    let rows = failure_rows(&report);
    assert!(rows.iter().all(|w| w.starts_with("Ogre: Greatclub failed ")), "{rows:?}");
    assert!(
        rows.iter().any(|w| w.contains(" as a reaction during another creature's action (invalid dice expression 70); ")),
        "{rows:?}"
    );
}

#[test]
fn a_failed_legendary_action_loses_the_legendary_action() {
    let mut ogre = fixture("ogre");
    let mut tail = ogre.actions[0].clone();
    tail.id = "tail".into();
    tail.name = "Tail".into();
    set_damage_dice(&mut tail, "70");
    ogre.legendary_actions.push(tail);
    ogre.legendary_uses_per_round = 1;
    let report = run(&spec(ogre, vec![5], 4)).unwrap();
    let rows = failure_rows(&report);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("Ogre: Tail failed ") && rows[0].ends_with("; the legendary action was lost each time"), "{}", rows[0]);
}

#[test]
fn a_plan_whose_recomputed_plan_also_fails_lost_the_action() {
    let mut ogre = fixture("ogre");
    ogre.actions[0].id = "big-club".into();
    ogre.actions[0].name = "Big Club".into();
    ogre.actions[0].usage = Some(crate::effect::Usage::PerDay { uses: 1, group: None });
    set_damage_dice(&mut ogre.actions[0], "70");
    set_damage_dice(&mut ogre.actions[1], "71");
    if let Some(crate::effect::Effect::Attack(attack)) = ogre.actions[0].effects.first_mut() {
        attack.damage[0].modifier = 40;
    }
    let report = run(&spec(ogre, vec![1], 4)).unwrap();
    let rows = failure_rows(&report);
    let big = rows.iter().find(|w| w.starts_with("Ogre: Big Club failed ")).unwrap_or_else(|| panic!("{rows:?}"));
    assert!(big.ends_with("; the action was lost each time"), "{rows:?}");
}

#[test]
fn each_row_tail_says_what_followed_the_failures() {
    let failure = |action: &str, lost: bool, during: &'static str, reactor: bool| PlanFailure {
        combatant: "Ogre".into(),
        role_keyed: false,
        action: action.into(),
        error: "boom".into(),
        during,
        as_reaction: reactor,
        lost,
    };
    let result = FightResult {
        level: 1,
        index: 0,
        seed: 0,
        outcome: Outcome::PartyWin,
        rounds: 1,
        monster_damage: 0,
        pc_deaths: 0,
        log: None,
        plan_failures: vec![
            failure("Club", true, "action", false),
            failure("Club", false, "action", false),
            failure("Club", true, "action", false),
            failure("Shove", false, "bonus action", false),
            failure("Club", true, "action", true),
        ],
        party_casts: BTreeMap::new(),
    };
    let warnings = plan_failure_warnings(&[result]);
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    let facts = ["Club failed 3 times", "Club failed once as a reaction", "Shove failed once"];
    let tails = ["lost 2 times and a recomputed plan ran the other time", "lost each time", "recomputed plan ran instead each time"];
    for (warning, (fact, tail)) in warnings.iter().zip(facts.into_iter().zip(tails)) {
        assert!(warning.starts_with("Ogre: ") && warning.contains(fact) && warning.contains(tail) && warning.contains("(boom)"), "{warning}");
    }
}

fn break_longbow(block: &mut StatBlock) {
    let bow = block.actions.iter_mut().find(|a| a.id == "longbow").unwrap();
    set_damage_dice(bow, "70");
}

fn broken_striker_rows(levels: Vec<u8>, edit: impl Fn(&mut Party)) -> Vec<String> {
    let mut s = spec(fixture("ogre"), levels.clone(), 20);
    for l in &levels {
        s.party.get_mut(l).unwrap().iter_mut().filter(|b| b.id.contains("striker")).for_each(break_longbow);
    }
    edit(&mut s.party);
    failure_rows(&run(&s).unwrap()).into_iter().cloned().collect()
}

#[test]
fn a_broken_party_role_is_one_row_across_levels() {
    let rows = broken_striker_rows(vec![3, 4, 5], |_| {});
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("Striker (levels 3-5): Longbow failed "), "{rows:?}");
    assert!(rows[0].contains("(invalid dice expression 70)"), "{rows:?}");
}

#[test]
fn two_members_of_a_role_keep_their_names() {
    let rows = broken_striker_rows(vec![3], |party| {
        let mut extra = party[&3].iter().find(|b| b.id.contains("striker")).unwrap().clone();
        extra.id = "extra-striker-03".into();
        extra.name = "Extra Striker".into();
        party.get_mut(&3).unwrap().push(extra);
    });
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().any(|r| r.starts_with("Standard Striker (Level 3): Longbow failed ")), "{rows:?}");
    assert!(rows.iter().any(|r| r.starts_with("Extra Striker: Longbow failed ")), "{rows:?}");
}

#[test]
fn a_member_naming_no_role_keeps_its_name() {
    let rows = broken_striker_rows(vec![3], |party| {
        let members = party.get_mut(&3).unwrap();
        let striker = members.iter_mut().find(|b| b.id.contains("striker")).unwrap();
        striker.id = "archer-03".into();
    });
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].starts_with("Standard Striker (Level 3): Longbow failed "), "{rows:?}");
}

#[test]
fn ids_in_error_text_become_labels_on_whole_tokens() {
    let labels = |pairs: &[(&str, &str, bool)]| pairs.iter().map(|&(a, b, c)| (a.to_string(), b.to_string(), c)).collect::<Vec<_>>();
    let l = labels(&[("standard-striker-05-1", "Striker", true), ("standard-striker-05-10", "Other", false), ("ogre", "Ogre", false)]);
    assert_eq!(replace_ids("standard-striker-05-1 cannot act", &l), "Striker cannot act");
    assert_eq!(replace_ids("standard-striker-05-10 cannot act", &l), "Other cannot act");
    assert_eq!(replace_ids("(standard-striker-05-1, ogre)", &l), "(Striker, Ogre)");
    assert_eq!(replace_ids("x-standard-striker-05-1 and standard-striker-05-1x and ogres", &l), "x-standard-striker-05-1 and standard-striker-05-1x and ogres");
    assert_eq!(replace_ids("no ids here", &l), "no ids here");
}

#[test]
fn level_lists_are_compact_ascending_ranges() {
    let list = |v: &[u8]| level_list(&v.iter().copied().collect());
    assert_eq!(list(&[5]), "level 5");
    assert_eq!(list(&[3, 4, 5]), "levels 3-5");
    assert_eq!(list(&[10, 1, 2, 3, 4, 7, 9]), "levels 1-4, 7, 9-10");
}

#[test]
fn labels_resolve_roles_only_for_unique_party_members() {
    let mut s = spec(fixture("ogre"), vec![3], 1);
    let extra = {
        let mut e = s.party[&3].iter().find(|b| b.id.contains("striker")).unwrap().clone();
        e.id = "extra-striker-03".into();
        e.name = "Extra Striker".into();
        e
    };
    let party = s.party.get_mut(&3).unwrap();
    party.push(extra);
    let mut entrants = vec![Entrant { stat_block: s.monster.clone(), side: MONSTER_SIDE.into(), band: RangeBand::Near }];
    for pc in &s.party[&3] {
        entrants.push(Entrant { stat_block: pc.clone(), side: PARTY_SIDE.into(), band: RangeBand::Near });
    }
    let (state, _) = live::start(StartSpec {
        id: "labels".into(),
        origin_directory: String::new(),
        entrants,
        seed: 1,
        surprised: vec![],
        individual_initiative: true,
        settings: EncounterSettings { lighting: s.lighting, ..EncounterSettings::current() },
        homebrew_spells: vec![],
        pre_casts: vec![],
        batch: None,
    })
    .unwrap();
    let labels = failure_labels(&state);
    let label_of = |needle: &str| labels.iter().find(|(id, _, _)| id.contains(needle)).map(|(_, l, r)| (l.as_str(), *r)).unwrap();
    assert_eq!(label_of("defender"), ("Defender", true));
    assert_eq!(label_of("caster"), ("Caster", true));
    assert_eq!(label_of("standard-striker"), ("Standard Striker (Level 3)", false));
    assert_eq!(label_of("extra-striker"), ("Extra Striker", false));
    assert_eq!(label_of("ogre"), ("Ogre", false));
}

#[test]
fn a_clean_batch_has_no_plan_failure_warning() {
    let report = run(&spec(fixture("ogre"), vec![1, 2], 4)).unwrap();
    assert_eq!(failure_rows(&report), Vec::<&String>::new());
}

#[test]
fn skipped_defaults_warn() {
    let mut monster = fixture("ogre");
    monster.traits.push(AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "odd-aura".into(),
        name: "Odd Aura".into(),
        desc: None,
        kind: AbilityKind::Unmodeled,
        effects: vec![],
        agent_clauses: vec![],
        default_resolution: Some(DefaultResolution::Skipped),
        usage: None,
        trigger: None,
    });
    let report = run(&spec(monster, vec![1], 1)).unwrap();
    assert!(report.summary.warnings.iter().any(|w| w.contains("Odd Aura")));
    assert!(report.html.contains("Skipped mechanic"));
}

#[test]
fn no_provoke_and_disengage_abilities_are_not_called_unmodeled() {
    let mut monster = fixture("goblin-warrior");
    monster.traits.push(AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "flyby".into(),
        name: "Flyby".into(),
        desc: None,
        kind: AbilityKind::Modeled,
        effects: vec![crate::effect::Effect::NoProvoke],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let mut s = spec(monster, vec![1], 1);
    s.assumptions = baseline::ignoring_unresolved(&s.monster).1;
    let report = run(&s).unwrap();
    let kind = |id: &str| report.summary.findings.iter().find(|f| f.ability_id == id).map(|f| f.kind.as_str());
    assert_eq!((kind("flyby"), kind("nimble-escape")), (None, Some("ignored")));
    assert!(!report.summary.warnings.iter().any(|w| w.contains("Flyby") || w.contains("Nimble Escape")), "{:?}", report.summary.warnings);
    let log = replay_fight(&s, fight_index(1, 0, 1)).unwrap().log.unwrap();
    assert!(!log.contains("Skipped mechanic warning"), "{log}");
}

