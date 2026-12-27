# Decision report: 060 Round durations after the source leaves initiative

Build ticket, auto mode under wayfinder-master, one implementer (main thread, sonnet). Council audit: claude (haiku) and gpt seats; gemini skipped (weekly quota used up). Used the runner's gate, not the repo's own ticket loop.

## Decisions

| # | Question | Options | Choice | Made by |
|---|---|---|---|---|
| 1 | How to keep `started_round + N` after source ticks | (a) a new stored end-round field on `ActiveModifier` and `ConditionInstance`, like `PendingDelayed.fallback_round`; (b) each source tick also moves `started_round` on by one | (b): `started_round + remaining` is invariant under a tick, `lapsed` is the only reader and ignores `started_round` for a source still in the order, and (a) would touch about 30 struct literals and the serialized form | implementer |
| 2 | Reproduce first | test before fix | `a_rounds_duration_ends_at_its_start_round_plus_n_after_the_source_leaves` (rounds 3, started 1, mage ticks once in round 2 then leaves the order). Before the fix it failed at round 3 with `(0, 0)` against `(1, 1)`; after, it passes and the effect ends at round 4. Covers a modifier and a condition | implementer |
| 3 | Do fights change | regenerate baselines or not | Batch sets the initiative order once (`engine.rs:197`); only live `bench remove` (`live.rs:1249`) takes a source out. No batch cell can move. Regenerated anyway for the version bump | implementer |
| 4 | Version | bump or not | Engine 0.1.72 to 0.1.73: live warns on a recorded engine version that differs, and a refold of a saved live fight can now differ in this edge | implementer |
| 5 | Baseline regeneration | panel, then curve, then `--spells`, release binary, `nice -n 19`, `--threads 4` | `git diff -U0 data` shows exactly three changed lines, all `engine_version` 0.1.72 to 0.1.73 in `curve.json`, `spell-lift.json`, `spell-panel.json`. No cell or win count moved | implementer |
| 6 | Records | ADR 0005 bullet after the round-durations bullet, CHANGELOG entry, field doc comments | all written | implementer |

## Tests

One new test (above). `cargo test`: all pass (784 in `bench-core`, plus 39, 10, 5, 10 in the other suites).

## Audit

Round 1: gpt 9 APPROVE, no problems. claude 7 DISAPPROVE for missing evidence only (baseline diff not yet shown, red run not shown, other `started_round` readers not listed). All three answered with evidence in round 2: the data diff, the red run output, and a grep showing the only non-test readers are the two `lapsed` calls at `engine.rs:2483` and `:2491`.
Round 2: claude 8 APPROVE. Final: `COUNCIL APPROVE | round 2 | claude 8 | gemini skipped | gpt 9`.

Declined minor problems: one. The claude seat noted serialized state (saved live state, debug output) now shows the shifted `started_round`. Declined: it is documented on both fields, nothing reads it outside `lapsed`, and a saved live fight refolds from its recorded actions under the engine version warning.

Skipped gates: the commit question to the user (the master's brief says commit without asking); CI (the master runs it on the merged batch).
