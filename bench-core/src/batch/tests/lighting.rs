use super::*;

fn lit_run(monster: &str, lighting: Lighting) -> BatchReport {
    let mut s = spec(fixture(monster), vec![1], 1);
    s.assumptions = baseline::ignoring_unresolved(&s.monster).1;
    s.lighting = lighting;
    s.baseline = Some(baseline::embedded().unwrap().unwrap());
    run(&s).unwrap()
}

#[test]
fn darkness_is_stated_and_uneven_sight_adds_a_hint_with_the_replay_command() {
    let dark = lit_run("ogre", Lighting::Darkness);
    assert!(dark.html.contains("darkness (nonmagical), a creature without Darkvision, Blindsight or Truesight sees no one; spell targeting not gated by sight (set by"), "{}", dark.html);
    assert!(dark.logs.iter().all(|(_, log)| log.contains("  lighting = darkness\n")));
    assert!(dark.summary.samples.iter().all(|s| s.replay.ends_with(" --lighting darkness")));
    assert!(dark.summary.warnings.iter().all(|w| !w.starts_with("Sight is uneven")));
    let hint = |report: &BatchReport| report.summary.warnings.iter().find(|w| w.starts_with("Sight is uneven")).cloned();
    let text = hint(&lit_run("ogre", Lighting::Unspecified)).expect("the ogre has no Darkvision and the standard party does");
    assert!(text.contains("darkness would change this result") && text.contains("--lighting darkness"), "{text}");
}

#[test]
fn even_sight_adds_no_darkness_hint() {
    let mut s = spec(fixture("ogre"), vec![1], 1);
    s.assumptions = baseline::ignoring_unresolved(&s.monster).1;
    let all_blind = |b: &mut StatBlock| b.senses.darkvision = None;
    all_blind(&mut s.monster);
    s.party.values_mut().flatten().for_each(|b| {
        b.senses.darkvision = None;
        b.senses.blindsight = None;
        b.senses.truesight = None;
    });
    let report = run(&s).unwrap();
    assert!(report.summary.warnings.iter().all(|w| !w.starts_with("Sight is uneven")), "{:?}", report.summary.warnings);
}

fn finding<'a>(report: &'a BatchReport, id: &str) -> &'a Finding {
    report.summary.findings.iter().find(|f| f.ability_id == id).unwrap()
}

#[test]
fn the_default_lighting_is_stated_and_turns_lighting_traits_off() {
    let report = lit_run("kobold-warrior", Lighting::Unspecified);
    assert!(report.html.contains("<th scope=\"row\">Lighting</th><td>unspecified, lighting traits off (set by <code>--lighting</code>)</td>"), "{}", report.html);
    assert!(report.logs.iter().all(|(_, log)| log.contains("STANDING ASSUMPTIONS\n  standard batch rules: one monster against the party, both sides start near, round cap counts as a stalemate\n  lighting = unspecified\n")));
    assert_eq!(serde_json::to_value(&report.summary).unwrap()["lighting"], "unspecified");
    assert!(finding(&report, "sunlight-sensitivity").note.starts_with("Applies in sunlight") && finding(&report, "sunlight-sensitivity").note.ends_with("off in this run."));
    assert_eq!(finding(&report, "sunlight-sensitivity").kind, "lighting");
    assert!(report.summary.samples.iter().all(|s| !s.replay.contains("--lighting")));
    assert!(!report.summary.comparison.unwrap().basis.contains("lighting unspecified"));
}

#[test]
fn sunlight_is_stated_and_turns_sunlight_traits_on() {
    let report = lit_run("kobold-warrior", Lighting::Sunlight);
    assert!(report.html.contains("<td>sunlight (also Bright Light) (set by <code>--lighting</code>)</td>"));
    assert!(report.logs.iter().all(|(_, log)| log.contains("  lighting = sunlight\n")));
    assert_eq!(serde_json::to_value(&report.summary).unwrap()["lighting"], "sunlight");
    assert!(finding(&report, "sunlight-sensitivity").note.starts_with("Applies in sunlight") && finding(&report, "sunlight-sensitivity").note.ends_with("on in this run."));
    assert!(report.summary.samples.iter().all(|s| s.replay.ends_with(" --lighting sunlight")), "{:?}", report.summary.samples);
    assert!(report.summary.comparison.unwrap().basis.ends_with(" The baseline curve's fixtures fought with lighting unspecified."));
}

#[test]
fn dim_and_bright_light_rows_and_the_cloaker_line() {
    assert!(lit_run("cloaker", Lighting::DimLight).html.contains("<td>dim light (set by"));
    let bright = lit_run("cloaker", Lighting::BrightLight);
    assert!(bright.html.contains("<td>bright light (set by"));
    assert!(finding(&bright, "light-sensitivity").note.starts_with("Applies in Bright Light") && finding(&bright, "light-sensitivity").note.ends_with("on in this run."));
}

#[test]
fn a_vampire_spawn_in_sunlight_reports_its_lighting_and_its_clause() {
    let report = lit_run("vampire-spawn", Lighting::Sunlight);
    let sunlight = finding(&report, "sunlight");
    assert_eq!(sunlight.kind, "skipped");
    assert!(sunlight.note.starts_with("Applies in sunlight; on in this run.") && sunlight.note.contains("The vampire takes 20 Radiant damage") && sunlight.note.ends_with("starts its turn in sunlight."), "{}", sunlight.note);
    assert!(report.summary.warnings.iter().any(|w| w.starts_with("Skipped mechanic: Sunlight (sunlight)")));
}

