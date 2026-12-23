//! CLI arms and reference-data branches that `cli.rs` does not reach (ticket 080).

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Bench {
    root: PathBuf,
    cwd: PathBuf,
}

impl Bench {
    fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("bench-arms-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let cwd = root.join("work");
        std::fs::create_dir_all(root.join("home")).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        Self { root, cwd }
    }

    fn run(&self, args: &[&str]) -> (i32, Value) {
        let out = Command::new(env!("CARGO_BIN_EXE_bench"))
            .args(args)
            .env("BENCH_HOME", self.root.join("home"))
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

    fn err(&self, args: &[&str]) -> Value {
        let (code, json) = self.run(args);
        assert_ne!(code, 0, "{args:?} should fail: {json:#}");
        json["error"].clone()
    }

    fn start(&self) {
        let pc = data("party/standard/standard-striker-03.json");
        let goblin = data("fixtures/goblin-warrior.json");
        self.ok(&["start", pc.as_str(), goblin.as_str(), "--seed", "11"]);
    }

    /// A checkout-shaped working folder: real fixtures, spells and party, and a `data/baseline` the caller fills.
    fn checkout(&self) -> PathBuf {
        let data_dir = self.cwd.join("data");
        std::fs::create_dir_all(data_dir.join("baseline")).unwrap();
        for sub in ["fixtures", "spells", "party"] {
            std::os::unix::fs::symlink(repo_data().join(sub), data_dir.join(sub)).unwrap();
        }
        data_dir
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn repo_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn data(rel: &str) -> String {
    repo_data().join(rel).display().to_string()
}

#[test]
fn schema_prints_the_monster_and_spell_schemas() {
    let bench = Bench::new();
    for kind in ["monster", "spell"] {
        let data = bench.ok(&["schema", kind]);
        assert!(data.get("$schema").is_some(), "{kind}: {data:#}");
    }
}

#[test]
fn disengage_logs_an_event_for_the_active_combatant() {
    let bench = Bench::new();
    bench.start();
    let data = bench.ok(&["disengage", "goblin-warrior"]);
    assert!(data.to_string().contains("disengage"), "{data:#}");
}

#[test]
fn zone_enter_rejects_an_unknown_zone() {
    let bench = Bench::new();
    bench.start();
    assert_eq!(bench.err(&["zone", "enter", "nope", "goblin-warrior"])["code"], "not_found");
}

#[test]
fn stamp_curve_with_unreadable_inputs_is_internal() {
    let bench = Bench::new();
    let err = bench.err(&[
        "baseline", "stamp-curve", "--old-effects", "/x", "--curve", "/x", "--adopted-from", "a", "--engine-version", "1",
    ]);
    assert_eq!(err["code"], "internal");
}

#[test]
fn stamp_spells_rejects_a_panel_file_with_the_panel_flag() {
    let bench = Bench::new();
    let err = bench.err(&["baseline", "stamp-spells", "--because", "x", "--panel", "--panel-file", "/x"]);
    assert_eq!(err["code"], "invalid_argument");
}

#[test]
fn status_reports_unembedded_tables_when_the_checkout_has_no_baseline() {
    let bench = Bench::new();
    bench.checkout();
    let status = bench.ok(&["baseline", "status"]);
    for (table, text) in [
        (&status, "no baseline was embedded at build time"),
        (&status["spell_panel"], "no spell panel was embedded at build time"),
    ] {
        assert_eq!(table["embedded"], false, "{status:#}");
        assert!(table["reasons"].to_string().contains(text), "{status:#}");
    }
}

#[test]
fn a_corrupt_baseline_file_is_reported_by_name() {
    for (file, message) in [("curve.json", "embedded baseline is invalid"), ("spell-panel.json", "embedded spell panel is invalid")] {
        let bench = Bench::new();
        let data_dir = bench.checkout();
        std::fs::write(data_dir.join("baseline").join(file), "{").unwrap();
        let err = bench.err(&["baseline", "status"]);
        assert!(err["message"].as_str().unwrap_or_default().contains(message), "{file}: {err:#}");
    }
}

#[test]
fn a_corrupt_party_file_is_an_error_naming_the_file() {
    let bench = Bench::new();
    let data_dir = bench.checkout();
    std::fs::remove_file(data_dir.join("party")).unwrap();
    copy_dir(&repo_data().join("party"), &data_dir.join("party"));
    std::fs::write(data_dir.join("party/standard/standard-striker-03.json"), "{").unwrap();
    let err = bench.err(&["baseline", "status"]);
    assert_eq!(err["code"], "invalid_argument");
    assert!(err["message"].as_str().unwrap().contains("standard/standard-striker-03.json"), "{err:#}");
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().map(Result::unwrap) {
        let dest = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            std::fs::copy(entry.path(), dest).unwrap();
        }
    }
}
