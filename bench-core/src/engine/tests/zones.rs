//! Zones: auras and placed zones (ADR 0025).
use super::*;
use crate::rules_vintage::RulesVintage;
use crate::effect::{ZoneMoment, ZoneOrigin};

const FAIL: i32 = 30;

fn spell(json: serde_json::Value) -> crate::spell::SpellEffect {
    crate::spell::SpellEffect::parse(json).unwrap()
}

fn guardians(radius: u32, spares: bool) -> crate::spell::SpellEffect {
    let mut zone = serde_json::json!({
        "area": {"emanation": {"radius": radius}}, "origin": "self_", "on": ["enter", "end_turn"],
        "effect": {"saving_throw": {"ability": "wis", "dc": FAIL, "half_on_success": true, "no_damage_on_success": false,
            "damage": [{"dice": "3d8", "type": "radiant"}]}},
    });
    if spares {
        zone["spares"] = "chosen".into();
    }
    spell(serde_json::json!({
        "id": "guardians", "name": "Guardians", "source": "homebrew", "pasted_source": "Guardians.",
        "level": 3, "casting_time": "action", "concentration": true, "effects": [{"zone": zone}],
    }))
}

fn tentacles() -> crate::spell::SpellEffect {
    spell(serde_json::json!({
        "id": "tentacles", "name": "Tentacles", "source": "homebrew", "pasted_source": "Tentacles.",
        "level": 4, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"cube": {"size": 20}}, "origin": "target_point", "on": ["appear", "enter", "end_turn"],
            "effect": {"saving_throw": {"ability": "str", "dc": FAIL, "half_on_success": false, "no_damage_on_success": false,
                "damage": [{"dice": "3d6", "type": "bludgeoning"}],
                "on_failure": [{"condition": {"condition": "restrained", "duration": "concentration",
                    "escape": {"check": "strength_athletics", "dc": "spell"}}}]}},
        }}],
    }))
}

/// Mage and an ally pc against two ogres, in that initiative order, mage to act.
fn arena(spell: crate::spell::SpellEffect) -> EncounterState {
    let mut state = crate::testing::arena(slotted_caster(&spell.id, Some(spell.level)), 30, &[("ogre1", "Ogre"), ("ogre2", "Ogre")], vec![pc_block("pc", 500)]);
    state.homebrew_spells = vec![spell];
    state
}

fn engage(state: &mut EncounterState, a: &str, b: &str) {
    let i = combatant_index(state, a);
    state.combatants[i].engagement.push(b.to_string());
}

fn kinds(events: &[EngineEvent]) -> Vec<&str> {
    events.iter().map(|e| e.kind.as_str()).collect()
}

fn restrained(state: &EncounterState, id: &str) -> usize {
    state.combatants[combatant_index(state, id)].conditions.iter().filter(|c| c.condition == Condition::Restrained).count()
}

fn end_turn(state: &mut EncounterState) -> Vec<EngineEvent> {
    step_events(state, StepRequest::end_turn()).unwrap()
}

fn cmd(state: &mut EncounterState, zone: &str, who: &str, enter: bool) -> Result<Vec<EngineEvent>, EngineError> {
    step_events(state, StepRequest::Zone { zone: zone.into(), creature_id: who.into(), enter })
}

fn guarded() -> EncounterState {
    let mut state = arena(guardians(15, true));
    engage(&mut state, "ogre1", "mage");
    act(&mut state, "mage", "guardians", &[]).unwrap();
    state
}

#[test]
fn an_aura_reads_the_engaged_opponents_and_spares_the_casters_side() {
    let state = guarded();
    let zone = &state.zones[0];
    assert_eq!(zone.zone.origin, ZoneOrigin::Self_);
    assert_eq!(zone.members, vec!["ogre1".to_string()]);
    assert!(zone.concentration);
    assert_eq!(state.combatants[0].concentration.as_deref(), Some("guardians"));
    assert_eq!(hp(&state, "ogre1"), 500, "no `appear` moment, so nothing fires at the cast");
}

#[test]
fn a_zone_event_names_its_spell_first_and_its_effect_events_follow_under_the_casters_id() {
    let mut state = guarded();
    end_turn(&mut state);
    let events = end_turn(&mut state);
    let at = events.iter().position(|e| e.kind == "zone").unwrap();
    assert!(events[at].message.starts_with("ZONE guardians ("), "batch stats read the spell from this prefix: {events:?}");
    assert_eq!(events[at].actor_id.as_deref(), Some("mage"));
    let after: Vec<(&str, Option<&str>)> = events[at + 1..].iter().take_while(|e| e.kind != "start_turn").map(|e| (e.kind.as_str(), e.actor_id.as_deref())).collect();
    assert_eq!(after, vec![("save", Some("mage")), ("damage", Some("mage"))], "the whole firing sits under the caster's id: {events:?}");
}

#[test]
fn a_member_takes_the_end_turn_trigger_on_its_own_turn_only() {
    let mut state = guarded();
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("ogre1"));
    assert_eq!(hp(&state, "ogre1"), 500, "the start of its turn is not a listed moment");
    let events = end_turn(&mut state);
    assert!(events.iter().any(|e| e.kind == "zone" && e.message.contains("end_turn for ogre1")), "{events:?}");
    assert!(hp(&state, "ogre1") < 500);
    assert_eq!(hp(&state, "ogre2"), 500, "not a member");
    let after = hp(&state, "ogre1");
    end_turn(&mut state);
    end_turn(&mut state);
    assert_eq!(hp(&state, "ogre1"), after, "the zone acts on the member's own turn, not on every turn");
}

#[test]
fn a_spell_acts_on_a_creature_once_per_turn() {
    let mut state = guarded();
    cmd(&mut state, "guardians", "ogre2", true).unwrap();
    let first = hp(&state, "ogre2");
    assert!(first < 500);
    let events = cmd(&mut state, "guardians", "ogre2", true).unwrap();
    assert_eq!(hp(&state, "ogre2"), first, "{events:?}");
    assert!(kinds(&events).contains(&"zone_skip"), "{events:?}");
    assert!(events.iter().any(|e| e.message.contains("already affected by guardians this turn")), "{events:?}");
    end_turn(&mut state);
    let events = cmd(&mut state, "guardians", "ogre2", true).unwrap();
    assert!(hp(&state, "ogre2") < first, "a new turn clears the record: {events:?}");
}

#[test]
fn two_copies_of_one_spell_share_the_record() {
    let mut state = guarded();
    let second = state.zones[0].clone();
    let mut copy = second;
    copy.id = "zone-9".into();
    state.zones.push(copy);
    cmd(&mut state, "zone-1", "ogre2", true).unwrap();
    let first = hp(&state, "ogre2");
    let events = cmd(&mut state, "zone-9", "ogre2", true).unwrap();
    assert_eq!(hp(&state, "ogre2"), first, "{events:?}");
}

#[test]
fn an_aura_without_spares_reads_allies_in_the_same_melee() {
    let mut state = arena(guardians(15, false));
    engage(&mut state, "ogre1", "mage");
    engage(&mut state, "ogre1", "pc");
    act(&mut state, "mage", "guardians", &[]).unwrap();
    let zone = &state.zones[0];
    assert!(zone.members.contains(&"ogre1".to_string()));
    assert!(zone.fill.contains(&"pc".to_string()), "{zone:?}");
}

#[test]
fn the_fill_reads_opponents_in_melee_with_the_bearers_side_up_to_the_size_class() {
    let mut state = arena(guardians(15, true));
    engage(&mut state, "ogre1", "mage");
    engage(&mut state, "ogre2", "pc");
    act(&mut state, "mage", "guardians", &[]).unwrap();
    let zone = &state.zones[0];
    assert_eq!(zone.members, vec!["ogre1".to_string()]);
    assert_eq!(zone.fill, vec!["ogre2".to_string()], "a 15-ft aura fills a second creature");
}

#[test]
fn a_fill_member_never_fires_enter_but_fires_its_turn_triggers() {
    let mut state = arena(guardians(15, true));
    engage(&mut state, "ogre1", "mage");
    engage(&mut state, "ogre2", "pc");
    act(&mut state, "mage", "guardians", &[]).unwrap();
    assert_eq!(hp(&state, "ogre2"), 500);
    end_turn(&mut state);
    end_turn(&mut state);
    end_turn(&mut state);
    assert!(hp(&state, "ogre2") < 500, "end_turn fires for a fill member");
}

#[test]
fn there_is_no_fill_at_far_and_none_for_a_five_foot_aura() {
    let mut far = arena(guardians(15, true));
    engage(&mut far, "ogre2", "pc");
    act(&mut far, "mage", "guardians", &[]).unwrap();
    assert!(far.zones[0].members.is_empty() && far.zones[0].fill.is_empty(), "the bearer is far from every foe: {:?}", far.zones[0]);

    let mut small = arena(guardians(5, true));
    engage(&mut small, "ogre1", "mage");
    engage(&mut small, "ogre2", "pc");
    act(&mut small, "mage", "guardians", &[]).unwrap();
    assert_eq!(small.zones[0].members, vec!["ogre1".to_string()]);
    assert!(small.zones[0].fill.is_empty());
}

#[test]
fn a_newly_engaged_creature_fires_enter_through_a_move() {
    let mut state = guarded();
    end_turn(&mut state);
    end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("ogre2"));
    let before = hp(&state, "ogre2");
    let events = step_events(
        &mut state,
        StepRequest::Move { actor_id: "ogre2".into(), target_id: Some("mage".into()), band: RangeBand::Engaged, feet: 30, opportunity: vec![], declined: vec![] },
    )
    .unwrap();
    assert!(state.zones[0].members.contains(&"ogre2".to_string()), "{events:?}");
    assert!(hp(&state, "ogre2") < before, "enter fired: {events:?}");
}

#[test]
fn a_placed_zone_fires_appear_on_its_roster_and_restrains_on_a_failed_save() {
    let mut state = arena(tentacles());
    let events = act(&mut state, "mage", "tentacles", &["ogre1", "ogre2"]).unwrap();
    assert_eq!(state.zones[0].members, vec!["ogre1".to_string(), "ogre2".to_string()]);
    assert!(events.iter().any(|e| e.kind == "zone" && e.message.contains("appear for ogre1")), "{events:?}");
    assert!(hp(&state, "ogre1") < 500 && hp(&state, "ogre2") < 500);
    assert_eq!(restrained(&state, "ogre1"), 1);
}

#[test]
fn a_zones_firing_names_its_spell_and_cast_on_the_events_its_effect_resolves() {
    let mut state = arena(tentacles());
    let cast_events = act(&mut state, "mage", "tentacles", &["ogre1"]).unwrap();
    let cast = cast_events.iter().find(|e| e.kind == "cast");
    assert_eq!(cast.and_then(|e| e.source_spell.as_deref()), Some("tentacles"), "{cast_events:?}");
    end_turn(&mut state);
    let events = end_turn(&mut state);
    let damage = events.iter().find(|e| e.kind == "damage" && e.actor_id.as_deref() == Some("mage")).expect("the zone's damage");
    assert_eq!((damage.source_spell.as_deref(), damage.cast_id), (Some("tentacles"), Some(state.zones[0].cast)), "{events:?}");
    let start = events.iter().find(|e| e.kind == "start_turn" || e.kind == "end_turn");
    assert!(start.is_none_or(|e| e.source_spell.is_none()), "{events:?}");
}

#[test]
fn a_member_already_restrained_takes_the_damage_and_keeps_one_copy() {
    let mut state = arena(tentacles());
    act(&mut state, "mage", "tentacles", &["ogre1"]).unwrap();
    end_turn(&mut state);
    let before = hp(&state, "ogre1");
    let events = end_turn(&mut state);
    assert!(hp(&state, "ogre1") < before, "{events:?}");
    assert_eq!(restrained(&state, "ogre1"), 1, "{events:?}");
    assert!(events.iter().any(|e| e.kind == "condition_kept" && e.message == "ogre1 is already restrained"), "{events:?}");
    assert!(!events.iter().any(|e| e.kind == "condition" && e.message.ends_with("is restrained")), "{events:?}");
}

#[test]
fn a_member_leaves_a_placed_roster_by_moving_and_keeps_the_condition() {
    let mut state = arena(tentacles());
    act(&mut state, "mage", "tentacles", &["ogre1", "ogre2"]).unwrap();
    end_turn(&mut state);
    let events = step_events(
        &mut state,
        StepRequest::Move { actor_id: "ogre1".into(), target_id: None, band: RangeBand::Far, feet: 35, opportunity: vec![], declined: vec![] },
    )
    .unwrap();
    assert_eq!(state.zones[0].members, vec!["ogre2".to_string()]);
    assert!(events.iter().any(|e| e.kind == "zone_leave" && e.message.contains("ogre1 leaves the zone")), "{events:?}");
    assert_eq!(restrained(&state, "ogre1"), 1, "leaving does not end an until-the-spell-ends condition");
}

#[test]
fn a_forced_move_or_teleport_takes_a_member_out_and_death_prunes_the_roster() {
    let mut state = arena(tentacles());
    act(&mut state, "mage", "tentacles", &["ogre1", "ogre2"]).unwrap();
    let mut events = vec![];
    zone::after_change_own(&mut state, &["ogre1"], &["ogre1"], &mut events).unwrap();
    assert_eq!(state.zones[0].members, vec!["ogre2".to_string()]);
    let i = combatant_index(&state, "ogre2");
    state.combatants[i].end_state = EndState::Dead;
    zone::prune(&mut state, &mut events);
    assert!(state.zones[0].members.is_empty());
}

#[test]
fn the_zone_ends_with_the_casters_concentration_and_releases_its_condition() {
    let mut state = arena(tentacles());
    act(&mut state, "mage", "tentacles", &["ogre1"]).unwrap();
    assert!(zone::held_by(&state, "mage"));
    let events = end_concentration(&mut state, &["mage".to_string()]).unwrap();
    assert!(state.zones.is_empty(), "{events:?}");
    assert!(events.iter().any(|e| e.kind == "zone_end" && e.message.contains("its concentration ended")), "{events:?}");
    assert_eq!(restrained(&state, "ogre1"), 0, "{events:?}");
}

#[test]
fn a_timed_zone_runs_out_by_the_round_clock() {
    let mut timed = guardians(15, true);
    timed.concentration = false;
    let mut json = serde_json::to_value(&timed).unwrap();
    json["concentration"] = false.into();
    json["effects"][0]["zone"]["duration"] = serde_json::json!({"rounds": 2});
    let mut state = arena(spell(json));
    act(&mut state, "mage", "guardians", &[]).unwrap();
    assert_eq!(state.zones[0].rounds_left, Some(2));
    assert!(!state.zones[0].concentration);
    for _ in 0..4 {
        end_turn(&mut state);
    }
    assert_eq!(state.zones[0].rounds_left, Some(1));
    for _ in 0..4 {
        end_turn(&mut state);
    }
    assert!(state.zones.is_empty());
}

#[test]
fn a_timed_zone_counts_the_casters_turns_when_the_setting_is_on() {
    let mut json = serde_json::to_value(guardians(15, true)).unwrap();
    json["concentration"] = false.into();
    json["effects"][0]["zone"]["duration"] = serde_json::json!({"rounds": 1});
    let mut state = arena(spell(json));
    state.settings.rules_vintage = RulesVintage::RoundDurations;
    act(&mut state, "mage", "guardians", &[]).unwrap();
    assert!(state.zones[0].by_source);
    for _ in 0..4 {
        end_turn(&mut state);
    }
    assert!(state.zones.is_empty(), "the caster's next turn came round");
}

#[test]
fn an_aura_ends_when_its_bearer_dies() {
    let mut state = guarded();
    state.combatants[0].end_state = EndState::Dead;
    let mut events = vec![];
    zone::prune(&mut state, &mut events);
    assert!(state.zones.is_empty());
    assert!(events.iter().any(|e| e.message.contains("its bearer died")), "{events:?}");
}

#[test]
fn the_zone_command_adds_a_creature_and_fires_enter() {
    let mut state = guarded();
    let events = cmd(&mut state, "guardians", "ogre2", true).unwrap();
    assert!(state.zones[0].members.contains(&"ogre2".to_string()));
    assert!(kinds(&events).contains(&"zone_enter"), "{events:?}");
    assert!(hp(&state, "ogre2") < 500);
}

#[test]
fn the_zone_command_leave_drops_a_member_and_nothing_fires() {
    let mut state = guarded();
    let events = cmd(&mut state, "zone-1", "ogre1", false).unwrap();
    assert!(!state.zones[0].members.contains(&"ogre1".to_string()));
    assert!(kinds(&events).contains(&"zone_leave"), "{events:?}");
}

#[test]
fn the_zone_command_refuses_what_it_cannot_do() {
    let mut state = guarded();
    let err = cmd(&mut state, "nothing", "ogre1", true).unwrap_err();
    assert!(err.to_string().contains("no zone nothing"), "{err}");
    let err = cmd(&mut state, "guardians", "pc", true).unwrap_err();
    assert!(err.to_string().contains("spares"), "{err}");
    let err = cmd(&mut state, "guardians", "ogre2", false).unwrap_err();
    assert!(err.to_string().contains("is not in"), "{err}");
    state.combatants[2].end_state = EndState::Unconscious;
    let err = cmd(&mut state, "guardians", "ogre2", true).unwrap_err();
    assert!(err.to_string().contains("down"), "{err}");
    let mut copy = state.zones[0].clone();
    copy.id = "zone-9".into();
    copy.cast += 1;
    state.zones.push(copy);
    let err = cmd(&mut state, "guardians", "ogre1", false).unwrap_err();
    assert!(err.to_string().contains("more than one zone"), "{err}");
}

#[test]
fn a_dm_change_on_an_aura_holds_until_the_creature_or_bearer_next_changes() {
    let mut state = guarded();
    cmd(&mut state, "guardians", "ogre1", false).unwrap();
    let mut events = vec![];
    zone::after_change_own(&mut state, &[], &[], &mut events).unwrap();
    assert!(!state.zones[0].members.contains(&"ogre1".to_string()), "the removal holds through a recompute that touches nobody");
    zone::after_change_own(&mut state, &["ogre1"], &["ogre1"], &mut events).unwrap();
    assert!(state.zones[0].members.contains(&"ogre1".to_string()), "the engagement reading returns once the creature changes");

    cmd(&mut state, "guardians", "ogre2", true).unwrap();
    zone::after_change_own(&mut state, &[], &[], &mut events).unwrap();
    assert!(state.zones[0].members.contains(&"ogre2".to_string()));
    zone::after_change_own(&mut state, &["mage"], &["mage"], &mut events).unwrap();
    assert!(!state.zones[0].members.contains(&"ogre2".to_string()), "a bearer change reverts the added creature");
}

#[test]
fn a_start_turn_zone_fires_at_the_members_turn_start() {
    let mut spell = guardians(15, true);
    spell.effects.iter_mut().for_each(|e| {
        if let crate::effect::Effect::Zone(z) = e {
            z.on = vec![ZoneMoment::StartTurn];
        }
    });
    let mut state = arena(spell);
    engage(&mut state, "ogre1", "mage");
    act(&mut state, "mage", "guardians", &[]).unwrap();
    assert_eq!(hp(&state, "ogre1"), 500);
    let events = end_turn(&mut state);
    assert_eq!(state.active_turn.as_deref(), Some("ogre1"));
    assert!(events.iter().any(|e| e.kind == "zone" && e.message.contains("start_turn for ogre1")), "{events:?}");
    assert!(hp(&state, "ogre1") < 500);
}

#[test]
fn a_timed_concentration_zone_still_ends_when_concentration_does() {
    let mut timed = guardians(15, true);
    timed.effects.iter_mut().for_each(|e| {
        if let crate::effect::Effect::Zone(z) = e {
            z.duration = Some(crate::effect::Duration::Rounds(10));
        }
    });
    let mut state = arena(timed);
    engage(&mut state, "ogre1", "mage");
    act(&mut state, "mage", "guardians", &[]).unwrap();
    assert!(zone::held_by(&state, "mage"));
    let events = end_concentration(&mut state, &["mage".to_string()]).unwrap();
    assert!(state.zones.is_empty(), "{events:?}");
}

#[test]
fn a_dead_aura_member_frees_its_cap_slot() {
    let mut state = guarded();
    assert_eq!(state.zones[0].members, vec!["ogre1".to_string()]);
    let i = combatant_index(&state, "ogre1");
    state.combatants[i].end_state = EndState::Dead;
    let mut events = vec![];
    zone::prune(&mut state, &mut events);
    assert!(state.zones[0].members.is_empty());
}

fn quake(break_it: bool) -> crate::spell::SpellEffect {
    let on_failure = if break_it { serde_json::json!([{"condition": {"condition": "prone", "duration": {"instant": null}}}, "break_concentration"]) } else { serde_json::json!([]) };
    spell(serde_json::json!({
        "id": "quake", "name": "Quake", "source": "homebrew", "pasted_source": "Quake.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"sphere": {"radius": 100}}, "origin": "target_point", "on": ["appear", "source_end_turn"],
            "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": false, "no_damage_on_success": false,
                "damage": [{"dice": "3d6", "type": "bludgeoning"}], "on_failure": on_failure}},
        }}],
    }))
}

fn storm() -> crate::spell::SpellEffect {
    let hit = |on: serde_json::Value, extra: serde_json::Value| {
        let mut zone = serde_json::json!({
            "area": {"sphere": {"radius": 100}}, "origin": "target_point", "on": on,
            "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": false, "no_damage_on_success": false,
                "damage": [{"dice": "2d6", "type": "cold"}]}},
        });
        for (k, v) in extra.as_object().unwrap() {
            zone[k] = v.clone();
        }
        serde_json::json!({"zone": zone})
    };
    spell(serde_json::json!({
        "id": "storm", "name": "Storm", "source": "homebrew", "pasted_source": "Storm.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [
            hit(serde_json::json!(["appear"]), serde_json::json!({})),
            hit(serde_json::json!(["source_start_turn"]), serde_json::json!({"turns": [2]})),
            hit(serde_json::json!(["source_start_turn"]), serde_json::json!({"turns": [3], "pick": 1})),
        ],
    }))
}

fn fired(events: &[EngineEvent], creature: &str, moment: &str) -> usize {
    events.iter().filter(|e| e.kind == "zone" && e.message.ends_with(&format!("{moment} for {creature}"))).count()
}

#[test]
fn a_source_end_turn_zone_acts_on_the_roster_at_the_casters_turn_end_after_the_once_per_turn_skip() {
    let mut state = arena(quake(false));
    act(&mut state, "mage", "quake", &["ogre1", "ogre2", "pc"]).unwrap();
    let after_cast = hp(&state, "ogre1");
    let (ogre2_cast, pc_cast) = (hp(&state, "ogre2"), hp(&state, "pc"));
    assert!(after_cast < 500 && ogre2_cast < 500 && pc_cast < 500);
    let events = end_turn(&mut state);
    assert_eq!(hp(&state, "ogre1"), after_cast, "the cast turn's appear already used the once-per-turn record: {events:?}");
    assert!(events.iter().any(|e| e.kind == "zone_skip" && e.message.contains("source_end_turn")), "{events:?}");
    for _ in 0..3 {
        let events = end_turn(&mut state);
        assert_eq!(fired(&events, "ogre1", "source_end_turn"), 0, "a member's own turn end does not fire a caster-turn moment: {events:?}");
    }
    assert_eq!(hp(&state, "ogre1"), after_cast);
    let events = end_turn(&mut state);
    assert_eq!(fired(&events, "ogre1", "source_end_turn"), 1, "{events:?}");
    assert!(hp(&state, "ogre1") < after_cast && hp(&state, "ogre2") < ogre2_cast && hp(&state, "pc") < pc_cast, "allies in the roster count without spares");
}

#[test]
fn turns_limit_a_caster_turn_zone_to_the_casters_nth_turn_and_pick_hits_opponents_only() {
    let mut state = arena(storm());
    act(&mut state, "mage", "storm", &["ogre1", "ogre2", "pc"]).unwrap();
    let round = |state: &mut EncounterState| (0..4).flat_map(|_| end_turn(state)).collect::<Vec<_>>();
    let second = round(&mut state);
    for who in ["ogre1", "ogre2", "pc"] {
        assert_eq!(fired(&second, who, "source_start_turn"), 1, "turn 2 hits {who}: {second:?}");
    }
    let third = round(&mut state);
    assert_eq!(fired(&third, "ogre1", "source_start_turn"), 1, "{third:?}");
    assert_eq!(fired(&third, "ogre2", "source_start_turn"), 0, "pick 1 takes the first opponent only: {third:?}");
    assert_eq!(fired(&third, "pc", "source_start_turn"), 0, "pick never takes an ally: {third:?}");
    let fourth = round(&mut state);
    assert_eq!(fired(&fourth, "ogre1", "source_start_turn"), 0, "no zone names turn 4: {fourth:?}");
}

#[test]
fn zones_of_one_cast_share_a_roster_for_the_zone_command_and_a_move() {
    let mut state = arena(storm());
    act(&mut state, "mage", "storm", &["ogre1", "ogre2", "pc"]).unwrap();
    assert_eq!(state.zones.len(), 3);
    assert!(state.zones.iter().all(|z| z.cast == state.zones[0].cast));
    cmd(&mut state, "storm", "ogre1", false).unwrap();
    assert!(state.zones.iter().all(|z| !z.members.contains(&"ogre1".to_string())), "one leave takes ogre1 out of every zone of the cast");
    let events = cmd(&mut state, "storm", "ogre1", true).unwrap();
    assert!(state.zones.iter().all(|z| z.members.contains(&"ogre1".to_string())), "{events:?}");
    let mut events = vec![];
    zone::after_change_own(&mut state, &["ogre2"], &["ogre2"], &mut events).unwrap();
    assert!(state.zones.iter().all(|z| !z.members.contains(&"ogre2".to_string())));
}

#[test]
fn two_casts_of_one_spell_are_still_two_zones_to_the_command() {
    let mut state = arena(storm());
    act(&mut state, "mage", "storm", &["ogre1"]).unwrap();
    let mut again = state.zones.clone();
    for z in &mut again {
        z.id = format!("{}b", z.id);
        z.cast += 1;
    }
    state.zones.extend(again);
    assert!(cmd(&mut state, "storm", "ogre1", false).is_err());
    assert!(cmd(&mut state, "zone-1", "ogre1", false).is_ok());
}

#[test]
fn break_concentration_ends_the_targets_concentration_on_a_failed_save() {
    let mut state = arena(quake(true));
    let i = combatant_index(&state, "ogre1");
    state.combatants[i].concentration = Some("bless".into());
    let events = act(&mut state, "mage", "quake", &["ogre1", "ogre2"]).unwrap();
    assert!(state.combatants[i].concentration.is_none(), "{events:?}");
    assert!(events.iter().any(|e| e.kind == "concentration" && e.message == "ogre1 loses concentration"), "{events:?}");
    assert!(state.combatants[combatant_index(&state, "mage")].concentration.is_some(), "the caster keeps its own");
}

#[test]
fn a_zone_effect_may_break_concentration_directly() {
    let direct = spell(serde_json::json!({
        "id": "snap", "name": "Snap", "source": "homebrew", "pasted_source": "Snap.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {"area": {"sphere": {"radius": 20}}, "origin": "target_point", "on": ["appear"], "effect": "break_concentration"}}],
    }));
    let mut state = arena(direct);
    let i = combatant_index(&state, "ogre1");
    state.combatants[i].concentration = Some("bless".into());
    act(&mut state, "mage", "snap", &["ogre1"]).unwrap();
    assert!(state.combatants[i].concentration.is_none());
}

#[test]
fn a_pick_is_taken_once_per_pass_so_a_downed_pick_does_not_let_the_next_opponent_in() {
    let deadly = spell(serde_json::json!({
        "id": "deadly", "name": "Deadly", "source": "homebrew", "pasted_source": "Deadly.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"sphere": {"radius": 100}}, "origin": "target_point", "on": ["source_start_turn"], "pick": 1,
            "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": false, "no_damage_on_success": false,
                "damage": [{"dice": "200d10", "type": "bludgeoning"}]}},
        }}],
    }));
    let mut state = arena(deadly);
    act(&mut state, "mage", "deadly", &["ogre1", "ogre2"]).unwrap();
    let events = (0..4).flat_map(|_| end_turn(&mut state)).collect::<Vec<_>>();
    assert_eq!(fired(&events, "ogre1", "source_start_turn"), 1, "{events:?}");
    assert_eq!(fired(&events, "ogre2", "source_start_turn"), 0, "the dead pick is not replaced mid-pass: {events:?}");
}

fn pack() -> crate::spell::SpellEffect {
    spell(serde_json::json!({
        "id": "pack", "name": "Pack", "source": "homebrew", "pasted_source": "Pack.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"cube": {"size": 30}}, "origin": "target_point", "on": ["enter", "end_turn"], "move": "with_caster", "spares": "chosen",
            "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": false, "no_damage_on_success": true,
                "damage": [{"dice": "3d10", "type": "slashing"}],
                "on_failure": [{"condition": {"condition": "restrained", "duration": "concentration"}}]}},
        }}],
    }))
}

fn members(state: &EncounterState) -> Vec<String> {
    let mut m = state.zones[0].members.clone();
    m.sort();
    m
}

fn repick(state: &mut EncounterState, picked: &[&str]) -> Vec<EngineEvent> {
    let picked: Vec<String> = picked.iter().map(|s| s.to_string()).collect();
    let id = state.zones[0].id.clone();
    zone::repick(state, &id, &picked, None).unwrap()
}

/// The mage's next turn, with the other three creatures' turns ended in between.
fn to_caster_turn(state: &mut EncounterState) {
    for _ in 0..4 {
        end_turn(state);
    }
    assert_eq!(state.active_turn.as_deref(), Some("mage"));
}

#[test]
fn a_movable_zone_is_ready_from_the_casters_second_turn_and_only_while_it_can_move() {
    let mut state = arena(pack());
    act(&mut state, "mage", "pack", &["ogre1"]).unwrap();
    assert!(zone::movable(&state, "mage").is_empty(), "the cast turn's pick is the roster");
    to_caster_turn(&mut state);
    assert_eq!(zone::movable(&state, "mage"), vec![state.zones[0].id.clone()]);
    assert!(zone::movable(&state, "ogre1").is_empty(), "only the caster's zones");
    let m = combatant_index(&state, "mage");
    let free = state.combatants[m].clone();
    state.combatants[m].conditions.push(sourced(Condition::Restrained, Some("ogre1")));
    assert!(zone::movable(&state, "mage").is_empty(), "restrained gives walk speed 0");
    state.combatants[m] = free;
    state.combatants[m].conditions.push(sourced(Condition::Stunned, Some("ogre1")));
    assert!(zone::movable(&state, "mage").is_empty(), "a stunned caster cannot act");
}

#[test]
fn a_movable_zone_beside_a_fixed_zone_moves_only_itself() {
    let mut state = arena(tentacles());
    act(&mut state, "mage", "tentacles", &["ogre1"]).unwrap();
    to_caster_turn(&mut state);
    assert!(zone::movable(&state, "mage").is_empty(), "no move key, no re-pick");
}

#[test]
fn a_repick_drops_a_member_keeps_its_held_condition_and_fires_enter_for_a_newcomer_only() {
    let mut state = arena(pack());
    act(&mut state, "mage", "pack", &["ogre1"]).unwrap();
    assert_eq!(members(&state), vec!["ogre1".to_string()]);
    to_caster_turn(&mut state);
    assert_eq!(restrained(&state, "ogre1"), 1, "its own end_turn restrained it");
    let before = hp(&state, "ogre1");
    let keep = repick(&mut state, &["ogre1"]);
    assert!(keep.iter().all(|e| e.kind != "zone"), "a kept member fires nothing: {keep:?}");
    assert_eq!(hp(&state, "ogre1"), before);
    let events = repick(&mut state, &["ogre1", "ogre2"]);
    assert_eq!(fired(&events, "ogre2", "enter"), 1, "{events:?}");
    assert_eq!(fired(&events, "ogre1", "enter"), 0, "{events:?}");
    assert!(hp(&state, "ogre2") < 500);
    assert_eq!(members(&state), vec!["ogre1".to_string(), "ogre2".to_string()]);
    let events = repick(&mut state, &["ogre2"]);
    assert!(events.iter().any(|e| e.kind == "zone_leave" && e.message.contains("ogre1")), "{events:?}");
    assert_eq!(members(&state), vec!["ogre2".to_string()]);
    assert_eq!(restrained(&state, "ogre1"), 1, "dropping a member leaves its until-the-spell-ends condition on it");
}

#[test]
fn a_repick_never_takes_the_casters_side_and_obeys_the_once_per_turn_record() {
    let mut state = arena(pack());
    act(&mut state, "mage", "pack", &["ogre1"]).unwrap();
    to_caster_turn(&mut state);
    repick(&mut state, &["ogre1", "pc"]);
    assert_eq!(members(&state), vec!["ogre1".to_string()], "spares: chosen keeps the caster's side out");
    let first = repick(&mut state, &["ogre1", "ogre2"]);
    assert_eq!(fired(&first, "ogre2", "enter"), 1, "{first:?}");
    repick(&mut state, &["ogre1"]);
    let again = repick(&mut state, &["ogre1", "ogre2"]);
    assert_eq!(fired(&again, "ogre2", "enter"), 0, "ogre2 was already affected by pack this turn");
    assert!(again.iter().any(|e| e.kind == "zone_skip" && e.message.contains("ogre2")), "{again:?}");
}

#[test]
fn the_planner_re_picks_a_movable_zone_by_the_area_pick_and_spares_the_casters_side() {
    let constants = crate::tactics::PolicyConstants::default();
    let mut state = arena(pack());
    act(&mut state, "mage", "pack", &["ogre2"]).unwrap();
    to_caster_turn(&mut state);
    let id = state.zones[0].id.clone();
    assert_eq!(movable_zones(&state, "mage"), vec![id.clone()]);
    let mut picked = crate::tactics::zone_repick(&state, &id, &constants).unwrap();
    picked.sort();
    assert_eq!(picked, vec!["ogre1".to_string(), "ogre2".to_string()], "both opponents fit a size class 4 area, and the ally is spared");
    let events = repick_zone(&mut state, &id, &picked, None).unwrap();
    assert_eq!(fired(&events, "ogre1", "enter"), 1, "{events:?}");
    assert_eq!(fired(&events, "ogre2", "enter"), 0, "{events:?}");
    let down = combatant_index(&state, "ogre1");
    state.combatants[down].end_state = EndState::Dead;
    let after = crate::tactics::zone_repick(&state, &id, &constants).unwrap();
    assert_eq!(after, vec!["ogre2".to_string()], "a dead creature is not picked");
}

/// A placed zone that grips one creature at a time: `hold: 1`, a Restrained that a repeat save at `repeat_dc` ends.
fn grip(repeat_dc: i32, timed: bool) -> crate::spell::SpellEffect {
    let mut zone = serde_json::json!({
        "area": {"cube": {"size": 20}}, "origin": "target_point", "on": ["appear", "enter", "start_turn"], "spares": "chosen", "hold": 1,
        "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": false, "no_damage_on_success": true, "damage": [],
            "on_failure": [{"condition": {"condition": "restrained", "duration": {"until_save": {"ability": "dex", "dc": repeat_dc, "concentration": true}}}}]}},
    });
    if timed {
        zone["duration"] = serde_json::json!({"rounds": 2});
        zone["effect"]["saving_throw"]["on_failure"] = serde_json::json!([{"condition": {"condition": "restrained", "duration": "permanent"}}]);
    }
    spell(serde_json::json!({
        "id": "grip", "name": "Grip", "source": "homebrew", "pasted_source": "Grip.",
        "level": 5, "casting_time": "action", "concentration": !timed, "effects": [{"zone": zone}],
    }))
}

fn gripped(repeat_dc: i32) -> EncounterState {
    let mut state = arena(grip(repeat_dc, false));
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    act(&mut state, "mage", "grip", &["ogre1", "ogre2"]).unwrap();
    state
}

#[test]
fn a_held_zone_does_nothing_for_a_second_creature_while_one_is_gripped() {
    let state = gripped(40);
    assert_eq!(restrained(&state, "ogre1"), 1);
    assert_eq!(restrained(&state, "ogre2"), 0, "hold 1: the first Restrained closes the zone");
    assert_eq!(state.zones[0].members, vec!["ogre1".to_string(), "ogre2".to_string()], "ogre2 is still a member");
    assert_eq!(state.combatants[combatant_index(&state, "ogre1")].conditions[0].zone.as_deref(), Some("zone-1"));
}

#[test]
fn the_hold_logs_why_a_moment_did_nothing() {
    let mut state = gripped(40);
    let events = cmd(&mut state, "grip", "ogre2", true).unwrap();
    assert!(events.iter().any(|e| e.kind == "zone_hold" && e.message.contains("ogre2") && e.message.contains("holds 1")), "{events:?}");
    assert_eq!(fired(&events, "ogre2", "enter"), 0, "{events:?}");
}

#[test]
fn a_gripped_creature_counts_wherever_it_is_and_stops_counting_when_it_ends_dies_or_the_zone_ends() {
    let mut state = gripped(40);
    cmd(&mut state, "grip", "ogre1", false).unwrap();
    assert!(!state.zones[0].members.contains(&"ogre1".to_string()));
    cmd(&mut state, "grip", "ogre2", true).unwrap();
    assert_eq!(restrained(&state, "ogre2"), 0, "ogre1 is off the roster but still gripped");

    let freed = combatant_index(&state, "ogre1");
    let kept = state.combatants[freed].conditions.clone();
    state.combatants[freed].conditions.clear();
    cmd(&mut state, "grip", "ogre2", true).unwrap();
    assert_eq!(restrained(&state, "ogre2"), 1, "the condition ended, so the hold reopened");

    let other = combatant_index(&state, "ogre2");
    state.combatants[other].conditions.clear();
    state.zone_fired.clear();
    state.combatants[freed].conditions = kept;
    cmd(&mut state, "grip", "ogre2", false).unwrap();
    cmd(&mut state, "grip", "ogre2", true).unwrap();
    assert_eq!(restrained(&state, "ogre2"), 0, "ogre1 is gripped again and holds the zone");
    state.combatants[freed].end_state = EndState::Dead;
    state.zone_fired.clear();
    cmd(&mut state, "grip", "ogre2", false).unwrap();
    cmd(&mut state, "grip", "ogre2", true).unwrap();
    assert_eq!(restrained(&state, "ogre2"), 1, "a dead creature stops counting");
}

#[test]
fn a_gripped_creature_stops_counting_when_the_zone_ends_but_its_condition_stays() {
    let mut state = arena(grip(40, true));
    act(&mut state, "mage", "grip", &["ogre1", "ogre2"]).unwrap();
    assert_eq!(restrained(&state, "ogre1"), 1);
    let mut events = vec![];
    zone::tick_round(&mut state, &mut events);
    zone::tick_round(&mut state, &mut events);
    assert!(state.zones.is_empty(), "{events:?}");
    let ogre = &state.combatants[combatant_index(&state, "ogre1")];
    assert_eq!((ogre.conditions.len(), ogre.conditions[0].zone.clone()), (1, None), "the permanent condition stays and no longer belongs to a zone");
    let mage = combatant_index(&state, "mage");
    state.combatants[mage].action_economy.action_used = false;
    act(&mut state, "mage", "grip", &["ogre2"]).unwrap();
    assert_eq!(state.zones[0].id, "zone-1", "the id is reused");
    assert_eq!(restrained(&state, "ogre2"), 1, "the old zone's tag does not hold the new zone");
}

fn to_ogre_turn(state: &mut EncounterState, who: &str) -> Vec<EngineEvent> {
    let mut all = Vec::new();
    while state.active_turn.as_deref() != Some(who) {
        all.extend(end_turn(state));
    }
    all
}

#[test]
fn a_creature_that_breaks_free_is_not_saved_again_by_the_zone_that_turn_and_the_hold_reopens_after() {
    let mut state = gripped(1);
    let events = to_ogre_turn(&mut state, "ogre1");
    assert!(events.iter().any(|e| e.kind == "repeat_save" && e.message.contains("ogre1")), "{events:?}");
    assert_eq!(restrained(&state, "ogre1"), 0, "a DC 1 repeat save frees it");
    assert!(events.iter().any(|e| e.kind == "zone_skip" && e.message.contains("ogre1")), "the repeat save counts as the spell's turn: {events:?}");
    to_ogre_turn(&mut state, "ogre2");
    assert_eq!(restrained(&state, "ogre2"), 1, "the hold reopened for the other member");
    assert_eq!(restrained(&state, "ogre1"), 0);
}

#[test]
fn a_creature_that_fails_its_repeat_save_stays_gripped_and_the_hold_keeps_the_other_out() {
    let mut state = gripped(40);
    let events = to_ogre_turn(&mut state, "ogre1");
    assert_eq!(restrained(&state, "ogre1"), 1);
    assert!(events.iter().any(|e| e.kind == "zone_hold" && e.message.contains("ogre1")), "its own hold closes the zone to it: {events:?}");
    let events = to_ogre_turn(&mut state, "ogre2");
    assert_eq!(restrained(&state, "ogre2"), 0);
    assert!(events.iter().any(|e| e.kind == "zone_hold" && e.message.contains("ogre2")), "{events:?}");
}

#[test]
fn a_zone_without_hold_leaves_the_repeat_save_out_of_the_once_per_turn_record() {
    let mut state = arena(tentacles());
    state.settings.rules_vintage = RulesVintage::RepeatSaves;
    act(&mut state, "mage", "tentacles", &["ogre1"]).unwrap();
    let ogre = combatant_index(&state, "ogre1");
    assert_eq!(state.combatants[ogre].conditions[0].zone, None, "only a held zone tags its conditions");
    assert!(state.zone_fired.iter().any(|f| f.creature == "ogre1"), "the cast itself is on the record");
    state.zone_fired.clear();
    zone::note_repeat_save(&mut state, "ogre1", &["zone-1".to_string()]);
    assert!(state.zone_fired.is_empty(), "a zone with no hold is not on the record");
}

fn mending(origin: &str) -> crate::spell::SpellEffect {
    let area = if origin == "self_" { serde_json::json!({"emanation": {"radius": 10}}) } else { serde_json::json!({"cube": {"size": 20}}) };
    spell(serde_json::json!({
        "id": "mending", "name": "Mending", "source": "homebrew", "pasted_source": "Mending.",
        "level": 3, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {"area": area, "origin": origin, "on": ["appear", "enter"], "spares": "opponents", "effect": {"heal": {"dice": "1d4"}}}}],
    }))
}

#[test]
fn an_ally_only_placed_zone_takes_only_the_casters_side_and_the_zone_command_refuses_the_rest() {
    let mut state = arena(mending("target_point"));
    let events = act(&mut state, "mage", "mending", &["ogre1", "pc"]).unwrap();
    assert_eq!(state.zones[0].members, vec!["pc".to_string()], "the opponent is left out");
    assert_eq!(fired(&events, "pc", "appear"), 1, "{events:?}");
    let refused = cmd(&mut state, "mending", "ogre1", true).unwrap_err();
    assert!(refused.to_string().contains("spares"), "{refused}");
    assert!(cmd(&mut state, "mending", "mage", true).is_ok(), "the caster's side may enter");
    assert_eq!(state.zones[0].members, vec!["pc".to_string(), "mage".to_string()]);
}

#[test]
fn an_ally_only_aura_reads_the_bearers_engaged_allies_and_never_an_opponent() {
    let mut state = arena(mending("self_"));
    engage(&mut state, "ogre1", "mage");
    engage(&mut state, "pc", "mage");
    act(&mut state, "mage", "mending", &[]).unwrap();
    assert_eq!(state.zones[0].members, vec!["pc".to_string()]);
    assert!(state.zones[0].fill.is_empty());
}

#[test]
fn a_repick_of_an_ally_only_zone_keeps_its_own_side_and_the_planner_keeps_the_roster() {
    let mut state = arena(mending("target_point"));
    act(&mut state, "mage", "mending", &["pc"]).unwrap();
    state.zones[0].zone.move_ = Some(crate::effect::ZoneMove::WithCaster);
    let events = repick(&mut state, &["ogre1", "pc"]);
    assert_eq!(members(&state), vec!["pc".to_string()], "{events:?}");
    let id = state.zones[0].id.clone();
    let constants = crate::tactics::PolicyConstants::default();
    assert_eq!(crate::tactics::zone_repick(&state, &id, &constants).unwrap(), vec!["pc".to_string()]);
}

#[test]
fn a_tied_ranking_keeps_the_creature_already_in_the_movable_zone() {
    let mut constants = crate::tactics::PolicyConstants::default();
    constants.area_counts.large = 1;
    let mut state = arena(pack());
    act(&mut state, "mage", "pack", &["ogre2"]).unwrap();
    to_caster_turn(&mut state);
    let id = state.zones[0].id.clone();
    let hurt = combatant_index(&state, "ogre2");
    let other = combatant_index(&state, "ogre1");
    state.combatants[other].hp = state.combatants[hurt].hp;
    assert_eq!(members(&state), vec!["ogre2".to_string()]);
    assert_eq!(crate::tactics::zone_repick(&state, &id, &constants).unwrap(), vec!["ogre2".to_string()], "equal rank keeps the member over the lower id");
    state.combatants[other].hp -= 1;
    assert_eq!(crate::tactics::zone_repick(&state, &id, &constants).unwrap(), vec!["ogre1".to_string()], "a lower hit-point fraction outranks the member");
}

#[test]
fn stinking_cloud_takes_a_members_actions_for_the_turn_it_fails_its_save() {
    let mut cloud = crate::spell::SpellBook::srd().unwrap().get("stinking-cloud").unwrap().clone();
    cloud.id = "cloud".into();
    let Effect::Zone(zone) = &mut cloud.effects[0] else { panic!("a zone") };
    let Effect::SavingThrow(save) = zone.effect.as_mut() else { panic!("a save") };
    save.dc = FAIL;
    let mut state = arena(cloud);
    act(&mut state, "mage", "cloud", &["ogre1"]).unwrap();
    end_turn(&mut state);
    assert!(no_actions(&state, "ogre1"));
    let poisoned = |s: &EncounterState| s.combatants[1].conditions.iter().any(|c| c.condition == Condition::Poisoned);
    assert!(poisoned(&state));
    end_turn(&mut state);
    assert!(!poisoned(&state) && !no_actions(&state, "ogre1"));
}

/// A shipped entry under its own id, with every save it makes forced to fail.
fn srd_arena(id: &str) -> EncounterState {
    let mut spell = crate::spell::SpellBook::srd().unwrap().get(id).unwrap().clone();
    fn force(effect: &mut Effect) {
        match effect {
            Effect::Zone(z) => force(&mut z.effect),
            Effect::Area(a) => force(&mut a.effect),
            Effect::SavingThrow(s) => s.dc = FAIL,
            _ => {}
        }
    }
    spell.effects.iter_mut().for_each(force);
    arena(spell)
}

#[test]
fn black_tentacles_restrains_with_an_escape_and_saves_again_at_end_of_turn() {
    let mut state = srd_arena("black-tentacles");
    act(&mut state, "mage", "black-tentacles", &["ogre1"]).unwrap();
    assert_eq!(restrained(&state, "ogre1"), 1);
    let i = combatant_index(&state, "ogre1");
    assert!(state.combatants[i].conditions.iter().any(|c| c.escape.is_some()));
    let hp = state.combatants[i].hp;
    end_turn(&mut state);
    end_turn(&mut state);
    assert!(state.combatants[i].hp < hp, "the end_turn save deals damage again");
    assert_eq!(restrained(&state, "ogre1"), 1);
}

#[test]
fn entangle_restrains_at_the_cast_and_leaves_no_zone() {
    let mut state = srd_arena("entangle");
    act(&mut state, "mage", "entangle", &["ogre1", "ogre2"]).unwrap();
    assert!(state.zones.is_empty());
    for ogre in ["ogre1", "ogre2"] {
        assert_eq!(restrained(&state, ogre), 1);
        let i = combatant_index(&state, ogre);
        assert!(state.combatants[i].conditions.iter().any(|c| c.escape.is_some()));
    }
}

#[test]
fn the_placed_damage_zones_damage_at_the_cast_and_at_a_members_end_of_turn() {
    for id in ["cloudkill", "incendiary-cloud", "insect-plague", "moonbeam"] {
        let mut state = srd_arena(id);
        let i = combatant_index(&state, "ogre1");
        state.combatants[i].hp = 500;
        state.combatants[i].max_hp = 500;
        act(&mut state, "mage", id, &["ogre1"]).unwrap();
        assert_eq!(state.zones.len(), 1, "{id}");
        let cast = state.combatants[i].hp;
        assert!(cast < 500, "{id} appear");
        end_turn(&mut state);
        end_turn(&mut state);
        assert!(state.combatants[i].hp < cast, "{id} end_turn");
    }
}

#[test]
fn conjure_woodland_beings_is_an_aura_that_gives_the_caster_a_disengage_action() {
    let mut state = srd_arena("conjure-woodland-beings");
    engage(&mut state, "mage", "ogre1");
    engage(&mut state, "ogre1", "mage");
    act(&mut state, "mage", "conjure-woodland-beings", &[]).unwrap();
    assert_eq!(state.zones.len(), 1);
    assert!(state.active_modifiers.iter().any(|m| m.bearer.as_deref() == Some("mage") && matches!(&m.target,
        crate::effect::ModifierTarget::ExtraAction { only } if only == &[crate::effect::ExtraActionUse::Disengage])));
}

#[test]
fn a_vanished_bearers_aura_ends_except_for_a_summon_in_an_older_save() {
    let summon = crate::encounter::SummonLink { summoner: "pc".into(), spell_id: "conjure".into(), command: crate::summon::SummonCommand::Free, commanded: false };
    let old = crate::rules_vintage::RulesVintage::Departures.before();
    let current = crate::rules_vintage::RulesVintage::CURRENT;
    for (vintage, link, left) in [(current, None, 0), (current, Some(summon.clone()), 0), (old, None, 0), (old, Some(summon), 1)] {
        let mut state = arena(mending("self_"));
        act(&mut state, "mage", "mending", &["pc"]).unwrap();
        state.settings.rules_vintage = vintage;
        let mage = state.combatants.iter_mut().find(|c| c.id == "mage").unwrap();
        mage.summon = link.clone();
        mage.end_state = EndState::Vanished;
        super::super::zone::prune(&mut state, &mut Vec::new());
        assert_eq!(state.zones.len(), left, "{vintage:?} {link:?}");
    }
}

fn blades() -> crate::spell::SpellEffect {
    spell(serde_json::json!({
        "id": "blades", "name": "Blades", "source": "homebrew", "pasted_source": "Blades.",
        "level": 5, "casting_time": "action", "concentration": true,
        "effects": [{"zone": {
            "area": {"line": {"length": 100, "width": 5}}, "origin": "target_point", "on": ["appear", "enter", "end_turn"], "wall": true,
            "effect": {"saving_throw": {"ability": "dex", "dc": FAIL, "half_on_success": true, "no_damage_on_success": false,
                "damage": [{"dice": "6d10", "type": "force"}]}},
        }}],
    }))
}

#[test]
fn a_wall_member_that_can_move_steps_out_and_one_that_cannot_stays() {
    let mut state = arena(blades());
    act(&mut state, "mage", "blades", &["ogre1", "ogre2"]).unwrap();
    let held = combatant_index(&state, "ogre2");
    state.combatants[held].conditions.push(serde_json::from_value(serde_json::json!({"condition": "restrained", "duration": "permanent"})).unwrap());
    let events = crate::engine::step_out_of_walls(&mut state, "ogre1");
    assert_eq!(kinds(&events), vec!["zone_leave"], "{events:?}");
    assert!(crate::engine::step_out_of_walls(&mut state, "ogre2").is_empty());
    assert_eq!(state.zones[0].members, vec!["ogre2".to_string()]);
}

#[test]
fn a_member_that_cannot_act_stays_in_a_wall_and_no_one_steps_out_of_another_zone() {
    let mut state = arena(blades());
    act(&mut state, "mage", "blades", &["ogre1"]).unwrap();
    let held = combatant_index(&state, "ogre1");
    state.combatants[held].conditions.push(serde_json::from_value(serde_json::json!({"condition": "incapacitated", "duration": "permanent"})).unwrap());
    assert!(crate::engine::step_out_of_walls(&mut state, "ogre1").is_empty());
    let mut state = arena(tentacles());
    act(&mut state, "mage", "tentacles", &["ogre1"]).unwrap();
    state.combatants[held].conditions.clear();
    assert!(crate::engine::step_out_of_walls(&mut state, "ogre1").is_empty());
}

#[test]
fn a_wall_is_a_placed_zone_that_acts_only_at_appear_enter_and_end_turn() {
    let wall = |origin: &str, on: &str| {
        let effect: Effect = serde_json::from_value(serde_json::json!({"zone": {"area": {"cube": {"size": 10}}, "origin": origin, "on": [on], "wall": true,
            "effect": {"damage": {"dice": "1d8", "type": "fire"}}}}))
        .unwrap();
        effect.check_zones(true)
    };
    assert!(wall("target_point", "end_turn").is_ok());
    assert!(wall("self_", "end_turn").is_err());
    assert!(wall("target_point", "start_turn").is_err());
}
