---
id: 013
title: Curve cells carry fingerprints and status names stale rows
type: task
mode: AFK
status: closed
blocked_by: [009, 012]
claimed: false
---

## Question

Put the row fingerprint on every committed curve cell, replace the whole-file stale check with a per-row one, and make `bench baseline status` say exactly which rows are stale. Stamp the committed curve without re-running it.

## Done when

- [x] `data/baseline/curve.json` carries a fingerprint per cell, in the shape ADR 0033 fixes. Its result fields are unchanged: a `jq` diff that ignores the fingerprint fields is empty.
- [x] `bench baseline status` reports, per table, the count of stale rows and names them, through a typed status report. The existing `current` fields still answer, so the verification skill's doctor keeps working.
- [x] A test builds a small table, changes one row's input, and sees exactly that row reported stale. Another shows a version bump stales nothing.
- [x] The pooled CR cells are rebuilt from rows at assembly and equal `build_cells(fixtures)`.
- [x] `calibration.rs:40`, `:218` and `cli.rs:712` are rewritten onto the per-row check with the same meaning. They still pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: A1 (parts c and d), Q1, Q14 (the 45-line nested `json!` status becomes a typed report), the fragile-tests lists.
- Files: `baseline.rs:33-42, 155-164, 199-225` (`stale_reasons`), `:517-558` (`build_cells`), `bench/src/main.rs:1172-1298` (status), `bench-core/tests/calibration.rs:40, 218`, `bench/tests/cli.rs:712`.
- Backfill rule (ADR 0033, point 5): the curve's whole-file stamp is current on `main`, so every cell is stamped from current inputs with no simulation. Do it with a dev-only command, not by hand.
- The journal from ticket 009 now records the row fingerprint as its digest.
- A batch report still says when it was computed against stale data (ADR 0011), by the rule ADR 0033 sets.
- Check that `scripts/curve-tiers.py` and the other readers of `data/baseline/` still parse the file.
- Keep `bench batch` start-up cheap: `baseline check` took 58 ms at the audit. Record the new time.
- Baseline: the file gains fingerprints. No number moves. No regen.

## Scope change from ADR 0033 (ticket 001)

"Stamp the committed curve without re-running it" becomes adoption on differential evidence against the curve's last generation commit (7b0bfff, from git history). Rows exposed to a rule or data change since then are regenerated. Rows record provenance. Add a version-bump test that stales nothing. The monster batch report counts stale rows among those it reads.

## Resolution

Every committed curve cell now carries its row fingerprint, a `provenance` (`fought` or `adopted`) and its fixture hash; the file's `inputs` (epoch, policy, per-level party hashes, knobs, `adopted_from`, `engine_version`) only name which input moved. A row is stale when its fingerprint differs from the one its inputs give now; the engine version is provenance and stales nothing. Pooled CR cells are rebuilt from rows by `Baseline::assemble` and equal `build_cells`. `bench baseline status` is a typed report (`CurveStatus`, `PanelStatus`, `SpellStatus`, `RowCounts`) with `rows {total, stale}` and `stale_rows`; the `current` fields still answer. `calibration.rs` and `cli.rs:712` run on the per-row check.

Stamped by adoption, not regeneration: a hidden `bench baseline stamp-curve` adopted all 6820 rows from 7b0bfff (none exposed to a spell change). Differential evidence: curves generated at `--fights 1` by the 7b0bfff binary and by this branch have identical rows (341 fixtures, 6820 cells); engine, tactics, effect, fixtures and party are byte-identical since 7b0bfff. No number moved, no regen.

Tests: 18 baseline unit tests pass; workspace green except the two known spell-table failures (ticket 008). `baseline check` takes 127 ms on the fast build (60 ms before), because it hashes all 6820 rows; surfaced. Audit: council APPROVE in round 2 (claude 9, gemini 9, gpt skipped). Decision report: [013 report](../assets/013-curve-cells-carry-fingerprints-report.md).

Timing: wall 27m, active 25m, user 0s, wait 0s, blocked 0s | implement 18m, audit 6m (2 rounds), handoff 30s | tools 122 (4 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 155k | cost $4.34 sonnet-5-5 + $0.01 haiku-5-5
