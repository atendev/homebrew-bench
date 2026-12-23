//! Holds the import direction between the layers of `bench-core/src` by scanning the source.
//!
//! Only shipped code counts: test files and `#[cfg(test)]` items may reach any layer.

use std::collections::BTreeSet;
use std::path::Path;

use Layer::{Live, Policy, Rules, Shared, Sim};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    Shared,
    Rules,
    Policy,
    Sim,
    Live,
}

/// Every top-level module of the crate. A new module must be given a layer here.
const MODULES: &[(Layer, &[&str])] = &[
    (Shared, &["config", "embedded", "error", "paths", "schema", "testing"]),
    (Rules, &["choice", "effect", "encounter", "engine", "log", "party", "rng", "rules", "rules_vintage", "spell", "stat_block", "summon"]),
    (Policy, &["pre_cast", "tactics"]),
    (Sim, &["baseline", "batch", "journal", "regen", "row_fingerprint", "spell_lift", "spell_panel", "spell_report", "verify"]),
    (Live, &["cast_card", "digest", "live", "override_path", "store"]),
];

/// The layer edges that may exist, importer first. A layer may always import itself.
const ALLOWED: &[(Layer, Layer)] = &[
    (Rules, Shared),
    (Policy, Rules),
    (Sim, Rules),
    (Sim, Policy),
    (Sim, Shared),
    (Live, Rules),
    (Live, Shared),
];

/// `engine::pre_cast` holds the rules of a pre-cast; above the rules only the policy's `pre_cast.rs` reaches into it.
const ENGINE_PRE_CAST_USER: &str = "pre_cast.rs";

fn layer_of(module: &str) -> Option<Layer> {
    MODULES.iter().find(|(_, names)| names.contains(&module)).map(|(layer, _)| *layer)
}

/// The source without comments and `#[cfg(test)]` items. An item starts at the attribute and ends
/// at the first line at the same indent that closes it, or where its enclosing block closes.
fn shipped_code(source: &str) -> String {
    let mut out = String::new();
    let mut skipping: Option<usize> = None;
    for line in source.lines() {
        let code = line.split("//").next().unwrap_or_default().trim_end();
        let indent = code.len() - code.trim_start().len();
        if let Some(start) = skipping {
            if code.is_empty() || indent > start {
                continue;
            }
            if indent == start {
                if code.ends_with([';', '}', ',']) {
                    skipping = None;
                }
                continue;
            }
            skipping = None;
        }
        if code.trim_start() == "#[cfg(test)]" {
            skipping = Some(indent);
            continue;
        }
        out.push_str(code);
        out.push('\n');
    }
    out
}

/// The first segment of each branch of the path that follows `::`, so `{a::b, c}` gives `a` and `c`.
fn heads(rest: &str) -> Vec<&str> {
    let ident = |s: &str| s.find(|c: char| !c.is_alphanumeric() && c != '_' && c != '*').unwrap_or(s.len());
    let Some(group) = rest.strip_prefix('{') else {
        return vec![&rest[..ident(rest)]];
    };
    let mut depth = 0;
    let mut start = 0;
    let mut found = Vec::new();
    for (i, c) in group.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            ',' | '}' if depth == 0 => {
                let branch = group[start..i].trim();
                found.push(&branch[..ident(branch)]);
                start = i + 1;
                if c == '}' {
                    break;
                }
            }
            _ => {}
        }
    }
    found
}

/// The crate-root names `code` reaches, through `crate::` or enough `super::`s to climb out of a file
/// `depth` modules below the root.
fn root_imports(code: &str, depth: usize) -> BTreeSet<&str> {
    let climb = "super::".repeat(depth);
    ["crate::", climb.as_str()]
        .iter()
        .flat_map(|prefix| {
            code.match_indices(prefix)
                .filter(|(i, _)| !code[..*i].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
                .flat_map(move |(i, _)| heads(&code[i + prefix.len()..]))
        })
        .collect()
}

/// What `file` (a path under `src/`) imports against the direction.
fn violations(file: &str, source: &str) -> Vec<String> {
    let module = file.split('/').next().unwrap_or(file).trim_end_matches(".rs");
    let Some(from) = layer_of(module) else {
        return vec![format!("{file}: module `{module}` has no layer in MODULES")];
    };
    let code = shipped_code(source);
    let depth = file.trim_end_matches("/mod.rs").split('/').count();
    let mut found: Vec<String> = root_imports(&code, depth)
        .into_iter()
        .filter_map(|name| {
            if name == "*" {
                return Some(format!("{file}: a glob of the crate root hides what it imports"));
            }
            let to = layer_of(name)?;
            (to != from && !ALLOWED.contains(&(from, to))).then(|| format!("{file}: {from:?} must not import `{name}` ({to:?})"))
        })
        .collect();
    let uses_engine_pre_cast = code.match_indices("engine::").any(|(i, path)| heads(&code[i + path.len()..]).iter().any(|head| ["pre_cast", "*"].contains(head)));
    if from != Rules && file != ENGINE_PRE_CAST_USER && uses_engine_pre_cast {
        found.push(format!("{file}: only {ENGINE_PRE_CAST_USER} may import `engine::pre_cast`"));
    }
    found
}

fn sources(dir: &Path, prefix: &str, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = format!("{prefix}{}", path.file_name().unwrap().to_str().unwrap());
        if path.is_dir() {
            if !name.ends_with("tests") {
                sources(&path, &format!("{name}/"), out);
            }
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") && name != "lib.rs" && name != "testing.rs" {
            out.push((name, std::fs::read_to_string(&path).unwrap()));
        }
    }
}

#[test]
fn no_module_imports_against_the_direction() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), "", &mut files);
    files.sort();
    assert!(files.len() > 50, "the scan found only {} files", files.len());
    let found: Vec<String> = files.iter().flat_map(|(name, source)| violations(name, source)).collect();
    assert!(found.is_empty(), "imports against the direction:\n{}", found.join("\n"));
}

#[test]
fn an_upward_import_is_reported_however_it_is_written() {
    for (file, source) in [
        ("encounter.rs", "use crate::live::StartSpec;"),
        ("encounter.rs", "fn f() { crate::pre_cast::lasts(); }"),
        ("encounter.rs", "use super::live::StartSpec;"),
        ("encounter.rs", "use crate::{\n    effect::Cast,\n    batch::{Party, BatchError},\n};"),
        ("engine/turn.rs", "use super::super::tactics;"),
        ("batch.rs", "#[cfg(test)]\nmod t;\nuse crate::live::Entrant;"),
        ("tactics.rs", "use crate::engine::pre_cast::ready;"),
        ("encounter.rs", "use crate::*;"),
        ("unheard_of.rs", ""),
        ("tactics.rs", "use crate::engine::{self, pre_cast};"),
        ("encounter.rs", "#[cfg(test)]\nfn t() {}\nuse crate::live::StartSpec;"),
        ("encounter.rs", "struct S {\n    #[cfg(test)]\n    probe: u8,\n}\nuse crate::live::StartSpec;"),
        ("encounter.rs", "impl S {\n    #[cfg(test)]\n    Probe\n}\nuse crate::live::StartSpec;"),
        ("live/mod.rs", "use super::tactics;"),
        ("tactics.rs", "use crate::engine::*;"),
    ] {
        assert_eq!(violations(file, source).len(), 1, "{file}: {source}");
    }
}

#[test]
fn allowed_edges_and_test_only_imports_pass() {
    for (file, source) in [
        ("pre_cast.rs", "use crate::engine::pre_cast::{inner, ready};"),
        ("encounter.rs", "use crate::{rules_vintage::RulesVintage, ENGINE_VERSION};"),
        ("batch/fight.rs", "use super::log::Log;\nuse crate::tactics;"),
        ("encounter.rs", "/// See [`live::start`](crate::live::start)."),
        ("batch.rs", "#[cfg(test)]\nuse {\n    crate::live,\n};\nfn f() {}"),
        ("encounter.rs", "#[cfg(test)]\nmod tests {\n    use crate::live;\n}"),
    ] {
        assert_eq!(violations(file, source), Vec::<String>::new(), "{file}: {source}");
    }
}
