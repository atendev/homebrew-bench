//! Every committed SRD fixture must deserialize into the canonical stat block schema.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use bench_core::embedded;
use bench_core::testing;
use bench_core::stat_block::StatBlock;

fn fixture_text(id: &str) -> &'static str {
    testing::data();
    embedded::fixture_json(id).unwrap_or_else(|| panic!("no fixture {id}"))
}

fn fixture_files() -> embedded::Table {
    testing::data();
    embedded::fixtures()
}

#[test]
fn srd_fixtures_validate_against_stat_block_schema() {
    let mut count = 0;
    let mut failures = Vec::new();
    for (path, text) in fixture_files() {
        if let Err(err) = serde_json::from_str::<StatBlock>(text) {
            failures.push(format!("{path}: {err}"));
        }
        count += 1;
    }
    assert!(count > 0, "no fixtures found");
    assert!(failures.is_empty(), "fixtures failing the schema:\n{}", failures.join("\n"));
}

fn action_clauses(fixture: &str, action_id: &str) -> Vec<String> {
    let block: serde_json::Value = serde_json::from_str(fixture_text(fixture)).expect("fixture is JSON");
    let action = block["actions"]
        .as_array()
        .expect("actions array")
        .iter()
        .find(|a| a["id"] == action_id)
        .unwrap_or_else(|| panic!("{fixture} has no action {action_id}"));
    action["agent_clauses"]
        .as_array()
        .map(|clauses| clauses.iter().map(|c| c.as_str().expect("string clause").to_string()).collect())
        .unwrap_or_default()
}

#[test]
fn hit_sentence_tail_effects_become_agent_clauses() {
    let slam = action_clauses("clay-golem", "slam");
    assert_eq!(slam.len(), 1, "{slam:?}");
    assert!(slam[0].contains("Hit Point maximum decreases"), "{slam:?}");
    let otyugh = action_clauses("otyugh", "bite");
    assert_eq!(otyugh.len(), 2, "{otyugh:?}");
    assert!(otyugh[0].contains("Poisoned condition"), "{otyugh:?}");
    let roper = action_clauses("roper", "tentacle");
    assert_eq!(roper.len(), 2, "{roper:?}");
    assert!(roper[0].contains("Grappled condition (escape DC 14)") && roper[0].contains("Poisoned condition"), "{roper:?}");
    let bow = action_clauses("sprite", "enchanting-bow");
    assert_eq!(bow.len(), 1, "{bow:?}");
    assert!(bow[0].contains("Charmed condition until the start"), "{bow:?}");
}

#[test]
fn conditional_damage_tails_are_not_duplicated_as_effects() {
    let scimitar = action_clauses("goblin-warrior", "scimitar");
    assert_eq!(scimitar.len(), 1, "{scimitar:?}");
    assert!(scimitar[0].starts_with("Conditional damage, not modeled") && scimitar[0].contains("1d4"), "{scimitar:?}");
}

fn multiattack_steps(fixture: &str) -> Vec<bench_core::effect::MultiattackStep> {
    let block: StatBlock = serde_json::from_str(fixture_text(fixture)).expect("valid fixture");
    let action = block.actions.into_iter().find(|a| a.id == "multiattack").expect("multiattack action");
    match action.effects.into_iter().next() {
        Some(bench_core::effect::Effect::Multiattack(multi)) => multi.steps,
        other => panic!("{fixture} multiattack is {other:?}"),
    }
}

#[test]
fn all_srd_monsters_graduate() {
    assert_eq!(fixture_files().len(), 341);
}

#[test]
fn multiattack_spell_options_cast_through_spellcasting() {
    use bench_core::effect::MultiattackStep;
    let steps = multiattack_steps("adult-black-dragon");
    let MultiattackStep::Choice { options, pick: 1 } = &steps[1] else { panic!("{steps:?}") };
    let cast = options[1].cast.as_ref().expect("acid arrow option casts");
    assert_eq!((options[1].action_id.as_str(), cast.spell_id.as_str(), cast.slot_level, cast.upcast), ("spellcasting", "acid-arrow", Some(3), true));
}

#[test]
fn grouped_and_optional_multiattack_steps_become_alternatives() {
    use bench_core::effect::MultiattackStep;
    let medusa = multiattack_steps("medusa");
    let [MultiattackStep::Alternatives { sets }] = medusa.as_slice() else { panic!("{medusa:?}") };
    assert_eq!(sets.iter().map(Vec::len).collect::<Vec<_>>(), [2, 1]);
    let erinyes = multiattack_steps("erinyes");
    let MultiattackStep::Alternatives { sets } = &erinyes[1] else { panic!("{erinyes:?}") };
    assert!(sets[1].is_empty(), "Entangling Rope is optional");
}

fn casts_in(value: &serde_json::Value, out: &mut Vec<bench_core::effect::Cast>) {
    match value {
        serde_json::Value::Object(map) => {
            if map.contains_key("spell_id") {
                out.push(serde_json::from_value(value.clone()).expect("cast"));
            }
            map.values().for_each(|v| casts_in(v, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| casts_in(v, out)),
        _ => {}
    }
}

#[test]
fn fixture_and_party_casts_upcast_exactly_above_the_spell_level() {
    testing::data();
    let effects: serde_json::Value = serde_json::from_str(embedded::spell_effects_json()).unwrap();
    let mut faults = Vec::new();
    let mut checked = 0;
    let party: Vec<_> = embedded::standard_party_json().collect();
    for files in [fixture_files(), &party] {
        for (path, text) in files {
            let block: serde_json::Value = serde_json::from_str(text).unwrap();
            let mut casts = Vec::new();
            casts_in(&block, &mut casts);
            for cast in casts {
                let Some(level) = effects[&cast.spell_id]["level"].as_u64() else {
                    continue;
                };
                checked += 1;
                let slot = cast.slot_level.map(u64::from);
                if slot.is_some_and(|s| s < level) || (level == 0 && slot.is_some()) {
                    faults.push(format!(
                        "{}: {} at slot {slot:?} is below level {level}",
                        path,
                        cast.spell_id
                    ));
                }
                if cast.upcast != slot.is_some_and(|s| s > level) {
                    faults.push(format!(
                        "{}: {} at slot {slot:?} has upcast {}",
                        path,
                        cast.spell_id,
                        cast.upcast
                    ));
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} casts checked");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

fn lighting_trait(fixture: &str) -> serde_json::Value {
    let block: serde_json::Value = serde_json::from_str(fixture_text(fixture)).expect("fixture is JSON");
    block["traits"]
        .as_array()
        .expect("traits array")
        .iter()
        .find(|t| t["effects"].as_array().is_some_and(|e| e.iter().any(|e| e.get("roll_modifier").is_some())))
        .unwrap_or_else(|| panic!("{fixture} has no lighting trait"))
        .clone()
}

fn modifiers(lighting: &str, targets: &[&str]) -> serde_json::Value {
    targets
        .iter()
        .map(|t| {
            let target = if *t == "attack_rolls" { serde_json::json!(t) } else { serde_json::json!({ *t: {"ability": null} }) };
            serde_json::json!({"roll_modifier": {"disposition": "disadvantage", "lighting": lighting, "target": target}})
        })
        .collect()
}

#[test]
fn the_eleven_lighting_traits_import_as_roll_modifiers() {
    let checks_and_attacks = modifiers("sunlight", &["attack_rolls", "ability_checks"]);
    for fixture in ["kobold-warrior", "drider", "specter", "wight", "wraith"] {
        let t = lighting_trait(fixture);
        assert_eq!((t["kind"].as_str(), &t["effects"]), (Some("modeled"), &checks_and_attacks), "{fixture}");
        assert!(t.get("default_resolution").is_none(), "{fixture}");
    }
    let shadow = lighting_trait("shadow");
    assert_eq!(shadow["effects"], modifiers("sunlight", &["attack_rolls", "saving_throws", "ability_checks"]));
    assert_eq!(shadow["kind"], "modeled");
    let cloaker = lighting_trait("cloaker");
    assert_eq!(cloaker["effects"], modifiers("bright_light", &["attack_rolls"]));
    assert_eq!(cloaker["kind"], "modeled");
    for fixture in ["vampire-spawn", "vampire-vampire", "vampire-bat", "vampire-mist"] {
        let t = lighting_trait(fixture);
        assert_eq!(t["effects"], checks_and_attacks, "{fixture}");
        assert_eq!(t["kind"], "partly_modeled", "{fixture}");
        assert_eq!(t["default_resolution"], "skipped", "{fixture}");
        let clauses = t["agent_clauses"].as_array().unwrap();
        assert_eq!(clauses.len(), 1, "{fixture}");
        assert!(clauses[0].as_str().unwrap().contains("20 Radiant damage"), "{fixture}");
    }
}

fn reaction(fixture: &str, reaction_id: &str) -> serde_json::Value {
    let block: serde_json::Value = serde_json::from_str(fixture_text(fixture)).expect("fixture is JSON");
    block["reactions"]
        .as_array()
        .expect("reactions array")
        .iter()
        .find(|r| r["id"] == reaction_id)
        .unwrap_or_else(|| panic!("{fixture} has no reaction {reaction_id}"))
        .clone()
}

#[test]
fn reflexive_antennae_uses_antennae_when_hit() {
    let antennae = reaction("rust-monster", "reflexive-antennae");
    assert_eq!(antennae["trigger"], serde_json::json!({"hit_by_attack_roll": {"attack": "any"}}));
    assert_eq!(antennae["effects"], serde_json::json!([{"use_action": {"action_id": "antennae"}}]));
    assert_eq!(antennae["kind"], "partly_modeled");
    assert_eq!(antennae["default_resolution"], "skipped");
    assert!(antennae["agent_clauses"][0].as_str().unwrap().contains("Antennae is not modeled"));
}

#[test]
fn protective_magic_splits_into_shield_and_counterspell_on_one_pool() {
    for (fixture, usage, dc) in [
        ("mage", serde_json::json!({"per_day": {"group": "protective-magic", "uses": 3}}), 14),
        ("archmage", serde_json::json!({"per_day": {"group": "protective-magic", "uses": 3}}), 17),
        ("lich", serde_json::Value::Null, 20),
    ] {
        let shield = reaction(fixture, "protective-magic-shield");
        assert_eq!(shield["trigger"], serde_json::json!({"hit_by_attack_roll": {"attack": "any"}}), "{fixture}");
        assert_eq!(shield["effects"], serde_json::json!([{"cast": {"spell_id": "shield", "slot_level": null, "upcast": false}}]), "{fixture}");
        let counter = reaction(fixture, "protective-magic-counterspell");
        assert_eq!(counter["trigger"], serde_json::json!({"spell_cast": {"caster": "enemy"}}), "{fixture}");
        assert_eq!(counter["effects"], serde_json::json!([{"cast": {"spell_id": "counterspell", "slot_level": null, "upcast": false}}]), "{fixture}");
        for entry in [&shield, &counter] {
            assert_eq!(entry["usage"], usage, "{fixture}");
            assert_eq!(entry["kind"], "modeled", "{fixture}");
            assert!(entry.get("agent_clauses").is_none(), "{fixture}");
        }
        let block: serde_json::Value = serde_json::from_str(fixture_text(fixture)).unwrap();
        assert_eq!(block["spellcasting"], serde_json::json!({"ability": "int", "attack_bonus": dc - 8, "save_dc": dc}), "{fixture}");
    }
}

#[test]
fn srd_importer_reproduces_the_committed_fixtures() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join("srd-import");
    if copy.exists() {
        fs::remove_dir_all(&copy).unwrap();
    }
    for input in [
        "scripts/import-srd-monsters.py",
        "data/srd/COMMIT",
        "data/srd/corrections.json",
        "data/srd/2024/5e-SRD-Monsters.json",
        "data/srd/2024/5e-SRD-Spells.json",
        "data/spells/effects.json",
    ] {
        fs::create_dir_all(copy.join(input).parent().unwrap()).unwrap();
        fs::copy(repo.join(input), copy.join(input)).unwrap();
    }
    let status = Command::new("python3")
        .arg("-I")
        .arg(copy.join("scripts/import-srd-monsters.py"))
        .status()
        .expect("run the importer with python3");
    assert!(status.success(), "importer failed: {status}");

    let fixture_names = |root: &Path| -> BTreeSet<String> {
        fs::read_dir(root.join("data/fixtures"))
            .unwrap()
            .map(|entry| format!("data/fixtures/{}", entry.unwrap().file_name().to_string_lossy()))
            .collect()
    };
    let mut outputs = fixture_names(repo);
    assert_eq!(outputs, fixture_names(&copy), "the importer writes a different set of fixtures");
    outputs.extend(["data/srd/import-review.md", "data/srd/import-review.json"].map(String::from));
    let drifted: Vec<_> = outputs
        .iter()
        .filter(|file| fs::read(repo.join(file)).unwrap() != fs::read(copy.join(file)).unwrap())
        .collect();
    assert!(drifted.is_empty(), "hand edits the importer would drop, record them in data/srd/corrections.json: {drifted:?}");
}
