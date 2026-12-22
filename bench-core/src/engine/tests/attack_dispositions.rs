use super::*;
use crate::rules_vintage::RulesVintage;

#[test]
fn blinded_and_petrified_targets_give_advantage() {
    assert_eq!(duel_disposition(|_, c| c[1].conditions.push(sourced(Condition::Blinded, None))), RollDisposition::Advantage);
    assert_eq!(duel_disposition(|_, c| c[1].conditions.push(sourced(Condition::Petrified, None))), RollDisposition::Advantage);
}

#[test]
fn a_restrained_attacker_has_disadvantage() {
    assert_eq!(duel_disposition(|_, c| c[0].conditions.push(sourced(Condition::Restrained, None))), RollDisposition::Disadvantage);
}

#[test]
fn a_blinded_attacker_with_blindsight_keeps_disadvantage() {
    let d = duel_disposition(|b, c| {
        b[0].senses.blindsight = Some(10);
        c[0].conditions.push(sourced(Condition::Blinded, None));
    });
    assert_eq!(d, RollDisposition::Disadvantage);
}

#[test]
fn a_prone_target_gives_advantage_only_within_engagement() {
    let prone = |c: &mut Vec<Combatant>| c[1].conditions.push(sourced(Condition::Prone, None));
    assert_eq!(duel_disposition(|_, c| { prone(c); engage_duel(c); }), RollDisposition::Advantage);
    assert_eq!(
        duel_disposition(|_, c| {
            prone(c);
            c[0].ranges.insert("goblin".into(), RangeBand::Near);
            c[1].ranges.insert("fighter".into(), RangeBand::Near);
        }),
        RollDisposition::Disadvantage
    );
    assert_eq!(duel_disposition(|_, c| { prone(c); c[1].engagement.push("fighter".into()); }), RollDisposition::Advantage);
}

#[test]
fn a_grappled_attacker_rolls_straight_only_against_its_grappler() {
    assert_eq!(duel_disposition(|_, c| c[0].conditions.push(sourced(Condition::Grappled, Some("goblin")))), RollDisposition::Normal);
    assert_eq!(duel_disposition(|_, c| c[0].conditions.push(sourced(Condition::Grappled, Some("ogre")))), RollDisposition::Disadvantage);
    assert_eq!(duel_disposition(|_, c| c[0].conditions.push(sourced(Condition::Grappled, None))), RollDisposition::Disadvantage);
}

#[test]
fn a_frightened_attacker_has_disadvantage_while_it_sees_the_source() {
    let with_ogre = |b: &mut Vec<StatBlock>, c: &mut Vec<Combatant>, source: Option<&str>| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
        c[0].conditions.push(sourced(Condition::Frightened, source));
    };
    assert_eq!(duel_disposition(|b, c| with_ogre(b, c, Some("ogre"))), RollDisposition::Disadvantage);
    assert_eq!(
        duel_disposition(|b, c| {
            with_ogre(b, c, Some("ogre"));
            c[2].conditions.push(sourced(Condition::Invisible, None));
        }),
        RollDisposition::Normal
    );
    assert_eq!(duel_disposition(|b, c| with_ogre(b, c, Some("gone"))), RollDisposition::Normal);
    assert_eq!(
        duel_disposition(|b, c| {
            with_ogre(b, c, Some("ogre"));
            c[2].end_state = EndState::Dead;
        }),
        RollDisposition::Disadvantage
    );
    assert_eq!(duel_disposition(|b, c| with_ogre(b, c, None)), RollDisposition::Disadvantage);
}

#[test]
fn invisible_counts_only_against_an_observer_without_blindsight_or_truesight() {
    let attacker_invisible = |c: &mut Vec<Combatant>| c[0].conditions.push(sourced(Condition::Invisible, None));
    let target_invisible = |c: &mut Vec<Combatant>| c[1].conditions.push(sourced(Condition::Invisible, None));
    assert_eq!(duel_disposition(|_, c| attacker_invisible(c)), RollDisposition::Advantage);
    assert_eq!(duel_disposition(|b, c| { b[1].senses.truesight = Some(120); attacker_invisible(c); }), RollDisposition::Normal);
    assert_eq!(duel_disposition(|b, c| { b[1].senses.blindsight = Some(10); attacker_invisible(c); }), RollDisposition::Normal);
    assert_eq!(duel_disposition(|b, c| { b[1].senses.tremorsense = Some(60); attacker_invisible(c); }), RollDisposition::Advantage);
    assert_eq!(duel_disposition(|_, c| target_invisible(c)), RollDisposition::Disadvantage);
    assert_eq!(duel_disposition(|b, c| { b[0].senses.blindsight = Some(10); target_invisible(c); }), RollDisposition::Normal);
    assert_eq!(duel_disposition(|b, c| { b[0].senses.tremorsense = Some(60); target_invisible(c); }), RollDisposition::Disadvantage);
}

#[test]
fn see_invisible_counts_from_a_trait_or_a_modifier_on_the_observer() {
    let attacker_invisible = |c: &mut Vec<Combatant>| c[0].conditions.push(sourced(Condition::Invisible, None));
    assert_eq!(duel_disposition(|b, c| { sees_invisible_trait(&mut b[1]); attacker_invisible(c); }), RollDisposition::Normal);

    let mut cast = duel(|_, c| attacker_invisible(c));
    see_invisibility(&mut cast, "goblin");
    assert_eq!(disposition(&cast, &cast.combatants[0], &cast.combatants[1], &sword()), RollDisposition::Normal);

    let mut wrong_bearer = duel(|_, c| attacker_invisible(c));
    see_invisibility(&mut wrong_bearer, "fighter");
    assert_eq!(disposition(&wrong_bearer, &wrong_bearer.combatants[0], &wrong_bearer.combatants[1], &sword()), RollDisposition::Advantage);
}

#[test]
fn see_invisible_helps_neither_a_blinded_observer_nor_one_in_darkness() {
    let blinded = duel(|b, c| {
        sees_invisible_trait(&mut b[0]);
        c[0].conditions.push(sourced(Condition::Blinded, None));
    });
    assert_eq!(unseen_reason(&blinded, &blinded.combatants[0], &blinded.combatants[1]).as_deref(), Some("fighter is blinded and cannot see goblin"));

    let mut dark = duel(|b, c| {
        sees_invisible_trait(&mut b[0]);
        c[1].conditions.push(sourced(Condition::Invisible, None));
    });
    assert_eq!(unseen_reason(&dark, &dark.combatants[0], &dark.combatants[1]), None);
    dark.settings.lighting = Lighting::Darkness;
    assert_eq!(unseen_reason(&dark, &dark.combatants[0], &dark.combatants[1]).as_deref(), Some("fighter cannot see goblin in darkness"));
}

#[test]
fn see_invisibility_is_cast_on_the_caster_without_concentration_and_lasts_an_hour_of_rounds() {
    let mut state = duel(|_, c| c[1].conditions.push(sourced(Condition::Invisible, None)));
    state.settings.rules_vintage = RulesVintage::LongDurations;
    state.active_turn = Some("fighter".into());
    let cast = Effect::Cast(crate::effect::Cast { spell_id: "see-invisibility".into(), slot_level: None, upcast: false });
    resolve_effect(&mut state, &mut Stream::from_state(RngState::new(1)), "fighter", cast, &[], &mut vec![]).unwrap();
    assert!(state.combatants[0].concentration.is_none());
    assert!(sees(&state, &state.combatants[0], &state.combatants[1]));
    finish_turn(&mut state).unwrap();
    assert!(sees(&state, &state.combatants[0], &state.combatants[1]), "an hour is 600 rounds, so one turn does not end it");
}

#[test]
fn see_invisible_makes_opportunity_attacks_on_an_invisible_mover_eligible() {
    let mut cast = provoking_encounter(0);
    cast.combatants[0].conditions.push(sourced(Condition::Invisible, None));
    assert!(!opportunity_eligible(&cast, "b", "a"));
    see_invisibility(&mut cast, "b");
    assert!(opportunity_eligible(&cast, "b", "a"));
}

#[test]
fn a_downed_target_counts_as_unconscious_and_prone() {
    for down in [EndState::Unconscious, EndState::Stable] {
        assert_eq!(duel_disposition(|_, c| { c[1].end_state = down; engage_duel(c); }), RollDisposition::Advantage, "{down:?}");
        assert_eq!(
            duel_disposition(|_, c| {
                c[1].end_state = down;
                c[0].ranges.insert("goblin".into(), RangeBand::Far);
                c[1].ranges.insert("fighter".into(), RangeBand::Far);
            }),
            RollDisposition::Normal,
            "{down:?}"
        );
        let state = duel(|_, c| c[1].end_state = down);
        assert!(state.combatants[1].conditions.is_empty(), "nothing is pushed into conditions");
    }
}

#[test]
fn an_engaged_bow_shot_has_disadvantage_and_a_thrown_or_melee_weapon_at_the_engaged_foe_does_not() {
    assert_eq!(shot_disposition(&bow(), |_, c| engage_duel(c)), RollDisposition::Disadvantage);
    assert_eq!(shot_disposition(&bare_attack(Some(5), Some((20, 60))), |_, c| engage_duel(c)), RollDisposition::Normal);
    assert_eq!(shot_disposition(&sword(), |_, c| engage_duel(c)), RollDisposition::Normal);
}

#[test]
fn an_engaged_creature_throwing_at_a_foe_it_is_not_engaged_with_has_disadvantage() {
    let state = duel(|b, c| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
        engage_duel(c);
    });
    let javelin = bare_attack(Some(5), Some((30, 120)));
    let (thrower, goblin, ogre) = (&state.combatants[0], &state.combatants[1], &state.combatants[2]);
    assert_eq!(disposition(&state, thrower, ogre, &javelin), RollDisposition::Disadvantage);
    assert_eq!(disposition(&state, thrower, goblin, &javelin), RollDisposition::Normal);
    assert_eq!(disposition_with(&state, thrower, ogre, &javelin, Within::HeldAnd("ogre")), RollDisposition::Normal, "moving in makes it a melee attack");
    let alone = duel(|b, c| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
    });
    assert_eq!(disposition(&alone, &alone.combatants[0], &alone.combatants[2], &javelin), RollDisposition::Normal, "nobody engaged");
}

#[test]
fn a_shot_from_the_near_band_rolls_straight() {
    let near = |c: &mut Vec<Combatant>| {
        c[0].ranges.insert("goblin".into(), RangeBand::Near);
        c[1].ranges.insert("fighter".into(), RangeBand::Near);
    };
    assert_eq!(shot_disposition(&bow(), |_, c| near(c)), RollDisposition::Normal);
}

#[test]
fn engagement_recorded_only_on_the_enemy_counts_for_close_combat() {
    assert_eq!(shot_disposition(&bow(), |_, c| c[1].engagement.push("fighter".into())), RollDisposition::Disadvantage);
}

#[test]
fn an_engaged_enemy_that_cannot_act_gives_no_close_combat_disadvantage() {
    for condition in [Condition::Incapacitated, Condition::Paralyzed, Condition::Stunned, Condition::Unconscious, Condition::Petrified] {
        // Each of these also gives Advantage against the goblin when it is the target, so the
        // shot goes at a second enemy, the ogre, from an archer engaged only with the goblin.
        let state = duel(|b, c| {
            b.push(test_stat_block("ogre", "Ogre", 30, 11));
            c.push(test_combatant("ogre", "ogre", 30, "enemy"));
            engage_duel(c);
            c[1].conditions.push(sourced(condition, None));
        });
        assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[2], &bow()), RollDisposition::Normal, "{condition:?}");
    }
    for end in [EndState::Unconscious, EndState::Stable, EndState::Dead] {
        let state = duel(|b, c| {
            b.push(test_stat_block("ogre", "Ogre", 30, 11));
            c.push(test_combatant("ogre", "ogre", 30, "enemy"));
            engage_duel(c);
            c[1].end_state = end;
        });
        assert_eq!(disposition(&state, &state.combatants[0], &state.combatants[2], &bow()), RollDisposition::Normal, "{end:?}");
    }
}

#[test]
fn an_engaged_enemy_that_cannot_see_the_archer_gives_no_close_combat_disadvantage() {
    let invisible = |c: &mut Vec<Combatant>| c[0].conditions.push(sourced(Condition::Invisible, None));
    // An unseen archer keeps Invisible's Advantage and takes no close-combat Disadvantage.
    // A goblin with Truesight sees it: Advantage goes and the close-combat source applies.
    assert_eq!(shot_disposition(&bow(), |_, c| { engage_duel(c); invisible(c); }), RollDisposition::Advantage);
    assert_eq!(shot_disposition(&bow(), |b, c| { b[1].senses.truesight = Some(60); engage_duel(c); invisible(c); }), RollDisposition::Disadvantage);
    let blinded = duel(|b, c| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
        engage_duel(c);
        c[1].conditions.push(sourced(Condition::Blinded, None));
    });
    assert_eq!(disposition(&blinded, &blinded.combatants[0], &blinded.combatants[2], &bow()), RollDisposition::Normal);
}

#[test]
fn an_engaged_ally_gives_no_close_combat_disadvantage() {
    let d = shot_disposition(&bow(), |b, c| {
        b.push(test_stat_block("squire", "Squire", 10, 12));
        c.push(test_combatant("squire", "squire", 10, "ally"));
        c[0].engagement.push("squire".into());
    });
    assert_eq!(d, RollDisposition::Normal);
}

#[test]
fn two_engaged_enemies_give_one_disadvantage_that_advantage_cancels() {
    let two = |b: &mut Vec<StatBlock>, c: &mut Vec<Combatant>| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
        engage_duel(c);
        c[2].engagement.push("fighter".into());
    };
    assert_eq!(shot_disposition(&bow(), two), RollDisposition::Disadvantage);
    assert_eq!(
        shot_disposition(&bow(), |b, c| {
            two(b, c);
            c[1].conditions.push(sourced(Condition::Restrained, None));
        }),
        RollDisposition::Normal
    );
}

#[test]
fn disposition_with_reads_close_combat_from_where_the_attacker_is_left() {
    let state = duel(|b, c| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
        engage_duel(c);
    });
    let (archer, ogre) = (&state.combatants[0], &state.combatants[2]);
    assert_eq!(disposition_with(&state, archer, ogre, &bow(), Within::Held), RollDisposition::Disadvantage);
    assert_eq!(disposition_with(&state, archer, ogre, &bow(), Within::Nobody), RollDisposition::Normal);
    let alone = duel(|b, c| {
        b.push(test_stat_block("ogre", "Ogre", 30, 11));
        c.push(test_combatant("ogre", "ogre", 30, "enemy"));
    });
    let (archer, ogre) = (&alone.combatants[0], &alone.combatants[2]);
    assert_eq!(disposition_with(&alone, archer, ogre, &bow(), Within::Held), RollDisposition::Normal);
    assert_eq!(disposition_with(&alone, archer, ogre, &bow(), Within::HeldAnd("ogre")), RollDisposition::Disadvantage);
}

#[test]
fn a_close_combat_shot_names_its_source_on_the_attack_event() {
    let mut state = duel(|b, c| {
        b[0].actions.push(ability("bow", vec![Effect::Attack(bow())], None));
        engage_duel(c);
    });
    let resp = step(&mut state, StepRequest::Action { actor_id: "fighter".into(), action_id: "bow".into(), target_ids: vec!["goblin".into()], slot_level: None, extra: false, choice: None }).unwrap();
    let attack = resp.events.iter().find(|e| e.kind == "attack").expect("attack event");
    assert!(attack.message.ends_with("(Disadvantage: ranged attack in close combat)"), "{}", attack.message);
}

#[test]
fn an_engaged_hit_on_a_paralyzed_target_is_critical() {
    let paralyzed = one_damage_bite(|_, f| f.conditions.push(sourced(Condition::Paralyzed, None)));
    let (after, attack, _) = bite_on(&paralyzed, |n| n == 2);
    assert!(attack.message.contains("(hit) (critical: paralyzed, within 5 feet)"), "{}", attack.message);
    assert_eq!(fighter_of(&after).hp, 98, "a critical rolls the damage dice twice");

    let mut near = paralyzed.clone();
    disengage_bite(&mut near, RangeBand::Near);
    let (after, attack, _) = bite_on(&near, |n| n == 2);
    assert!(attack.message.ends_with("(hit)"), "{}", attack.message);
    assert_eq!(fighter_of(&after).hp, 99);
}

#[test]
fn an_engaged_hit_on_a_downed_pc_is_critical_with_two_failures() {
    let downed = one_damage_bite(|_, f| {
        f.hp = 0;
        f.end_state = EndState::Unconscious;
    });
    let (after, attack, _) = bite_on(&downed, |n| n > 1 && n < 20);
    assert!(attack.message.contains("(critical: unconscious, within 5 feet)"), "{}", attack.message);
    assert_eq!(fighter_of(&after).death_saves.failures, 2);

    let mut far = downed.clone();
    disengage_bite(&mut far, RangeBand::Far);
    let (after, attack, _) = bite_on(&far, |n| n > 1 && n < 20);
    assert!(attack.message.ends_with("(hit)"), "{}", attack.message);
    assert_eq!(fighter_of(&after).death_saves.failures, 1);
}

#[test]
fn damage_to_a_stable_pc_makes_it_dying_with_a_failure() {
    let stable = one_damage_bite(|_, f| {
        f.hp = 0;
        f.end_state = EndState::Stable;
    });
    let mut far = stable.clone();
    disengage_bite(&mut far, RangeBand::Far);
    let (after, _, events) = bite_on(&far, |n| n > 1 && n < 20);
    let fighter = fighter_of(&after);
    assert_eq!((fighter.end_state, fighter.death_saves.failures, fighter.hp), (EndState::Unconscious, 1, 0));
    assert!(events.iter().any(|e| e.message == "fighter is no longer stable"), "{events:?}");

    let (after, _, _) = bite_on(&stable, |n| n > 1 && n < 20);
    assert_eq!((fighter_of(&after).end_state, fighter_of(&after).death_saves.failures), (EndState::Unconscious, 2));

    let mut failing = far.clone();
    failing.combatants[0].death_saves.failures = 2;
    let (after, _, _) = bite_on(&failing, |n| n > 1 && n < 20);
    assert_eq!(fighter_of(&after).end_state, EndState::Dead);
}

#[test]
fn damage_at_or_over_max_hp_kills_a_downed_pc() {
    let downed = |end_state, max_hp, temp_hp| {
        let mut state = one_damage_bite(|_, f| {
            f.hp = 0;
            f.max_hp = max_hp;
            f.temp_hp = temp_hp;
            f.end_state = end_state;
        });
        disengage_bite(&mut state, RangeBand::Far);
        state
    };
    let hit = |n: u32| n > 1 && n < 20;

    let (after, _, events) = bite_on(&downed(EndState::Unconscious, 1, 0), hit);
    assert_eq!(fighter_of(&after).end_state, EndState::Dead);
    assert!(events.iter().any(|e| e.message == "fighter dies from massive damage"), "{events:?}");

    let (after, _, _) = bite_on(&downed(EndState::Unconscious, 2, 0), hit);
    assert_eq!((fighter_of(&after).end_state, fighter_of(&after).death_saves.failures), (EndState::Unconscious, 1));

    let (after, _, _) = bite_on(&downed(EndState::Stable, 1, 0), hit);
    assert_eq!(fighter_of(&after).end_state, EndState::Dead);

    let (after, _, _) = bite_on(&downed(EndState::Unconscious, 1, 1), hit);
    let fighter = fighter_of(&after);
    assert_eq!((fighter.end_state, fighter.death_saves.failures, fighter.temp_hp), (EndState::Unconscious, 1, 0), "temporary HP soaks the hit first");

    let engaged = one_damage_bite(|_, f| {
        f.hp = 0;
        f.max_hp = 2;
        f.end_state = EndState::Unconscious;
    });
    let (after, attack, events) = bite_on(&engaged, hit);
    assert!(attack.message.contains("(critical: unconscious, within 5 feet)"), "{}", attack.message);
    assert_eq!(fighter_of(&after).end_state, EndState::Dead, "the critical's 2 damage meets max HP 2");
    assert!(events.iter().any(|e| e.message == "fighter dies from massive damage"), "{events:?}");
    assert_eq!(fighter_of(&after).death_saves.failures, 0, "massive damage kills without counting failures");

    let soaked = one_damage_bite(|_, f| {
        f.hp = 0;
        f.max_hp = 1;
        f.temp_hp = 1;
        f.end_state = EndState::Unconscious;
    });
    let (after, _, _) = bite_on(&soaked, hit);
    assert_eq!(fighter_of(&after).end_state, EndState::Dead, "1 temporary HP leaves 1 of the critical's 2 damage, meeting max HP 1");
}

#[test]
fn dropping_to_zero_hit_points_ends_concentration_without_a_save() {
    let concentrating = |dying: bool, max_hp: i32| {
        let mut state = one_damage_bite(|b, f| {
            b.dying = dying;
            f.hp = 1;
            f.max_hp = max_hp;
            f.concentration = Some("haste".into());
        });
        disengage_bite(&mut state, RangeBand::Far);
        state
    };
    for (state, natural, end_state) in [
        (concentrating(true, 100), 10, EndState::Unconscious),
        (concentrating(true, 1), 20, EndState::Dead),
        (concentrating(false, 100), 10, EndState::Dead),
    ] {
        let (after, _, events) = bite_on(&state, |n| n == natural);
        let fighter = fighter_of(&after);
        assert_eq!((fighter.end_state, fighter.concentration.as_deref()), (end_state, None), "{events:?}");
        assert!(events.iter().any(|e| e.message == "fighter loses concentration"), "{events:?}");
        assert!(events.iter().all(|e| e.kind != "concentration_save"), "{events:?}");
    }
}

#[test]
fn an_incapacitating_condition_ends_concentration() {
    let condition = |condition| Effect::Condition(crate::effect::ConditionEffect { condition, duration: Duration::Permanent, ends_on_damage: false, source_ability: None, escape: None, while_: vec![] });
    let mut state = caster_and(true, "haste");
    act(&mut state, "mage", "haste", &["other"]).unwrap();
    assert!(state.combatants[0].concentration.is_some());
    let mut events = vec![];
    resolve_effect(&mut state, &mut Stream::from_state(RngState::new(1)), "other", condition(Condition::Stunned), &["mage".to_string()], &mut events).unwrap();
    assert_eq!(state.combatants[0].concentration, None);
    assert!(events.iter().any(|e| e.message == "mage loses concentration"), "{events:?}");
    assert!(!state.active_modifiers.iter().any(|m| m.source.as_deref() == Some("mage") && matches!(m.remaining, Duration::Concentration)), "Haste ends");

    let mut prone = caster_and(true, "haste");
    act(&mut prone, "mage", "haste", &["other"]).unwrap();
    resolve_effect(&mut prone, &mut Stream::from_state(RngState::new(1)), "other", condition(Condition::Prone), &["mage".to_string()], &mut vec![]).unwrap();
    assert!(prone.combatants[0].concentration.is_some(), "Prone doesn't incapacitate");
}

#[test]
fn opportunity_attacks_use_the_sight_rule() {
    let mut truesight = provoking_encounter(0);
    truesight.stat_blocks[1].stat_block.senses.truesight = Some(60);
    truesight.combatants[0].conditions.push(sourced(Condition::Invisible, None));
    assert!(opportunity_eligible(&truesight, "b", "a"));
    assert!(!opportunity_eligible(&truesight, "c", "a"));

    let mut blindsight = provoking_encounter(0);
    blindsight.stat_blocks[1].stat_block.senses.blindsight = Some(10);
    blindsight.combatants[1].conditions.push(sourced(Condition::Blinded, None));
    assert!(opportunity_eligible(&blindsight, "b", "a"));

    let mut blinded = provoking_encounter(0);
    blinded.combatants[1].conditions.push(sourced(Condition::Blinded, None));
    let events = move_combatant(&mut blinded, "a", None, RangeBand::Far, 35, &[], &[]).unwrap();
    assert!(events.iter().any(|e| e.message == "ASSUMPTION b is blinded and cannot see a, so it makes no Opportunity Attack on a"), "{events:?}");
}
