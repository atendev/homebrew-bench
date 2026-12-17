---
id: 088
title: Why cargo test lib and cli run far slower than ticket 006 measured
type: research
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

[Shrink the slow simulation tests](006-shrink-the-slow-simulation-tests.md) recorded the bench-core lib test binary at 15.2 s and the bench cli test binary at 3.6 s. [Drift checks move to the canary](025-drift-checks-move-to-the-canary.md) measured them at about 105 s and about 101 s on a quiet checkout, the same before and after its own change. What made them 7x and 28x slower since ticket 006? Name the tests or the change that account for the time, and say what would bring the whole `cargo test` back to the ticket 025 target of about 22 s.

## Done when

- [ ] The per-test times of the lib and cli binaries are measured (release-like settings off, as `cargo test` runs them), and the tests that hold most of the time are named.
- [ ] The cause of the jump since ticket 006 is found: a test that grew, a new test, a debug-build cost, or a change in a shared helper. The commit that introduced it is named when git history shows one.
- [ ] A recommendation: which tests move to the slow tier, shrink, or go, and the new tickets for it. This ticket changes no code.

## Notes

- Skills: `verify-homebrew-bench`, `why`.
- Source: surfaced by [Drift checks move to the canary](025-drift-checks-move-to-the-canary.md); its decision report and `assets/timings.md` hold the before and after table.
- Method: `cargo test -p bench-core --lib -- --report-time` needs nightly; on stable use `--test-threads 1` with a per-test timing wrapper, or run the binary with `-- --list` and time the heaviest names one by one. Run under `nice -n 19` and the heavy-job lock.
- Baseline: moves no numbers. No regen.

## Resolution

