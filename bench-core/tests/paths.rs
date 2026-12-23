//! `paths` reads `BENCH_HOME`, so this binary sets it once, in its only test, before any path is asked for.

use bench_core::config::OutputTarget;
use bench_core::paths;
use bench_core::testing::TempDir;

#[test]
fn the_layout_hangs_off_bench_home_and_the_working_directory() {
    let root = TempDir::new("paths");
    let home = root.path().join("home");
    let cwd = root.path().join("work");
    std::env::set_var("BENCH_HOME", &home);

    assert_eq!(paths::home_dir().unwrap(), home);
    assert!(home.is_dir(), "the home folder is created on demand");
    assert_eq!(paths::config_file().unwrap(), home.join("config.toml"));
    assert_eq!(paths::index_file().unwrap(), home.join("index"));

    assert_eq!(paths::workspace_dir(&cwd).unwrap(), cwd.join(".bench"));
    assert!(cwd.join(".bench").is_dir());

    assert_eq!(paths::encounters_dir(OutputTarget::Home, &cwd).unwrap(), home.join("encounters"));
    assert_eq!(paths::encounters_dir(OutputTarget::Workspace, &cwd).unwrap(), cwd.join(".bench/encounters"));
    assert!(home.join("encounters").is_dir() && cwd.join(".bench/encounters").is_dir());

    assert_eq!(paths::reports_dir(OutputTarget::Home, &cwd).unwrap(), home.join("reports"));
    assert_eq!(paths::reports_dir(OutputTarget::Workspace, &cwd).unwrap(), cwd.join(".bench/reports"));

    assert_eq!(paths::house_rule_dirs(&cwd).unwrap(), [cwd.join(".bench/house-rules"), home.join("house-rules")], "the project layer comes first");
    assert_eq!(paths::party_dirs("duo", &cwd).unwrap(), [cwd.join(".bench/parties/duo"), home.join("parties/duo")]);
}
