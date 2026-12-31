//! Shared test support: reference data, fixtures, spec builders, panels, scratch folders and encounter states.
//!
//! Compiled for unit tests and, with the `testing` feature, for integration tests.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::batch::{self, BatchSpec, Party};
use crate::effect::Lighting;
use crate::embedded;
use crate::encounter::{
    ActionEconomy, Combatant, EncounterState, EndState, Side, StatBlockSnapshot,
};
use crate::rng::RngState;
use crate::spell::SpellEffect;
use crate::spell_lift::LiftSpec;
use crate::spell_panel::{self, Member, Shape, SpellPanel};
use crate::stat_block::{AbilityScores, ArmorClass, DeathSaves, HitPoints, Senses, Size, SpeedValue, StatBlock};

/// Reads the reference data from the checked-in `data/` folder. Every helper below calls it first.
pub fn data() {
    embedded::install_from_disk();
}

pub fn fixture(id: &str) -> StatBlock {
    data();
    serde_json::from_str(embedded::fixture_json(id).unwrap_or_else(|| panic!("no fixture {id}"))).unwrap()
}

pub fn standard_party() -> Party {
    data();
    batch::standard_party().unwrap()
}

/// A one-copy batch of `monster` against the standard party: master seed 42, no assumptions.
pub fn batch_spec(monster: StatBlock, levels: Vec<u8>, fights: u32) -> BatchSpec {
    BatchSpec {
        monster,
        monster_copies: 1,
        party_name: "standard".into(),
        party: standard_party(),
        levels,
        fights,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        master_seed: 42,
        assumptions: vec![],
        lighting: Lighting::Unspecified,
        baseline: None,
        invocation: None,
        homebrew_spells: vec![],
        pre_cast: None,
    }
}

/// A one-thread lift of `spell_id` over `panel`: no assumptions, no baseline, no skipped levels.
pub fn lift_spec<'a>(spell_id: &str, party: &'a Party, panel: &'a SpellPanel, fights: u32) -> LiftSpec<'a> {
    LiftSpec {
        spell_id: spell_id.into(),
        homebrew: vec![],
        party_name: "standard".into(),
        party,
        panel,
        fights,
        max_rounds: batch::DEFAULT_MAX_ROUNDS,
        assumptions: vec![],
        lighting: Lighting::Unspecified,
        threads: 1,
        invocation: None,
        baseline: None,
        skip_levels: vec![],
    }
}

/// The committed spell panel. Its members change when the panel is regenerated, so name a member with `panel_with`.
pub fn committed_panel() -> SpellPanel {
    data();
    spell_panel::embedded().expect("data/baseline/spell-panel.json is committed").expect("the panel parses")
}

/// The committed panel with every level's members replaced by the named fixtures, so a regen never changes what a test fights.
pub fn panel_with(singles: &[&str], groups: &[&str]) -> SpellPanel {
    let mut panel = committed_panel();
    let base_seed = panel.base_seed;
    let member = |id: &str, shape: Shape| Member {
        id: id.into(),
        cr: fixture(id).challenge_rating.unwrap_or(0.0),
        copies: shape.copies(),
        seed: spell_panel::member_seed(base_seed, id, shape),
        spellcaster: false,
        fights: panel.fights,
        wins: panel.fights / 2,
        deaths: 0,
        win_rate: 0.5,
    };
    for level in &mut panel.levels {
        level.single = singles.iter().map(|id| member(id, Shape::Single)).collect();
        level.group = groups.iter().map(|id| member(id, Shape::Group)).collect();
    }
    panel
}

/// The member of `panel` named `id` at `party_level` in `shape`.
pub fn member<'a>(panel: &'a SpellPanel, party_level: u8, shape: Shape, id: &str) -> &'a Member {
    let level = panel.level(party_level).unwrap_or_else(|| panic!("no panel level {party_level}"));
    let members = if shape == Shape::Single { &level.single } else { &level.group };
    members.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no {id} in the panel at level {party_level}"))
}

/// A scratch folder under the system temp dir, removed when it drops.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new(name: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("bench-test-{}-{n}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, contents).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A homebrew spell with an area save for its default effect. `extra` overrides or adds top-level fields.
pub fn homebrew_spell(id: &str, level: u8, casting_time: &str, extra: serde_json::Value) -> SpellEffect {
    let mut entry = serde_json::json!({
        "id": id, "name": id, "source": "homebrew", "pasted_source": format!("{id}, as pasted"), "level": level,
        "casting_time": casting_time, "concentration": false,
        "effects": [{"saving_throw": {"ability": "dex", "damage": [{"dice": "2d6", "magical": true, "type": "fire"}], "dc": 0, "half_on_success": true, "no_damage_on_success": false}}],
    });
    for (k, v) in extra.as_object().unwrap() {
        entry[k] = v.clone();
    }
    SpellEffect::parse(entry).unwrap()
}

/// A `summon` effect of one plain creature, with `count` and its Hit Points left to the test.
pub fn drake_summon(count: serde_json::Value, hit_points: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"summon": {"count": count, "stat_block": {
        "id": "drake", "name": "Drake", "source": "homebrew", "schema_version": "1", "size": "medium",
        "type": "dragon", "alignment": "neutral", "armor_class": [{"value": 12}],
        "hit_points": {"average": hit_points, "dice": "1d8"},
        "speeds": {"walk": {"feet": 30, "hover": false}}, "ability_scores": {"strength": 10, "dexterity": 10, "constitution": 10, "intelligence": 10, "wisdom": 10, "charisma": 10},
        "initiative": 0, "proficiency_bonus": 2, "senses": {"passive_perception": 10}
    }}})
}

/// `drake_summon` with a Bite and the given `command`, for tests where the creature must act.
pub fn biting_drake(command: &str) -> serde_json::Value {
    let mut summon = drake_summon(serde_json::json!(1), serde_json::json!(10));
    summon["summon"]["command"] = serde_json::json!(command);
    summon["summon"]["stat_block"]["actions"] = serde_json::json!([{"id": "bite", "name": "Bite", "kind": "modeled", "effects": [
        {"attack": {"damage": [{"dice": "1d6", "modifier": 5, "type": "piercing"}], "modifier": 15, "reach": 5, "target_count": 1}}
    ]}]);
    summon
}

pub fn hp(state: &EncounterState, id: &str) -> i32 {
    state.combatants.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no combatant {id}")).hp
}

/// A caster (`mage`, an ally) against `foes` (id, name; 500 hp, enemies), then any `more_allies` (each its own stat block id and combatant id, 500 hp).
pub fn arena(mut caster: StatBlock, caster_hp: i32, foes: &[(&str, &str)], more_allies: Vec<StatBlock>) -> EncounterState {
    caster.id = "mage".into();
    let mut blocks = vec![caster];
    let mut combatants = vec![test_combatant("mage", "mage", caster_hp, "ally")];
    for (id, name) in foes {
        blocks.push(test_stat_block(id, name, 500, 1));
        combatants.push(test_combatant(id, id, 500, "enemy"));
    }
    for ally in more_allies {
        combatants.push(test_combatant(&ally.id, &ally.id, 500, "ally"));
        blocks.push(ally);
    }
    test_encounter(blocks, combatants)
}

pub fn test_stat_block(id: &str, name: &str, hp: i32, ac: i32) -> StatBlock {
    StatBlock {
        id: id.into(),
        name: name.into(),
        source: "test".into(),
        schema_version: "1".into(),
        size: Size::Medium,
        size_choice: vec![],
        creature_type: "humanoid".into(),
        alignment: "neutral".into(),
        armor_class: vec![ArmorClass { value: ac, source: None }],
        hit_points: HitPoints { average: hp, dice: format!("{hp}d8") },
        speeds: {
            let mut m = crate::FastMap::default();
            m.insert("walk".into(), SpeedValue { feet: 30, hover: false });
            m
        },
        ability_scores: AbilityScores {
            strength: 10,
            dexterity: 10,
            constitution: 10,
            intelligence: 10,
            wisdom: 10,
            charisma: 10,
        },
        saving_throws: Default::default(),
        skills: HashMap::new(),
        initiative: 0,
        proficiency_bonus: 2,
        damage_vulnerabilities: vec![],
        damage_resistances: vec![],
        damage_immunities: vec![],
        condition_immunities: vec![],
        senses: Senses { passive_perception: 10, ..Default::default() },
        languages: vec![],
        challenge_rating: None,
        xp: None,
        lair_xp: None,
        traits: vec![],
        actions: vec![],
        bonus_actions: vec![],
        reactions: vec![],
        legendary_actions: vec![],
        legendary_uses_per_round: 0,
        class: None,
        level: None,
        spell_slots: None,
        dying: false,
        death_saves: DeathSaves::default(),
        gear: vec![],
        spellcasting: None,
        notes: vec![],
        pasted_source: None,
        intake_flags: vec![],
    }
}

pub fn test_encounter(
    stat_blocks: Vec<StatBlock>,
    combatants: Vec<Combatant>,
) -> EncounterState {
    let stat_block_snapshots: Vec<StatBlockSnapshot> = stat_blocks
        .into_iter()
        .map(|s| StatBlockSnapshot::from_stat_block(s.id.clone(), s))
        .collect();
    let mut state = EncounterState {
        turn_behavior: None,
        id: "test-enc".into(),
        engine_version: "0.1.0".into(),
        origin_directory: "/tmp".into(),
        stat_blocks: stat_block_snapshots,
        sides: vec![
            Side { id: "ally".into(), name: "Allies".into() },
            Side { id: "enemy".into(), name: "Enemies".into() },
        ],
        combatants,
        round: 1,
        initiative_order: vec![],
        active_turn: None,
        active_effects: vec![],
        active_modifiers: vec![],
        standing_assumptions: vec![],
        pending_delayed: vec![],
        zones: vec![],
        zone_fired: vec![],
        aura_immunities: vec![],
        repeat_damage: vec![],
        save_tallies: vec![],
        homebrew_spells: vec![],
        command_history: vec![],
        pending: None,
        rng: RngState::new(1),
        initiative_rolls: HashMap::new(),
        settings: Default::default(),
        ended: None,
        initial_snapshot: None,
        log: vec![],
        tamper_hash: String::new(),
        player_dice: Default::default(),
        reactions: Default::default(),
        rolled: vec![],
    by_spell: false,
    magic: Default::default(),
    source_spell: None,
        spell_marked: vec![],
        resolving: None,
        choice: None,
        unseen_at_start: Vec::new(),
    };
    state.initiative_order = state.combatants.iter().map(|c| c.id.clone()).collect();
    state.active_turn = state.initiative_order.first().cloned();
    state.update_tamper_hash();
    state
}

pub fn test_combatant(id: &str, stat_block_id: &str, hp: i32, side: &str) -> Combatant {
    Combatant {
        id: id.into(),
        stat_block_id: stat_block_id.into(),
        name: id.into(),
        side_id: side.into(),
        hp,
        temp_hp: 0,
        max_hp: hp,
        conditions: vec![],
        concentration: None,
        resources: Default::default(),
        action_economy: ActionEconomy::default(),
        engagement: vec![],
        ranges: Default::default(),
        end_state: EndState::Active,
        death_saves: DeathSaves::default(),
        summon: None,
        repeat: None,
    }
}

// engine tests

/// Ability id `cast_effect` installs on the actor.
pub const PROBE_ACTION: &str = "probe-effect";

/// Run `effect` through `engine::step_events` as an action `actor` takes on `targets`: a one-effect action is put on the actor's stat block, the actor takes the turn and its action is marked unspent, so one test can cast several effects in a row. The probe action and the previous active turn are put back afterwards. The stream continues from `state.rng`; set `state.rng` first for a fixed seed. A test of a turn or economy refusal calls `engine::step_events` itself.
pub fn cast_effect(
    state: &mut EncounterState,
    actor: &str,
    effect: crate::effect::Effect,
    targets: &[&str],
) -> Result<Vec<crate::engine::EngineEvent>, crate::engine::EngineError> {
    let block_id = state.combatants.iter().find(|c| c.id == actor).unwrap_or_else(|| panic!("no combatant {actor}")).stat_block_id.clone();
    let snapshot = state.stat_blocks.iter_mut().find(|s| s.id == block_id).unwrap_or_else(|| panic!("no stat block {block_id}"));
    snapshot.stat_block.actions.retain(|a| a.id != PROBE_ACTION);
    snapshot.stat_block.actions.push(crate::stat_block::AbilityEntry { magical_effect: false, repeats_spell: false, must_see: None,
        id: PROBE_ACTION.into(),
        name: PROBE_ACTION.into(),
        desc: None,
        kind: Default::default(),
        effects: vec![effect],
        agent_clauses: vec![],
        default_resolution: None,
        usage: None,
        trigger: None,
    });
    let turn = state.active_turn.replace(actor.into());
    state.combatants.iter_mut().find(|c| c.id == actor).unwrap().action_economy.action_used = false;
    let result = crate::engine::step_events(state, crate::engine::StepRequest::Action {
        actor_id: actor.into(),
        action_id: PROBE_ACTION.into(),
        target_ids: targets.iter().map(|t| t.to_string()).collect(),
        slot_level: None,
        extra: false,
        choice: None,
    });
    state.active_turn = turn;
    if let Some(snapshot) = state.stat_blocks.iter_mut().find(|s| s.id == block_id) {
        snapshot.stat_block.actions.retain(|a| a.id != PROBE_ACTION);
    }
    result
}

/// `actor` moves through `engine::step_events`.
pub fn move_step(
    state: &mut EncounterState,
    actor: &str,
    target: Option<&str>,
    band: crate::encounter::RangeBand,
    feet: u32,
    opportunity: &[crate::engine::OpportunityAttack],
    declined: &[String],
) -> Result<Vec<crate::engine::EngineEvent>, crate::engine::EngineError> {
    crate::engine::step_events(state, crate::engine::StepRequest::Move {
        actor_id: actor.into(),
        target_id: target.map(str::to_string),
        band,
        feet,
        opportunity: opportunity.to_vec(),
        declined: declined.to_vec(),
    })
}

/// The position of combatant `id` in `state.combatants`.
pub fn combatant_index(state: &EncounterState, id: &str) -> usize {
    state.combatants.iter().position(|c| c.id == id).unwrap_or_else(|| panic!("no combatant {id}"))
}

/// The active combatant ends its turn through `engine::step_events`, with no legendary actions.
pub fn end_turn_step(state: &mut EncounterState) -> Result<Vec<crate::engine::EngineEvent>, crate::engine::EngineError> {
    crate::engine::step_events(state, crate::engine::StepRequest::EndTurn { legendary: vec![] })
}

/// The stat block of combatant `id`, the test-side twin of the engine's lookup.
pub fn block_of<'a>(state: &'a EncounterState, id: &str) -> &'a StatBlock {
    let block_id = &state.combatants[combatant_index(state, id)].stat_block_id;
    &state.stat_blocks.iter().find(|s| &s.id == block_id).unwrap_or_else(|| panic!("no stat block {block_id}")).stat_block
}

/// `id` ends its turn through `engine::step_events`, so its end-of-turn rules run and the next creature starts its turn.
pub fn end_turn_of(state: &mut EncounterState, id: &str) -> Result<Vec<crate::engine::EngineEvent>, crate::engine::EngineError> {
    state.active_turn = Some(id.into());
    end_turn_step(state)
}

/// `id` starts its turn through `engine::step_events`: the creature before it in initiative ends its turn. A lone creature ends its own.
pub fn start_turn_of(state: &mut EncounterState, id: &str) -> Result<Vec<crate::engine::EngineEvent>, crate::engine::EngineError> {
    let order = &state.initiative_order;
    let at = order.iter().position(|c| c == id).unwrap_or_else(|| panic!("{id} is not in the initiative order"));
    let before = order[(at + order.len() - 1) % order.len()].clone();
    end_turn_of(state, &before)
}

/// `source` deals `amount` flat force damage to `target` through `cast_effect`.
pub fn strike(state: &mut EncounterState, source: &str, target: &str, amount: i32) -> Result<Vec<crate::engine::EngineEvent>, crate::engine::EngineError> {
    let effect = serde_json::from_value(serde_json::json!({"damage": {"dice": "1d1", "modifier": amount - 1, "type": "force"}})).expect("a damage effect");
    cast_effect(state, source, effect, &[target])
}

/// `a` and `b` stand engaged: each holds the other in `ranges` at `Engaged` and in `engagement`.
pub fn engage(state: &mut EncounterState, a: &str, b: &str) {
    for (me, other) in [(a, b), (b, a)] {
        let i = combatant_index(state, me);
        state.combatants[i].ranges.insert(other.into(), crate::encounter::RangeBand::Engaged);
        if !state.combatants[i].engagement.iter().any(|e| e == other) {
            state.combatants[i].engagement.push(other.into());
        }
    }
}

/// Rows of a recorded result that `now` no longer matches, one line each, or none when every row holds.
/// A row is a (label, value) pair; a label in only one side counts as moved.
pub fn moved_rows<K: std::fmt::Display + PartialEq, V: std::fmt::Debug>(recorded: &[(K, V)], now: &[(K, V)], same: impl Fn(&V, &V) -> bool) -> Vec<String> {
    let mut moved = Vec::new();
    for (key, was) in recorded {
        match now.iter().find(|(k, _)| k == key) {
            None => moved.push(format!("{key}: recorded {was:?}, no longer produced")),
            Some((_, is)) if !same(was, is) => moved.push(format!("{key}: recorded {was:?}, now {is:?}")),
            Some(_) => {}
        }
    }
    moved.extend(now.iter().filter(|(k, _)| !recorded.iter().any(|(r, _)| r == k)).map(|(k, is)| format!("{k}: not recorded, now {is:?}")));
    moved
}

/// Panics naming every row of `now` that differs from `recorded`, so a rule change shows what moved instead of one opaque mismatch.
pub fn assert_unmoved<K: std::fmt::Display + PartialEq, V: std::fmt::Debug + PartialEq>(what: &str, recorded: &[(K, V)], now: &[(K, V)]) {
    assert_unmoved_by(what, recorded, now, |a, b| a == b);
}

/// `assert_unmoved` with the row comparison supplied, for rows whose recorded value is a range or a tolerance.
pub fn assert_unmoved_by<K: std::fmt::Display + PartialEq, V: std::fmt::Debug>(what: &str, recorded: &[(K, V)], now: &[(K, V)], same: impl Fn(&V, &V) -> bool) {
    let moved = moved_rows(recorded, now, same);
    assert!(moved.is_empty(), "{what}: {} rows moved ({} recorded)\n  {}", moved.len(), recorded.len(), moved.join("\n  "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_rows_name_changed_missing_and_new_rows() {
        let recorded = [("a", 1), ("b", 2), ("c", 3)];
        let now = [("a", 1), ("b", 5), ("d", 4)];
        assert_eq!(
            moved_rows(&recorded, &now, |x, y| x == y),
            ["b: recorded 2, now 5", "c: recorded 3, no longer produced", "d: not recorded, now 4"]
        );
        assert!(moved_rows(&recorded, &recorded, |x, y| x == y).is_empty());
    }

    #[test]
    #[should_panic(expected = "1 rows moved (2 recorded)")]
    fn assert_unmoved_counts_the_moved_rows() {
        assert_unmoved("table", &[("a", 1), ("b", 2)], &[("a", 1), ("b", 3)]);
    }
}
