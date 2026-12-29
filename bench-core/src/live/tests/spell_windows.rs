use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn a_hasted_striker_spends_its_extra_action_with_extra() {
    const STRIKER: &str = "standard-striker-03";
    let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/ogre.json", "monsters")], 1, PcDice::Engine);
    spec.entrants.push(Entrant { stat_block: block("party/standard/standard-striker-03.json"), side: PARTY_SIDE.into(), band: RangeBand::Near });
    let (mut state, _) = start(spec).unwrap();
    turn_of(&mut state, CASTER);
    execute(&mut state, Command::Action { actor: CASTER.into(), action: "haste".into(), targets: vec![STRIKER.into()], slot: None, extra: false, choose: None }).unwrap();
    turn_of(&mut state, STRIKER);
    execute(&mut state, Command::Move { actor: STRIKER.into(), target: Some("ogre".into()), band: RangeBand::Engaged, feet: None, opportunity: vec![] }).unwrap();
    let out = execute(&mut state, swing(STRIKER, "shortsword", "ogre")).unwrap();
    assert_eq!(out.digest["extra_action"], serde_json::json!(["one_attack", "disengage"]));
    let extra = Command::Action { actor: STRIKER.into(), action: "shortsword".into(), targets: vec!["ogre".into()], slot: None, extra: true, choose: None };
    let out = execute(&mut state, extra.clone()).unwrap();
    assert!(lines(&out).contains(&format!("{STRIKER} uses its extra action")), "{:?}", lines(&out));
    assert!(out.digest.get("extra_action").is_none());
    assert!(matches!(execute(&mut state, extra), Err(LiveError::Illegal(m)) if m == "extra action already used"));
    assert_eq!(state.command_history.last().unwrap().args["extra"], true);
    assert!(replay(&state).matches);
}

#[test]
fn haste_cast_on_an_ally_lets_it_close_from_far() {
    const STRIKER: &str = "standard-striker-03";
    let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/ogre.json", "monsters")], 1, PcDice::Engine);
    spec.entrants.push(Entrant { stat_block: block("party/standard/standard-striker-03.json"), side: PARTY_SIDE.into(), band: RangeBand::Far });
    let (mut state, _) = start(spec).unwrap();
    let close = Command::Move { actor: STRIKER.into(), target: Some("ogre".into()), band: RangeBand::Engaged, feet: None, opportunity: vec![] };
    let mut slow = state.clone();
    turn_of(&mut slow, STRIKER);
    assert!(matches!(execute(&mut slow, close.clone()), Err(LiveError::Illegal(m)) if m.contains("requires 35 feet")), "35 feet is beyond a 30-foot Speed");
    turn_of(&mut state, CASTER);
    let haste = Command::Action { actor: CASTER.into(), action: "haste".into(), targets: vec![STRIKER.into()], slot: None, extra: false, choose: None };
    assert!(lines(&execute(&mut state, haste).unwrap()).contains(&format!("{STRIKER} gains haste from {CASTER}")));
    assert_eq!((remaining_speed(&state, CASTER).unwrap(), remaining_speed(&state, STRIKER).unwrap()), (30, 60));
    turn_of(&mut state, STRIKER);
    execute(&mut state, close).unwrap();
    let striker = state.combatants.iter().find(|c| c.id == STRIKER).unwrap();
    assert!(striker.engagement.contains(&"ogre".to_string()));
    assert_eq!(remaining_speed(&state, STRIKER).unwrap(), 25);
}

#[test]
fn a_spell_cast_window_holds_the_cast_and_undo_and_replay_cover_it() {
    let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/knight.json", "monsters")], 1, PcDice::Engine);
    let mut knight = spec.entrants[1].stat_block.clone();
    knight.spell_slots = Some(vec![0, 0, 3, 0, 0, 0, 0, 0, 0]);
    knight.spellcasting = Some(crate::stat_block::Spellcasting { ability: crate::stat_block::Ability::Int, save_dc: 40, attack_bonus: 0 });
    knight.reactions.push(
        serde_json::from_value(serde_json::json!({
            "id": "counterspell", "name": "Counterspell", "kind": "modeled",
            "effects": [{"cast": {"spell_id": "counterspell", "slot_level": 3, "upcast": false}}],
            "trigger": {"spell_cast": {"caster": "enemy"}}
        }))
        .unwrap(),
    );
    spec.entrants[1].stat_block = knight;
    let (mut state, _) = start(spec).unwrap();
    while state.active_turn.as_deref() != Some(CASTER) {
        execute(&mut state, Command::end_turn()).unwrap();
    }
    let before = state.clone();
    execute(&mut state, swing(CASTER, "magic-missile", "knight")).unwrap();
    let prompt = state.pending.clone().expect("spell-cast window");
    assert_eq!(prompt.kind, "reaction");
    assert_eq!(prompt.actor_id, "knight");
    assert!(prompt.message.contains("standard-caster-05 is casting magic-missile (level 1)"), "{}", prompt.message);
    assert!(!state.combatants.iter().any(|c| c.resources.contains_key(&format!("{CASTER}:slot:1"))));
    let taken = execute(&mut state, take("counterspell")).unwrap();
    let text = lines(&taken).join("\n");
    assert!(text.contains("PROMPT") && text.contains("answered: takes Counterspell"), "{text}");
    assert!(text.contains("REACTION knight: Counterspell (cast by standard-caster-05)"), "{text}");
    assert!(text.contains("is countered by knight (slot not expended)"), "{text}");
    assert!(state.pending.is_none());
    assert!(!state.combatants.iter().find(|c| c.id == CASTER).unwrap().resources.contains_key(&format!("{CASTER}:slot:1")));
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("reaction"), "undo returns to the open window");
    assert_eq!(state.round, before.round);
    assert!(replay(&state).matches);
    execute(&mut state, decline()).unwrap();
    assert!(state.pending.is_none());
    assert!(state.combatants.iter().find(|c| c.id == CASTER).unwrap().resources.contains_key(&format!("{CASTER}:slot:1")));
}

#[test]
fn an_old_state_leaves_spell_cast_windows_off() {
    let (_, state) = old_state();
    assert!((state.settings.rules_vintage < RulesVintage::SpellCastWindows));
}

#[test]
fn a_resistance_window_is_answered_by_respond_and_the_public_view_shows_only_a_taken_one() {
    let mut spec = reaction_spec(&[(CASTER_FILE, PARTY_SIDE), ("fixtures/knight.json", "monsters")], 1, PcDice::Engine);
    spec.entrants[0].stat_block.spellcasting.as_mut().unwrap().save_dc = 40;
    spec.entrants[1].stat_block.traits.push(
        serde_json::from_value(serde_json::json!({
            "id": "legendary-resistance", "name": "Legendary Resistance", "kind": "modeled",
            "effects": [{"legendary_resistance": {}}], "usage": {"per_day": {"uses": 3}}
        }))
        .unwrap(),
    );
    let (mut state, _) = start(spec).unwrap();
    turn_of(&mut state, CASTER);
    execute(&mut state, swing(CASTER, "fireball", "knight")).unwrap();
    let prompt = state.pending.clone().expect("resistance window");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str()), ("resistance", "knight"));
    assert!(prompt.message.contains("failed a Dex save against DC 40") && prompt.message.contains("3 uses left"), "{}", prompt.message);
    let public = |state: &EncounterState| {
        let digest = crate::digest::digest(state, true).to_string();
        let log = state.log.iter().flat_map(|e| &e.lines).filter_map(|l| l.public_text()).collect::<Vec<_>>().join("\n");
        format!("{digest}\n{log}")
    };
    assert!(!public(&state).contains("Legendary Resistance"), "{}", public(&state));

    let mut declined = state.clone();
    execute(&mut declined, decline()).unwrap();
    assert!(declined.pending.is_none());
    assert!(!public(&declined).contains("Legendary Resistance"), "{}", public(&declined));

    let taken = execute(&mut state, take("")).unwrap();
    assert!(lines(&taken).join("\n").contains("knight uses Legendary Resistance (2 left) and succeeds"), "{:?}", lines(&taken));
    let shown = public(&state);
    assert!(shown.contains("knight uses Legendary Resistance and succeeds"), "{shown}");
    assert!(!shown.contains("uses left") && !shown.contains("2 left"), "{shown}");
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("resistance"), "undo returns to the open window");
    assert!(replay(&state).matches);
}

fn holder() -> crate::stat_block::AbilityEntry {
    serde_json::from_value(serde_json::json!({
        "id": "legendary-resistance", "name": "Legendary Resistance", "kind": "modeled",
        "effects": [{"legendary_resistance": {}}], "usage": {"per_day": {"uses": 3}}
    }))
    .unwrap()
}

fn doom_save() -> serde_json::Value {
    serde_json::json!({"saving_throw": {"ability": "wis", "dc": 40, "half_on_success": false, "no_damage_on_success": true,
        "damage": [{"dice": "2d6", "type": "necrotic"}], "on_failure": []}})
}

/// A goblin with an aura whose enter moment forces a save, and a holder ready to be added into it.
fn aura_and_newcomer(vintage: RulesVintage) -> (EncounterState, Command) {
    let mut spec = spec(PcDice::Engine);
    spec.settings.rules_vintage = vintage;
    let aura = serde_json::json!({"id": "dread", "name": "Dread", "kind": "modeled", "effects": [{"zone": {
        "area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["enter"], "effect": doom_save()}}]});
    spec.entrants[1].stat_block.traits.push(serde_json::from_value(aura).unwrap());
    let mut newcomer = block("fixtures/knight.json");
    newcomer.traits.push(holder());
    let (state, _) = start(spec).unwrap();
    let add = Command::Add { stat_block: Box::new(newcomer), side: PARTY_SIDE.into(), band: None, engaged_with: Some("goblin-warrior".into()) };
    (state, add)
}

#[test]
fn a_save_set_off_by_add_opens_a_resistance_window() {
    let (mut state, add) = aura_and_newcomer(RulesVintage::CURRENT);
    execute(&mut state, add).unwrap();
    let prompt = state.pending.clone().expect("resistance window");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str()), ("resistance", "knight"));
    assert!(!state.combatants.iter().any(|c| c.id == "knight"), "held until answered");

    let taken = execute(&mut state, take("")).unwrap();
    assert!(state.pending.is_none());
    let got = lines(&taken).join("\n");
    assert!(got.contains("ADD knight") && got.contains("knight uses Legendary Resistance (2 left) and succeeds"), "{got}");
    let knight = state.combatants.iter().find(|c| c.id == "knight").unwrap();
    assert_eq!(knight.hp, knight.max_hp);
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("resistance"), "undo returns to the open window");
}

#[test]
fn a_save_an_add_sets_off_stays_unasked_before_its_rules_vintage() {
    let (mut state, add) = aura_and_newcomer(RulesVintage::AddOverrideWindows.before());
    execute(&mut state, add).unwrap();
    assert!(state.pending.is_none());
    let knight = state.combatants.iter().find(|c| c.id == "knight").unwrap();
    assert!(knight.hp < knight.max_hp);
}

/// The goblin concentrates on a modifier whose end makes the knight save.
fn ending_concentration_saves() -> EncounterState {
    let mut spec = reaction_spec(&[("fixtures/goblin-warrior.json", PARTY_SIDE), ("fixtures/knight.json", "monsters")], 1, PcDice::Engine);
    spec.entrants[1].stat_block.traits.push(holder());
    let (mut state, _) = start(spec).unwrap();
    state.combatants[0].concentration = Some("doom".into());
    state.active_modifiers.push(serde_json::from_value(serde_json::json!({
        "target": "armor_class", "change": {"add": -1}, "remaining": "concentration",
        "source": "goblin-warrior", "bearer": "knight", "on_end": [doom_save()], "started_round": 1
    }))
    .unwrap());
    state
}

fn stun_the_goblin() -> Command {
    Command::Override {
        path: "goblin-warrior.conditions".into(),
        value: Some(serde_json::json!(["stunned"])),
        reason: "stunned".into(),
        rule: None,
        standing: false,
    }
}

#[test]
fn a_save_set_off_by_override_opens_a_resistance_window() {
    let mut state = ending_concentration_saves();
    execute(&mut state, stun_the_goblin()).unwrap();
    let prompt = state.pending.clone().expect("resistance window");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str()), ("resistance", "knight"));
    let taken = execute(&mut state, take("")).unwrap();
    assert!(lines(&taken).join("\n").contains("knight uses Legendary Resistance (2 left) and succeeds"), "{:?}", lines(&taken));
    assert_eq!(state.combatants[0].concentration, None);
}

#[test]
fn an_override_that_would_open_a_second_prompt_is_refused() {
    let mut state = ending_concentration_saves();
    let (mut other, add) = aura_and_newcomer(RulesVintage::CURRENT);
    execute(&mut other, add).unwrap();
    state.pending = other.pending.clone();
    let before = serde_json::to_value(&state).unwrap();
    let refused = execute(&mut state, stun_the_goblin()).unwrap_err();
    assert!(matches!(refused, LiveError::Pending(_)), "{refused:?}");
    assert_eq!(serde_json::to_value(&state).unwrap(), before);
}

#[test]
fn an_override_that_sets_off_nothing_keeps_the_open_prompt() {
    let (mut state, add) = aura_and_newcomer(RulesVintage::CURRENT);
    execute(&mut state, add).unwrap();
    let open = state.pending.as_ref().map(|p| p.id.clone());
    let hp = Command::Override { path: "goblin-warrior.hp".into(), value: Some(serde_json::json!(3)), reason: "r".into(), rule: None, standing: false };
    execute(&mut state, hp).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.id.clone()), open);
}

#[test]
fn a_held_add_keeps_the_entered_initiative_through_its_save_and_window() {
    let (mut state, add) = aura_and_newcomer(RulesVintage::CURRENT);
    state.settings.pc_dice = PcDice::Ask;
    let Command::Add { mut stat_block, side, band, engaged_with } = add else { unreachable!() };
    stat_block.class = block("party/standard/standard-striker-03.json").class;
    execute(&mut state, Command::Add { stat_block, side, band, engaged_with }).unwrap();
    let answer = |values: Vec<u32>| Command::Respond { values, decline: false, take: None };
    execute(&mut state, answer(vec![17])).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| (p.kind.as_str(), p.sides)), Some(("dice", Some(20))), "the save die");
    execute(&mut state, answer(vec![2])).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("resistance"));
    execute(&mut state, take("")).unwrap();
    assert!(state.pending.is_none());
    assert_eq!(state.initiative_rolls["knight"], 17);
}

#[test]
fn a_held_party_newcomers_window_is_public_like_any_party_window() {
    let (mut state, add) = aura_and_newcomer(RulesVintage::CURRENT);
    execute(&mut state, add).unwrap();
    let public = |state: &EncounterState| state.log.iter().flat_map(|e| &e.lines).filter_map(|l| l.public_text()).collect::<Vec<_>>().join("\n");
    assert!(public(&state).contains("PROMPT knight: failed"), "{}", public(&state));
    assert_eq!(crate::digest::digest(&state, true)["pending"]["actor_id"], "knight");
    assert!(crate::digest::digest(&state, true)["pending"]["message"].is_string());
    execute(&mut state, decline()).unwrap();
    assert!(public(&state).contains("declined"), "{}", public(&state));
}

#[test]
fn a_save_an_override_sets_off_stays_unasked_before_its_rules_vintage() {
    let mut state = ending_concentration_saves();
    state.settings.rules_vintage = RulesVintage::AddOverrideWindows.before();
    execute(&mut state, stun_the_goblin()).unwrap();
    assert!(state.pending.is_none());
    assert!(state.combatants[1].hp < state.combatants[1].max_hp);
}

fn remove(id: &str) -> Command {
    Command::Remove { id: id.into(), reason: "fled".into() }
}

#[test]
fn a_save_set_off_by_remove_opens_a_resistance_window() {
    let mut state = ending_concentration_saves();
    execute(&mut state, remove("goblin-warrior")).unwrap();
    let prompt = state.pending.clone().expect("resistance window");
    assert_eq!((prompt.kind.as_str(), prompt.actor_id.as_str()), ("resistance", "knight"));
    assert!(state.combatants.iter().any(|c| c.id == "goblin-warrior"), "held until answered");

    let taken = execute(&mut state, take("")).unwrap();
    assert!(state.pending.is_none());
    let got = lines(&taken).join("\n");
    assert!(got.contains("REMOVE goblin-warrior") && got.contains("knight uses Legendary Resistance (2 left) and succeeds"), "{got}");
    assert_eq!(state.combatants.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["knight"]);
    assert_eq!(state.combatants[0].hp, state.combatants[0].max_hp);
}

/// The ogre holds the turn, and `knight` next in order starts its own in the goblin's aura.
fn aura_after_the_ogre(knight: crate::stat_block::StatBlock) -> EncounterState {
    let mut spec = reaction_spec(&[("fixtures/goblin-warrior.json", "monsters"), ("fixtures/ogre.json", PARTY_SIDE)], 1, PcDice::Engine);
    let aura = serde_json::json!({"id": "dread", "name": "Dread", "kind": "modeled", "effects": [{"zone": {
        "area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["start_turn"], "effect": doom_save()}}]});
    spec.entrants[0].stat_block.traits.push(serde_json::from_value(aura).unwrap());
    let (mut state, _) = start(spec).unwrap();
    execute(&mut state, Command::Add { stat_block: Box::new(knight), side: PARTY_SIDE.into(), band: None, engaged_with: Some("goblin-warrior".into()) }).unwrap();
    turn_of(&mut state, "ogre");
    state.initiative_order = ["ogre", "knight", "goblin-warrior"].map(String::from).to_vec();
    state
}

fn resisting_knight() -> crate::stat_block::StatBlock {
    let mut knight = block("fixtures/knight.json");
    knight.traits.push(holder());
    knight
}

#[test]
fn a_save_in_the_turn_a_remove_ends_holds_the_whole_remove() {
    let mut state = aura_after_the_ogre(resisting_knight());

    execute(&mut state, remove("ogre")).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| (p.kind.as_str(), p.actor_id.as_str())), Some(("resistance", "knight")));
    assert_eq!(state.active_turn.as_deref(), Some("ogre"));
    assert!(state.combatants.iter().any(|c| c.id == "ogre"));

    let taken = execute(&mut state, take("")).unwrap();
    assert!(state.pending.is_none());
    assert!(!state.combatants.iter().any(|c| c.id == "ogre"));
    assert_eq!(state.active_turn.as_deref(), Some("knight"));
    assert!(lines(&taken).join("\n").contains("REMOVE ogre"), "{:?}", lines(&taken));
}

#[test]
fn a_held_remove_asks_for_the_save_die_in_the_turn_it_ends() {
    let mut knight = resisting_knight();
    knight.class = block("party/standard/standard-striker-03.json").class;
    let mut state = aura_after_the_ogre(knight);
    state.settings.pc_dice = PcDice::Ask;
    execute(&mut state, remove("ogre")).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| (p.kind.as_str(), p.sides)), Some(("dice", Some(20))));
    execute(&mut state, Command::Respond { values: vec![2], decline: false, take: None }).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("resistance"));
    assert!(state.combatants.iter().any(|c| c.id == "ogre"));
}

#[test]
fn a_save_in_the_turn_a_remove_ends_stays_unasked_before_its_rules_vintage() {
    let mut state = aura_after_the_ogre(block("fixtures/knight.json"));
    state.settings.rules_vintage = RulesVintage::RemoveWindows.before();
    state.settings.pc_dice = PcDice::Ask;
    execute(&mut state, remove("ogre")).unwrap();
    assert!(state.pending.is_none());
    assert!(!state.combatants.iter().any(|c| c.id == "ogre"));
    let knight = state.combatants.iter().find(|c| c.id == "knight").unwrap();
    assert!(knight.hp < knight.max_hp);
}

#[test]
fn a_held_remove_replays_and_undoes() {
    let mut spec = spec(PcDice::Engine);
    let aura = serde_json::json!({"id": "dread", "name": "Dread", "kind": "modeled", "effects": [{"zone": {
        "area": {"emanation": {"radius": 5}}, "origin": "self_", "on": ["start_turn"], "effect": doom_save()}}]});
    spec.entrants[1].stat_block.traits.push(serde_json::from_value(aura).unwrap());
    let (mut state, _) = start(spec).unwrap();
    let mut knight = block("fixtures/knight.json");
    knight.traits.push(holder());
    execute(&mut state, Command::Add { stat_block: Box::new(knight), side: PARTY_SIDE.into(), band: None, engaged_with: Some("goblin-warrior".into()) }).unwrap();
    for _ in 0..state.initiative_order.len() {
        let order = &state.initiative_order;
        let active = state.active_turn.clone().unwrap();
        let next = order[(order.iter().position(|id| *id == active).unwrap() + 1) % order.len()].clone();
        if next == "knight" {
            break;
        }
        execute(&mut state, Command::EndTurn { legendary: vec![] }).unwrap();
    }
    let active = state.active_turn.clone().unwrap();
    execute(&mut state, remove(&active)).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("resistance"));
    execute(&mut state, take("")).unwrap();
    assert!(replay(&state).matches);
    execute(&mut state, Command::Undo).unwrap();
    assert_eq!(state.pending.as_ref().map(|p| p.kind.as_str()), Some("resistance"), "undo returns to the open window");
}

#[test]
fn a_save_a_remove_sets_off_stays_unasked_before_its_rules_vintage() {
    let mut state = ending_concentration_saves();
    state.settings.rules_vintage = RulesVintage::RemoveWindows.before();
    execute(&mut state, remove("goblin-warrior")).unwrap();
    assert!(state.pending.is_none());
    assert_eq!(state.combatants.len(), 1);
    assert!(state.combatants[0].hp < state.combatants[0].max_hp);
}
