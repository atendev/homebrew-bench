# Report: Correct the stale-baseline note in the spell-lift journey

## What the journey shows (bench 0.1.89, `batch --test-spell sleep`)

| `--fights` | Stale spell baseline warning |
|---|---|
| 2, 20, 101 | yes, 22 of 22 rows placed against |
| 100 | no (no warnings at all) |

`baseline status --spells` on the same checkout: current, 0 stale rows. The run's `--fights` goes into the row fingerprints it compares (`spell_lift.rs`, `table::read_rows_status`); the committed rows were measured at 100.

## Decisions

- **How to correct the check** (implementer). Options: drop the check; invert it at 2 fights (it would fail); keep it and state the real cause. Chose to keep it: it still proves the warning is emitted.
- **Absence at 100 fights** (implementer). Options: add a second recipe step; one sentence. Chose one sentence, verified through `vb`.
- **`lift-warnings` bullet** (implementer). It repeated the wrong claim ("while spell-lift.json lags"), so it was corrected too.

## Verification

Both checks PASS through `vb` (warning present at 2 fights, absent at 100). `cargo test -p bench --test skill`: 5 passed. No baseline data changed.

## Noticed, not changed

The engine's warning text says "an input of the row changed since it was stamped" even when only the run's `--fights` differs.

## Audit

Council APPROVE in round 1, two seats (GPT out of quota): claude 8, gemini 10. Commit gate: skipped, child of wayfinder-master (commit always).

Minor problems declined (claude seat only):

1. The bullet names only `--fights` of the other stale causes. "Inputs that differ from the run's" already covers them.
2. The check's note could suggest only 2 fights triggers the warning. The bullet says any differing input, `--fights` included.
3. Link to `baselines.md` unverified. The file exists in `features/`.
