# 089 Shrink the shared-control lib test: decision report

## Decisions

1. **Cut the panel or `#[ignore]` the test?** Options: cut to a small panel, or move to the slow tier. Chose the cut (main thread): it keeps the property in the default tier. Audit: APPROVE, 8/10, round 1.
2. **Which cut?** Options: truncate members only (4 members: 2 single + 2 group, 5.9 s at 2 fights, 4.8 s at 1 member each of single and group); 1 fight (row goes unmeasured, test fails); one single member and no group members. Chose one level, one single member, 2 fights (3.4 s). Main thread, by measurement.
3. **Which level?** `headline_party_level(3)` (party level 5): bane's level-3 upcast row and fireball's headline row share one control, so reuse is still exercised. Levels are cut with `LiftSpec.skip_levels` (no panel level is removed), and the other levels' members are truncated.
4. **Guards against a vacuous pass.** Added `after_fireball > 0` and exactly one Measured row in the own run. The equality assert on serialized rows is unchanged.

## Measurements (debug, 4 threads, other tickets' builds sharing the machine)

- The test alone: 80.1 s before, 3.4 s after.
- `cargo test -p bench-core --lib`: 300 s to 309 s after, not the ~38 s the ticket expected. Per-test times show why: `a_stale_or_unservable_stored_control_runs_live_and_says_so` takes 270 s and `a_current_stored_control_is_read_and_gives_the_row_a_live_control_gives` 137 s (ticket 020's tests, both run the full panel at 2 fights through `stored_controls`). They run in parallel, so they set the lib wall time. Third is 15 s. With them skipped the lib is about 20 s of wall time.
- Full workspace: 1154 passed, 0 failed, 3 ignored.

## Declined minor problems (3)

- `assert_eq!(added, 0)` instead of `added < own_len`: unproven, and the existing form is the original assertion.
- Count Measured rows in `warm`: the row equality already covers it.
- Rename the test: the name still states the property.

## Surfaced

- Shrink ticket 020's two stored-control lib tests (270 s and 137 s on the full panel).
