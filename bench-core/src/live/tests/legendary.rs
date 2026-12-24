use super::*;
use crate::digest;

/// The goblin gets a legendary Kick and the striker a legendary Volley, one use each.
fn legendary_spec(pc_dice: PcDice) -> StartSpec {
    let mut spec = spec(pc_dice);
    for (entrant, from, id) in [(0, "shortsword", "volley"), (1, "scimitar", "kick")] {
        let block = &mut spec.entrants[entrant].stat_block;
        let mut action = block.actions.iter().find(|a| a.id == from).unwrap().clone();
        action.id = id.into();
        action.name = id.into();
        block.legendary_actions.push(action);
        block.legendary_uses_per_round = 1;
    }
    spec
}

fn until_turn(state: &mut EncounterState, id: &str) {
    while state.active_turn.as_deref() != Some(id) {
        execute(state, Command::end_turn()).unwrap();
    }
}

fn legendary(holder: &str, action: &str, target: &str) -> Command {
    Command::EndTurn {
        legendary: vec![LegendaryUse { holder_id: holder.into(), action_id: action.into(), target_ids: vec![target.into()] }],
    }
}

#[test]
fn end_turn_takes_legendary_actions_between_the_turns_and_undo_reverts_it_all() {
    let (mut state, _) = start(legendary_spec(PcDice::Engine)).unwrap();
    until_turn(&mut state, STRIKER);
    let before = (serde_json::to_value(&state.combatants).unwrap(), state.round, state.active_turn.clone());
    let out = execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap();
    let lines = lines(&out);
    let at = |needle: &str| lines.iter().position(|l| l.contains(needle)).unwrap_or_else(|| panic!("{needle}: {lines:?}"));
    assert!(at("ends its turn") < at("LEGENDARY ACTION goblin-warrior: kick (1 of 1)"), "{lines:?}");
    assert!(at("LEGENDARY ACTION") < at("Goblin Warrior attacks"), "{lines:?}");
    assert!(at("Goblin Warrior attacks") < at("starts its turn"), "{lines:?}");
    assert_eq!(state.command_history.last().unwrap().args["legendary"][0]["holder_id"], GOBLIN);

    execute(&mut state, Command::Undo).unwrap();
    assert_eq!((serde_json::to_value(&state.combatants).unwrap(), state.round, state.active_turn.clone()), before);
    execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap();
    assert!(replay(&state).matches);
}

#[test]
fn an_ineligible_legendary_declaration_fails_the_end_turn() {
    let (mut state, _) = start(legendary_spec(PcDice::Engine)).unwrap();
    until_turn(&mut state, GOBLIN);
    let history = state.command_history.len();
    let err = execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap_err();
    assert!(matches!(&err, LiveError::Illegal(why) if why.contains("turn is ending")), "{err:?}");
    assert_eq!(state.command_history.len(), history);
    assert_eq!(state.active_turn.as_deref(), Some(GOBLIN));
}

#[test]
fn digest_lists_who_may_take_a_legendary_action_next() {
    let (mut state, _) = start(legendary_spec(PcDice::Engine)).unwrap();
    until_turn(&mut state, GOBLIN);
    let digest = digest::digest(&state, false);
    assert_eq!(digest["legendary"], serde_json::json!([{"id": STRIKER, "uses_left": 1, "ready_actions": ["volley"]}]));
    assert!(digest::digest(&state, true).get("legendary").is_none());
}

#[test]
fn ask_mode_holds_the_whole_end_turn_on_a_pc_legendary_attack() {
    let (mut state, _) = start(legendary_spec(PcDice::Ask)).unwrap();
    execute(&mut state, Command::Respond { values: vec![10], decline: false, take: None }).unwrap();
    until_turn(&mut state, GOBLIN);
    let before = (serde_json::to_value(&state.combatants).unwrap(), state.round);
    let asked = execute(&mut state, legendary(STRIKER, "volley", GOBLIN)).unwrap();
    assert_eq!(asked.pending.as_ref().map(|p| p.actor_id.as_str()), Some(STRIKER));
    assert_eq!((serde_json::to_value(&state.combatants).unwrap(), state.round), before);
    assert_eq!(state.active_turn.as_deref(), Some(GOBLIN));

    let mut answered = vec![];
    while let Some(p) = state.pending.clone() {
        let out = execute(&mut state, Command::Respond { values: vec![p.sides.unwrap(); p.remaining as usize], decline: false, take: None }).unwrap();
        answered.extend(lines(&out));
    }
    assert_eq!(answered.iter().filter(|l| l.contains("ends its turn")).count(), 1, "{answered:?}");
    assert!(answered.iter().any(|l| l == "LEGENDARY ACTION standard-striker-03: volley (1 of 1)"), "{answered:?}");
    assert_eq!(state.active_turn.as_deref(), Some(STRIKER));
    assert!(replay(&state).matches);
}

#[test]
fn a_bare_end_turn_still_reads_and_writes_the_same() {
    let bare = serde_json::json!({"command": "end_turn"});
    let cmd: Command = serde_json::from_value(bare.clone()).unwrap();
    assert!(matches!(&cmd, Command::EndTurn { legendary } if legendary.is_empty()));
    assert_eq!(serde_json::to_value(&cmd).unwrap(), bare);
    let held: StepRequest = stored_request(&serde_json::json!("end_turn")).unwrap();
    assert!(matches!(held, StepRequest::EndTurn { legendary } if legendary.is_empty()));
}

/// `legendary_spec` with a glare that needs a Frightened target as the goblin's "kick", and as the
/// striker's "volley" plus some damage, so only the first can be refused.
fn glare_spec() -> StartSpec {
    let mut spec = legendary_spec(PcDice::Engine);
    let glare: crate::effect::Effect = serde_json::from_value(serde_json::json!({"saving_throw": {
        "ability": "wis", "dc": 11, "half_on_success": false, "no_damage_on_success": true,
        "target_has": {"any_of": ["frightened"]}, "damage": [], "on_failure": ["drop_to_zero"]
    }}))
    .unwrap();
    let goblin = &mut spec.entrants[1].stat_block;
    goblin.legendary_actions[0].effects = vec![glare.clone()];
    let mut own = goblin.legendary_actions[0].clone();
    own.id = "glare".into();
    goblin.actions.push(own.clone());
    own.id = "glare-and-dash".into();
    own.effects = vec![glare, crate::effect::Effect::Disengage];
    goblin.actions.push(own);
    spec
}

#[test]
fn a_legendary_action_no_target_qualifies_for_is_refused_before_anything_is_spent() {
    let (mut state, _) = start(glare_spec()).unwrap();
    until_turn(&mut state, STRIKER);
    let history = state.command_history.len();
    let err = execute(&mut state, legendary(GOBLIN, "kick", STRIKER)).unwrap_err();
    assert!(matches!(&err, LiveError::Invalid(why) if why.contains("Frightened") && why.contains("bench override")), "{err:?}");
    assert_eq!((state.command_history.len(), state.active_turn.as_deref()), (history, Some(STRIKER)));
    assert!(state.combatants.iter().all(|c| c.resources.get(&format!("{GOBLIN}:legendary")).is_none()));
}

#[test]
fn an_action_no_target_qualifies_for_is_refused_unless_it_does_something_else() {
    let (mut state, _) = start(glare_spec()).unwrap();
    until_turn(&mut state, GOBLIN);
    let history = state.command_history.len();
    let action = |id: &str| Command::Action { actor: GOBLIN.into(), action: id.into(), targets: vec![STRIKER.into()], slot: None, extra: false, choose: None };
    let err = execute(&mut state, action("glare")).unwrap_err();
    assert!(matches!(&err, LiveError::Invalid(why) if why.contains("Frightened")), "{err:?}");
    assert_eq!(state.command_history.len(), history);
    let bare = Command::Action { actor: GOBLIN.into(), action: "glare".into(), targets: vec![], slot: None, extra: false, choose: None };
    assert!(matches!(execute(&mut state, bare), Err(LiveError::Invalid(why)) if why.contains("Frightened")));
    execute(&mut state, action("glare-and-dash")).unwrap();
}

const CASTER: &str = "standard-caster-05";

/// `glare_spec` with a PC caster to take the turn and `volley` as the striker's legendary effect.
fn two_holder_spec(pc_dice: PcDice, volley: serde_json::Value) -> StartSpec {
    let mut spec = glare_spec();
    spec.settings.pc_dice = pc_dice;
    spec.entrants.push(Entrant { stat_block: block(CASTER_FILE), side: PARTY_SIDE.into(), band: RangeBand::Near });
    let crate::effect::Effect::SavingThrow(glare) = &mut spec.entrants[1].stat_block.legendary_actions[0].effects[0] else { panic!("glare is a save") };
    glare.dc = 30;
    spec.entrants[0].stat_block.legendary_actions[0].effects = vec![serde_json::from_value(volley).unwrap()];
    spec
}

fn frighten() -> serde_json::Value {
    serde_json::json!({"condition": {"condition": "frightened", "duration": {"rounds": 1}}})
}

fn volley_then_kick(at: &str) -> Command {
    let used = |holder: &str, action: &str| LegendaryUse { holder_id: holder.into(), action_id: action.into(), target_ids: vec![at.into()] };
    Command::EndTurn { legendary: vec![used(STRIKER, "volley"), used(GOBLIN, "kick")] }
}

#[test]
fn a_legendary_use_can_need_the_condition_an_earlier_use_landed() {
    let (mut state, _) = start(two_holder_spec(PcDice::Engine, frighten())).unwrap();
    until_turn(&mut state, CASTER);
    execute(&mut state, volley_then_kick(CASTER)).unwrap();
    assert_eq!(state.combatants.iter().find(|c| c.id == CASTER).unwrap().hp, 0);
}

#[test]
fn a_holder_stopped_by_an_earlier_use_loses_its_action_instead_of_being_refused() {
    let stun = serde_json::json!({"condition": {"condition": "stunned", "duration": {"rounds": 1}}});
    let (mut state, _) = start(two_holder_spec(PcDice::Engine, stun)).unwrap();
    until_turn(&mut state, CASTER);
    let out = execute(&mut state, volley_then_kick(GOBLIN)).unwrap();
    assert!(lines(&out).iter().any(|l| l.contains("loses its remaining legendary actions")), "{:?}", lines(&out));
}

#[test]
fn a_refused_later_use_leaves_the_earlier_one_undone() {
    let prone = serde_json::json!({"condition": {"condition": "prone", "duration": {"rounds": 1}}});
    let (mut state, _) = start(two_holder_spec(PcDice::Engine, prone)).unwrap();
    until_turn(&mut state, CASTER);
    let before = serde_json::to_value(&state).unwrap();
    let err = execute(&mut state, volley_then_kick(CASTER)).unwrap_err();
    assert!(matches!(&err, LiveError::Invalid(why) if why.contains("Frightened")), "{err:?}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
}

#[test]
fn a_pending_pc_save_is_asked_before_a_later_use_is_judged() {
    let dc = 2 + block(CASTER_FILE).saving_throws[&crate::stat_block::Ability::Wis];
    let save = serde_json::json!({"saving_throw": {"ability": "wis", "dc": dc, "half_on_success": false, "no_damage_on_success": true,
        "damage": [], "on_failure": [frighten()]}});
    let (mut state, _) = start(two_holder_spec(PcDice::Ask, save)).unwrap();
    while let Some(p) = state.pending.clone() {
        execute(&mut state, Command::Respond { values: vec![10; p.remaining as usize], decline: false, take: None }).unwrap();
    }
    until_turn(&mut state, CASTER);
    let asked = execute(&mut state, volley_then_kick(CASTER)).unwrap();
    assert_eq!(asked.pending.map(|p| p.actor_id), Some(CASTER.to_string()));
    while state.pending.is_some() {
        execute(&mut state, Command::Respond { values: vec![1], decline: false, take: None }).unwrap();
    }
    assert_eq!(state.combatants.iter().find(|c| c.id == CASTER).unwrap().hp, 0);
}
