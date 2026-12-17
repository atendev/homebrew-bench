//! `bench baseline verify` against scratch copies of the committed tables.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const FILES: [&str; 3] = ["curve.json", "spell-panel.json", "spell-lift.json"];

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("bench-verify-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/baseline");
        for file in FILES {
            std::fs::copy(committed.join(file), dir.join(file)).unwrap();
        }
        Self(dir)
    }

    fn edit(&self, file: &str, change: impl FnOnce(&mut Value)) {
        let path = self.0.join(file);
        let mut table: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        change(&mut table);
        std::fs::write(path, serde_json::to_string_pretty(&table).unwrap()).unwrap();
    }

    fn verify(&self, args: &[&str]) -> (i32, Value) {
        let out = Command::new(env!("CARGO_BIN_EXE_bench"))
            .args(["baseline", "verify", "--allow-debug", "--threads", "2", "--tables"])
            .arg(&self.0)
            .args(args)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        (out.status.code().unwrap_or(-1), serde_json::from_str(&text).unwrap_or_else(|e| panic!("{args:?}: {e}\n{text}")))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_doctored_curve_cell_fails_verify_and_is_named_while_a_clean_one_passes() {
    let scratch = Scratch::new("curve");
    let row = "curve giant-venomous-snake level 4";
    let (code, json) = scratch.verify(&["--rows", row]);
    assert_eq!(code, 0, "{json:#}");
    assert_eq!(json["data"]["verified"], 1);

    scratch.edit("curve.json", |t| {
        let fixture = t["fixtures"].as_array_mut().unwrap().iter_mut().find(|f| f["id"] == "giant-venomous-snake").unwrap();
        let cell = fixture["cells"].as_array_mut().unwrap().iter_mut().find(|c| c["level"] == 4).unwrap();
        cell["wins"] = (cell["wins"].as_u64().unwrap() + 1).into();
    });
    let (code, json) = scratch.verify(&["--rows", row]);
    assert_ne!(code, 0, "{json:#}");
    let message = json["error"]["message"].as_str().unwrap();
    assert!(message.contains(row) && message.contains("wins:") && message.contains("by hand"), "{message}");
    assert_eq!(json["error"]["details"]["moved"][0]["row"], row);
}

#[test]
fn a_doctored_panel_member_fails_verify_and_is_named() {
    let scratch = Scratch::new("panel");
    let row = "panel cloaker single level 3";
    assert_eq!(scratch.verify(&["--rows", row]).0, 0);
    scratch.edit("spell-panel.json", |t| {
        let level = t["levels"].as_array_mut().unwrap().iter_mut().find(|l| l["party_level"] == 3).unwrap();
        let cell = level["cells"].as_array_mut().unwrap().iter_mut().find(|c| c["id"] == "cloaker" && c["shape"] == "single").unwrap();
        cell["deaths"] = (cell["deaths"].as_u64().unwrap() + 1).into();
    });
    let (code, json) = scratch.verify(&["--rows", row]);
    assert_ne!(code, 0, "{json:#}");
    assert_eq!(json["error"]["details"]["moved"][0]["row"], row);
}

#[test]
fn a_sample_is_the_same_for_the_same_seed_and_a_dry_run_names_rows_and_fights_and_writes_nothing() {
    let scratch = Scratch::new("dry");
    let before: Vec<Vec<u8>> = FILES.iter().map(|f| std::fs::read(scratch.0.join(f)).unwrap()).collect();
    let (code, a) = scratch.verify(&["--sample", "3", "--seed", "9", "--dry-run"]);
    assert_eq!(code, 0, "{a:#}");
    let (_, b) = scratch.verify(&["--sample", "3", "--seed", "9", "--dry-run"]);
    let (_, c) = scratch.verify(&["--sample", "3", "--seed", "10", "--dry-run"]);
    assert_eq!(a, b);
    assert_ne!(a["data"]["rows"], c["data"]["rows"]);
    assert_eq!(a["data"]["total_rows"], 9, "three rows of each table");
    for r in a["data"]["rows"].as_array().unwrap() {
        let (fights, simulated) = (r["fights"].as_u64().unwrap(), r["simulated"].as_u64().unwrap());
        if r["row"].as_str().unwrap().starts_with("panel ") {
            assert!(0 < fights && fights <= 100 && simulated == fights, "a panel cell replays the fights it stopped at: {a:#}");
        } else {
            assert!(fights == 100 && simulated >= 100, "{a:#}");
        }
    }
    assert!(a["data"]["total_fights"].as_u64().unwrap() > 0);
    let (_, curve_only) = scratch.verify(&["--sample", "3", "--seed", "9", "--table", "curve", "--dry-run"]);
    assert_eq!(curve_only["data"]["total_rows"], 3);
    let after: Vec<Vec<u8>> = FILES.iter().map(|f| std::fs::read(scratch.0.join(f)).unwrap()).collect();
    assert_eq!(before, after);
}

#[test]
fn an_unknown_row_is_named_and_a_debug_build_refuses_a_full_count_without_allow_debug() {
    let scratch = Scratch::new("refuse");
    let (code, json) = scratch.verify(&["--rows", "curve no-such-monster level 4"]);
    assert_ne!(code, 0);
    assert!(json["error"]["message"].as_str().unwrap().contains("no-such-monster"), "{json:#}");
    if !cfg!(debug_assertions) {
        return;
    }
    let out = Command::new(env!("CARGO_BIN_EXE_bench"))
        .args(["baseline", "verify", "--rows", "curve giant-venomous-snake level 4", "--tables"])
        .arg(&scratch.0)
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["error"]["code"], "invalid_argument", "{json:#}");
    assert!(json["error"]["message"].as_str().unwrap().contains("--allow-debug"));
}
