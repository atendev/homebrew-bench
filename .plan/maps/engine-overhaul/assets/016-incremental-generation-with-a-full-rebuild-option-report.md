# 016 decision report: incremental generation with a full rebuild option

Audit: COUNCIL APPROVE, round 4 (auto, two seats). claude 8 | gemini 9 | gpt skipped (Copilot credits 18 <= 20). Rounds: r1 claude DISAPPROVE 6, gemini APPROVE 8; r2 claude DISAPPROVE 6; r3 claude APPROVE 8; r4 gemini APPROVE 9 (confirming, after the test fix).

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| 1 | Shape of the shared interface | one generic loop; a `Regen {mode, selector, prior}` plan each generator consults per unit | `regen.rs`: `Mode`, `Selector`, `Fate`, `Committed`, `Generated {table, reused, ran}`. Each generator splits into units (fixture, panel level, spell), asks `fate`, runs the rest, rebuilds aggregates from rows. | implementer (handoff 0) |
| 2 | Unit with no committed row under a selector | skip; run | Always run, so the table stays whole | implementer |
| 3 | `--full` over a table on disk | start from nothing; keep rows outside the selector | CLI `--full` ignores `--out` (prior `None`); `Regen::full_over` keeps out-of-selector rows for ticket 017 | implementer |
| 4 | File-level `inputs` when nothing ran | refresh from now; keep prior | Keep prior, so an unchanged run is byte-identical (committed curve says 0.1.85 with `adopted_from`) | implementer; claude seat minor, rebutted |
| 5 | Partial regen and the fixture hash | per-cell run; whole fixture | A fixture reruns all 20 rows and restamps its hash with its cells | implementer, per ticket 083 |
| 6 | Done-when #1 for the lift table | commit stamps here; amend wording | Committed lift rows carry no fingerprints until ticket 018 stamps them, and this ticket moves no numbers. Wording amended in the ticket to say the check holds on a stamped table. Proof: after `stamp-spells` on a scratch copy, 0 fights and byte-identical. | main thread; claude seat blocking in r1 and r2, approved r3 |
| 7 | Progress count semantics | rows from journal count as reused; as ran | `ran` counts rows run or resumed from the journal | main thread; gemini minor, declined |

## Verdicts and fixes
- r1: claude blocking (lift evidence): rebutted as decision 6. Gemini minor 3 (panel test did not pin `reused`): fixed, the assertion is now `(reused, ran) == (first.ran - fresh_members, fresh_members)`.
- Final claude minor (done-when #1 reworded): ticket 018 must check the original wording on a real run. Noted here for the master.

## Minor problems declined
- Spell order is `srd_entries` order, not id order (claude): unchanged from before; `--full --fights 1` rows are byte-identical to the 2027cdb binary.
- No spell-table thread-count test (claude): the spell table uses the same `run_journaled` pool the curve test covers.
- Whole-file effects hash reruns all panel levels on any spell edit (gemini): deliberate and conservative.
- Journal-resumed rows count as `ran` (gemini): they ran in an earlier session; the summary is about this table, not this process.

## Verification
- `cargo check --workspace --tests` clean. Unit tests listed in the ticket pass; `cargo test --workspace` fails only on the two lift tests that are red on purpose until ticket 018.
- `--full --fights 1 --threads 4` rows byte-identical to the 2027cdb binary on curve, panel and lift.
- Unchanged repo: 0 fights, byte-identical curve and panel.

## Surfaced
- Panel level currency ignores non-member fixtures | task | blocked-by 016
