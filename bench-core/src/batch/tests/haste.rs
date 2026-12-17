use super::*;

/// An ogre with 400 HP that the standard caster's spells can't hurt or control, so it ranks
/// another PC first and the caster hastes.
fn hasting_ogre() -> StatBlock {
    use crate::stat_block::{Condition, DamageType};
    let mut ogre = fixture("ogre");
    ogre.hit_points.average = 400;
    ogre.damage_immunities = vec![DamageType::Fire, DamageType::Force, DamageType::Thunder, DamageType::Lightning, DamageType::Cold];
    ogre.condition_immunities = vec![Condition::Charmed, Condition::Incapacitated, Condition::Paralyzed, Condition::Unconscious];
    ogre
}

fn turn_log(state: &mut EncounterState, actor: &str) -> String {
    state.active_turn = Some(actor.into());
    let mut log = Log::new(true);
    let mut damage = 0;
    take_turn(state, actor, &PolicyConstants::default(), &mut log, &mut damage);
    log.finish().unwrap()
}

/// The level 5 caster takes its turn against the hasting ogre and hastes the striker.
fn striker_hasted_by_the_caster() -> EncounterState {
    let mut state = level_five_fight(hasting_ogre());
    let log = turn_log(&mut state, "standard-caster-05");
    assert!(log.contains("DECISION standard-caster-05 action: haste -> standard-striker-05 | reason: haste on standard-striker-05 (+2 AC"), "{log}");
    state
}

#[test]
fn a_hasted_striker_makes_one_extra_attack_per_turn_and_never_a_multiattack() {
    let mut state = striker_hasted_by_the_caster();
    let log = turn_log(&mut state, "standard-striker-05");
    let extras: Vec<&str> = log.lines().filter(|l| l.contains("DECISION standard-striker-05 extra action:")).collect();
    assert_eq!(extras.len(), 1, "{log}");
    assert!(extras[0].contains("extra action: longbow ") || extras[0].contains("extra action: shortsword "), "{log}");
    assert!(log.contains("standard-striker-05 uses its extra action"), "{log}");
    assert!(!log.contains("extra action: multiattack"), "{log}");
}

#[test]
fn when_haste_ends_the_striker_loses_its_next_turn() {
    let mut state = striker_hasted_by_the_caster();
    let events = engine::end_concentration(&mut state, &["standard-caster-05".to_string()]).unwrap();
    assert!(events.iter().any(|e| e.message == "haste ends on standard-striker-05"), "{events:?}");
    let log = turn_log(&mut state, "standard-striker-05");
    assert!(log.contains("DECISION standard-striker-05 action: no legal plan"), "{log}");
    assert!(!log.contains("extra action"), "{log}");
}

#[test]
fn a_failed_extra_action_is_reported_as_a_lost_extra_action() {
    let mut s = spec(hasting_ogre(), vec![5], 6);
    for pc in s.party.get_mut(&5).unwrap().iter_mut().filter(|b| b.id == "standard-striker-05") {
        for a in pc.actions.iter_mut() {
            set_damage_dice(a, "70");
        }
    }
    let report = run(&s).unwrap();
    let rows = failure_rows(&report);
    assert!(rows.iter().any(|r| r.contains("the extra action was lost")), "{rows:?}");
}

