---
id: 092
title: Add a test-time guard that lists any test over 10 s
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

Ticket 025's 22 s target slipped because two 80 s tests were added by later tickets and nobody saw them. Add a script or a `verify-homebrew-bench` step that runs `RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time` (this works on the stable toolchain, ticket 088 used it) and lists any test over 10 s, so the next slow test shows up in its own ticket.

## Done when

- [x] One command lists every test over 10 s in the lib and cli binaries, with its time, and exits 0 (a report, not a gate).
- [x] The `verify-homebrew-bench` skill names it in the test-tier section, and `AGENTS.md` or the skill says when to run it (after a ticket that adds or changes a simulation test).

## Notes

- Source: surfaced by [Why cargo test lib and cli run far slower than ticket 006 measured](088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md), whose decision report (`assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`) and per-test times (`assets/088-per-test-times.md`) hold the measurements.
- Skills: `verify-homebrew-bench`.
- Run it under `nice -n 19` and the heavy-job lock, like every test run.
- Baseline: moves no numbers. No regen.

## Resolution

Added `scripts/slow-tests.sh [seconds]`: it runs the bench-core lib and bench cli tests with `RUSTC_BOOTSTRAP=1 ... --report-time` under `nice` and the heavy-job lock, lists every test over 10 s with its time, slowest first, and exits 0 (an INCOMPLETE header marks a failed build or test). `verify-homebrew-bench` section 6 names it, and AGENTS.md says to run it after a ticket that adds or changes a simulation test. A first run found 8 tests over 10 s, two of them spell_lift tests that ticket 094 owns. Report: `assets/092-a-test-time-guard-report.md`.

Timing: wall 9m, active 9m, user 0s, wait 0s, blocked 0s | implement 8m | tools 13 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 72k | cost $0.41 sonnet-5-5 + $0.01 haiku-5-5
