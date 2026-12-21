use super::*;
use crate::stat_block::Condition;

const CASTER_ENTRANT: usize = 0;
const GOBLIN_ENTRANT: usize = 2;

fn entry(id: &str, effects: Value) -> crate::stat_block::AbilityEntry {
    serde_json::from_value(serde_json::json!({"id": id, "name": id, "kind": "modeled", "effects": effects})).unwrap()
}

fn blindness() -> Value {
    serde_json::json!({"cast": {"spell_id": "blindness-deafness", "slot_level": 2, "upcast": false}})
}

/// The caster spec with `entries` added to `section` of one entrant, who always out-rolls its save DC.
fn spec_with(entrant: usize, section: &str, entries: Vec<crate::stat_block::AbilityEntry>) -> StartSpec {
    let mut spec = caster_spec();
    let block = &mut spec.entrants[entrant].stat_block;
    block.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 40, attack_bonus: 4 });
    match section {
        "actions" => block.actions.extend(entries),
        "reactions" => block.reactions.extend(entries),
        "legendary_actions" => block.legendary_actions.extend(entries),
        other => panic!("no section {other}"),
    }
    spec
}

fn chooses(actor: &str, target: &str, choose: Option<&str>) -> Command {
    Command::Action { actor: actor.into(), action: "blind".into(), targets: vec![target.into()], slot: None, extra: false, choose: choose.map(str::to_string) }
}

fn has(state: &EncounterState, id: &str, condition: Condition) -> bool {
    state.combatants.iter().find(|c| c.id == id).unwrap().conditions.iter().any(|c| c.condition == condition)
}

fn blind_caster() -> EncounterState {
    let (mut state, _) = start(spec_with(CASTER_ENTRANT, "actions", vec![entry("blind", serde_json::json!([blindness()]))])).unwrap();
    turn_of(&mut state, CASTER);
    state
}

#[test]
fn a_cast_applies_the_chosen_option_and_logs_it() {
    let mut state = blind_caster();
    let outcome = execute(&mut state, chooses(CASTER, GOBLIN, Some("deafened"))).unwrap();
    assert!(has(&state, GOBLIN, Condition::Deafened) && !has(&state, GOBLIN, Condition::Blinded));
    assert!(lines(&outcome).iter().any(|l| l.contains("chooses deafened")), "{:?}", lines(&outcome));
}

#[test]
fn a_missing_unknown_or_needless_choice_is_refused() {
    let mut state = blind_caster();
    let before = serde_json::to_value(&state).unwrap();
    let missing = execute(&mut state, chooses(CASTER, GOBLIN, None)).unwrap_err().to_string();
    assert!(missing.contains("needs a choice, one of: blinded, deafened"), "{missing}");
    let unknown = execute(&mut state, chooses(CASTER, GOBLIN, Some("mute"))).unwrap_err().to_string();
    assert!(unknown.contains("no option mute"), "{unknown}");
    let mut needless = cast_at(CASTER, "fire-bolt", None);
    if let Command::Action { choose, .. } = &mut needless {
        *choose = Some("blinded".into());
    }
    let needless = execute(&mut state, needless).unwrap_err().to_string();
    assert!(needless.contains("has no choice to make"), "{needless}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
}

#[test]
fn a_prompt_in_the_middle_of_a_cast_keeps_the_choice() {
    let mut spec = spec_with(GOBLIN_ENTRANT, "actions", vec![entry("blind", serde_json::json!([blindness()]))]);
    spec.settings.pc_dice = PcDice::Ask;
    let (mut state, _) = start(spec).unwrap();
    loop {
        while state.pending.is_some() {
            execute(&mut state, decline()).unwrap();
        }
        if state.active_turn.as_deref() == Some(GOBLIN) {
            break;
        }
        execute(&mut state, Command::end_turn()).unwrap();
    }
    execute(&mut state, chooses(GOBLIN, STRIKER, Some("deafened"))).unwrap();
    assert!(state.pending.is_some(), "the PC's save is asked for");
    while state.pending.is_some() {
        execute(&mut state, decline()).unwrap();
    }
    assert!(has(&state, STRIKER, Condition::Deafened) && !has(&state, STRIKER, Condition::Blinded));
}

#[test]
fn a_saved_cast_from_before_the_choice_refolds_as_the_first_option() {
    let mut state = blind_caster();
    execute(&mut state, chooses(CASTER, GOBLIN, Some("blinded"))).unwrap();
    for record in &mut state.command_history {
        record.args.as_object_mut().unwrap().remove("choose");
    }
    execute(&mut state, Command::end_turn()).unwrap();
    execute(&mut state, Command::Undo).unwrap();
    assert!(has(&state, GOBLIN, Condition::Blinded));
}

#[test]
fn a_start_refuses_every_use_that_has_no_way_to_name_a_choice() {
    let refused = |spec: StartSpec| start(spec).unwrap_err().to_string();
    let cast = || entry("blind", serde_json::json!([blindness()]));
    let err = refused(spec_with(GOBLIN_ENTRANT, "reactions", vec![cast()]));
    assert!(err.contains("blind in reactions reaches a choose_one"), "{err}");
    let err = refused(spec_with(GOBLIN_ENTRANT, "legendary_actions", vec![cast()]));
    assert!(err.contains("blind in legendary_actions reaches a choose_one"), "{err}");
    let bite = entry("bite", serde_json::json!([{"attack": {"modifier": 4, "reach": 5, "target_count": 1,
        "damage": [{"dice": "1d4", "type": "piercing"}], "on_hit": [blindness()]}}]));
    let err = refused(spec_with(GOBLIN_ENTRANT, "actions", vec![bite]));
    assert!(err.contains("attack's on_hit"), "{err}");
    let multi = entry("frenzy", serde_json::json!([{"multiattack": {"steps": [{"action": {"action_id": "blind", "count": 2}}]}}]));
    let err = refused(spec_with(GOBLIN_ENTRANT, "actions", vec![cast(), multi]));
    assert!(err.contains("frenzy in actions reaches more than one choose_one"), "{err}");
}

#[test]
fn a_reaction_spell_may_not_hold_a_choice() {
    let option = |id: &str| serde_json::json!({"id": id, "effects": [{"condition": {"condition": id, "duration": {"rounds": 1}}}]});
    let err = crate::spell::SpellEffect::parse(serde_json::json!({
        "id": "hush", "name": "Hush", "source": "homebrew", "pasted_source": "pasted", "level": 1,
        "casting_time": "reaction", "concentration": false,
        "effects": [{"choose_one": {"options": [option("blinded"), option("deafened")]}}],
    }))
    .unwrap_err();
    assert!(err.contains("a reaction spell can't hold a choose_one"), "{err}");
}
