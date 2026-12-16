---
id: 084
title: Baseline check hashes only the rows asked for
type: task
mode: AFK
status: open
blocked_by: [013]
claimed: false
---

## Question

After [Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md), `bench baseline check` takes about 127 ms on the `fast` build, up from about 60 ms. The cause is `current_curve()`, which hashes all 6,820 curve rows even when the check reads a few. Cut the time back toward 60 ms by hashing only the rows the check asks for.

## Done when

- [ ] `baseline check` hashes only the rows it reads. `baseline status` still checks every row.
- [ ] The output of `baseline check` and `baseline status` is byte-identical before and after, for a clean tree and for a tree with one edited fixture.
- [ ] A test shows the check does not compute the fingerprint of a row it did not ask for (a counter, or a row that would panic if hashed).
- [ ] The before and after time of `baseline check` on the same machine, best of five, goes into `assets/timings.md` with the command and the profile.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: the 013 report, decision 8 and section Surfaced.
- Files: `bench-core/src/baseline.rs` (`current_curve`, `row_status`), `bench/src/main.rs` (the `baseline check` arm). Line numbers drift; find the functions with `grep -n`.
- Overlap: do not share a batch with a ticket that edits `baseline.rs` or `main.rs`. Tickets 010, 016, 017, 082 and 083 do.
- Baseline: moves no numbers. No regen.

## Resolution
