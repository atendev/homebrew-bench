---
id: 084
title: Baseline check hashes only the rows asked for
type: task
mode: AFK
status: closed
blocked_by: [013]
---

## Question

After [Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md), `bench baseline check` takes about 127 ms on the `fast` build, up from about 60 ms. The cause is `current_curve()`, which hashes all 6,820 curve rows even when the check reads a few. Cut the time back toward 60 ms by hashing only the rows the check asks for.

## Done when

- [x] `baseline check` hashes only the rows it reads. `baseline status` still checks every row.
- [x] The output of `baseline check` and `baseline status` is byte-identical before and after, for a clean tree and for a tree with one edited fixture.
- [x] A test shows the check does not compute the fingerprint of a row it did not ask for (a counter, or a row that would panic if hashed).
- [x] The before and after time of `baseline check` on the same machine, best of five, goes into `assets/timings.md` with the command and the profile.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: the 013 report, decision 8 and section Surfaced.
- Files: `bench-core/src/baseline.rs` (`current_curve`, `row_status`), `bench/src/main.rs` (the `baseline check` arm). Line numbers drift; find the functions with `grep -n`.
- Overlap: do not share a batch with a ticket that edits `baseline.rs` or `main.rs`. Tickets 010, 016, 017, 082 and 083 do.
- Baseline: moves no numbers. No regen.

## Resolution

Closed as moot. `bench baseline check` is a clap alias of `status` (`bench/src/main.rs`), so it reads all 6,820 rows by design and its output is byte-identical to `status`. The one subset reader, `compare`, already calls `row_status(now, Some(&levels))`, which filters on the asked levels before it computes parts or a hash. A test, `a_subset_check_reads_only_the_levels_it_asks_for`, passes on the current code and fails with the filter removed. Done-when items 1 and 3 are met by that filter and the test. Items 2 and 4 are met trivially: no output changed, and the before and after are the same 146 ms (best of five, `fast`, see `assets/timings.md`). No code outside the test changed, no regen. Decision report: [084 report](../assets/084-baseline-check-hashes-only-the-rows-asked-for-report.md).

Timing: wall 9m, active 5m, user 0s, wait 3m, blocked 0s | implement 9m | tools 46 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 115k | cost $1.17 sonnet-5-5 + $0.01 haiku-5-5
