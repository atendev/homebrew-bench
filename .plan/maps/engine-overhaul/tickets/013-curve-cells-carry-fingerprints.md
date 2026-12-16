---
id: 013
title: Curve cells carry fingerprints and status names stale rows
type: task
mode: AFK
status: open
blocked_by: [009, 012]
claimed: false
---

## Question

Put the row fingerprint on every committed curve cell, replace the whole-file stale check with a per-row one, and make `bench baseline status` say exactly which rows are stale. Stamp the committed curve without re-running it.

## Done when

- [ ] `data/baseline/curve.json` carries a fingerprint per cell, in the shape ADR 0033 fixes. Its result fields are unchanged: a `jq` diff that ignores the fingerprint fields is empty.
- [ ] `bench baseline status` reports, per table, the count of stale rows and names them, through a typed status report. The existing `current` fields still answer, so the verification skill's doctor keeps working.
- [ ] A test builds a small table, changes one row's input, and sees exactly that row reported stale. Another shows a version bump stales nothing.
- [ ] The pooled CR cells are rebuilt from rows at assembly and equal `build_cells(fixtures)`.
- [ ] `calibration.rs:40`, `:218` and `cli.rs:712` are rewritten onto the per-row check with the same meaning. They still pass.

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

