use super::*;

#[test]
fn replay_command_quotes_the_invocation_and_names_the_level_for_partial_parties() {
    let mut s = spec(fixture("ogre"), vec![1], 4);
    assert_eq!(replay_command(&s, 2), "bench batch ogre --seed 42 --fight 2 --fights 4");
    s.invocation = Some(Invocation {
        monster: "ogre".into(),
        party: Some("standard".into()),
        assumptions_file: None,
        assume: vec![],
        assume_reason: None,
        spells: vec![],
    });
    assert_eq!(replay_command(&s, 2), "bench batch ogre --seed 42 --fight 2 --fights 4 --party standard");
    s.invocation = Some(Invocation {
        monster: "brews/my ogre.json".into(),
        party: Some("mine".into()),
        assumptions_file: Some("a.json".into()),
        assume: vec!["abilities.x=ignored".into()],
        assume_reason: Some("the DM's call".into()),
        spells: vec![],
    });
    s.party.retain(|&l, _| l == 3);
    s.party_name = "mine".into();
    assert_eq!(
        replay_command(&s, 9),
        r"bench batch 'brews/my ogre.json' --seed 42 --fight 9 --fights 4 --party mine --levels 3 --assumptions a.json --assume abilities.x=ignored --assume-reason 'the DM'\''s call'"
    );
}

#[test]
fn unresolved_abilities_refuse_and_assumptions_clear_them() {
    let mut monster = fixture("ogre");
    monster.actions[0].agent_clauses = vec!["Something unusual happens.".into()];
    monster.actions[0].default_resolution = None;
    let id = monster.actions[0].id.clone();
    let mut s = spec(monster, vec![1], 1);
    assert_eq!(run(&s).unwrap_err(), BatchError::Unresolved(vec![id.clone()]));
    s.assumptions.push(StandingAssumption { path: format!("abilities.{id}"), value: "ignored".into(), reason: "test".into() });
    let report = run(&s).unwrap();
    assert!(report.summary.findings.iter().any(|f| f.ability_id == id && f.kind == "ignored"));
}

fn assume(spec: &mut BatchSpec, id: &str, value: &str) {
    spec.assumptions.push(StandingAssumption { path: format!("abilities.{id}"), value: value.into(), reason: "test".into() });
}

fn invalid(err: BatchError) -> String {
    match err {
        BatchError::Invalid(m) => m,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn an_assumption_on_an_ability_with_nothing_to_resolve_is_refused() {
    for value in ["ignored", "once per fight"] {
        let mut s = spec(fixture("ogre"), vec![1], 1);
        assume(&mut s, "greatclub", value);
        let message = invalid(run(&s).unwrap_err());
        assert!(message.contains("`abilities.greatclub` names Ogre's Greatclub, a `modeled` ability with no agent clauses"), "{message}");
        assert!(message.ends_with("To fight without it, edit a copy of the stat block."), "{message}");
        assert!(invalid(replay_fight(&s, 0).unwrap_err()).contains("edit a copy"));
    }
    let mut s = spec(fixture("ogre"), vec![1], 1);
    s.monster.actions[0].kind = AbilityKind::Inert;
    assume(&mut s, "greatclub", "ignored");
    assert!(invalid(run(&s).unwrap_err()).contains("a `inert` ability"));
    s.assumptions.clear();
    s.monster.actions[0].kind = AbilityKind::PartlyModeled;
    assume(&mut s, "greatclub", "ignored");
    assert!(invalid(run(&s).unwrap_err()).contains("a `partly_modeled` ability with no agent clauses"));
}

#[test]
fn an_assumption_naming_no_ability_is_refused_naming_the_monster() {
    let mut s = spec(fixture("ogre"), vec![1], 1);
    assume(&mut s, "no-such-ability", "ignored");
    assert!(invalid(run(&s).unwrap_err()).contains("`abilities.no-such-ability` names no ability of Ogre"));
    let mut s = spec(fixture("ogre"), vec![1], 1);
    assume(&mut s, "spells.x.agent_clauses.0", "ignored");
    assert!(invalid(run(&s).unwrap_err()).contains("names no ability"));
}

#[test]
fn an_assumption_with_something_to_resolve_is_accepted() {
    let mut s = spec(fixture("mage"), vec![1], 1);
    assume(&mut s, "spellcasting", "ignored");
    let report = run(&s).expect("an unmodeled ability with a default_resolution");
    assert_eq!(report.summary.standing_assumptions.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["abilities.spellcasting"]);
    let mut s = spec(fixture("ogre"), vec![1], 1);
    s.monster.actions[0].kind = AbilityKind::PartlyModeled;
    s.monster.actions[0].agent_clauses = vec!["Something unusual happens.".into()];
    s.monster.actions[0].default_resolution = None;
    assume(&mut s, "greatclub", "ignored");
    let report = run(&s).expect("a partly modeled ability with clauses");
    assert_eq!(report.summary.standing_assumptions.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["abilities.greatclub"]);
}

#[test]
fn ignored_on_a_partly_modeled_ability_says_only_the_clauses_are_left_out() {
    let mut s = spec(fixture("ogre"), vec![1], 1);
    s.monster.actions[0].kind = AbilityKind::PartlyModeled;
    s.monster.actions[0].agent_clauses = vec!["Something unusual happens.".into()];
    s.monster.actions[0].default_resolution = None;
    assume(&mut s, "greatclub", "ignored");
    let report = run(&s).unwrap();
    let f = report.summary.findings.iter().find(|f| f.ability_id == "greatclub").unwrap();
    assert_eq!(f.kind, "ignored");
    assert!(f.note.starts_with("Modeled effects run") && f.note.contains("left out") && f.note.ends_with("Something unusual happens."), "{}", f.note);
    let html = render_html(&report.summary);
    assert!(html.contains("Left out by assumption:") && !html.contains("Ignored by assumption"));
    let mut s = spec(fixture("mage"), vec![1], 1);
    assume(&mut s, "spellcasting", "ignored");
    let f = run(&s).unwrap().summary.findings.into_iter().find(|f| f.ability_id == "spellcasting").unwrap();
    assert_eq!(f.kind, "ignored");
    assert!(f.note.contains("standing assumption"), "{}", f.note);
}

#[test]
fn the_cr_curve_assumptions_pass_the_ability_check_on_every_fixture() {
    for monster in baseline::embedded_fixtures().unwrap() {
        let (_, assumptions) = baseline::ignoring_unresolved(&monster);
        let (_, resolutions) = resolve_assumptions(&assumptions).unwrap();
        check_ability_assumptions(&monster, &resolutions).unwrap_or_else(|e| panic!("{}: {e}", monster.id));
    }
}

#[test]
fn an_upcast_with_an_unapplied_clause_warns() {
    let mut monster = fixture("ogre");
    monster.actions.push(AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: "dominate-person".into(),
        name: "Dominate Person".into(),
        desc: None,
        kind: AbilityKind::Modeled,
        effects: vec![crate::effect::Effect::Cast(crate::effect::Cast {
            spell_id: "dominate-person".into(),
            slot_level: Some(6),
            upcast: true,
        })],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let report = run(&spec(monster, vec![1], 1)).unwrap();
    let expected = "Spell `dominate-person` at level 6: Your Concentration can last longer with a spell slot of level 6 (up to 10 minutes), 7 (up to 1 hour), or 8+ (up to 8 hours) is not applied; results may understate this monster.";
    assert_eq!(
        report
            .summary
            .warnings
            .iter()
            .filter(|w| *w == expected)
            .count(),
        1,
        "{:?}",
        report.summary.warnings
    );
    assert!(run(&spec(fixture("ogre"), vec![1], 1))
        .unwrap()
        .summary
        .warnings
        .iter()
        .all(|w| !w.contains("is not applied")));
}

#[test]
fn bad_assumption_paths_are_rejected() {
    let mut s = spec(fixture("ogre"), vec![1], 1);
    s.assumptions.push(StandingAssumption { path: "hp".into(), value: 3.into(), reason: "x".into() });
    assert!(matches!(run(&s), Err(BatchError::Invalid(_))));
}


#[test]
fn homebrew_spell_clauses_refuse_until_each_is_assumed_and_a_stray_path_is_invalid() {
    let mut monster = fixture("ogre");
    monster.actions.push(
        serde_json::from_value(serde_json::json!({"id": "spark-darts", "name": "Spark Darts", "kind": "modeled", "usage": "at_will",
            "effects": [{"cast": {"slot_level": null, "spell_id": "spark-darts", "upcast": false}}]}))
        .unwrap(),
    );
    let dart = serde_json::json!({"damage": {"dice": "1d4", "modifier": 1, "type": "force", "magical": true}});
    let spell = crate::spell::SpellEffect::parse(serde_json::json!({"id": "spark-darts", "name": "Spark Darts", "source": "homebrew",
        "pasted_source": "Spark Darts. 1st-level evocation...", "level": 1, "casting_time": "action", "concentration": false,
        "effects": [dart, dart, dart], "agent_clauses": ["Each dart sheds light.", "The goblin glows."], "upcast_clause": "One more dart per level."}))
    .unwrap();
    let paths = ["spells.spark-darts.agent_clauses.0", "spells.spark-darts.agent_clauses.1", "spells.spark-darts.upcast_clause"];
    let assume_path = |s: &mut BatchSpec, path: &str| s.assumptions.push(StandingAssumption { path: path.into(), value: "ignored".into(), reason: "test".into() });
    let mut s = spec(monster, vec![2], 1);
    s.homebrew_spells = vec![spell];

    assert_eq!(run(&s).unwrap_err(), BatchError::Unresolved(paths.map(String::from).to_vec()));
    assume_path(&mut s, paths[0]);
    assert_eq!(run(&s).unwrap_err(), BatchError::Unresolved(paths[1..].iter().map(|p| p.to_string()).collect()));
    for path in &paths[1..] {
        assume_path(&mut s, path);
    }
    let report = run(&s).unwrap();
    assert_eq!(report.summary.findings.iter().filter(|f| f.kind == "ignored" && f.ability_id.starts_with("spells.")).count(), 3);

    for (stray, why) in [("spells.other-spell.upcast_clause", "names no clause of a loaded homebrew spell"), ("spells.spark-darts", "is not a spell clause path")] {
        let mut s = s.clone();
        assume_path(&mut s, stray);
        let message = invalid(run(&s).unwrap_err());
        assert!(message.contains(why), "{stray}: {message}");
    }
}
