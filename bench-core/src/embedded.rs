//! Reference data compiled into the binary (ADR 0013).
//!
//! Tables hold `(path relative to the data root, file text)` pairs, sorted by
//! path. The tables come from `build.rs`.
//!
//! The baseline tables (curve, spell panel, spell lift) are not embedded here:
//! the `bench` crate embeds them and hands them over through [`ReferenceData`],
//! so a regen write recompiles only the binary crate.

mod tables {
    include!(concat!(env!("OUT_DIR"), "/embedded_data.rs"));
}

pub use tables::{FIXTURES, PARTY, SPELLS};

use std::sync::OnceLock;

fn find(table: &'static [(&'static str, &'static str)], path: &str) -> Option<&'static str> {
    table.binary_search_by(|(p, _)| (*p).cmp(path)).ok().map(|i| table[i].1)
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Text of the SRD fixture with this id.
pub fn fixture_json(id: &str) -> Option<&'static str> {
    valid_slug(id).then(|| find(FIXTURES, &format!("{id}.json"))).flatten()
}

/// Text of the standard party member with this id.
pub fn party_member_json(id: &str) -> Option<&'static str> {
    valid_slug(id).then(|| find(PARTY, &format!("standard/{id}.json"))).flatten()
}

/// A bare slug resolved against fixtures, then standard party members.
pub fn stat_block_json(slug: &str) -> Option<&'static str> {
    fixture_json(slug).or_else(|| party_member_json(slug))
}

/// The engine-owned spell effects file.
pub fn spell_effects_json() -> &'static str {
    find(SPELLS, "effects.json").expect("data/spells/effects.json is embedded")
}

/// Reference data the binary crate passes into the engine as values.
///
/// Today it holds the three baseline tables. Fixtures, party and spell effects
/// join it when they leave `bench-core`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReferenceData {
    /// `data/baseline/curve.json`, when it existed at build time.
    pub baseline: Option<&'static str>,
    /// `data/baseline/spell-panel.json`, when it existed at build time.
    pub spell_panel: Option<&'static str>,
    /// `data/baseline/spell-lift.json`, when it existed at build time.
    pub spell_lift: Option<&'static str>,
}

static REFERENCE: OnceLock<ReferenceData> = OnceLock::new();

/// Hand the engine its reference data. The first call wins.
pub fn install(data: ReferenceData) {
    let _ = REFERENCE.set(data);
}

/// Read the committed tables from `data/baseline` on disk and install them.
/// Tests that need the committed tables call this one helper.
pub fn install_from_disk() {
    REFERENCE.get_or_init(|| {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/baseline");
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok().map(|text| &*Box::leak(text.into_boxed_str()));
        ReferenceData { baseline: read("curve.json"), spell_panel: read("spell-panel.json"), spell_lift: read("spell-lift.json") }
    });
}

fn reference() -> ReferenceData {
    #[cfg(test)]
    install_from_disk();
    REFERENCE.get().copied().unwrap_or_default()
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
    PARTY.iter().filter(|(p, _)| p.starts_with("standard/")).map(|(p, t)| (*p, *t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_sorted_and_populated() {
        for table in [FIXTURES, SPELLS, PARTY] {
            assert!(table.windows(2).all(|w| w[0].0 < w[1].0));
        }
        assert!(FIXTURES.len() >= 341);
        assert_eq!(standard_party_json().count(), 80);
        assert!(fixture_json("ogre").is_some());
        assert!(party_member_json("standard-defender-01").is_some());
        assert!(stat_block_json("../ogre").is_none());
        assert!(spell_effects_json().starts_with('{'));
    }
}
