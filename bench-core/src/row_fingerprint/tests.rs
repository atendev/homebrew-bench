use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

use serde_json::{json, Value};

use super::*;
use crate::baseline::embedded_fixtures;
use crate::batch::standard_party;
use crate::stat_block::AbilityEntry;

const SOURCE: &str = include_str!("../row_fingerprint.rs");

#[derive(Clone)]
struct World {
    fixtures: Vec<StatBlock>,
    party: Party,
    spells: Vec<SpellEffect>,
    constants: PolicyConstants,
    panel_levels: Vec<PanelLevel>,
    rules_epoch: u32,
    rules: Vec<(Feature, u32)>,
    curve_base_seed: u64,
    panel_base_seed: u64,
    curve: Knobs,
    panel: Knobs,
    lift: Knobs,
}

type Fingerprints = BTreeMap<RowKey, String>;

fn knobs(fights: u32) -> Knobs {
    Knobs { fights, max_rounds: 20, lighting: Lighting::Unspecified }
}

fn base() -> &'static World {
    static BASE: OnceLock<World> = OnceLock::new();
    BASE.get_or_init(|| World {
        fixtures: embedded_fixtures().expect("embedded fixtures"),
        party: standard_party().expect("standard party"),
        spells: SpellBook::srd().expect("srd spells").srd_entries().into_iter().cloned().collect(),
        constants: PolicyConstants::default(),
        panel_levels: crate::testing::committed_panel().levels,
        rules_epoch: RULES_EPOCH,
        rules: RULES.to_vec(),
        curve_base_seed: 11,
        panel_base_seed: 23,
        curve: knobs(200),
        panel: knobs(300),
        lift: knobs(400),
    })
}

impl World {
    fn rows(&self) -> Rows<'_> {
        Rows::new(Recipe {
            fixtures: &self.fixtures,
            party: &self.party,
            spells: &self.spells,
            constants: &self.constants,
            panel_levels: &self.panel_levels,
            rules_epoch: self.rules_epoch,
            rules: &self.rules,
            curve_base_seed: self.curve_base_seed,
            panel_base_seed: self.panel_base_seed,
            curve: self.curve,
            panel: self.panel,
            lift: self.lift,
        })
    }

    fn fingerprints(&self) -> Fingerprints {
        let rows = self.rows();
        rows.keys().into_iter().map(|key| (key.clone(), rows.fingerprint(&key).expect("every listed row has a fingerprint"))).collect()
    }

    fn fixture_mut(&mut self, id: &str) -> &mut StatBlock {
        self.fixtures.iter_mut().find(|f| f.id == id).expect("fixture")
    }

    fn spell_mut(&mut self, id: &str) -> &mut SpellEffect {
        self.spells.iter_mut().find(|s| s.id == id).expect("spell")
    }

    fn members_at(&self, party_level: u8) -> impl Iterator<Item = &str> {
        let level = self.panel_levels.iter().find(|l| l.party_level == party_level);
        level.into_iter().flat_map(|l| l.single.iter().chain(&l.group)).map(|m| m.id.as_str())
    }

    fn is_member(&self, id: &str) -> bool {
        self.panel_levels.iter().any(|l| self.members_at(l.party_level).any(|m| m == id))
    }

    fn rated(&self) -> impl Iterator<Item = &StatBlock> {
        self.fixtures.iter().filter(|f| f.challenge_rating.is_some())
    }

    fn outsider(&self) -> String {
        self.rated().find(|f| !self.is_member(&f.id)).expect("a rated fixture outside the panel").id.clone()
    }

    fn member(&self) -> String {
        self.rated().find(|f| self.is_member(&f.id)).expect("a rated panel member").id.clone()
    }

    fn curve_key(&self) -> RowKey {
        RowKey::Curve { fixture: self.rated().next().expect("a rated fixture").id.clone(), party_level: 5 }
    }

    fn panel_key(&self) -> RowKey {
        RowKey::Panel { fixture: self.rated().next().expect("a rated fixture").id.clone(), party_level: 5, shape: Shape::Single }
    }

    fn control_key(&self) -> RowKey {
        self.rows().keys().into_iter().find(|k| matches!(k, RowKey::Control { .. })).expect("a control row")
    }

    fn lift_key(&self, spell: &str) -> RowKey {
        self.rows().keys().into_iter().find(|k| matches!(k, RowKey::Lift { spell: s, .. } if s == spell)).expect("a lift row")
    }
}

fn base_fingerprints() -> &'static Fingerprints {
    static PRINTS: OnceLock<Fingerprints> = OnceLock::new();
    PRINTS.get_or_init(|| base().fingerprints())
}

fn changed(before: &Fingerprints, after: &Fingerprints) -> BTreeSet<RowKey> {
    assert_eq!(before.keys().collect::<Vec<_>>(), after.keys().collect::<Vec<_>>(), "an edit must not add or drop rows");
    before.iter().filter(|(key, print)| after[*key] != **print).map(|(key, _)| key.clone()).collect()
}

fn changed_by(world: &World, before: &Fingerprints, edit: impl FnOnce(&mut World)) -> BTreeSet<RowKey> {
    let mut edited = world.clone();
    edit(&mut edited);
    changed(before, &edited.fingerprints())
}

fn of_fixture(key: &RowKey, id: &str) -> bool {
    match key {
        RowKey::Curve { fixture, .. } | RowKey::Panel { fixture, .. } => fixture == id,
        _ => false,
    }
}

fn of_spell(key: &RowKey, id: &str) -> bool {
    matches!(key, RowKey::Lift { spell, .. } if spell == id)
}

fn count(keys: &BTreeSet<RowKey>, kind: &str) -> usize {
    keys.iter().filter(|k| k.kind() == kind).count()
}

#[test]
fn editing_one_fixture_changes_its_curve_and_panel_cells_and_nothing_else() {
    let world = base();
    let id = world.outsider();
    let moved = changed_by(world, base_fingerprints(), |w| w.fixture_mut(&id).name.push('!'));
    assert_eq!(count(&moved, "curve"), 20, "{moved:?}");
    assert_eq!(count(&moved, "panel"), 18, "{moved:?}");
    assert!(moved.iter().all(|k| of_fixture(k, &id)), "{moved:?}");
}

#[test]
fn editing_a_panel_member_also_changes_the_control_runs_and_lift_rows_at_its_levels() {
    let world = base();
    let id = world.member();
    let levels: BTreeSet<u8> = world.panel_levels.iter().filter(|l| world.members_at(l.party_level).any(|m| m == id)).map(|l| l.party_level).collect();
    let moved = changed_by(world, base_fingerprints(), |w| w.fixture_mut(&id).name.push('!'));
    let expected: BTreeSet<RowKey> = base_fingerprints()
        .keys()
        .filter(|key| match key {
            RowKey::Curve { .. } | RowKey::Panel { .. } => of_fixture(key, &id),
            RowKey::Control { member, party_level, .. } => member == &id || levels.contains(party_level),
            RowKey::Lift { party_level, .. } => levels.contains(party_level),
        })
        .cloned()
        .collect();
    assert_eq!(moved, expected);
    assert!(count(&moved, "control") > 0 && count(&moved, "lift") > 0, "the member must reach the spell side");
}

#[test]
fn panel_numbers_that_leave_membership_alone_change_nothing() {
    let moved = changed_by(base(), base_fingerprints(), |w| {
        for level in &mut w.panel_levels {
            for m in level.single.iter_mut().chain(&mut level.group) {
                m.cr += 1.0;
                m.fights += 1;
                m.wins += 1;
                m.deaths += 1;
                m.win_rate = 0.5;
            }
        }
    });
    assert!(moved.is_empty(), "{moved:?}");
}

fn spell(id: &str, effects: Value) -> SpellEffect {
    let mut entry = serde_json::to_value(base().spells.iter().find(|s| s.id == "guiding-bolt").expect("guiding bolt")).expect("serializes");
    entry["id"] = id.into();
    entry["name"] = id.into();
    entry["effects"] = effects;
    entry["scaling"] = json!([]);
    serde_json::from_value(entry).expect("a spell entry")
}

fn bolt() -> Value {
    json!([{"attack": {"damage": [{"dice": "1d6", "magical": true, "type": "radiant"}], "modifier": 0, "range": [60, 60], "target_count": 1}}])
}

/// A whole stat block whose only ability is `actions`, as a summon template.
fn template(actions: Value) -> Value {
    let plain = base().fixtures.iter().find(|f| f.casts().is_empty() && f.reactions.is_empty()).expect("a fixture that casts nothing and has no reaction");
    let mut block = serde_json::to_value(plain).expect("serializes");
    for list in ["traits", "bonus_actions", "legendary_actions"] {
        block[list] = json!([]);
    }
    block["actions"] = actions;
    block
}

fn summoning(inner: &str) -> Value {
    let zap = json!([{"id": "zap", "name": "Zap", "effects": [{"cast": {"spell_id": inner, "slot_level": null, "upcast": false}}]}]);
    json!([{"summon": {"count": 1, "stat_block": template(zap)}}])
}

fn recast(value: &mut Value, from: &str, to: &str) {
    match value {
        Value::Object(map) => {
            if map.get("spell_id").and_then(Value::as_str) == Some(from) {
                map.insert("spell_id".into(), to.into());
            }
            map.values_mut().for_each(|v| recast(v, from, to));
        }
        Value::Array(items) => items.iter_mut().for_each(|v| recast(v, from, to)),
        _ => {}
    }
}

fn caster_copy(id: &str, spell_id: &str) -> StatBlock {
    let mut value = serde_json::to_value(base().fixtures.iter().find(|f| f.id == "adult-green-dragon").expect("a fixture that casts mind-spike")).expect("serializes");
    value["id"] = id.into();
    recast(&mut value, "mind-spike", spell_id);
    let block: StatBlock = serde_json::from_value(value).expect("a stat block");
    assert!(block_casts(&block).contains(spell_id), "the copy must cast {spell_id}");
    block
}

/// The real data plus a fixture that casts `zz-outer`, which summons a creature that casts
/// `zz-inner`, and a spell nothing reaches.
fn synthetic() -> World {
    let mut world = base().clone();
    world.spells.push(spell("zz-inner", bolt()));
    world.spells.push(spell("zz-outer", summoning("zz-inner")));
    world.spells.push(spell("zz-unrelated", bolt()));
    world.fixtures.push(caster_copy("zz-caster", "zz-outer"));
    world
}

fn synthetic_fingerprints() -> &'static Fingerprints {
    static PRINTS: OnceLock<Fingerprints> = OnceLock::new();
    PRINTS.get_or_init(|| synthetic().fingerprints())
}

fn spell_edit(world: &World, before: &Fingerprints, id: &str) -> BTreeSet<RowKey> {
    changed_by(world, before, |w| w.spell_mut(id).name.push('!'))
}

fn expected(before: &Fingerprints, pick: impl Fn(&RowKey) -> bool) -> BTreeSet<RowKey> {
    before.keys().filter(|k| pick(k)).cloned().collect()
}

#[test]
#[ignore = "slow tier: three full fingerprint passes over a synthetic world, about 10 s in debug"]
fn a_spell_edit_changes_its_lift_rows_and_the_cells_whose_closure_holds_it() {
    let (world, before) = (synthetic(), synthetic_fingerprints());
    let caster_cells = |k: &RowKey| of_fixture(k, "zz-caster");

    let inner = spell_edit(&world, before, "zz-inner");
    assert_eq!(inner, expected(before, |k| caster_cells(k) || of_spell(k, "zz-inner") || of_spell(k, "zz-outer")), "the closure follows the summon template");
    assert_eq!((count(&inner, "curve"), count(&inner, "panel")), (20, 18));

    let outer = spell_edit(&world, before, "zz-outer");
    assert_eq!(outer, expected(before, |k| caster_cells(k) || of_spell(k, "zz-outer")), "a spell the summon casts does not hold its caller");

    let unrelated = spell_edit(&world, before, "zz-unrelated");
    assert_eq!(unrelated, expected(before, |k| of_spell(k, "zz-unrelated")));
    assert!(count(&unrelated, "lift") > 0);
}

#[test]
fn adding_a_spell_a_fixture_already_casts_stales_that_fixture() {
    let mut world = base().clone();
    world.fixtures.push(caster_copy("zz-late-caster", "zz-late"));
    let before = world.fingerprints();
    world.spells.push(spell("zz-late", bolt()));
    let after = world.fingerprints();
    let moved: BTreeSet<RowKey> = before.iter().filter(|(key, print)| after[*key] != **print).map(|(key, _)| key.clone()).collect();
    assert_eq!(moved, expected(&before, |k| of_fixture(k, "zz-late-caster")));
    assert_eq!(count(&moved, "curve") + count(&moved, "panel"), 38);
}

fn mentions(value: &impl Serialize, spell: &str) -> bool {
    serde_json::to_string(value).expect("serializes").contains(&format!("\"spell_id\":\"{spell}\""))
}

/// Which rows can cast `spell`, read off the serialized inputs with no walk of the effects.
fn text_oracle(world: &World, spell: &str) -> BTreeSet<RowKey> {
    let book = SpellBook::homebrew_only(&world.spells);
    let fixture_casts: BTreeSet<&str> = world.fixtures.iter().filter(|f| mentions(f, spell)).map(|f| f.id.as_str()).collect();
    let party_casts: BTreeSet<u8> = world.party.iter().filter(|(_, blocks)| mentions(blocks, spell)).map(|(&level, _)| level).collect();
    let mut controls: HashMap<(u8, u8), bool> = HashMap::new();
    let mut control_casts = |level: u8, csl: u8| -> bool {
        *controls.entry((level, csl)).or_insert_with(|| {
            let blocks: Vec<StatBlock> = world.party[&level].iter().map(|m| if spell_panel::is_caster(m) { spell_panel::without_spell_level(m, csl, &book) } else { m.clone() }).collect();
            mentions(&blocks, spell)
        })
    };
    let swapped_casts = |tested: &SpellEffect, level: u8, csl: u8, cast_level: Option<u8>| -> bool {
        let blocks: Vec<StatBlock> = world.party[&level].iter().map(|m| if spell_panel::is_caster(m) { spell_panel::without_spell_level(m, csl, &book) } else { m.clone() }).collect();
        mentions(&swap_party(&Party::from([(level, blocks)]), tested, cast_level), spell)
    };
    let rows = world.rows();
    rows.keys()
        .into_iter()
        .filter(|key| match key {
            RowKey::Curve { fixture, party_level } => fixture_casts.contains(fixture.as_str()) || party_casts.contains(party_level),
            RowKey::Panel { fixture, party_level, .. } => fixture_casts.contains(fixture.as_str()) || control_casts(*party_level, control_spell_level(*party_level)),
            RowKey::Control { member, party_level, control_spell_level: csl, .. } => fixture_casts.contains(member.as_str()) || control_casts(*party_level, *csl),
            RowKey::Lift { spell: tested, party_level, cast_level } => {
                let entry = world.spells.iter().find(|s| &s.id == tested).expect("spell");
                let csl = plan_rows(entry).into_iter().find(|p| p.party_level == *party_level && p.cast_level == *cast_level).expect("plan").control_spell_level;
                tested == spell
                    || world.members_at(*party_level).any(|m| fixture_casts.contains(m))
                    || control_casts(*party_level, csl)
                    || swapped_casts(entry, *party_level, csl, *cast_level)
            }
        })
        .collect()
}

#[test]
#[ignore = "slow tier: a full fingerprint pass and a text oracle for each of four real spells, about 12 s in debug"]
fn editing_a_real_spell_changes_exactly_the_rows_that_can_cast_it() {
    let world = base();
    for id in ["guiding-bolt", "mind-spike", "fireball", "magic-missile"] {
        let moved = spell_edit(world, base_fingerprints(), id);
        let oracle = text_oracle(world, id);
        assert_eq!(moved, oracle, "{id}");
        assert!(count(&moved, "lift") > 0, "{id} must have lift rows");
    }
}

#[test]
fn no_version_reaches_a_fingerprint() {
    for forbidden in ["ENGINE_VERSION", "CARGO_PKG_VERSION", "engine_version", "Fingerprints"] {
        assert!(!SOURCE.contains(forbidden), "row_fingerprint.rs must not read {forbidden}");
    }
    let before = base().rows().fingerprint(&base().curve_key()).expect("fingerprint");
    let again = base().rows().fingerprint(&base().curve_key()).expect("fingerprint");
    assert_eq!(before, again, "the recipe is the only input, so a version bump has nothing to change");
}

fn reversed(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let fields: Vec<String> = map.iter().rev().map(|(k, v)| format!("{}:{}", serde_json::to_string(k).expect("key"), reversed(v))).collect();
            format!("{{{}}}", fields.join(","))
        }
        Value::Array(items) => format!("[{}]", items.iter().map(reversed).collect::<Vec<_>>().join(",")),
        other => other.to_string(),
    }
}

fn reread<T: Serialize + serde::de::DeserializeOwned>(item: &T) -> T {
    let value = serde_json::to_value(item).expect("serializes");
    serde_json::from_str(&reversed(&value)).expect("reads back")
}

#[test]
fn json_key_order_changes_no_fingerprint() {
    let world = synthetic();
    let mut shuffled = world.clone();
    shuffled.fixtures = world.fixtures.iter().map(reread).collect();
    shuffled.spells = world.spells.iter().map(reread).collect();
    shuffled.party = world.party.iter().map(|(&level, blocks)| (level, blocks.iter().map(reread).collect())).collect();
    assert_ne!(reversed(&serde_json::to_value(&world.fixtures[0]).expect("serializes")), serde_json::to_string(&world.fixtures[0]).expect("serializes"), "the reversed text must differ");
    assert_eq!(synthetic_fingerprints(), &shuffled.fingerprints());
}

fn struct_fields(file: &str, source: &str, name: &str) -> BTreeSet<String> {
    let start = source.find(&format!("pub struct {name}")).unwrap_or_else(|| panic!("{file} has no struct {name}"));
    let body = &source[start..];
    let body = &body[..body.find("\n}").expect("struct end")];
    body.lines()
        .filter_map(|line| line.strip_prefix("    pub "))
        .map(|line| format!("{file}::{name}.{}", line.split(':').next().expect("field name")))
        .collect()
}

#[test]
fn every_generation_option_is_in_the_fingerprint_or_on_the_not_an_input_list() {
    let sources: [(&str, &str, &str); 5] = [
        ("baseline", include_str!("../baseline.rs"), "GenerateSpec"),
        ("spell_panel", include_str!("../spell_panel.rs"), "GenerateSpec"),
        ("spell_lift::generate", include_str!("../spell_lift/generate.rs"), "GenerateSpec"),
        ("spell_lift", include_str!("../spell_lift.rs"), "LiftSpec"),
        ("batch", include_str!("../batch.rs"), "BatchSpec"),
    ];
    let mut found = BTreeSet::new();
    for (file, source, name) in sources {
        let fields = struct_fields(file, source, name);
        assert!(!fields.is_empty(), "{file}::{name} has no fields");
        found.extend(fields);
    }
    let listed: Vec<&str> = KNOBS.iter().map(|(name, _)| *name).collect();
    assert_eq!(listed.len(), listed.iter().collect::<BTreeSet<_>>().len(), "a knob is listed twice");
    let listed: BTreeSet<String> = listed.into_iter().map(String::from).collect();
    assert_eq!(found.difference(&listed).collect::<Vec<_>>(), Vec::<&String>::new(), "a generation option is neither in the fingerprint nor on the not-an-input list");
    assert_eq!(listed.difference(&found).collect::<Vec<_>>(), Vec::<&String>::new(), "the list names an option that no longer exists");
    for (name, usage) in KNOBS {
        if let Use::NotAnInput(reason) = usage {
            assert!(reason.len() > 10, "{name} needs a reason");
        }
    }
}

struct Probe {
    part: &'static str,
    edit: fn(&mut World),
    key: fn(&World) -> RowKey,
}

fn first_rated(w: &mut World) -> &mut StatBlock {
    let id = w.curve_key();
    let RowKey::Curve { fixture, .. } = id else { unreachable!() };
    w.fixture_mut(&fixture)
}

fn first_member(w: &mut World) -> &mut crate::spell_panel::Member {
    let level = w.panel_levels.iter_mut().find(|l| !l.single.is_empty()).expect("a level with single members");
    &mut level.single[0]
}

fn member_level_key(w: &World, kind: &str) -> RowKey {
    let level = w.panel_levels.iter().find(|l| !l.single.is_empty()).expect("a level with single members");
    let id = level.single[0].id.clone();
    w.rows()
        .keys()
        .into_iter()
        .find(|k| match k {
            RowKey::Control { party_level, member, .. } => kind == "control" && *party_level == level.party_level && member == &id,
            RowKey::Lift { party_level, .. } => kind == "lift" && *party_level == level.party_level,
            _ => false,
        })
        .expect("a row at the member's level")
}

fn probes() -> Vec<Probe> {
    vec![
        Probe { part: "fixture", edit: |w| first_rated(w).name.push('!'), key: World::curve_key },
        Probe { part: "party", edit: |w| w.party.get_mut(&5).expect("level 5").first_mut().expect("a block").name.push('!'), key: World::curve_key },
        Probe { part: "spells", edit: |w| w.spell_mut("guiding-bolt").name.push('!'), key: |w| w.lift_key("guiding-bolt") },
        Probe { part: "curve_base_seed", edit: |w| w.curve_base_seed += 1, key: World::curve_key },
        Probe { part: "panel_base_seed", edit: |w| w.panel_base_seed += 1, key: World::panel_key },
        Probe { part: "fights", edit: |w| w.curve.fights += 1, key: World::curve_key },
        Probe { part: "fights", edit: |w| w.panel.fights += 1, key: World::panel_key },
        Probe { part: "fights", edit: |w| w.lift.fights += 1, key: World::control_key },
        Probe { part: "fights", edit: |w| w.lift.fights += 1, key: |w| w.lift_key("guiding-bolt") },
        Probe { part: "max_rounds", edit: |w| w.curve.max_rounds += 1, key: World::curve_key },
        Probe { part: "max_rounds", edit: |w| w.panel.max_rounds += 1, key: World::panel_key },
        Probe { part: "max_rounds", edit: |w| w.lift.max_rounds += 1, key: World::control_key },
        Probe { part: "max_rounds", edit: |w| w.lift.max_rounds += 1, key: |w| w.lift_key("guiding-bolt") },
        Probe { part: "lighting", edit: |w| w.curve.lighting = Lighting::Darkness, key: World::curve_key },
        Probe { part: "lighting", edit: |w| w.panel.lighting = Lighting::Darkness, key: World::panel_key },
        Probe { part: "lighting", edit: |w| w.lift.lighting = Lighting::Darkness, key: World::control_key },
        Probe { part: "lighting", edit: |w| w.lift.lighting = Lighting::Darkness, key: |w| w.lift_key("guiding-bolt") },
        Probe { part: "copies", edit: |w| first_member(w).copies += 1, key: |w| member_level_key(w, "control") },
        Probe { part: "panel_members", edit: |w| first_member(w).seed += 1, key: |w| member_level_key(w, "lift") },
    ]
}

#[test]
fn each_input_knob_moves_a_fingerprint_it_belongs_to() {
    let named: BTreeSet<&str> = KNOBS.iter().filter_map(|(_, usage)| if let Use::Input(parts) = usage { Some(parts) } else { None }).flat_map(|parts| parts.iter().copied()).collect();
    let probed: BTreeSet<&str> = probes().iter().map(|p| p.part).collect();
    assert_eq!(named, probed, "every named part needs a probe, and every probe a knob");
    let world = base();
    for probe in probes() {
        let key = (probe.key)(world);
        let before = world.rows().fingerprint(&key).expect("fingerprint");
        let mut edited = world.clone();
        (probe.edit)(&mut edited);
        assert_ne!(before, edited.rows().fingerprint(&key).expect("fingerprint"), "{} did not move {key}", probe.part);
    }
}

#[test]
fn the_rules_epoch_and_the_constants_change_every_fingerprint() {
    let before = base_fingerprints();
    for edit in [|w: &mut World| w.rules_epoch += 1, |w: &mut World| w.constants.heal_threshold += 0.01] {
        let mut edited = base().clone();
        edit(&mut edited);
        let moved = changed(before, &edited.fingerprints());
        assert_eq!(moved.len(), before.len());
    }
}

#[test]
fn every_row_has_its_own_fingerprint() {
    let prints = base_fingerprints();
    assert_eq!(prints.values().collect::<BTreeSet<_>>().len(), prints.len());
    assert_eq!(count(&prints.keys().cloned().collect(), "curve") % 20, 0);
}

#[test]
fn a_key_the_recipe_does_not_hold_is_an_error() {
    let rows = base().rows();
    assert!(rows.fingerprint(&RowKey::Curve { fixture: "no-such-fixture".into(), party_level: 5 }).is_err());
    assert!(rows.fingerprint(&RowKey::Curve { fixture: base().member(), party_level: 99 }).is_err());
    assert!(rows.fingerprint(&RowKey::Lift { spell: "no-such-spell".into(), party_level: 5, cast_level: Some(1) }).is_err());
}

#[test]
fn every_cast_in_the_embedded_data_is_found_by_the_closure() {
    let world = base();
    let check = |what: String, value: Value, found: usize| {
        assert_eq!(value.to_string().matches("\"spell_id\"").count(), found, "{what} holds a spell_id that the typed casts miss");
    };
    for f in &world.fixtures {
        check(format!("fixture {}", f.id), serde_json::to_value(f).expect("serializes"), f.casts().len());
    }
    for s in &world.spells {
        let delayed: usize = s.delayed.iter().map(|d| casts_in(std::slice::from_ref(&d.effect)).len()).sum();
        check(format!("spell {}", s.id), serde_json::to_value(s).expect("serializes"), casts_in(&s.effects).len() + delayed);
    }
    for (level, blocks) in &world.party {
        check(format!("party level {level}"), serde_json::to_value(blocks).expect("serializes"), blocks.iter().map(|b| b.casts().len()).sum());
    }
}

fn bumped(world: &World, feature: Feature) -> World {
    let mut out = world.clone();
    for (f, epoch) in &mut out.rules {
        if *f == feature {
            *epoch += 1;
        }
    }
    out
}

/// What the feature looks like in serialized inputs, read without the walk under test.
fn markers(feature: Feature) -> &'static [&'static str] {
    match feature {
        Feature::Core => &[""],
        Feature::Zones => &["\"zone\":"],
        Feature::Summons => &["\"summon\":"],
        Feature::RepeatSaves => &["\"until_save\":", "\"repeat_damage\":", "\"save_count\":"],
        Feature::RepeatDamage => &["\"repeat_damage\":"],
        Feature::Reactions => &["\"reactions\":[", "\"casting_time\":\"reaction\""],
        Feature::Counterspell => &["\"counter_spell\":", "\"spell_cast\":"],
        Feature::Restrained => &["\"condition\":\"restrained\""],
        Feature::BehaviorTables => &["\"behavior_table\":"],
        Feature::SaveMarks => &["\"from\":\"source\""],
        Feature::Frightened => &["\"condition\":\"frightened\""],
        Feature::KillBands => &["\"dies\"", "\"drop_to_zero\""],
        Feature::Marks => &["\"from\":\"source\""],
        Feature::Grapples => &["\"grapple\":"],
        Feature::SaveAdvantage => &["\"advantage\":\""],
        Feature::Charmed => &["\"condition\":\"charmed\""],
        Feature::CheckModifiers => &["\"ability_checks\":", "\"condition\":\"poisoned\""],
        Feature::GrantedAdvantage => &["attacks_against"],
        Feature::UnheldConditions => &["\"grapple\":", "\"condition\":\""],
        Feature::DeathSaveModifiers => &["\"saving_throws\":{\"ability\":null}"],
        Feature::AttackAdvantage => &["\"target\":\"attack_rolls\""],
        Feature::Control => &["\"target\":\"controlled\""],
    }
}

/// Whether serialized inputs use `feature`. A save mark counts only inside a failure list, a kill
/// only inside a Hit Point band.
fn uses_feature(feature: Feature, inputs: &str) -> bool {
    let within: Vec<&str> = match feature {
        Feature::SaveMarks => lists_under(inputs, "\"on_failure\":["),
        Feature::KillBands => lists_under(inputs, "\"bands\":["),
        // A charm that lands with Incapacitated beside it is not the feature.
        Feature::Charmed => [lists_under(inputs, "\"on_failure\":["), lists_under(inputs, "\"on_hit\":[")].concat().into_iter().filter(|l| !l.contains("\"condition\":\"incapacitated\"")).collect(),
        Feature::GrantedAdvantage => objects_under(inputs, "\"timed_modifier\":{")
            .into_iter()
            .filter(|m| m.contains("\"change\":\"advantage\"") && !m.contains("\"bearer\":\"actor\""))
            .collect(),
        // A die or a flat bonus on every save is not the feature.
        Feature::DeathSaveModifiers => objects_under(inputs, "\"timed_modifier\":{")
            .into_iter()
            .filter(|m| m.contains("advantage\""))
            .collect(),
        Feature::AttackAdvantage => objects_under(inputs, "\"timed_modifier\":{")
            .into_iter()
            .filter(|m| m.contains("\"change\":\"advantage\"") && m.contains("\"target\":\"attack_rolls\""))
            .collect(),
        // One line per block or spell: a block counts only when it casts.
        Feature::UnheldConditions => inputs
            .lines()
            .filter(|l| !l.contains("\"ability_scores\":") || l.contains("\"cast\":"))
            .flat_map(|l| objects_under(l, "\"condition\":{").into_iter().filter(|c| outlasts(c)).chain(l.match_indices("\"grapple\":").map(|(_, m)| m)))
            .collect(),
        _ => vec![inputs],
    };
    within.iter().any(|text| markers(feature).iter().any(|m| text.contains(m)))
}

/// A serialized condition that concentration does not hold and no turn of its bearer's ends.
fn outlasts(condition: &str) -> bool {
    let ended = ["until_end_of_next_turn", "until_end_of_turn", "until_start_of_next_turn", "triggering_attack", "\"duration\":\"concentration\"", "\"concentration\":null", "\"concentration\":true"];
    !ended.iter().any(|d| condition.contains(d))
}

/// Every JSON list that follows `key`, which ends at the list's opening bracket.
fn lists_under<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.match_indices(key).map(|(at, key)| list_at(&text[at + key.len() - 1..])).collect()
}

/// Every JSON object that follows `key`, which ends at the object's opening brace.
fn objects_under<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.match_indices(key)
        .map(|(at, key)| {
            let from = &text[at + key.len() - 1..];
            let mut depth = 0;
            let end = from.find(|c| {
                depth += match c {
                    '{' => 1,
                    '}' => -1,
                    _ => 0,
                };
                depth == 0
            });
            &from[..=end.expect("a closed object")]
        })
        .collect()
}

/// The JSON list `text` starts with, by bracket depth; no serialized string here holds a bracket.
fn list_at(text: &str) -> &str {
    let mut depth = 0;
    let end = text.find(|c| {
        depth += match c {
            '[' => 1,
            ']' => -1,
            _ => 0,
        };
        depth == 0
    });
    &text[..=end.expect("a closed list")]
}

/// The spell ids a serialized input names.
fn named(text: &str) -> impl Iterator<Item = &str> {
    text.split("\"spell_id\":\"").skip(1).map(|rest| &rest[..rest.find('"').expect("a closing quote")])
}

/// The serialized fixture, party and every spell they reach, read with no walk of the effects.
fn curve_inputs(world: &World, spells: &HashMap<&str, String>, fixture: &str, party_level: u8) -> String {
    let block = world.fixtures.iter().find(|f| f.id == fixture).expect("fixture");
    let blocks = std::iter::once(block).chain(&world.party[&party_level]);
    let mut text: String = blocks.map(|b| serde_json::to_string(b).expect("serializes") + "\n").collect();
    let mut seen = BTreeSet::new();
    let mut left: Vec<&str> = named(&text).collect();
    let mut reached = Vec::new();
    while let Some(id) = left.pop() {
        if let Some(entry) = spells.get(id).filter(|_| seen.insert(id)) {
            reached.push(entry.as_str());
            left.extend(named(entry));
        }
    }
    text.push_str(&reached.join("\n"));
    text
}

type Users = BTreeMap<Feature, BTreeSet<RowKey>>;

/// The rows that list each feature, from one pass with every feature at epoch 1. A bump changes
/// only that entry of a row's parts, so it stales exactly these rows.
fn users(world: &World) -> Users {
    let mut live = world.clone();
    let mut out = Users::new();
    for (feature, epoch) in live.rules.iter_mut().filter(|(f, _)| *f != Feature::Core) {
        *epoch = 1;
        out.insert(*feature, BTreeSet::new());
    }
    let rows = live.rows();
    for key in rows.keys() {
        for feature in rows.parts(&key).expect("every listed row has parts").features.into_keys() {
            out.get_mut(&feature).expect("a listed feature").insert(key.clone());
        }
    }
    out
}

fn base_users() -> &'static Users {
    static USERS: OnceLock<Users> = OnceLock::new();
    USERS.get_or_init(|| users(base()))
}

#[test]
fn a_bumped_feature_stales_the_curve_rows_whose_inputs_use_it() {
    let before = base_fingerprints();
    let spells = base().spells.iter().map(|s| (s.id.as_str(), serde_json::to_string(s).expect("serializes"))).collect();
    let curve: Vec<(&RowKey, String)> = before
        .keys()
        .filter_map(|key| match key {
            RowKey::Curve { fixture, party_level } => Some((key, curve_inputs(base(), &spells, fixture, *party_level))),
            _ => None,
        })
        .collect();
    for (&feature, stale) in base_users() {
        for (key, inputs) in &curve {
            let uses = uses_feature(feature, inputs);
            assert_eq!(stale.contains(*key), uses, "{} and {key}", feature.word());
        }
    }
    assert_eq!(changed(before, &bumped(base(), Feature::Zones).fingerprints()), base_users()[&Feature::Zones], "a bump stales the rows that list the feature");
}

/// One ability that uses `feature`, and whether it belongs under `reactions`.
fn ability_using(feature: Feature) -> (AbilityEntry, bool) {
    let effect = match feature {
        Feature::Core => unreachable!("core is in every row"),
        Feature::Zones => json!({"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["end_turn"], "effect": "no_provoke"}}),
        Feature::Summons => json!({"summon": {"count": 1, "stat_block": template(json!([]))}}),
        Feature::RepeatSaves => json!({"condition": {"condition": "paralyzed", "duration": {"until_save": {"ability": "wis", "dc": 15}}}}),
        Feature::RepeatDamage => json!({"saving_throw": {"ability": "wis", "dc": 15, "damage": [], "half_on_success": false, "no_damage_on_success": true,
            "on_failure": [{"condition": {"condition": "paralyzed", "duration": {"until_save": {"ability": "wis"}}, "source_ability": "Test Ability"}}],
            "repeat_damage": [{"dice": "1d8", "type": "psychic"}]}}),
        Feature::Reactions => json!("no_provoke"),
        Feature::Counterspell => json!({"counter_spell": {}}),
        Feature::Restrained => json!({"condition": {"condition": "restrained", "duration": "until_end_of_turn"}}),
        Feature::BehaviorTables => json!({"timed_modifier": {"target": {"behavior_table": {"die": 10, "rows": [{"from": 1, "to": 10, "behavior": "normal"}]}}, "change": "none", "duration": {"rounds": 1}}}),
        Feature::Frightened => json!({"condition": {"condition": "frightened", "duration": "until_end_of_turn"}}),
        Feature::KillBands => json!({"hit_point_bands": {"bands": [{"max": 10, "effects": ["dies"]}]}}),
        Feature::Marks => json!({"timed_modifier": {"target": {"extra_damage": {"dice": "1d8", "type": "necrotic", "from": "source"}}, "change": "none", "duration": {"rounds": 1}}}),
        Feature::Grapples => json!({"grapple": {"escape_dc": 14}}),
        Feature::Charmed => json!({"saving_throw": {"ability": "wis", "dc": 15, "damage": [], "half_on_success": false, "no_damage_on_success": false,
            "on_failure": [{"condition": {"condition": "charmed", "duration": "until_end_of_turn"}}]}}),
        Feature::SaveAdvantage => json!({"saving_throw": {"ability": "wis", "dc": 15, "damage": [], "half_on_success": false, "no_damage_on_success": false,
            "advantage": "fighting"}}),
        Feature::GrantedAdvantage => json!({"timed_modifier": {"target": {"attacks_against": null}, "change": "advantage", "duration": {"rounds": 1}}}),
        Feature::CheckModifiers => json!({"timed_modifier": {"target": {"ability_checks": {"ability": "str"}}, "change": "disadvantage", "duration": {"rounds": 1}}}),
        Feature::DeathSaveModifiers => json!({"timed_modifier": {"target": {"saving_throws": {"ability": null}}, "change": "advantage", "duration": {"rounds": 1}}}),
        Feature::AttackAdvantage => json!({"timed_modifier": {"target": "attack_rolls", "change": "advantage", "duration": {"rounds": 1}}}),
        Feature::Control => json!({"condition": {"condition": "charmed", "duration": "until_end_of_turn", "while": [{"target": "controlled", "change": "none"}]}}),
        // A block counts only when it casts.
        Feature::UnheldConditions => json!({"condition": {"condition": "blinded", "duration": {"rounds": 1}}}),
        Feature::SaveMarks => json!({"saving_throw": {"ability": "wis", "dc": 15, "damage": [], "half_on_success": false, "no_damage_on_success": false,
            "on_failure": [{"timed_modifier": {"target": {"extra_damage": {"dice": "1d8", "type": "necrotic", "from": "source"}}, "change": "none", "duration": {"rounds": 1}}}]}}),
    };
    let cast = (feature == Feature::UnheldConditions).then(|| json!({"cast": {"spell_id": "fire-bolt", "upcast": false}}));
    let effects: Vec<Value> = std::iter::once(effect).chain(cast).collect();
    let entry = serde_json::from_value(json!({"id": "test-ability", "name": "Test Ability", "effects": effects})).expect("an ability parses");
    (entry, feature == Feature::Reactions)
}

/// The rows that fight `id`. A control run lists every panel member but fights only its own.
fn fights(id: &str) -> BTreeSet<RowKey> {
    let levels: BTreeSet<u8> = base().panel_levels.iter().filter(|l| base().members_at(l.party_level).any(|m| m == id)).map(|l| l.party_level).collect();
    expected(base_fingerprints(), |key| match key {
        RowKey::Curve { .. } | RowKey::Panel { .. } => of_fixture(key, id),
        RowKey::Control { member, .. } => member == id,
        RowKey::Lift { party_level, .. } => levels.contains(party_level),
    })
}

#[test]
fn a_fixture_that_gains_a_feature_joins_exactly_the_rows_that_fight_it_to_that_bump() {
    let mut edited = base().clone();
    let mut gained: BTreeMap<Feature, String> = BTreeMap::new();
    for (&feature, was) in base_users() {
        let id = base()
            .rated()
            .map(|f| &f.id)
            .find(|&id| base().is_member(id) && !gained.values().any(|g| g == id) && !fights(id).is_subset(was))
            .expect("a panel member with a row the feature has not reached")
            .clone();
        let (entry, is_reaction) = ability_using(feature);
        let block = edited.fixture_mut(&id);
        if is_reaction { &mut block.reactions } else { &mut block.actions }.push(entry);
        gained.insert(feature, id);
    }
    let now = users(&edited);
    for (feature, id) in &gained {
        let mut want: BTreeSet<RowKey> = base_users()[feature].union(&fights(id)).cloned().collect();
        // A save mark is a mark too.
        if *feature == Feature::Marks {
            want.extend(fights(&gained[&Feature::SaveMarks]));
        }
        // Repeat damage rides on a repeat save.
        if *feature == Feature::RepeatSaves {
            want.extend(fights(&gained[&Feature::RepeatDamage]));
        }
        // A control rides on a charm.
        if *feature == Feature::Charmed {
            want.extend(fights(&gained[&Feature::Control]));
        }
        assert_eq!(now[feature], want, "{}", feature.word());
    }
}

#[test]
fn a_save_trait_counts_for_death_saves_only_on_a_block_that_dies() {
    let mut block = base().rated().next().expect("a fixture").clone();
    let sunlight = json!({"roll_modifier": {"lighting": "sunlight", "disposition": "disadvantage", "target": {"saving_throws": {"ability": null}}}});
    block.traits.push(serde_json::from_value(json!({"id": "test-trait", "name": "Test Trait", "effects": [sunlight]})).expect("a trait parses"));
    block.dying = false;
    assert!(!features::of_block(&block).contains(&Feature::DeathSaveModifiers));
    block.dying = true;
    assert!(features::of_block(&block).contains(&Feature::DeathSaveModifiers));
}

#[test]
fn a_feature_at_epoch_zero_is_in_no_fingerprint() {
    let mut without = base().clone();
    without.rules = Vec::new();
    let mut zeroed = base().clone();
    for (_, epoch) in &mut zeroed.rules {
        *epoch = 0;
    }
    assert_eq!(without.fingerprints(), zeroed.fingerprints());
}

#[test]
fn frightened_is_detected_on_actions_traits_aura_zones_and_spells_however_nested() {
    let feared = || json!({"condition": {"condition": "frightened", "duration": "until_end_of_turn"}});
    let save = json!({"saving_throw": {"ability": "wis", "dc": 15, "damage": [], "half_on_success": false, "no_damage_on_success": false, "on_failure": [feared()]}});
    let aura = json!({"zone": {"area": {"emanation": {"radius": 10}}, "origin": "self_", "on": ["end_turn"], "effect": save.clone()}});
    let entry = |effect: &serde_json::Value| -> AbilityEntry { serde_json::from_value(json!({"id": "dread", "name": "Dread", "effects": [effect]})).expect("an ability parses") };
    let mut blank = base().rated().next().expect("a fixture").clone();
    (blank.traits, blank.actions, blank.bonus_actions, blank.reactions, blank.legendary_actions) = Default::default();
    assert!(!features::of_block(&blank).contains(&Feature::Frightened));
    for effect in [&save, &aura] {
        let mut action = blank.clone();
        action.actions.push(entry(effect));
        let mut trait_ = blank.clone();
        trait_.traits.push(entry(effect));
        for block in [action, trait_] {
            assert!(features::of_block(&block).contains(&Feature::Frightened), "{effect}");
        }
    }
    let spell: SpellEffect = serde_json::from_value(json!({"id": "dread", "name": "Dread", "source": "test", "level": 3, "casting_time": "action", "concentration": false, "effects": [aura]})).expect("a spell parses");
    assert!(features::of_spell(&spell).contains(&Feature::Frightened));
}

#[test]
fn a_charm_held_beside_incapacitated_is_not_the_charmed_feature() {
    let book = SpellBook::srd().expect("srd spells");
    let charmed = |id: &str| features::of_spell(book.get(id).expect("an SRD entry")).contains(&Feature::Charmed);
    assert!(!charmed("hypnotic-pattern"));
    assert!(charmed("irresistible-dance") && charmed("charm-person") && charmed("charm-monster"));
}
