# 094 Shrink ticket 020's two stored-control lib tests: decision report

## Decisions

1. **Cut the panel or `#[ignore]` the tests?** Options: cut to a small panel, or move to the slow tier. Chose the cut (main thread): both tests drop under 2 s and stay in the default tier. Audit: APPROVE, 8/10, round 1, single-mode (haiku).
2. **Which cut?** Same as ticket 089: every level's `single` truncated to one member, `group` cleared, and `skip_levels` set to every level but `headline_party_level(3)`. Two helpers (`one_member_panel`, `one_level_spec`) are shared by the two tests, and `stored_controls` builds on them.
3. **Properties kept.** All assertions are unchanged: stored bits read and equal the live row, `live_summary` is `None`, cooked bits are read; stale fingerprint, other fight count, missing row and non-clause assumption each run live and warn, and a forced live control does not warn. The first test already asserts the stored rows are non-empty, so the cut cannot pass vacuously.

## Measurements (fast profile, 4 test threads, shared machine)

- `a_current_stored_control_is_read_and_gives_the_row_a_live_control_gives`: about 137 s before, 0.76 s after.
- `a_stale_or_unservable_stored_control_runs_live_and_says_so`: about 270 s before, 1.13 s after.
- `cargo test -p bench-core --lib`: 1060 passed, 0 failed, finished in 6.57 s (about 300 s before). Slowest test: 1.9 s.

## Declined minor problems (4)

- Timing evidence is not in the diff: it is recorded here and in the ticket.
- Narrower coverage (other levels, group members): the ticket asks for exactly this cut.
- Reuse 089's inline cut in its own test: leaves 089's test untouched; the duplicated lines are four.
- `(1..=20)` level range: matches 089's cut and the engine's level range.

## Surfaced

- None.
