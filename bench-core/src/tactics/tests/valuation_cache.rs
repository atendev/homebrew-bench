use super::*;

fn threats_at_every_level(ctx: &Ctx, ids: &[&str]) -> Vec<f64> {
    (0..=MAX_THREAT_NESTING + 1)
        .flat_map(|level| {
            ctx.threat_nesting.set(level);
            let at_level: Vec<f64> = ids.iter().map(|id| ctx.threat(ctx.combatant(id).unwrap())).collect();
            ctx.threat_nesting.set(0);
            at_level
        })
        .collect()
}

#[test]
fn a_cached_threat_equals_a_fresh_read_at_every_nesting_level() {
    let state = skirmish();
    let constants = PolicyConstants::default();
    let warm = ctx(&state, &constants);
    let first = threats_at_every_level(&warm, &["archer", "brute"]);
    let again = threats_at_every_level(&warm, &["archer", "brute"]);
    assert_eq!(first, again);
    let uncached = ctx(&state, &constants);
    for (level, expected) in first.chunks(2).enumerate() {
        uncached.threat_nesting.set(level as u8);
        let read: Vec<f64> = ["archer", "brute"].iter().map(|id| uncached.threat_parts_fresh(uncached.combatant(id).unwrap()).total).collect();
        assert_eq!(read, expected);
    }
}

#[test]
fn no_threat_survives_a_change_of_state() {
    let mut state = skirmish();
    let constants = PolicyConstants::default();
    let before = {
        let ctx = ctx(&state, &constants);
        ctx.threat(ctx.combatant("brute").unwrap())
    };
    snapshot(&mut state, "brute").actions.push(melee("maul", 5, "4d12"));
    let ctx = ctx(&state, &constants);
    assert!(ctx.threat(ctx.combatant("brute").unwrap()) > before);
}

#[test]
fn a_revived_threat_does_not_read_or_write_the_downed_ones_cached_threat() {
    let mut state = skirmish();
    combatant(&mut state, "archer").end_state = EndState::Dead;
    let constants = PolicyConstants::default();
    let ctx = ctx(&state, &constants);
    let archer = ctx.combatant("archer").unwrap();
    assert_eq!(ctx.threat(archer), 0.0);
    assert!(ctx.revived_threat(archer) > 0.0);
    assert_eq!(ctx.threat(archer), 0.0);
}
