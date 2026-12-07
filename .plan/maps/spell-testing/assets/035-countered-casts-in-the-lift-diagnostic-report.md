# Countered casts in the lift diagnostic: decision report

Engine 0.1.52, policy v6 (unchanged).

## Decisions

All were made by the implementer. The ticket and [Counter pricing](../tickets/022-counter-pricing.md) fixed only the field name and where it appears.

| # | Question | Options | Choice | Why |
|---|---|---|---|---|
| 1 | Is a countered cast still a cast? | keep in `casts`; take it out | keep | `casts` already counted it, so `countered <= casts` and no existing number moves |
| 2 | Per-cast divisor | every cast; only casts that resolved | every cast | unchanged figures; the cast was spent and delivered nothing |
| 3 | Damage after a countered cast in the same plan | credit it to the countered cast; credit nothing | nothing | a cancelled spell delivers nothing; no committed number changes |
| 4 | Rows with no count | omit on `not_measured`, 0 on `never_cast`; always 0 | follow `casts` | "not measured" is never zero (ADR 0020) |
| 5 | `report.txt` | always `Casts: N, M countered`; only when M > 0 | always when the row has a count | absence then never has to be read as zero |
| 6 | Table schema version | bump; keep 1 | keep 1 | an added optional field; the engine fingerprint already marks old tables stale |
| 7 | Engine version | bump to 0.1.52; no bump | bump | the output and the embedded table change; the master renumbers at merge |

## Evidence

- The batch test `a_countered_party_cast_counts_as_a_cast_and_as_countered` failed before the counting code (0 counted, 6 log lines) and passes after it.
- `cargo test`: 678 passed, 1 ignored.
- Regeneration commands, in order, each under `nice -n 19`: `bench baseline generate --threads 4`, `bench baseline panel --threads 4`, a release rebuild, `bench baseline generate --spells --threads 4`.
- With `countered` and `engine_version` removed, the old and new `curve.json`, `spell-panel.json` and `spell-lift.json` are identical.
- `spell-lift.json`: 355 rows, 287 with `countered`, 19 above zero, 927 countered of 70,910 casts. The highest share is Cone of Cold at party level 13 (187 of 410).
- `cargo test` was run again in the pickup thread at `570f0c3`: 678 passed, 0 failed, 1 ignored.

## Audit

Council APPROVE at round 2 of 5, auto mode, all three seats: claude 9, gemini 9, gpt 10. No minor problems were declined.

| Problem | Raised by | Outcome |
|---|---|---|
| No evidence of the regeneration thread count | gpt (blocking), gemini (minor), round 1 | Rebutted with the building session's logged command, all `--threads 4`, exit 0. Both dropped it in round 2 |
| CHANGELOG 0.1.52 bullet glued to the 0.1.49 bullet | claude, gemini (minor), round 1 | Fixed. The missing newline was already on the base commit, between the 0.1.51 and 0.1.49 bullets |

Round 1 scores: claude APPROVE 8, gemini APPROVE 8, gpt DISAPPROVE 7.

## Gates

The runner's commit gate was answered by the master's brief (commit, no question, the master merges). CI was skipped on the same instruction.
