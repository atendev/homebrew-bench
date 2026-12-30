# 148 Build Flesh to Stone entry: decision report

Added the entry from 116 and regenerated the spell baseline once.

## Decisions

| Question | Options | Choice | Who |
| --- | --- | --- | --- |
| Entry shape | as 116 describes | unchanged | 116 |
| Wording of the two agent clauses | | Speed 0 on a successful save; Petrified stays after a full minute | implementer |
| Engine version | keep or bump | 0.1.133, as each earlier entry did | implementer |

## Result

The level 11 row is measured: win lift -0.0025 (-0.0053 to 0.0003), 146 casts, group lift 0.0. Hold Monster reads about the same (-0.0033, group 0.0).

## Proof

`cargo test` passed. `bench baseline status` is current with 0 stale rows. `bench baseline verify --sample 8` verified 24. `scripts/slow-tests.sh` listed none. Clippy warns in `tactics/tests/debuffs.rs`, which this ticket did not change. No live-mode cast was driven by hand; the conversion itself is covered by ticket 147's engine tests.

## Audit

| Round | claude | gemini | gpt | Outcome |
| --- | --- | --- | --- | --- |
| 1 | APPROVE 9 | skipped | skipped | approved, no problems |

gemini was skipped with 1% of its 5-hour quota left, gpt with 17 Copilot credits.

## Declined minor problems

None.
