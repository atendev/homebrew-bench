use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Bench {
    home: PathBuf,
    cwd: PathBuf,
}

impl Bench {
    fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("bench-cli-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let cwd = root.join("work");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        Self { home, cwd }
    }

    fn run(&self, args: &[&str]) -> (i32, Value) {
        let out = Command::new(env!("CARGO_BIN_EXE_bench"))
            .args(args)
            .env("BENCH_HOME", &self.home)
            .current_dir(&self.cwd)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        let json = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{args:?}: {e}\n{text}"));
        (out.status.code().unwrap_or(-1), json)
    }

    fn ok(&self, args: &[&str]) -> Value {
        let (code, json) = self.run(args);
        assert_eq!(code, 0, "{args:?}: {json:#}");
        json["data"].clone()
    }

    fn err(&self, args: &[&str]) -> String {
        let (code, json) = self.run(args);
        assert_ne!(code, 0, "{args:?} should fail: {json:#}");
        json["error"]["code"].as_str().unwrap().to_string()
    }

    fn start(&self, extra: &[&str]) -> Value {
        let pc = data("party/standard/standard-striker-03.json");
        let goblin = data("fixtures/goblin-warrior.json");
        let mut args = vec!["start", pc.as_str(), goblin.as_str(), "--seed", "11"];
        args.extend_from_slice(extra);
        self.ok(&args)
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.home.parent().unwrap());
    }
}

fn data(rel: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data").join(rel).display().to_string()
}

fn attack(bench: &Bench) -> Vec<String> {
    let state = bench.ok(&["state"]);
    let actor = state["digest"]["active_turn"].as_str().unwrap().to_string();
    let (action, target) = if actor == "standard-striker-03" {
        ("longbow", "goblin-warrior")
    } else {
        ("shortbow", "standard-striker-03")
    };
    vec!["action".into(), actor, action.into(), target.into()]
}

fn strs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

#[test]
fn start_writes_state_log_and_index() {
    let bench = Bench::new();
    let out = bench.start(&[]);
    assert_eq!(out["encounter"], "goblin-warrior-1");
    assert!(out["digest"].is_object());
    assert!(out["events"].as_array().unwrap().len() > 2);
    let state = bench.home.join("encounters/goblin-warrior-1.json");
    let log = bench.home.join("encounters/goblin-warrior-1.log");
    assert!(state.is_file() && log.is_file());
    let list = bench.ok(&["list"]);
    assert_eq!(list["encounters"][0]["id"], "goblin-warrior-1");

    let second = bench.start(&["--output", "workspace"]);
    assert_eq!(second["encounter"], "goblin-warrior-2");
    assert!(bench.cwd.join(".bench/encounters/goblin-warrior-2.json").is_file());
}

#[test]
fn undo_then_reissue_gets_the_same_dice_and_replay_matches() {
    let bench = Bench::new();
    bench.start(&[]);
    let cmd = attack(&bench);
    let first = bench.ok(&strs(&cmd));
    let undo = bench.ok(&["undo"]);
    assert!(undo["events"][0]["line"].as_str().unwrap().starts_with("UNDO reverts entry [1]"));
    let again = bench.ok(&strs(&cmd));
    assert_eq!(first["events"], again["events"]);
    bench.ok(&["end-turn"]);
    let replay = bench.ok(&["replay"]);
    assert_eq!(replay["matches"], true, "{replay:#}");
    assert_eq!(replay["commands"], 4);
}

#[test]
fn nimble_escape_disengages_as_a_bonus_action_with_no_target() {
    let bench = Bench::new();
    let start = bench.start(&[]);
    assert_eq!(start["digest"]["active_turn"], "goblin-warrior");
    let out = bench.ok(&["action", "goblin-warrior", "nimble-escape"]);
    assert_eq!(out["events"][0]["line"], "goblin-warrior uses Nimble Escape to Disengage");
    let goblin = out["digest"]["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "goblin-warrior").unwrap();
    assert_eq!(goblin["action_economy"]["bonus_action_used"], true);
    assert_eq!(goblin["action_economy"]["action_used"], false);
    let replay = bench.ok(&["replay"]);
    assert_eq!(replay["matches"], true, "{replay:#}");
}

#[test]
fn escape_spends_the_action_to_end_a_held_condition() {
    let bench = Bench::new();
    bench.start(&[]);
    let held = r#"[{"condition":"restrained","duration":"permanent","escape":{"check":"best","dc":{"fixed":1}}}]"#;
    bench.ok(&["override", "goblin-warrior.conditions", held, "--reason", "netted"]);
    let out = bench.ok(&["escape", "goblin-warrior"]);
    let lines: Vec<String> = out["events"].as_array().unwrap().iter().map(|e| e["line"].as_str().unwrap().to_string()).collect();
    assert!(lines.iter().any(|l| l.contains("succeeds to escape restrained")), "{lines:?}");
    let goblin = out["digest"]["combatants"].as_array().unwrap().iter().find(|c| c["id"] == "goblin-warrior").unwrap();
    assert_eq!(goblin["action_economy"]["action_used"], true);
    assert!(goblin["conditions"].as_array().unwrap().is_empty(), "{goblin:#}");
    assert_eq!(bench.err(&["escape", "goblin-warrior"]), "illegal_action");
    let replay = bench.ok(&["replay"]);
    assert_eq!(replay["matches"], true, "{replay:#}");
}

#[test]
fn hand_edited_state_is_refused() {
    let bench = Bench::new();
    bench.start(&[]);
    let path = bench.home.join("encounters/goblin-warrior-1.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut state: Value = serde_json::from_str(&text).unwrap();
    state["combatants"][1]["hp"] = Value::from(1);
    state["combatants"][0]["hp"] = Value::from(1);
    std::fs::write(&path, serde_json::to_string(&state).unwrap()).unwrap();
    assert_eq!(bench.err(&["state"]), "state_tampered");
    assert_eq!(bench.err(&["end-turn"]), "state_tampered");
}

#[test]
fn override_validates_paths_and_public_view_hides_values() {
    let bench = Bench::new();
    bench.start(&[]);
    bench.ok(&["override", "goblin-warrior.hp", "2", "--reason", "earlier fight"]);
    bench.ok(&["override", "standard-striker-03.conditions", r#"["prone"]"#, "--reason", "tripped"]);
    bench.ok(&["override", "standard-striker-03.conditions", "--clear", "--reason", "stood"]);
    assert_eq!(bench.err(&["override", "goblin-warrior.id", "x", "--reason", "r"]), "invalid_override");
    assert_eq!(bench.err(&["override", "engine_version", "\"9\"", "--reason", "r"]), "invalid_override");
    assert_eq!(bench.err(&["override", "goblin-warrior.hp", "lots", "--reason", "r"]), "invalid_override");
    assert_eq!(bench.err(&["override", "nobody.hp", "3", "--reason", "r"]), "invalid_override");

    let public = bench.ok(&["state", "--public"]);
    let goblin = public["digest"]["combatants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "goblin-warrior")
        .unwrap()
        .clone();
    assert_eq!(goblin["wounded"], "at death's door");
    assert!(goblin.get("hp").is_none());

    let log = bench.ok(&["log", "--public"])["log"].as_str().unwrap().to_string();
    assert!(log.contains("OVERRIDE goblin-warrior.hp (reason: earlier fight)"), "{log}");
    assert!(!log.contains("= 2"), "{log}");
    let full = bench.ok(&["log"])["log"].as_str().unwrap().to_string();
    assert!(full.contains("OVERRIDE goblin-warrior.hp = 2 (reason: earlier fight)"), "{full}");
}

#[test]
fn house_rule_slugs_are_checked() {
    let bench = Bench::new();
    bench.start(&[]);
    assert_eq!(bench.err(&["roll", "1d6", "--reason", "r", "--rule", "flanking"]), "unknown_house_rule");
    let rules = bench.cwd.join(".bench/house-rules");
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::write(rules.join("flanking.md"), "# Flanking\n").unwrap();
    let out = bench.ok(&["roll", "1d6", "--reason", "r", "--rule", "flanking"]);
    let line = out["events"][0]["line"].as_str().unwrap();
    assert!(line.starts_with("AGENT JUDGMENT roll 1d6 = "), "{line}");
    assert!(line.ends_with("[house rule: flanking]"), "{line}");
}

#[test]
fn pending_prompt_gates_commands() {
    let bench = Bench::new();
    let started = bench.start(&["--pc-dice", "ask"]);
    assert_eq!(started["pending"]["actor_id"], "standard-striker-03");
    assert_eq!(started["pending"]["sides"], 20);
    assert_eq!(bench.err(&["end-turn"]), "pending_prompt");
    bench.ok(&["respond", "12"]);
    if bench.ok(&["state"])["digest"]["active_turn"] != "standard-striker-03" {
        bench.ok(&["end-turn"]);
    }
    let asked = bench.ok(&strs(&attack(&bench)));
    let prompt = asked["pending"].clone();
    assert_eq!(prompt["kind"], "dice");
    assert_eq!(bench.err(&["end-turn"]), "pending_prompt");
    assert_eq!(bench.err(&["respond", "99"]), "invalid_argument");
    bench.ok(&["respond", "--decline"]);
    bench.ok(&["end-turn"]);
    assert_eq!(bench.ok(&["replay"])["matches"], true);
}

#[test]
fn respond_take_answers_an_opportunity_attack_window() {
    let bench = Bench::new();
    bench.start(&[]);
    if bench.ok(&["state"])["digest"]["active_turn"] != "standard-striker-03" {
        bench.ok(&["end-turn"]);
    }
    bench.ok(&["move", "standard-striker-03", "engaged", "--target", "goblin-warrior"]);
    let held = bench.ok(&["move", "standard-striker-03", "near"]);
    assert_eq!(held["pending"]["kind"], "reaction");
    assert_eq!(held["pending"]["message"], "goblin-warrior: Opportunity Attack on standard-striker-03 (scimitar)?");
    assert_eq!(bench.err(&["respond", "4"]), "invalid_argument");
    assert_eq!(bench.err(&["respond", "--take", "shortbow"]), "invalid_argument");
    let out = bench.ok(&["respond", "--take"]);
    let lines: Vec<&str> = out["events"].as_array().unwrap().iter().map(|e| e["line"].as_str().unwrap()).collect();
    assert_eq!(lines[0], "PROMPT goblin-warrior: Opportunity Attack on standard-striker-03 (scimitar)? answered: takes Scimitar");
    assert_eq!(lines[1], "OPPORTUNITY ATTACK goblin-warrior on standard-striker-03 (reaction)");
    assert_eq!(bench.ok(&["replay"])["matches"], true);
    bench.ok(&["undo"]);
    bench.ok(&["respond", "--decline"]);
    assert_eq!(bench.ok(&["replay"])["matches"], true);
}

#[test]
fn end_turn_takes_declared_legendary_actions() {
    let bench = Bench::new();
    let mut goblin: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/goblin-warrior.json")).unwrap()).unwrap();
    let mut kick = goblin["actions"][0].clone();
    kick["id"] = "kick".into();
    kick["name"] = "Kick".into();
    goblin["legendary_actions"] = Value::Array(vec![kick]);
    goblin["legendary_uses_per_round"] = 1.into();
    let path = bench.cwd.join("legendary-goblin.json");
    std::fs::write(&path, goblin.to_string()).unwrap();
    let pc = data("party/standard/standard-striker-03.json");
    bench.ok(&["start", pc.as_str(), path.to_str().unwrap(), "--seed", "11"]);
    if bench.ok(&["state"])["digest"]["active_turn"] != "standard-striker-03" {
        bench.ok(&["end-turn"]);
    }
    assert_eq!(bench.ok(&["state"])["digest"]["legendary"][0]["id"], "goblin-warrior");

    let out = bench.ok(&["end-turn", "--legendary", "goblin-warrior:kick=standard-striker-03"]);
    let lines: Vec<&str> = out["events"].as_array().unwrap().iter().map(|e| e["line"].as_str().unwrap()).collect();
    assert_eq!(lines[1], "LEGENDARY ACTION goblin-warrior: Kick (1 of 1)", "{lines:?}");
    assert_eq!(bench.err(&["end-turn", "--legendary", "goblin-warrior:kick=standard-striker-03"]), "illegal_action");
    for bad in ["goblin-warrior", "goblin-warrior:", ":kick", "goblin-warrior:kick=", "goblin-warrior:kick=a,"] {
        let out = Command::new(env!("CARGO_BIN_EXE_bench")).args(["end-turn", "--legendary", bad]).env("BENCH_HOME", &bench.home).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{bad}");
    }
    bench.ok(&["undo"]);
    bench.ok(&["end-turn", "--legendary", "goblin-warrior:kick=standard-striker-03"]);
    assert_eq!(bench.ok(&["replay"])["matches"], true);
}

#[test]
fn an_imported_cooldown_legendary_action_is_refused_a_second_time_in_one_round() {
    let bench = Bench::new();
    let pc = data("party/standard/standard-defender-20.json");
    let lich = data("fixtures/lich.json");
    bench.ok(&["start", pc.as_str(), lich.as_str(), "--seed", "11"]);
    if bench.ok(&["state"])["digest"]["active_turn"] != "standard-defender-20" {
        bench.ok(&["end-turn"]);
    }
    let disrupt = "lich:disrupt-life=standard-defender-20";
    let (code, json) = bench.run(&["end-turn", "--legendary", disrupt, "--legendary", disrupt]);
    assert_ne!(code, 0, "{json:#}");
    assert!(json["error"]["message"].as_str().unwrap().contains("disrupt-life is on cooldown"), "{json:#}");
    let out = bench.ok(&["end-turn", "--legendary", disrupt]);
    assert!(out["events"].as_array().unwrap().iter().any(|e| e["line"] == "LEGENDARY ACTION lich: Disrupt Life (1 of 3)"), "{out:#}");
}

#[test]
fn standing_override_tags_the_log() {
    let bench = Bench::new();
    bench.start(&[]);
    let set = bench.ok(&["override", "goblin-warrior.hp", "5", "--reason", "wounded scout", "--standing"]);
    let line = set["events"][0]["line"].as_str().unwrap();
    assert!(line.ends_with("[standing assumption]"), "{line}");
    let fought = attack(&bench);
    let lines = bench.ok(&strs(&fought));
    let first = lines["events"][0]["line"].as_str().unwrap();
    assert!(first.ends_with("[standing assumption: goblin-warrior.hp]"), "{first}");
}

#[test]
fn roster_changes_end_and_clean() {
    let bench = Bench::new();
    bench.start(&[]);
    let goblin = data("fixtures/goblin-warrior.json");
    let added = bench.ok(&["add", &goblin, "--side", "monsters", "--engaged-with", "standard-striker-03"]);
    let line = added["events"][0]["line"].as_str().unwrap();
    assert!(line.starts_with("ADD goblin-warrior-2 (Goblin Warrior 2) joins monsters"), "{line}");
    let removed = bench.ok(&["remove", "goblin-warrior-2", "--reason", "fled"]);
    assert_eq!(removed["events"][0]["line"], "REMOVE goblin-warrior-2 (reason: fled)");

    bench.ok(&["end", "--reason", "goblin surrendered"]);
    assert_eq!(bench.err(&["end-turn", "-e", "goblin-warrior-1"]), "encounter_ended");
    assert_eq!(bench.err(&["state"]), "not_found");
    assert!(bench.ok(&["state", "-e", "goblin-warrior-1"])["digest"].is_object());

    let cleaned = bench.ok(&["clean"]);
    assert_eq!(cleaned["removed"][0], "goblin-warrior-1");
    assert!(!bench.home.join("encounters/goblin-warrior-1.json").exists());
    assert!(bench.home.join("encounters/goblin-warrior-1.log").exists());
    assert_eq!(bench.ok(&["list"])["encounters"].as_array().unwrap().len(), 0);
}

#[test]
fn keep_encounters_false_prunes_ended_fights_at_next_start() {
    let bench = Bench::new();
    std::fs::write(bench.home.join("config.toml"), "keep_encounters = false\n").unwrap();
    bench.start(&[]);
    bench.ok(&["end", "--reason", "done"]);
    let undo = bench.ok(&["undo", "-e", "goblin-warrior-1"]);
    assert!(undo["events"][0]["line"].as_str().unwrap().starts_with("UNDO"));
    bench.ok(&["end", "--reason", "done"]);
    bench.start(&[]);
    assert!(!bench.home.join("encounters/goblin-warrior-1.json").exists());
    assert!(bench.home.join("encounters/goblin-warrior-1.log").exists());
    let ids: Vec<Value> = bench.ok(&["list"])["encounters"].as_array().unwrap().iter().map(|e| e["id"].clone()).collect();
    assert_eq!(ids, vec![Value::from("goblin-warrior-2")]);
}

#[test]
fn public_log_hides_seed_and_damage_amounts() {
    let bench = Bench::new();
    bench.start(&[]);
    for _ in 0..6 {
        let cmd = attack(&bench);
        bench.ok(&strs(&cmd));
        bench.ok(&["end-turn"]);
    }
    let public = bench.ok(&["log", "--public"]);
    let text = public["log"].as_str().unwrap();
    assert!(public.get("log_path").is_none());
    assert!(!text.contains("seed"), "{text}");
    for line in text.lines().filter(|l| l.contains("goblin-warrior takes")) {
        assert!(line.contains("goblin-warrior takes damage ("), "{line}");
    }
    assert!(bench.ok(&["log"])["log"].as_str().unwrap().contains("seed 11"));
}

#[test]
fn help_json_lists_every_command() {
    let bench = Bench::new();
    let catalog = bench.ok(&["help", "--json"]);
    let names: Vec<&str> = catalog["commands"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
    for name in [
        "start", "action", "move", "disengage", "respond", "end-turn", "end", "state", "list", "clean", "override", "roll", "add",
        "remove", "undo", "replay", "log", "batch", "fixture", "party", "baseline", "spell",
    ] {
        assert!(names.contains(&name), "{name} missing from {names:?}");
    }
}

#[test]
fn batch_is_byte_identical_and_fight_replays_its_log() {
    let bench = Bench::new();
    let args = ["batch", "ogre", "--seed", "5", "--levels", "2-3", "--fights", "3"];
    let run = |out: &str| {
        let mut a = args.to_vec();
        a.extend_from_slice(&["--out", out]);
        bench.ok(&a)
    };
    let first = run("one");
    let second = run("two");
    let html = |dir: &str| std::fs::read_to_string(bench.cwd.join(dir).join("report.html")).unwrap();
    assert_eq!(html("one"), html("two"));
    assert_eq!(first["levels"], second["levels"]);
    assert_eq!(first["master_seed"], 5);
    assert_eq!(first["levels"].as_array().unwrap().len(), 2);
    let sample = &first["samples"][0];
    let index = sample["index"].as_u64().unwrap().to_string();
    let replay = bench.ok(&["batch", "ogre", "--seed", "5", "--fights", "3", "--fight", index.as_str()]);
    let file = bench.cwd.join("one").join(sample["file"].as_str().unwrap());
    assert_eq!(replay["log"].as_str().unwrap(), std::fs::read_to_string(file).unwrap());
    assert!(replay["log"].as_str().unwrap().contains("STANDING ASSUMPTIONS"));
}

#[test]
fn batch_refuses_unresolved_homebrew_until_assumed() {
    let bench = Bench::new();
    let mut monster: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/ogre.json")).unwrap()).unwrap();
    monster["id"] = "odd-ogre".into();
    monster["actions"][0]["agent_clauses"] = serde_json::json!(["It does something strange."]);
    let id = monster["actions"][0]["id"].as_str().unwrap().to_string();
    let path = bench.cwd.join("odd-ogre.json");
    std::fs::write(&path, monster.to_string()).unwrap();
    let path = path.display().to_string();
    let (code, json) = bench.run(&["batch", path.as_str(), "--levels", "1", "--fights", "1", "--seed", "1"]);
    assert_ne!(code, 0);
    assert_eq!(json["error"]["code"], "unmodeled_ability_refused");
    assert_eq!(json["error"]["details"]["abilities"][0], id.as_str());
    let assume = format!("abilities.{id}=ignored");
    let out = bench.ok(&["batch", path.as_str(), "--levels", "1", "--fights", "1", "--seed", "1", "--assume", assume.as_str(), "--out", "r"]);
    assert_eq!(out["standing_assumptions"][0]["path"], format!("abilities.{id}"));
}

fn shell_words(cmd: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut chars = cmd.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' => words.extend(word.take()),
            '\'' => {
                let w = word.get_or_insert_with(String::new);
                for q in chars.by_ref() {
                    if q == '\'' {
                        break;
                    }
                    w.push(q);
                }
            }
            '\\' => word.get_or_insert_with(String::new).extend(chars.next()),
            _ => word.get_or_insert_with(String::new).push(c),
        }
    }
    words.extend(word);
    words
}

#[test]
fn sample_replay_commands_rerun_homebrew_files_with_their_assumptions() {
    let bench = Bench::new();
    let mut monster: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/ogre.json")).unwrap()).unwrap();
    monster["id"] = "odd-ogre".into();
    monster["actions"][0]["agent_clauses"] = serde_json::json!(["It does something strange."]);
    let id = monster["actions"][0]["id"].as_str().unwrap().to_string();
    std::fs::write(bench.cwd.join("my brew.json"), monster.to_string()).unwrap();
    let file_assumption = serde_json::json!([{ "path": "policy.weights.control", "value": 0.5, "reason": "file" }]);
    std::fs::write(bench.cwd.join("assume.json"), file_assumption.to_string()).unwrap();
    let assume = format!("abilities.{id}=ignored");
    let args = [
        "batch", "my brew.json", "--levels", "2", "--fights", "3", "--seed", "9", "--assumptions", "assume.json", "--assume",
        assume.as_str(), "--assume-reason", "the DM's call", "--out", "r",
    ];
    let out = bench.ok(&args);
    for sample in out["samples"].as_array().unwrap() {
        let replay = sample["replay"].as_str().unwrap();
        let words = shell_words(replay);
        assert_eq!(words[..2], ["bench", "batch"], "{replay}");
        let argv: Vec<&str> = words[1..].iter().map(String::as_str).collect();
        let fight = bench.ok(&argv);
        let file = bench.cwd.join("r").join(sample["file"].as_str().unwrap());
        assert_eq!(fight["log"].as_str().unwrap(), std::fs::read_to_string(file).unwrap(), "{replay}");
        assert_eq!(fight["replay"].as_str().unwrap(), replay);
    }
    let html = std::fs::read_to_string(bench.cwd.join("r/report.html")).unwrap();
    assert!(html.contains("my brew.json"));
}

/// An ogre that casts the homebrew `spark-darts` (two agent clauses and an upcast clause), and the spell file.
fn spark_ogre(bench: &Bench) {
    let mut block: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/ogre.json")).unwrap()).unwrap();
    block["actions"].as_array_mut().unwrap().push(serde_json::json!({
        "id": "spark-darts", "name": "Spark Darts", "desc": "Cast Spark Darts.", "kind": "modeled", "usage": "at_will",
        "effects": [{"cast": {"slot_level": null, "spell_id": "spark-darts", "upcast": false}}]
    }));
    std::fs::write(bench.cwd.join("spark-ogre.json"), block.to_string()).unwrap();
    let dart = serde_json::json!({"damage": {"dice": "1d4", "modifier": 1, "type": "force", "magical": true}});
    std::fs::write(bench.cwd.join("spark-darts.json"), serde_json::json!({
        "id": "spark-darts", "name": "Spark Darts", "source": "homebrew", "pasted_source": "Spark Darts. 1st-level evocation...",
        "level": 1, "casting_time": "action", "concentration": false, "effects": [dart, dart, dart],
        "agent_clauses": ["Each dart sheds light.", "The goblin glows."], "upcast_clause": "One more dart per level."
    }).to_string()).unwrap();
}

#[test]
fn batch_refuses_homebrew_spell_clauses_until_each_is_assumed_and_fingerprints_the_entry() {
    let bench = Bench::new();
    spark_ogre(&bench);
    let base = ["batch", "spark-ogre.json", "--levels", "2", "--fights", "3", "--seed", "9", "--spell", "spark-darts.json"];
    let (code, json) = bench.run(&base);
    assert_ne!(code, 0);
    assert_eq!(json["error"]["code"], "unmodeled_ability_refused");
    let paths = ["spells.spark-darts.agent_clauses.0", "spells.spark-darts.agent_clauses.1", "spells.spark-darts.upcast_clause"];
    let named: Vec<&str> = json["error"]["details"]["spell_clauses"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    assert_eq!(named, paths, "{json:#}");
    let message = json["error"]["message"].as_str().unwrap();
    assert!(paths.iter().all(|p| message.contains(p)), "{message}");

    let (code, json) = bench.run(&[&base[..], &["--assume", "spells.spark-darts.agent_clauses.0=ignored"]].concat());
    assert_ne!(code, 0);
    assert!(json["error"]["message"].as_str().unwrap().contains("spells.spark-darts.agent_clauses.1"), "{json:#}");

    let assumes: Vec<String> = paths.iter().map(|p| format!("{p}=ignored")).collect();
    let mut args = base.to_vec();
    for a in &assumes {
        args.extend(["--assume", a.as_str()]);
    }
    args.extend(["--out", "r"]);
    let out = bench.ok(&args);
    let fingerprint = out["homebrew_spells"][0]["fingerprint"].as_str().unwrap().to_string();
    assert_eq!(out["homebrew_spells"][0]["id"], "spark-darts");
    let findings = out["findings"].as_array().unwrap();
    assert_eq!(findings.iter().filter(|f| f["kind"] == "ignored" && f["ability_id"].as_str().unwrap().starts_with("spells.")).count(), 3, "{out:#}");
    let html = std::fs::read_to_string(bench.cwd.join("r/report.html")).unwrap();
    assert!(html.contains(&fingerprint), "report lacks the fingerprint");
    let log = std::fs::read_to_string(bench.cwd.join("r").join(out["samples"][0]["file"].as_str().unwrap())).unwrap();
    assert!(log.contains(&format!("fingerprint {fingerprint}")), "{log}");

    let mut entry: Value = serde_json::from_str(&std::fs::read_to_string(bench.cwd.join("spark-darts.json")).unwrap()).unwrap();
    entry["pasted_source"] = "Spark Darts, edited.".into();
    std::fs::write(bench.cwd.join("spark-darts.json"), entry.to_string()).unwrap();
    let again = bench.ok(&args);
    assert_ne!(again["homebrew_spells"][0]["fingerprint"].as_str().unwrap(), fingerprint);

    let mut stray = base.to_vec();
    stray.extend(["--assume", "spells.other-spell.upcast_clause=ignored"]);
    assert_eq!(bench.err(&stray), "invalid_argument");
    assert_eq!(bench.err(&["batch", "spark-ogre.json", "--assume", "spells.spark-darts=ignored", "--seed", "1"]), "invalid_argument");
    assert_eq!(bench.err(&["batch", "spark-ogre.json", "--seed", "1", "--spell", "missing.json"]), "invalid_argument");
    let mut blank = base.to_vec();
    blank.extend(["--assume", "spells.spark-darts.upcast_clause="]);
    assert_eq!(bench.err(&blank), "invalid_argument");

    let mut entry: Value = serde_json::from_str(&std::fs::read_to_string(bench.cwd.join("spark-darts.json")).unwrap()).unwrap();
    let edited = bench.ok(&args)["homebrew_spells"][0]["fingerprint"].as_str().unwrap().to_string();
    entry["effects"][0]["damage"]["dice"] = "1d6".into();
    std::fs::write(bench.cwd.join("spark-darts.json"), entry.to_string()).unwrap();
    assert_ne!(bench.ok(&args)["homebrew_spells"][0]["fingerprint"].as_str().unwrap(), edited);
}

#[test]
fn batch_reports_list_intake_flags_and_log_headers_count_them() {
    let bench = Bench::new();
    spark_ogre(&bench);
    let args = [
        "batch", "spark-ogre.json", "--levels", "2", "--fights", "3", "--seed", "9", "--spell", "spark-darts.json",
        "--assume", "spells.spark-darts.agent_clauses.0=ignored", "--assume", "spells.spark-darts.agent_clauses.1=ignored",
        "--assume", "spells.spark-darts.upcast_clause=ignored", "--out", "r",
    ];
    let header = |out: &Value| {
        let file = bench.cwd.join("r").join(out["samples"][0]["file"].as_str().unwrap());
        let log = std::fs::read_to_string(file).unwrap();
        log.lines().find(|l| l.starts_with("Homebrew spell:")).unwrap().to_string()
    };

    let plain = bench.ok(&args);
    assert!(plain["homebrew_spells"][0].get("intake_flags").is_none(), "{plain:#}");
    let fingerprint = plain["homebrew_spells"][0]["fingerprint"].as_str().unwrap();
    assert!(header(&plain).ends_with(&format!("fingerprint {fingerprint})")), "{}", header(&plain));
    assert!(!std::fs::read_to_string(bench.cwd.join("r/report.html")).unwrap().contains("Intake flag"));

    let path = bench.cwd.join("spark-darts.json");
    let mut entry: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    entry["intake_flags"] = serde_json::json!([
        {"path": "level", "note": "inferred <from> the dice"},
        {"path": "scaling", "note": "no upcast amount"},
    ]);
    std::fs::write(&path, entry.to_string()).unwrap();
    let out = bench.ok(&args);
    assert_eq!(out["homebrew_spells"][0]["intake_flags"], entry["intake_flags"]);
    assert!(header(&out).ends_with(", 2 intake flags)"), "{}", header(&out));
    let html = std::fs::read_to_string(bench.cwd.join("r/report.html")).unwrap();
    let row = html.lines().find(|l| l.contains("Homebrew spell <code>spark-darts</code>")).unwrap();
    for flag in ["Intake flag <code>level</code>: inferred &lt;from&gt; the dice", "Intake flag <code>scaling</code>: no upcast amount"] {
        assert!(row.contains(flag), "{row}");
    }
    let replay = out["samples"][0]["replay"].as_str().unwrap();
    let words = shell_words(replay);
    let argv: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    assert!(bench.ok(&argv)["log"].as_str().unwrap().contains(", 2 intake flags)"));
}

#[test]
fn sample_replay_commands_rerun_homebrew_spell_files() {
    let bench = Bench::new();
    spark_ogre(&bench);
    let args = [
        "batch", "spark-ogre.json", "--levels", "2", "--fights", "3", "--seed", "9", "--spell", "spark-darts.json",
        "--assume", "spells.spark-darts.agent_clauses.0=ignored", "--assume", "spells.spark-darts.agent_clauses.1=glow is flavor",
        "--assume", "spells.spark-darts.upcast_clause=ignored", "--out", "r",
    ];
    let out = bench.ok(&args);
    assert!(!out["samples"].as_array().unwrap().is_empty());
    for sample in out["samples"].as_array().unwrap() {
        let replay = sample["replay"].as_str().unwrap();
        assert!(replay.contains("--spell spark-darts.json"), "{replay}");
        let words = shell_words(replay);
        let argv: Vec<&str> = words[1..].iter().map(String::as_str).collect();
        let fight = bench.ok(&argv);
        let file = bench.cwd.join("r").join(sample["file"].as_str().unwrap());
        assert_eq!(fight["log"].as_str().unwrap(), std::fs::read_to_string(file).unwrap(), "{replay}");
    }
    let assumed = out["findings"].as_array().unwrap().iter().find(|f| f["kind"] == "assumed").unwrap();
    assert!(assumed["note"].as_str().unwrap().contains("glow is flavor"), "{out:#}");
}

#[test]
fn sample_replay_commands_keep_a_local_party_that_shadows_the_standard_name() {
    let bench = Bench::new();
    let dir = bench.cwd.join(".bench/parties/standard");
    std::fs::create_dir_all(&dir).unwrap();
    for file in ["standard-defender-02.json", "standard-striker-02.json"] {
        std::fs::copy(data(&format!("party/standard/{file}")), dir.join(file)).unwrap();
    }
    let out = bench.ok(&["batch", "ogre", "--party", "standard", "--levels", "2", "--fights", "2", "--seed", "3", "--out", "r"]);
    let sample = &out["samples"][0];
    let replay = sample["replay"].as_str().unwrap();
    assert!(replay.contains("--party standard --levels 2"), "{replay}");
    let words = shell_words(replay);
    let argv: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    let fight = bench.ok(&argv);
    let file = bench.cwd.join("r").join(sample["file"].as_str().unwrap());
    assert_eq!(fight["log"].as_str().unwrap(), std::fs::read_to_string(file).unwrap());
}

#[test]
fn batch_argument_errors() {
    let bench = Bench::new();
    assert_eq!(bench.err(&["batch", "no-such-monster", "--seed", "1"]), "not_found");
    assert_eq!(bench.err(&["batch", "ogre", "--levels", "0-3", "--seed", "1"]), "invalid_argument");
    assert_eq!(bench.err(&["batch", "ogre", "--party", "missing", "--seed", "1"]), "not_found");
}

#[test]
fn batch_test_spell_writes_the_lift_rows_and_replays_a_sample() {
    let bench = Bench::new();
    let first = bench.ok(&["batch", "--test-spell", "sleep", "--fights", "1", "--threads", "2", "--out", "lift"]);
    assert_eq!(first["spell"], "sleep");
    let rows = first["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "headline");
    assert_eq!(rows[0]["party_level"], 1);
    assert_eq!(first["fights_per_member"], 1);
    let written: Value = serde_json::from_str(&std::fs::read_to_string(bench.cwd.join("lift").join("lift.json")).unwrap()).unwrap();
    assert_eq!(written["rows"], first["rows"]);
    assert!(first["scope"].as_str().unwrap().contains("party tool only"));
    assert!(!first["spell_baseline"]["stale"].as_array().unwrap().is_empty(), "the committed rows it reads are stale");
    assert!(rows.iter().all(|r| r["placement"].is_object() == (r["status"] == "measured")), "{first:#}");
    let text = std::fs::read_to_string(bench.cwd.join("lift").join("report.txt")).unwrap();
    assert_eq!(first["text"], text.as_str());
    assert!(first["text_path"].as_str().unwrap().ends_with("report.txt"));
    assert!(["Spell lift: Sleep (level 1)", "Stale spell baseline", "party tool only", "Headline row: party level 1"].iter().all(|w| text.contains(w)), "{text}");
    let sample = first["samples"].as_array().unwrap().first().expect("a one-fight run finds at least one swing");
    let command = sample["replay"].as_str().unwrap();
    let words: Vec<&str> = command.split(' ').skip(1).collect();
    let replay = bench.ok(&words);
    let file = bench.cwd.join("lift").join(sample["file"].as_str().unwrap());
    assert_eq!(replay["log"].as_str().unwrap(), std::fs::read_to_string(file).unwrap());
}

#[test]
fn batch_test_spell_argument_errors() {
    let bench = Bench::new();
    assert_eq!(bench.err(&["batch", "--test-spell", "no-such-spell", "--fights", "1"]), "not_found");
    assert_eq!(bench.err(&["batch", "--test-spell", "shatter", "--seed", "1"]), "invalid_argument");
    assert_eq!(bench.err(&["batch", "--test-spell", "shatter", "--levels", "3"]), "invalid_argument");
    assert_eq!(bench.err(&["batch", "--test-spell", "shatter", "--fight", "3", "--row", "3", "--member", "ogre"]), "invalid_argument");
    assert_eq!(bench.err(&["batch", "ogre", "--fight", "3"]), "invalid_argument");
    assert_eq!(bench.err(&["batch", "--test-spell", "shatter", "--fights", "1", "--assume", "abilities.bite=ignored"]), "invalid_argument");
}

#[test]
fn fixture_and_party_commands_print_embedded_data() {
    let bench = Bench::new();
    let list = bench.ok(&["fixture", "list"]);
    assert!(list["count"].as_u64().unwrap() >= 341);
    let ogre = list["fixtures"].as_array().unwrap().iter().find(|f| f["id"] == "ogre").unwrap();
    assert_eq!(ogre["challenge_rating"], 2.0);
    let shown = bench.ok(&["fixture", "show", "ogre"]);
    assert_eq!(shown["id"], "ogre");
    assert_eq!(bench.err(&["fixture", "show", "no-such-monster"]), "not_found");
    let level = bench.ok(&["party", "show", "--level", "3"]);
    assert_eq!(level["members"].as_array().unwrap().len(), 4);
    assert_eq!(level["members"][0]["id"], "standard-defender-03");
    assert_eq!(bench.ok(&["party", "show"])["levels"].as_object().unwrap().len(), 20);
}

#[test]
fn bare_fixture_slugs_start_an_encounter_and_files_still_win() {
    let bench = Bench::new();
    let out = bench.ok(&["start", "standard-striker-03", "goblin-warrior", "--seed", "3"]);
    assert!(out.to_string().contains("goblin-warrior"));
    let path = bench.cwd.join("ogre");
    std::fs::write(&path, "not json").unwrap();
    assert_eq!(bench.err(&["start", "ogre", "goblin-warrior"]), "invalid_json");
}

#[test]
fn batch_compares_against_the_embedded_curve_outside_the_repo() {
    let bench = Bench::new();
    let out = bench.ok(&["batch", "ogre", "--seed", "5", "--levels", "2-3", "--fights", "3", "--out", "r"]);
    let comparison = &out["comparison"];
    assert!(comparison["verdict"].as_str().unwrap().contains("CR 2"));
    assert!(comparison["basis"].as_str().unwrap().starts_with("Basis: "));
    assert!(out["srd"]["xp"] == 450);
    let html = std::fs::read_to_string(bench.cwd.join("r/report.html")).unwrap();
    assert!(html.contains("Claimed-CR verdict"));
}

#[test]
fn baseline_check_prints_the_status_report_and_fails_only_on_a_stale_row() {
    let bench = Bench::new();
    let repo_tables = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/baseline");
    let tables = bench.cwd.join("tables");
    std::fs::create_dir_all(&tables).unwrap();
    for file in ["curve.json", "spell-panel.json", "spell-lift.json"] {
        std::fs::copy(repo_tables.join(file), tables.join(file)).unwrap();
    }
    let dir = tables.to_str().unwrap();
    let report = |sub: &str, spells: bool| {
        let mut args = vec!["baseline", sub, "--tables", dir];
        args.extend(spells.then_some("--spells"));
        bench.run(&args)
    };

    let (_, status) = report("status", true);
    assert_eq!(status["status"], "ok", "status is a report, whatever the tables hold: {status:#}");
    let (check_code, check) = report("check", true);
    let current = status["data"]["current"] == true && status["data"]["spell_panel"]["current"] == true && status["data"]["spell_baseline"]["current"] == true;
    assert_eq!(check_code == 0, current, "`check` exits 0 exactly when the report shows every table current: {check:#}");
    if current {
        assert_eq!(check, status, "a passing `check` prints the `status` report");
    }

    let curve_file = tables.join("curve.json");
    let mut curve: Value = serde_json::from_str(&std::fs::read_to_string(&curve_file).unwrap()).unwrap();
    curve["fixtures"][0]["cells"][0]["fingerprint"] = "stale".into();
    std::fs::write(&curve_file, serde_json::to_string(&curve).unwrap()).unwrap();
    let (code, json) = report("check", false);
    assert_ne!(code, 0, "{json:#}");
    assert_eq!(json["error"]["code"], "stale_baseline");
    assert!(json["error"]["message"].as_str().unwrap().contains("curve"), "{json:#}");
    assert_eq!(json["error"]["details"]["current"], false);
    let (code, json) = report("status", false);
    assert_eq!(code, 0, "{json:#}");
    assert!(json["data"].get("spell_baseline").is_none(), "without --spells the report covers the monster curve only");
    assert_eq!(json["data"]["current"], false);
    assert_eq!(json["data"]["rows"]["stale"], 1);
}

#[test]
fn baseline_generate_spells_refuses_a_seed_and_a_missing_panel_is_named() {
    let bench = Bench::new();
    assert_eq!(bench.err(&["baseline", "generate", "--spells", "--seed", "3"]), "invalid_argument");
    let (code, json) = bench.run(&["baseline", "generate", "--spells", "--panel", "no-such-panel.json", "--out", "out.json"]);
    assert_ne!(code, 0);
    assert_eq!(json["error"]["code"], "not_found");
    assert!(json["error"]["message"].as_str().unwrap().contains("no-such-panel.json"), "{json:#}");
    assert_eq!(bench.err(&["baseline", "generate", "--panel", "p.json"]), "invalid_argument");
}

#[test]
fn baseline_generators_outside_a_checkout_name_the_path_they_expected_and_write_nothing() {
    let bench = Bench::new();
    for args in [&["baseline", "generate", "--spells"][..], &["baseline", "generate"], &["baseline", "panel"]] {
        let (code, json) = bench.run(args);
        assert_ne!(code, 0, "{args:?}");
        assert_eq!(json["error"]["code"], "not_found", "{args:?}: {json:#}");
        let message = json["error"]["message"].as_str().unwrap();
        assert!(message.contains(bench.cwd.join("data/baseline").to_str().unwrap()), "{args:?}: {message}");
    }
    assert!(!bench.cwd.join("data").exists(), "nothing is written relative to the current directory");
}

#[test]
fn baseline_generators_refuse_a_debug_build_at_the_default_fight_count_and_write_nothing() {
    if !cfg!(debug_assertions) {
        return;
    }
    let bench = Bench::new();
    let out = bench.cwd.join("out.json");
    let out = out.to_str().unwrap();
    for sub in [&["baseline", "generate"][..], &["baseline", "panel"]] {
        let args = [sub, &["--out", out]].concat();
        let (code, json) = bench.run(&args);
        assert_ne!(code, 0, "{args:?}");
        assert_eq!(json["error"]["code"], "invalid_argument", "{args:?}: {json:#}");
        let message = json["error"]["message"].as_str().unwrap();
        assert!(message.contains("target/release/bench") && message.contains("--allow-debug"), "{args:?}: {message}");
    }
    assert!(!bench.cwd.join("out.json").exists() && !bench.cwd.join("out.json.journal.jsonl").exists());
}

#[test]
fn baseline_status_reads_the_committed_tables_from_a_folder_when_given_one() {
    let bench = Bench::new();
    let tables = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/baseline");
    let on_disk = bench.ok(&["baseline", "status", "--spells", "--tables", tables.to_str().unwrap()]);
    let embedded = bench.ok(&["baseline", "status", "--spells"]);
    assert_eq!(on_disk, embedded, "the committed files are the embedded ones");

    let empty = bench.cwd.join("empty-tables");
    std::fs::create_dir_all(&empty).unwrap();
    let (code, json) = bench.run(&["baseline", "status", "--tables", empty.to_str().unwrap()]);
    assert_ne!(code, 0, "a missing table is an error, not a report: {json:#}");
    assert!(json["error"]["message"].as_str().unwrap().contains("spell-panel.json"), "{json:#}");
}

#[test]
fn baseline_generate_and_panel_default_to_four_threads_or_the_core_count_if_lower() {
    let expected = std::thread::available_parallelism().map_or(1, usize::from).min(4);
    for sub in ["generate", "panel"] {
        let out = Command::new(env!("CARGO_BIN_EXE_bench")).args(["baseline", sub, "--help"]).output().unwrap();
        let help = String::from_utf8_lossy(&out.stdout);
        let line = help.lines().skip_while(|l| !l.contains("--threads")).take(3).collect::<Vec<_>>().join(" ");
        assert!(line.contains(&format!("[default: {expected}]")), "{sub}: {line}");
    }
}

/// Runs the full curve three times, so it needs the release binary: `cargo test --release -p bench --test cli -- --ignored`.
#[test]
#[ignore = "generates the full curve three times; run with --release"]
fn a_killed_baseline_generate_resumes_from_its_journal_and_matches_an_uninterrupted_run() {
    let bench = Bench::new();
    let stopped = bench.cwd.join("stopped.json");
    let journal = bench.cwd.join("stopped.json.journal.jsonl");
    let fresh = bench.cwd.join("fresh.json");
    let args = |out: &Path| ["baseline", "generate", "--fights", "1", "--threads", "2", "--out", out.to_str().unwrap()].map(String::from);

    let mut child = Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(args(&stopped))
        .env("BENCH_HOME", &bench.home)
        .current_dir(&bench.cwd)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let lines = || std::fs::read_to_string(&journal).map_or(0, |t| t.lines().count());
    let started = std::time::Instant::now();
    while lines() < 5 {
        assert!(started.elapsed().as_secs() < 120, "the run journaled no rows");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(!stopped.exists(), "the killed run must not have written the table");
    let journaled = std::fs::read_to_string(&journal).unwrap().lines().filter(|l| serde_json::from_str::<Value>(l).is_ok()).count() as u64;

    let refs: Vec<String> = args(&stopped).to_vec();
    let resumed = bench.ok(&refs.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(resumed["journal"]["reused"].as_u64().unwrap(), journaled, "{resumed:#}");
    assert!(!journal.exists(), "the journal goes once the table is in place");

    let refs: Vec<String> = args(&fresh).to_vec();
    let clean = bench.ok(&refs.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(clean["journal"]["reused"], 0);
    assert_eq!(std::fs::read(&stopped).unwrap(), std::fs::read(&fresh).unwrap());
}

#[test]
fn lighting_is_a_start_flag_and_a_misplaced_roll_modifier_fails_at_load() {
    let bench = Bench::new();
    let out = bench.start(&["--lighting", "bright_light"]);
    assert_eq!(out["digest"]["lighting"], "bright_light");
    bench.ok(&["override", "settings.lighting", "sunlight", "--reason", "noon"]);
    assert_eq!(bench.ok(&["state", "--public"])["digest"]["lighting"], "sunlight");

    let mut monster: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/kobold-warrior.json")).unwrap()).unwrap();
    monster["id"] = "glaring-kobold".into();
    monster["actions"][0]["effects"][0]["attack"]["on_hit"] =
        serde_json::json!([{"roll_modifier": {"lighting": "sunlight", "disposition": "disadvantage", "target": "attack_rolls"}}]);
    let path = bench.cwd.join("glaring-kobold.json");
    std::fs::write(&path, monster.to_string()).unwrap();
    let path = path.display().to_string();
    for args in [vec!["start", path.as_str(), "--seed", "1"], vec!["batch", path.as_str(), "--levels", "1", "--fights", "1", "--seed", "1"]] {
        let (code, json) = bench.run(&args);
        assert_ne!(code, 0);
        assert_eq!(json["error"]["details"][0]["message"].as_str().map(|m| m.starts_with("dagger: a roll modifier is a trait effect")), Some(true), "{json:#}");
    }
    assert_eq!(bench.ok(&["list"])["encounters"].as_array().unwrap().len(), 1);
}

#[test]
fn a_cast_below_its_spell_level_is_refused_before_any_dice() {
    let bench = Bench::new();
    let mut monster: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/kobold-warrior.json")).unwrap()).unwrap();
    monster["id"] = "fiery-kobold".into();
    monster["actions"].as_array_mut().unwrap().push(serde_json::json!({
        "id": "fireball", "name": "Fireball", "kind": "modeled",
        "effects": [{"cast": {"spell_id": "fireball", "slot_level": 1, "upcast": false}}]
    }));
    let path = bench.cwd.join("fiery-kobold.json");
    std::fs::write(&path, monster.to_string()).unwrap();
    let path = path.display().to_string();
    for args in [vec!["start", path.as_str(), "--seed", "1"], vec!["batch", path.as_str(), "--levels", "1", "--fights", "1", "--seed", "1"]] {
        let (code, json) = bench.run(&args);
        assert_ne!(code, 0);
        let message = json["error"]["details"][0]["message"].as_str().unwrap_or_default();
        assert!(message.starts_with("fireball: a cast's slot level is below the spell's level"), "{json:#}");
    }
    assert_eq!(bench.ok(&["list"])["encounters"].as_array().unwrap().len(), 0);
}

#[test]
fn schema_validate_warns_on_a_self_buff_with_no_bearer() {
    let bench = Bench::new();
    let knight = data("fixtures/knight.json");
    assert!(bench.ok(&["schema", "validate", knight.as_str()]).get("warnings").is_none());
    let mut block: Value = serde_json::from_str(&std::fs::read_to_string(&knight).unwrap()).unwrap();
    let parry = &mut block["reactions"][0]["effects"][0]["timed_modifier"];
    parry.as_object_mut().unwrap().remove("bearer");
    parry["duration"] = serde_json::json!({"rounds": 1});
    let path = bench.cwd.join("braced-knight.json");
    std::fs::write(&path, block.to_string()).unwrap();
    let data = bench.ok(&["schema", "validate", path.to_str().unwrap()]);
    assert_eq!(data["valid"], true);
    let warnings = data["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{data:#}");
    assert!(warnings[0].as_str().unwrap().contains("add \"bearer\": \"self\""));
}

#[test]
fn schema_validate_reads_homebrew_spell_files() {
    let bench = Bench::new();
    let mut block: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/knight.json")).unwrap()).unwrap();
    block["actions"].as_array_mut().unwrap().push(serde_json::json!({
        "id": "ember-bolt", "name": "Ember Bolt", "desc": "Cast Ember Bolt.", "kind": "modeled", "usage": "at_will",
        "effects": [{"cast": {"slot_level": null, "spell_id": "ember-bolt", "upcast": false}}]
    }));
    let stat_block = bench.cwd.join("ember-knight.json");
    std::fs::write(&stat_block, block.to_string()).unwrap();
    let path = stat_block.to_str().unwrap();
    let data = bench.ok(&["schema", "validate", path]);
    let warnings = data["warnings"].as_array().unwrap();
    assert!(warnings.iter().any(|w| w.as_str().unwrap().contains("`ember-bolt`")), "{data:#}");

    let spell = bench.cwd.join("ember-bolt.json");
    std::fs::write(&spell, serde_json::json!({
        "id": "ember-bolt", "name": "Ember Bolt", "source": "homebrew", "pasted_source": "Ember Bolt. 1st-level evocation...",
        "level": 1, "casting_time": "action", "concentration": false,
        "effects": [{"attack": {"modifier": 0, "target_count": 1, "damage": [{"dice": "1d6", "type": "fire"}]}}]
    }).to_string()).unwrap();
    let data = bench.ok(&["schema", "validate", path, "--spell", spell.to_str().unwrap()]);
    assert!(data.get("warnings").is_none(), "{data:#}");

    let clash = bench.cwd.join("shield.json");
    let mut entry: Value = serde_json::from_str(&std::fs::read_to_string(&spell).unwrap()).unwrap();
    entry["id"] = "shield".into();
    std::fs::write(&clash, entry.to_string()).unwrap();
    assert_eq!(bench.err(&["schema", "validate", path, "--spell", clash.to_str().unwrap()]), "invalid_argument");
}

#[test]
fn schema_validate_and_batch_refuse_an_undeclared_homebrew_upcast() {
    let bench = Bench::new();
    spark_ogre(&bench);
    let path = bench.cwd.join("spark-ogre.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut block: Value = serde_json::from_str(&text).unwrap();
    let darts = block["actions"].as_array_mut().unwrap().iter_mut().find(|a| a["id"] == "spark-darts").unwrap();
    darts["effects"][0]["cast"]["slot_level"] = 2.into();
    std::fs::write(&path, block.to_string()).unwrap();
    let refusal = "spark-darts: a homebrew cast's slot level is above the spell's level with upcast false (spark-darts is level 1, cast with a level 2 slot)";

    let (code, json) = bench.run(&["schema", "validate", "spark-ogre.json", "--spell", "spark-darts.json"]);
    assert_ne!(code, 0);
    assert_eq!(json["error"]["code"], "schema_validation_failed");
    assert!(json["error"]["message"].as_str().unwrap().starts_with(&format!("spark-ogre.json: {refusal}")), "{json:#}");

    let (code, json) = bench.run(&[
        "batch", "spark-ogre.json", "--levels", "2", "--fights", "3", "--seed", "9", "--spell", "spark-darts.json",
        "--assume", "spells.spark-darts.agent_clauses.0=ignored", "--assume", "spells.spark-darts.agent_clauses.1=ignored",
        "--assume", "spells.spark-darts.upcast_clause=ignored", "--out", "r",
    ]);
    assert_ne!(code, 0);
    assert!(json["error"]["message"].as_str().unwrap().contains(refusal), "{json:#}");
}

#[test]
fn start_copies_spell_files_into_the_encounter_and_a_running_encounter_refuses_them() {
    let bench = Bench::new();
    let mut block: Value = serde_json::from_str(&std::fs::read_to_string(data("fixtures/goblin-warrior.json")).unwrap()).unwrap();
    block["actions"].as_array_mut().unwrap().push(serde_json::json!({
        "id": "spark-darts", "name": "Spark Darts", "desc": "Cast Spark Darts.", "kind": "modeled", "usage": "at_will",
        "effects": [{"cast": {"slot_level": null, "spell_id": "spark-darts", "upcast": false}}]
    }));
    let goblin = bench.cwd.join("spark-goblin.json");
    std::fs::write(&goblin, block.to_string()).unwrap();
    let goblin = goblin.to_str().unwrap();
    let pc = data("party/standard/standard-striker-03.json");
    let dart = serde_json::json!({"damage": {"dice": "1d4", "modifier": 1, "type": "force", "magical": true}});
    let spell = bench.cwd.join("spark-darts.json");
    std::fs::write(&spell, serde_json::json!({
        "id": "spark-darts", "name": "Spark Darts", "source": "homebrew", "pasted_source": "Spark Darts. 1st-level evocation...",
        "level": 1, "casting_time": "action", "concentration": false, "effects": [dart, dart, dart]
    }).to_string()).unwrap();
    let spell = spell.to_str().unwrap();

    let warned = bench.ok(&["start", &pc, goblin, "--seed", "11", "--id", "warned"]);
    let warnings = warned["warnings"].as_array().unwrap();
    assert!(warnings.iter().any(|w| w.as_str().unwrap().contains("spark-darts casts spark-darts")), "{warned:#}");

    let started = bench.ok(&["start", &pc, goblin, "--seed", "11", "--id", "darts", "--spell", spell]);
    assert!(started.get("warnings").is_none(), "{started:#}");
    assert!(started["events"].as_array().unwrap().iter().any(|e| e["kind"] == "homebrew_spell"), "{started:#}");
    std::fs::remove_file(spell).unwrap();

    while bench.ok(&["state", "-e", "darts"])["digest"]["active_turn"] != "goblin-warrior" {
        bench.ok(&["end-turn", "-e", "darts"]);
    }
    let cast = bench.ok(&["action", "goblin-warrior", "spark-darts", "standard-striker-03", "-e", "darts"]);
    let kinds: Vec<&str> = cast["events"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds.iter().filter(|k| **k == "damage").count(), 3, "{cast:#}");
    assert!(!kinds.contains(&"unmodeled_cast"), "{cast:#}");
    assert_eq!(bench.ok(&["replay", "-e", "darts"])["matches"], true);

    let (code, refused) = bench.run(&["state", "-e", "darts", "--spell", "spark-darts.json"]);
    assert_ne!(code, 0);
    assert_eq!(refused["error"]["code"], "invalid_argument");
    assert!(refused["error"]["message"].as_str().unwrap().contains("bench start"), "{refused:#}");
    assert_eq!(bench.err(&["end-turn", "-e", "darts", "--spell", "spark-darts.json"]), "invalid_argument");
    assert_eq!(bench.err(&["replay", "-e", "darts", "--spell", "spark-darts.json"]), "invalid_argument");
    assert_eq!(bench.err(&["start", &pc, goblin, "--spell", "missing.json"]), "invalid_argument");
}

#[test]
fn spell_prints_a_cast_card_from_files_or_an_encounter() {
    let bench = Bench::new();
    let path = bench.cwd.join("cinder-wave.json");
    std::fs::write(&path, serde_json::json!({
        "id": "cinder-wave", "name": "Cinder Wave", "source": "homebrew", "pasted_source": "Cinder Wave. 2nd-level evocation...",
        "level": 2, "casting_time": "action", "concentration": false,
        "effects": [{"saving_throw": {"ability": "dex", "dc": 0, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "3d6", "type": "fire"}]}}],
        "scaling": [{"effect_index": 0, "per_slot": {"extra_dice": {"dice": "1d6"}}}],
        "agent_clauses": ["Unattended flammable objects in the line ignite."],
        "upcast_clause": "At level 4 or higher the line is 10 feet wide."
    }).to_string()).unwrap();
    let file = path.to_str().unwrap();

    let card = bench.ok(&["spell", "cinder-wave", "--spell", file, "--slot", "3"]);
    assert_eq!(card["cast_level"], 3);
    assert_eq!(card["effects"][0]["saving_throw"]["damage"][0]["dice"], "4d6");
    let text = card["text"].as_str().unwrap();
    assert!(text.contains("Unattended flammable objects in the line ignite.") && text.contains("10 feet wide"), "{text}");
    assert!(text.contains("takes 1 or more target ids"), "{text}");

    let (code, missing) = bench.run(&["spell", "cinder-wave"]);
    assert_ne!(code, 0);
    assert_eq!(missing["error"]["code"], "not_found");
    assert!(missing["error"]["message"].as_str().unwrap().contains("effects.json"), "{missing:#}");
    assert_eq!(bench.err(&["spell", "cinder-wave", "--spell", "missing.json"]), "invalid_argument");

    let caster = data("party/standard/standard-caster-05.json");
    let goblin = data("fixtures/goblin-warrior.json");
    bench.ok(&["start", &caster, &goblin, "--seed", "11", "--id", "card"]);
    let bolt = bench.ok(&["spell", "fire-bolt", "--caster", "standard-caster-05", "-e", "card"]);
    assert_eq!(bolt["effects"][0]["attack"]["damage"][0]["dice"], "2d10");
    assert_eq!(bolt["caster"]["save_dc"], 15);
    assert!(bolt["text"].as_str().unwrap().contains("`bench action standard-caster-05 fire-bolt` takes 1 target id"), "{bolt:#}");
    assert_eq!(bench.err(&["spell", "fire-bolt", "--caster", "standard-caster-05", "-e", "card", "--spell", file]), "invalid_argument");
    assert_eq!(bench.err(&["spell", "cinder-wave", "--caster", "standard-caster-05", "-e", "card"]), "not_found");
}

#[test]
fn a_live_cast_past_the_target_cap_is_refused_and_spends_no_slot() {
    let bench = Bench::new();
    bench.ok(&["start", "standard-caster-05", "standard-striker-03", "goblin-warrior", "--seed", "11"]);
    for _ in 0..3 {
        if bench.ok(&["state"])["digest"]["active_turn"] == "standard-caster-05" {
            break;
        }
        bench.ok(&["end-turn"]);
    }
    let (code, json) = bench.run(&["action", "standard-caster-05", "magic-missile", "goblin-warrior", "standard-striker-03"]);
    assert_ne!(code, 0, "{json:#}");
    let refusal = json["error"]["message"].as_str().unwrap();
    assert!(refusal.contains("takes 1 target id; 2 given"), "{refusal}");
    let card = bench.ok(&["spell", "magic-missile", "--caster", "standard-caster-05"]);
    assert!(card.to_string().contains("level 1 4/4"), "{card:#}");
    bench.ok(&["action", "standard-caster-05", "magic-missile", "goblin-warrior"]);
    let card = bench.ok(&["spell", "magic-missile", "--caster", "standard-caster-05"]);
    assert!(card.to_string().contains("level 1 3/4"), "{card:#}");
}

#[test]
fn batch_refuses_an_assumption_that_would_switch_off_a_modeled_ability() {
    let bench = Bench::new();
    let mage = data("fixtures/mage.json");
    let args = ["batch", mage.as_str(), "--levels", "1", "--fights", "1", "--seed", "1", "--assume", "abilities.protective-magic-counterspell=ignored"];
    let (code, json) = bench.run(&args);
    assert_ne!(code, 0);
    assert_eq!(json["error"]["code"], "invalid_argument");
    let message = json["error"]["message"].as_str().unwrap();
    assert!(message.contains("a `modeled` ability with no agent clauses") && message.contains("edit a copy of the stat block"), "{message}");
}

fn committed(file: &str) -> String {
    data(&format!("baseline/{file}"))
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_level_selector_reruns_only_that_panel_level() {
    let bench = Bench::new();
    std::fs::copy(committed("spell-panel.json"), bench.cwd.join("panel.json")).unwrap();
    let before = read(&bench.cwd.join("panel.json"));
    let levels = before["levels"].as_array().unwrap();
    let only = levels[0]["party_level"].as_u64().unwrap().to_string();

    let plan = bench.ok(&["baseline", "panel", "--fights", "1", "--level", only.as_str(), "--dry-run", "--out", "panel.json"]);
    assert_eq!(plan["would_run"], serde_json::json!([format!("party level {only}")]));
    assert_eq!(plan["reused"].as_u64().unwrap() as usize, levels.len() - 1);

    let run = bench.ok(&["baseline", "panel", "--fights", "1", "--threads", "2", "--level", only.as_str(), "--full", "--out", "panel.json"]);
    assert!(run["committed"]["reused"].as_u64().unwrap() > 0);
    let after = read(&bench.cwd.join("panel.json"));
    for (was, now) in levels.iter().zip(after["levels"].as_array().unwrap()) {
        assert_eq!(was["party_level"].to_string() == only, was != now, "only level {only} changes");
    }
}

#[test]
fn a_panel_dry_run_with_no_prior_table_plans_every_level() {
    let bench = Bench::new();
    let plan = bench.ok(&["baseline", "panel", "--fights", "1", "--dry-run", "--out", "panel.json"]);
    assert_eq!(plan["would_run"].as_array().unwrap().len(), 9, "{plan:#}");
    assert_eq!(plan["reused"], 0);
    assert!(!bench.cwd.join("panel.json").exists(), "a dry run writes nothing");
}

#[test]
#[ignore = "builds all 9 panel levels in a debug binary, about 90 s; run with --ignored"]
fn a_panel_run_with_no_prior_table_builds_every_level() {
    let bench = Bench::new();
    let run = bench.ok(&["baseline", "panel", "--fights", "1", "--threads", "4", "--out", "panel.json"]);
    assert_eq!(run["levels"].as_array().unwrap().len(), 9);
    assert_eq!(run["committed"]["reused"], 0);
    let table = read(&bench.cwd.join("panel.json"));
    assert_eq!(table["levels"].as_array().unwrap().len(), 9);
    assert_eq!(table["fights"], 1);
}

#[test]
fn a_fixture_selector_merges_one_curve_row_into_the_committed_table() {
    let bench = Bench::new();
    std::fs::copy(committed("curve.json"), bench.cwd.join("curve.json")).unwrap();
    let before = read(&bench.cwd.join("curve.json"));

    let run = bench.ok(&["baseline", "generate", "--fixture", "ogre", "--fights", "1", "--threads", "2", "--out", "curve.json"]);
    assert_eq!(run["committed"]["ran"], 20);
    let after = read(&bench.cwd.join("curve.json"));
    let fixture = |table: &Value, id: &str| table["fixtures"].as_array().unwrap().iter().find(|f| f["id"] == id).cloned().unwrap();
    assert_ne!(fixture(&before, "ogre"), fixture(&after, "ogre"));
    assert_eq!(fixture(&before, "aboleth"), fixture(&after, "aboleth"));
    assert_eq!(before["fixtures"].as_array().unwrap().len(), after["fixtures"].as_array().unwrap().len());
}

#[test]
fn spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing() {
    let bench = Bench::new();
    std::fs::copy(committed("spell-lift.json"), bench.cwd.join("lift.json")).unwrap();
    let before = std::fs::read_to_string(bench.cwd.join("lift.json")).unwrap();
    let panel = committed("spell-panel.json");

    let plan = bench.ok(&["baseline", "generate", "--spells", "--spell", "sleep", "--fights", "1", "--panel", panel.as_str(), "--out", "lift.json", "--dry-run"]);
    assert_eq!(plan["dry_run"], true);
    assert!(plan["would_run"].as_array().unwrap().iter().all(|u| u.as_str().unwrap().starts_with("sleep: ") || u.as_str().unwrap().starts_with("control ")));
    assert!(plan["fights"].as_u64().unwrap() > 0);
    assert_eq!(std::fs::read_to_string(bench.cwd.join("lift.json")).unwrap(), before, "a dry run writes nothing");
    assert!(!bench.cwd.join("lift.json.journal.jsonl").exists());

    let run = bench.ok(&["baseline", "generate", "--spells", "--spell", "sleep", "--fights", "1", "--threads", "2", "--panel", panel.as_str(), "--out", "lift.json"]);
    assert!(run["committed"]["ran"].as_u64().unwrap() > 0);
    let (was, now) = (serde_json::from_str::<Value>(&before).unwrap(), read(&bench.cwd.join("lift.json")));
    let spell = |table: &Value, id: &str| table["spells"].as_array().unwrap().iter().find(|s| s["id"] == id).cloned().unwrap();
    assert_ne!(spell(&was, "sleep"), spell(&now, "sleep"));
    assert_eq!(spell(&was, "bane"), spell(&now, "bane"));
    assert_eq!(was["spells"].as_array().unwrap().len(), now["spells"].as_array().unwrap().len());
}

#[test]
fn a_selector_names_a_unit_of_its_own_table() {
    let bench = Bench::new();
    let panel = committed("spell-panel.json");
    assert_eq!(bench.err(&["baseline", "generate", "--spells", "--fixture", "ogre", "--dry-run", "--panel", panel.as_str(), "--out", "x.json"]), "invalid_argument");
    assert_eq!(bench.err(&["baseline", "generate", "--spell", "bane", "--dry-run", "--out", "x.json"]), "invalid_argument");
    assert_eq!(bench.err(&["baseline", "generate", "--fixture", "no-such-fixture", "--dry-run", "--out", "x.json"]), "not_found");
    assert_eq!(bench.err(&["baseline", "panel", "--level", "99", "--dry-run", "--out", "x.json"]), "not_found");
    assert_eq!(bench.err(&["baseline", "generate", "--spells", "--spell", "nope", "--dry-run", "--panel", panel.as_str(), "--out", "x.json"]), "not_found");
}

#[test]
fn the_curve_dry_run_names_the_fixtures_that_would_run() {
    let bench = Bench::new();
    std::fs::copy(committed("curve.json"), bench.cwd.join("curve.json")).unwrap();
    let plan = bench.ok(&["baseline", "generate", "--fixture", "ogre", "--fights", "2", "--dry-run", "--out", "curve.json"]);
    assert_eq!(plan["would_run"], serde_json::json!(["ogre"]));
    assert_eq!(plan["fights"], 2 * 20);
}
