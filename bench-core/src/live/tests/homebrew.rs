use super::*;

fn homebrew(id: &str, casting_time: &str, effects: Value, scaling: Value) -> crate::spell::SpellEffect {
    crate::testing::homebrew_spell(id, 1, casting_time, serde_json::json!({"effects": effects, "scaling": scaling}))
}

fn ember_bolt(casting_time: &str) -> crate::spell::SpellEffect {
    homebrew("ember-bolt", casting_time, serde_json::json!([{"attack": {"modifier": 0, "target_count": 1, "damage": [{"dice": "1d6", "type": "fire"}]}}]), serde_json::json!([]))
}

fn spark_darts() -> crate::spell::SpellEffect {
    let dart = serde_json::json!({"damage": {"dice": "1d4", "modifier": 1, "type": "force", "magical": true}});
    homebrew("spark-darts", "action", serde_json::json!([dart, dart, dart]), serde_json::json!([{"effect_index": 0, "per_slot": {"extra_effects": {"count": 1}}}]))
}

fn cast_entry(id: &str, spell: &str, slot: Option<u8>, upcast: bool) -> crate::stat_block::AbilityEntry {
    serde_json::from_value(serde_json::json!({"id": id, "name": id, "effects": [{"cast": {"spell_id": spell, "slot_level": slot, "upcast": upcast}}]})).unwrap()
}

const CASTER_ENTRANT: usize = 0;
const GOBLIN_ENTRANT: usize = 2;

/// The caster spec with `spells` loaded and `entry` added to one entrant's `section`.
fn homebrew_spec(spells: Vec<crate::spell::SpellEffect>, entrant: usize, section: &str, entry: crate::stat_block::AbilityEntry) -> StartSpec {
    let mut spec = caster_spec();
    let block = &mut spec.entrants[entrant].stat_block;
    match section {
        "traits" => block.traits.push(entry),
        "actions" => block.actions.push(entry),
        "bonus_actions" => block.bonus_actions.push(entry),
        "reactions" => block.reactions.push(entry),
        "legendary_actions" => block.legendary_actions.push(entry),
        other => panic!("no section {other}"),
    }
    spec.homebrew_spells = spells;
    spec
}

fn start_error(spec: StartSpec) -> String {
    start(spec).unwrap_err().to_string()
}

fn give_spellcasting(spec: &mut StartSpec, entrant: usize) {
    spec.entrants[entrant].stat_block.spellcasting =
        Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 12, attack_bonus: 4 });
}

fn set_hp(state: &mut EncounterState, id: &str, value: i64) {
    let set = Command::Override { path: format!("{id}.hp"), value: Some(Value::from(value)), reason: "test".into(), rule: None, standing: false };
    execute(state, set).unwrap();
}

#[test]
fn start_refuses_a_homebrew_cast_whose_section_does_not_match_its_casting_time() {
    let err = start_error(homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "bonus_actions", cast_entry("flare", "ember-bolt", Some(1), false)));
    assert!(err.contains("flare in bonus_actions") && err.contains("casting time is action") && err.contains("move it to actions"), "{err}");
    let err = start_error(homebrew_spec(vec![ember_bolt("bonus_action")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false)));
    assert!(err.contains("flare in actions") && err.contains("casting time is bonus_action"), "{err}");
    let err = start_error(homebrew_spec(vec![ember_bolt("reaction")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false)));
    assert!(err.contains("flare in actions") && err.contains("casting time is reaction") && err.contains("move it to reactions"), "{err}");
}

#[test]
fn start_refuses_a_homebrew_cast_in_traits() {
    let err = start_error(homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "traits", cast_entry("flare", "ember-bolt", Some(1), false)));
    assert!(err.contains("flare in traits") && err.contains("casting time is action"), "{err}");
}

#[test]
fn start_refuses_a_homebrew_cast_in_legendary_actions() {
    let err = start_error(homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "legendary_actions", cast_entry("flare", "ember-bolt", None, false)));
    assert!(err.contains("flare in legendary_actions") && err.contains("casting time is action"), "{err}");
}

#[test]
fn start_refuses_a_long_homebrew_spell() {
    let err = start_error(homebrew_spec(vec![ember_bolt("long")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false)));
    assert!(err.contains("flare in actions") && err.contains("casting time is long"), "{err}");
}

#[test]
fn start_refuses_a_leveled_homebrew_attack_spell_without_a_spellcasting_block_and_allows_a_utility_spell() {
    let err = start_error(homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "actions", cast_entry("flare", "ember-bolt", None, false)));
    assert!(err.contains("flare in actions") && err.contains("no spellcasting block") && err.contains("casting time action"), "{err}");
    let mut spec = homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "actions", cast_entry("flare", "ember-bolt", None, false));
    give_spellcasting(&mut spec, GOBLIN_ENTRANT);
    assert!(start(spec).is_ok());
    assert!(start(homebrew_spec(vec![spark_darts()], GOBLIN_ENTRANT, "actions", cast_entry("darts", "spark-darts", None, false))).is_ok());
}

#[test]
fn start_refuses_a_leveled_homebrew_save_spell_without_a_spellcasting_block() {
    let save = serde_json::json!([{"saving_throw": {
        "ability": "dex", "dc": 0, "half_on_success": true, "no_damage_on_success": false, "damage": [{"dice": "2d6", "type": "fire"}]
    }}]);
    let cinders = homebrew("cinder-fan", "action", save, serde_json::json!([]));
    let err = start_error(homebrew_spec(vec![cinders], GOBLIN_ENTRANT, "actions", cast_entry("fan", "cinder-fan", None, false)));
    assert!(err.contains("fan in actions") && err.contains("no spellcasting block"), "{err}");
}

#[test]
fn start_refuses_a_homebrew_list_that_shadows_an_srd_spell() {
    let mut shadow = ember_bolt("action");
    shadow.id = "shield".into();
    let mut spec = caster_spec();
    spec.homebrew_spells = vec![shadow];
    assert!(start_error(spec).contains("SRD"));
}

#[test]
fn start_warns_on_a_cast_no_loaded_file_supplies() {
    let (_, out) = start(homebrew_spec(vec![], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false))).unwrap();
    assert!(out.warnings.iter().any(|w| w.contains("flare casts ember-bolt") && w.contains("unmodeled_cast")), "{:?}", out.warnings);
    let (_, quiet) = start(caster_spec()).unwrap();
    assert!(quiet.warnings.is_empty(), "{:?}", quiet.warnings);
    assert!(serde_json::to_value(&quiet).unwrap().get("warnings").is_none());
}

fn caster_duel() -> EncounterState {
    let mut spec = homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false));
    give_spellcasting(&mut spec, GOBLIN_ENTRANT);
    spec.entrants[GOBLIN_ENTRANT].stat_block.actions.push(cast_entry("hex-flare", "ember-bolt", None, false));
    let (mut state, out) = start(spec).unwrap();
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    set_hp(&mut state, GOBLIN, 500);
    set_hp(&mut state, STRIKER, 500);
    state
}

fn resolved_homebrew(out: &Outcome) -> bool {
    out.events.iter().any(|e| e.event.kind == "attack") && out.events.iter().all(|e| e.event.kind != "unmodeled_cast")
}

#[test]
fn a_pc_and_a_monster_cast_a_homebrew_spell_and_a_saved_encounter_replays_without_the_file() {
    let mut state = caster_duel();
    assert_eq!(state.homebrew_spells.len(), 1);
    let line = state.log[0].lines.iter().find(|l| l.text.starts_with("SPELL ember-bolt")).expect("spell line");
    assert!(line.text.contains(&ember_bolt("action").fingerprint()), "{}", line.text);
    assert!(line.public_text().is_none());
    turn_of(&mut state, CASTER);
    let pc = execute(&mut state, cast_at(CASTER, "flare", None)).unwrap();
    assert!(resolved_homebrew(&pc), "{:?}", lines(&pc));
    let caster = state.combatants.iter().find(|c| c.id == CASTER).unwrap();
    assert_eq!(caster.resources.get(&format!("{CASTER}:slot:1")), Some(&1));
    turn_of(&mut state, GOBLIN);
    let flare = Command::Action { actor: GOBLIN.into(), action: "hex-flare".into(), targets: vec![STRIKER.into()], slot: None, extra: false, choose: None };
    let monster = execute(&mut state, flare).unwrap();
    assert!(resolved_homebrew(&monster), "{:?}", lines(&monster));
    let saved: EncounterState = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
    assert!(replay(&saved).matches);
}

#[test]
fn the_spell_line_counts_intake_flags_and_says_nothing_without_them() {
    let spell_line = |flags: usize| {
        let mut bolt = ember_bolt("action");
        bolt.intake_flags = vec![crate::stat_block::IntakeFlag { path: "level".into(), note: "inferred".into() }; flags];
        let fingerprint = bolt.fingerprint();
        let (state, _) = start(homebrew_spec(vec![bolt], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false))).unwrap();
        let line = state.log[0].lines.iter().find(|l| l.text.starts_with("SPELL ember-bolt")).expect("spell line");
        assert!(line.public_text().is_none());
        line.text.split_once(&format!("fingerprint {fingerprint}")).expect("fingerprint").1.to_string()
    };
    assert_eq!(spell_line(0), ")");
    assert_eq!(spell_line(1), ", 1 intake flag)");
    assert_eq!(spell_line(2), ", 2 intake flags)");
}

fn clause_duel() -> EncounterState {
    let mut bolt = ember_bolt("action");
    bolt.agent_clauses = vec!["The target smolders.".into()];
    let mut spec = homebrew_spec(vec![bolt], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false));
    give_spellcasting(&mut spec, GOBLIN_ENTRANT);
    spec.entrants[GOBLIN_ENTRANT].stat_block.actions.push(cast_entry("hex-flare", "ember-bolt", None, false));
    let (mut state, _) = start(spec).unwrap();
    set_hp(&mut state, GOBLIN, 500);
    set_hp(&mut state, STRIKER, 500);
    state
}

#[test]
fn the_public_view_hides_a_monsters_cast_clauses_and_shows_a_pcs() {
    let mut state = clause_duel();
    turn_of(&mut state, CASTER);
    let pc = execute(&mut state, cast_at(CASTER, "flare", None)).unwrap();
    assert!(lines(&pc).iter().any(|l| l == &format!("{CASTER} ember-bolt, agent clause: The target smolders.")), "{:?}", lines(&pc));
    turn_of(&mut state, GOBLIN);
    let flare = Command::Action { actor: GOBLIN.into(), action: "hex-flare".into(), targets: vec![STRIKER.into()], slot: None, extra: false, choose: None };
    execute(&mut state, flare).unwrap();
    let private = crate::log::render(&state.log);
    let public = crate::log::render_public(&state.log);
    assert!(private.contains(&format!("{GOBLIN} ember-bolt, agent clause: The target smolders.")), "{private}");
    assert!(!public.contains(&format!("{GOBLIN} ember-bolt, agent clause")), "{public}");
    assert!(public.contains(&format!("{CASTER} ember-bolt, agent clause: The target smolders.")), "{public}");
    assert!(replay(&state).matches);
}

#[test]
fn the_public_view_hides_a_monsters_srd_clauses_and_shows_a_pcs() {
    let entry = cast_entry("hex-missile", "magic-missile", None, false);
    let (mut state, _) = start(homebrew_spec(vec![], GOBLIN_ENTRANT, "actions", entry)).unwrap();
    set_hp(&mut state, GOBLIN, 500);
    set_hp(&mut state, STRIKER, 500);
    turn_of(&mut state, CASTER);
    execute(&mut state, cast_at(CASTER, "magic-missile", None)).unwrap();
    turn_of(&mut state, GOBLIN);
    let hex = Command::Action { actor: GOBLIN.into(), action: "hex-missile".into(), targets: vec![STRIKER.into()], slot: None, extra: false, choose: None };
    execute(&mut state, hex).unwrap();
    let private = crate::log::render(&state.log);
    let public = crate::log::render_public(&state.log);
    let clause = |actor: &str| format!("{actor} magic-missile, agent clause: Each dart hits a visible target");
    assert!(private.contains(&clause(CASTER)) && private.contains(&clause(GOBLIN)), "{private}");
    assert!(public.contains(&clause(CASTER)), "{public}");
    assert!(!public.contains(&format!("{GOBLIN} magic-missile, agent clause")), "{public}");
    assert!(replay(&state).matches);
}

#[test]
fn a_state_saved_before_srd_clause_events_replays_and_only_gains_the_clause_lines() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/pre-srd-clauses.json");
    let state = crate::store::load(&path, crate::store::VersionCheck::Require).expect("an engine 0.1.60 state loads");
    assert_eq!(state.command_history[4].args["action"], "hold-person");
    assert_eq!(state.command_history[5].name, "respond");

    let mut folded = state.initial_snapshot.as_deref().expect("initial snapshot").bare();
    let mut gained = Vec::new();
    let (mut recorded_steps, mut now_steps) = (Vec::new(), Vec::new());
    for (n, (record, entry)) in state.command_history.iter().zip(&state.log[1..]).take(5).enumerate() {
        let cmd: Command = serde_json::from_value(record.args.clone()).unwrap();
        let applied = execute(&mut folded, cmd).unwrap();
        let (clauses, rest): (Vec<&str>, Vec<&str>) =
            applied.events.iter().map(|e| e.line.as_str()).partition(|line| line.contains(", agent clause: "));
        recorded_steps.push((format!("step {n} ({})", record.name), entry.lines.iter().map(|line| line.text.clone()).collect::<Vec<_>>()));
        now_steps.push((format!("step {n} ({})", record.name), rest.iter().map(|line| line.to_string()).collect::<Vec<_>>()));
        gained.extend(clauses.iter().map(|line| line.split(", agent clause: ").next().unwrap().to_string()));
    }
    crate::testing::assert_unmoved("the lines a pre-clause save recorded", &recorded_steps, &now_steps);
    let report = replay(&state);
    assert_eq!(report.first_divergence, Some(5), "{report:?}");
    let cast = |spell: &str| format!("standard-caster-07 {spell}");
    assert_eq!(gained, [cast("magic-missile"), cast("magic-missile")], "hold-person's remaining clause line is emitted by the respond command, past these five");
}

#[test]
fn a_pcs_homebrew_attack_spell_asks_for_dice_under_pc_dice_ask() {
    let mut spec = homebrew_spec(vec![ember_bolt("action")], CASTER_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(1), false));
    spec.settings.pc_dice = PcDice::Ask;
    let (mut state, _) = start(spec).unwrap();
    while let Some(p) = state.pending.clone() {
        execute(&mut state, Command::Respond { values: vec![10; p.remaining as usize], decline: false, take: None }).unwrap();
    }
    set_hp(&mut state, GOBLIN, 500);
    turn_of(&mut state, CASTER);
    let asked = execute(&mut state, cast_at(CASTER, "flare", None)).unwrap();
    let prompt = asked.pending.clone().expect("dice prompt");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str(), prompt.sides), ("dice", CASTER, Some(20)));
    while let Some(p) = state.pending.clone() {
        execute(&mut state, Command::Respond { values: vec![p.sides.unwrap(); p.remaining as usize], decline: false, take: None }).unwrap();
    }
    assert!(replay(&state).matches);
}

#[test]
fn a_monster_slot_is_refused() {
    let mut state = caster_duel();
    turn_of(&mut state, GOBLIN);
    let flare = Command::Action { actor: GOBLIN.into(), action: "hex-flare".into(), targets: vec![STRIKER.into()], slot: Some(1), extra: false, choose: None };
    let err = execute(&mut state, flare).unwrap_err().to_string();
    assert!(err.contains("monster") && err.contains("--slot is for PCs"), "{err}");
}

#[test]
fn a_pc_slot_above_a_homebrew_level_scales_only_on_an_upcast_cast() {
    let darts = |upcast: bool| {
        let (mut state, _) = start(homebrew_spec(vec![spark_darts()], CASTER_ENTRANT, "actions", cast_entry("darts", "spark-darts", Some(1), upcast))).unwrap();
        set_hp(&mut state, GOBLIN, 500);
        turn_of(&mut state, CASTER);
        state
    };
    let mut upcast = darts(true);
    let out = execute(&mut upcast, cast_at(CASTER, "darts", Some(2))).unwrap();
    assert_eq!(out.events.iter().filter(|e| e.event.kind == "damage").count(), 4, "{:?}", lines(&out));
    let caster = upcast.combatants.iter().find(|c| c.id == CASTER).unwrap();
    assert_eq!(caster.resources.get(&format!("{CASTER}:slot:2")), Some(&1));

    let mut flat = darts(false);
    let err = execute(&mut flat, cast_at(CASTER, "darts", Some(2))).unwrap_err().to_string();
    assert!(err.contains("upcast false") && err.contains("--slot 1"), "{err}");
    let out = execute(&mut flat, cast_at(CASTER, "darts", Some(1))).unwrap();
    assert_eq!(out.events.iter().filter(|e| e.event.kind == "damage").count(), 3, "{:?}", lines(&out));
}

#[test]
fn bench_add_holds_a_stat_block_to_the_encounters_homebrew_rules() {
    let mut state = caster_duel();
    let mut late = block("fixtures/goblin-warrior.json");
    late.id = "goblin-hexer".into();
    late.bonus_actions.push(cast_entry("flare", "ember-bolt", None, false));
    let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: None };
    let err = execute(&mut state, add).unwrap_err().to_string();
    assert!(err.contains("flare in bonus_actions"), "{err}");
}

#[test]
fn bench_add_raises_the_aura_of_an_engaged_newcomer_with_its_opponent_in_it() {
    let mut state = caster_duel();
    let mut late = serde_json::to_value(block("fixtures/goblin-warrior.json")).unwrap();
    late["id"] = "stinker".into();
    late["traits"] = serde_json::json!([{"id": "stench", "name": "Stench", "effects": [{"zone": {
        "area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["start_turn"],
        "effect": {"saving_throw": {"ability": "con", "dc": 10, "half_on_success": false, "no_damage_on_success": true, "damage": [], "on_failure": []}},
    }}]}]);
    let late = serde_json::from_value(late).unwrap();
    let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: Some(CASTER.into()) };
    let out = execute(&mut state, add).unwrap();
    let zone = state.zones.iter().find(|z| z.spell_id == "stench").unwrap();
    assert_eq!(zone.members, [CASTER], "{:?}", lines(&out));
}

fn lingering_acid() -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "linger", "name": "Linger", "source": "homebrew", "pasted_source": "Linger.",
        "level": 1, "casting_time": "action", "concentration": false, "effects": [],
        "delayed": [{"delay": "until_end_of_next_turn", "trigger": "always", "effect": {"damage": {"dice": "2d4", "type": "acid"}}}],
    }))
    .unwrap()
}

#[test]
fn a_pcs_delayed_damage_asks_for_player_dice_and_hides_monster_numbers_in_public() {
    let mut spec = homebrew_spec(vec![lingering_acid()], CASTER_ENTRANT, "actions", cast_entry("ooze", "linger", Some(1), false));
    spec.settings.pc_dice = PcDice::Ask;
    let (mut state, _) = start(spec).unwrap();
    let roll_all = |state: &mut EncounterState, mut out: Outcome| {
        while state.pending.is_some() {
            out = execute(state, Command::Respond { values: vec![], decline: true, take: None }).unwrap();
        }
        out
    };
    let opening = execute(&mut state, Command::Override { path: format!("{GOBLIN}.hp"), value: Some(Value::from(500)), reason: "t".into(), rule: None, standing: false }).unwrap();
    roll_all(&mut state, opening);
    while state.active_turn.as_deref() != Some(CASTER) {
        let out = execute(&mut state, Command::end_turn()).unwrap();
        roll_all(&mut state, out);
    }
    execute(&mut state, cast_at(CASTER, "ooze", None)).unwrap();
    while state.active_turn.as_deref() != Some(GOBLIN) {
        let out = execute(&mut state, Command::end_turn()).unwrap();
        roll_all(&mut state, out);
    }
    let asked = execute(&mut state, Command::end_turn()).unwrap();
    let prompt = asked.pending.expect("the delayed damage asks the caster's player");
    assert_eq!((prompt.actor_id.as_str(), prompt.sides, prompt.remaining), (CASTER, Some(4), 2));
    let out = execute(&mut state, Command::Respond { values: vec![3, 4], decline: false, take: None }).unwrap();
    let text = lines(&out);
    assert!(text.iter().any(|l| l.contains("linger from standard-caster-05 takes effect on goblin-warrior")), "{text:?}");
    assert!(text.iter().any(|l| l.contains("goblin-warrior takes 7") && l.contains("(player dice)")), "{text:?}");
    let public = crate::log::render_public(&state.log);
    assert!(public.contains("linger from standard-caster-05 takes effect on goblin-warrior"), "{public}");
    assert!(!public.contains("goblin-warrior takes 7"), "{public}");
    assert!(replay(&state).matches);
}

const UNDECLARED: &str = "a homebrew cast's slot level is above the spell's level with upcast false (spark-darts is level 1, cast with a level 2 slot); set slot_level to 1 or null, or set upcast true on the cast";

fn darts_error(entrant: usize, section: &str, entry: crate::stat_block::AbilityEntry) -> String {
    start_error(homebrew_spec(vec![spark_darts()], entrant, section, entry))
}

#[test]
fn start_refuses_an_undeclared_homebrew_upcast_from_a_monster_and_a_pc_in_any_section() {
    let cast = || cast_entry("darts", "spark-darts", Some(2), false);
    for entrant in [GOBLIN_ENTRANT, CASTER_ENTRANT] {
        for section in ["actions", "traits", "bonus_actions", "reactions", "legendary_actions"] {
            let err = darts_error(entrant, section, cast());
            assert!(err.contains(&format!("darts: {UNDECLARED}")), "{section}: {err}");
        }
    }
}

#[test]
fn start_refuses_an_undeclared_homebrew_upcast_inside_a_multiattack() {
    let cast = serde_json::json!({"spell_id": "spark-darts", "slot_level": 2, "upcast": false});
    let step = serde_json::json!({"action": {"action_id": "spellcasting", "count": 1, "cast": cast}});
    let choice = serde_json::json!({"choice": {"pick": 1, "options": [{"action_id": "spellcasting", "count": 1, "cast": cast}]}});
    for step in [step, choice] {
        let entry = serde_json::from_value(serde_json::json!({"id": "multiattack", "name": "Multiattack", "effects": [{"multiattack": {"steps": [step]}}]})).unwrap();
        let err = darts_error(GOBLIN_ENTRANT, "actions", entry);
        assert!(err.contains(&format!("multiattack: {UNDECLARED}")), "{err}");
    }
}

#[test]
fn start_refuses_an_undeclared_upcast_of_a_homebrew_spell_with_nothing_to_scale() {
    let mut spec = homebrew_spec(vec![ember_bolt("action")], GOBLIN_ENTRANT, "actions", cast_entry("flare", "ember-bolt", Some(2), false));
    give_spellcasting(&mut spec, GOBLIN_ENTRANT);
    let err = start_error(spec);
    assert!(err.contains("flare: a homebrew cast's slot level is above"), "{err}");
}

#[test]
fn a_homebrew_cantrip_cast_with_a_slot_gets_the_cantrip_refusal() {
    let mut darts = spark_darts();
    darts.level = 0;
    let err = start_error(homebrew_spec(vec![darts], GOBLIN_ENTRANT, "actions", cast_entry("darts", "spark-darts", Some(2), false)));
    assert!(err.contains("a cantrip's cast names a slot level"), "{err}");
}

#[test]
fn start_allows_a_declared_homebrew_upcast_and_an_undeclared_srd_one() {
    let (declared, outcome) = start(homebrew_spec(vec![spark_darts()], GOBLIN_ENTRANT, "actions", cast_entry("darts", "spark-darts", Some(2), true))).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert_eq!(declared.homebrew_spells.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["spark-darts"]);
    let (srd, outcome) = start(homebrew_spec(vec![], CASTER_ENTRANT, "actions", cast_entry("bolt", "guiding-bolt", Some(2), false))).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(srd.homebrew_spells.is_empty());
}

#[test]
fn bench_add_refuses_an_undeclared_homebrew_upcast() {
    let mut state = caster_duel();
    let mut late = block("fixtures/goblin-warrior.json");
    late.id = "goblin-hexer".into();
    late.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 12, attack_bonus: 4 });
    late.actions.push(cast_entry("flare", "ember-bolt", Some(2), false));
    let add = Command::Add { stat_block: Box::new(late), side: "monsters".into(), band: None, engaged_with: None };
    let err = execute(&mut state, add).unwrap_err().to_string();
    assert!(err.contains("flare: a homebrew cast's slot level is above"), "{err}");
}
