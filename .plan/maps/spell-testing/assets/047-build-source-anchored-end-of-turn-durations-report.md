# Decision report: Build source-anchored end-of-turn durations (047)

Branch `t3/source-anchored-turn-durations-1` (from `t3/source-anchored-turn-durations` at 4f1567b). Engine 0.1.64. Council: auto mode, full (claude, gemini, gpt), round 1, APPROVE.

## Decisions

| # | Question | Options | Choice | By |
|---|----------|---------|--------|----|
| 1 | Where does the new expiry live? | inline in `end_of_turn`; a helper keyed on `source` | `end_source_turn(state, source, passing, events)`, called from `end_of_turn` (bearer's own turn end, so a self effect expires with the other expiries before repeat saves), from the `start_next_turn` passed loop, and from the felled-`next` branch. Returns the ended modifiers for `on_end`. | implementer |
| 2 | Converting `until_end_of_source_next_turn` | convert in `start_of_turn` keyed on bearer; keyed on source | Keyed on source in `start_of_turn`; the active creature in `passed` only converts, its real turn end ends the effect. | implementer |
| 3 | Downed-source skipped slot | ignore without `round_durations`; always process | The `passed` loop moved out of the `round_durations` guard. Only the `tick_source_rounds` call stays guarded. A skipped slot converts and ends the new unit in one step. | implementer |
| 4 | Source None or not in the order | never expire; round clock | Both variants end once `round >= started_round + 1`, in `expire_long_durations`, whose early return was removed. It runs with both settings false and covers a source that leaves the order after conversion. | implementer |
| 5 | Tactics horizon | catch-all; explicit arms | Explicit arms: 1 for `until_end_of_source_next_turn`, 0 for `until_end_of_source_turn`, no catch-all. **Policy version is v8, not v5** (the ticket text was stale). Test added. | implementer |
| 6 | Cast-card wording | print "until the end of the caster's next turn"; print "at the end of the caster's ..." | "at the end of the caster's next turn" / "...caster's turn", because only delayed clocks print on the card. | implementer |
| 7 | `pre_cast::stays` | change; leave | Unchanged. Both new units stay, like `until_end_of_next_turn`. | implementer |
| 8 | `check_delayed` | accept the units as a delay; refuse | Still refuses them as a delay. | implementer |
| 9 | Baselines | regenerate; edit version lines only | Only the `engine_version` line of `curve.json`, `spell-lift.json`, `spell-panel.json` edited. No SRD entry uses the units, so outputs are unchanged. | implementer |
| 10 | Test 11 refold | serde round trip only; add a `live.rs` `fold` test | Added `a_state_holding_both_source_units_refolds_to_the_live_state_and_hashes`: both units on modifiers and conditions, four end-turns, `replay` matches, `fold` of the initial snapshot gives the same `game_hash` and last recorded hash. | implementer |
| 11 | End-of-turn order test (Notes) | skip as optional; test it | Added `a_source_expiry_at_the_bearers_own_turn_end_runs_before_the_repeat_saves`. Covers the stored form only: a next-turn unit landed on the source's own turn does not expire that turn, by design. | implementer, after claude seat minor 1 |

## Audit

Round 1, all three seats, no blocking problems.

| Seat | Verdict | Score |
|------|---------|-------|
| claude | APPROVE | 8 |
| gemini | APPROVE | 8 |
| gpt | APPROVE | 9 |

Minor problems and their handling:

- claude 1, the end-of-turn order has no test: fixed (decision 11).
- claude 2, "714+ tests pass" is asserted, not shown: declined. The full `cargo test --workspace` run is in this branch's history: 716 core tests pass after the fixes.
- claude 3, the `_ =>` catch-all kept in `cast_card::delayed_line`: declined. It is not part of the ticket and does not touch the new units.
- gemini 1, `passed.len() - usize::from(stopped)` could underflow on an empty initiative order: fixed. `skipped` is now captured before the stopped slot is pushed.
- gemini 2, `end_source_turn` emitted `condition_expire` with the source as actor and target: fixed. It now names the bearer, like `end_of_turn`.
- gpt: none.

The fixes for the minors landed after the seats' verdicts. They are small, the full suite passes, and they were not re-sent to the council. That is one declined re-check, flagged here for the reviewer. Declined: 2 minor problems.

## Left for the master

- Another build (058) also bumps the engine version to 0.1.64. At the batch merge keep both CHANGELOG lines and take the next free version.
