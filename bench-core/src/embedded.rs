//! Reference data behind one interface (ADR 0013): fixtures, party, spell
//! effects and the baseline tables.
//!
//! Two adapters fill [`ReferenceData`]. The `bench` crate's `build.rs` embeds the
//! files in the binary. [`load_disk`] reads a checkout's `data` folder. Neither
//! lives in this crate's build, so a data edit recompiles only the binary crate.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// `(path relative to the table's root, file text)` pairs, sorted by path.
pub type Table = &'static [(&'static str, &'static str)];

fn find(table: Table, path: &str) -> Option<&'static str> {
    table.binary_search_by(|(p, _)| (*p).cmp(path)).ok().map(|i| table[i].1)
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Reference data the binary crate passes into the engine as values (ADR 0013).
///
/// The embedded adapter is built by `bench/build.rs`; the disk adapter is [`load_disk`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ReferenceData {
    /// `data/baseline/curve.json`, when it existed at build time.
    pub baseline: Option<&'static str>,
    /// `data/baseline/spell-panel.json`, when it existed at build time.
    pub spell_panel: Option<&'static str>,
    /// `data/baseline/spell-lift.json`, when it existed at build time.
    pub spell_lift: Option<&'static str>,
    /// Every file under `data/fixtures`.
    pub fixtures: Table,
    /// Every file under `data/spells`.
    pub spells: Table,
    /// Every file under `data/party`.
    pub party: Table,
}

static REFERENCE: OnceLock<ReferenceData> = OnceLock::new();

/// Hand the engine its reference data. The first call wins.
pub fn install(data: ReferenceData) {
    let _ = REFERENCE.set(data);
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(read) = std::fs::read_dir(dir) else { return };
    for path in read.filter_map(Result::ok).map(|e| e.path()) {
        if path.is_dir() {
            collect(root, &path, out);
        } else if path.extension().is_some_and(|x| x == "json") {
            let rel = path.strip_prefix(root).expect("path under root").to_string_lossy().replace('\\', "/");
            out.push((rel, path));
        }
    }
}

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn read_table(root: &Path) -> Table {
    let mut files = Vec::new();
    collect(root, root, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let rows: Vec<(&'static str, &'static str)> = files
        .into_iter()
        .filter_map(|(rel, path)| Some((leak(rel), leak(std::fs::read_to_string(path).ok()?))))
        .collect();
    Box::leak(rows.into_boxed_slice())
}

/// The disk adapter: read the reference data from a `data` folder, such as the one in a checkout.
/// Returns `None` when the folder holds no fixtures, so a stray `data` folder is not mistaken for one.
pub fn load_disk(data: &Path) -> Option<ReferenceData> {
    let fixtures = read_table(&data.join("fixtures"));
    if fixtures.is_empty() {
        return None;
    }
    let baseline = data.join("baseline");
    let read = |name: &str| std::fs::read_to_string(baseline.join(name)).ok().map(leak);
    Some(ReferenceData {
        baseline: read("curve.json"),
        spell_panel: read("spell-panel.json"),
        spell_lift: read("spell-lift.json"),
        fixtures,
        spells: read_table(&data.join("spells")),
        party: read_table(&data.join("party")),
    })
}

/// Install the checkout's `data` folder through the disk adapter. Tests call this one helper.
pub fn install_from_disk() {
    REFERENCE.get_or_init(|| load_disk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).expect("data/fixtures holds the checked-in fixtures"));
}

fn reference() -> ReferenceData {
    #[cfg(test)]
    install_from_disk();
    REFERENCE.get().copied().unwrap_or_default()
}

/// Every SRD fixture file.
pub fn fixtures() -> Table {
    reference().fixtures
}

/// Every party file, relative to `data/party`.
pub fn party() -> Table {
    reference().party
}

/// Text of the SRD fixture with this id.
pub fn fixture_json(id: &str) -> Option<&'static str> {
    valid_slug(id).then(|| find(fixtures(), &format!("{id}.json"))).flatten()
}

/// Text of the standard party member with this id.
pub fn party_member_json(id: &str) -> Option<&'static str> {
    valid_slug(id).then(|| find(party(), &format!("standard/{id}.json"))).flatten()
}

/// A bare slug resolved against fixtures, then standard party members.
pub fn stat_block_json(slug: &str) -> Option<&'static str> {
    fixture_json(slug).or_else(|| party_member_json(slug))
}

/// The engine-owned spell effects file.
pub fn spell_effects_json() -> &'static str {
    find(reference().spells, "effects.json").expect("data/spells/effects.json is installed")
}

/// Text of `data/<rel>` under `fixtures`, `party` or `spells`, for tests.
pub fn data_json(rel: &str) -> Option<&'static str> {
    let (root, path) = rel.split_once('/')?;
    let data = reference();
    let table = match root {
        "fixtures" => data.fixtures,
        "party" => data.party,
        "spells" => data.spells,
        _ => return None,
    };
    find(table, path)
}

/// The committed baseline curve, if the binary installed one.
pub fn baseline_json() -> Option<&'static str> {
    reference().baseline
}

/// The committed spell panel, if the binary installed one.
pub fn spell_panel_json() -> Option<&'static str> {
    reference().spell_panel
}

/// The committed spell lift table, if the binary installed one.
pub fn spell_lift_json() -> Option<&'static str> {
    reference().spell_lift
}

/// Standard party stat block files.
pub fn standard_party_json() -> impl Iterator<Item = (&'static str, &'static str)> {
    party().iter().filter(|(p, _)| p.starts_with("standard/")).map(|(p, t)| (*p, *t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_sorted_and_populated() {
        let data = reference();
        for table in [data.fixtures, data.spells, data.party] {
            assert!(table.windows(2).all(|w| w[0].0 < w[1].0));
        }
        assert!(fixture_json("ogre").is_some());
        assert!(party_member_json("standard-defender-01").is_some());
        assert!(stat_block_json("../ogre").is_none());
        assert!(spell_effects_json().starts_with('{'));
    }

    #[test]
    fn load_disk_needs_fixtures_and_leaves_missing_tables_empty() {
        let dir = std::env::temp_dir().join(format!("bench-embedded-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(load_disk(&dir).is_none());

        std::fs::create_dir_all(dir.join("fixtures")).unwrap();
        std::fs::write(dir.join("fixtures/a.json"), "{}").unwrap();
        let data = load_disk(&dir).expect("one fixture is enough");
        assert_eq!(data.fixtures.iter().map(|(p, _)| *p).collect::<Vec<_>>(), ["a.json"]);
        assert!(data.baseline.is_none() && data.spell_panel.is_none() && data.spell_lift.is_none());
        assert!(data.spells.is_empty() && data.party.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
