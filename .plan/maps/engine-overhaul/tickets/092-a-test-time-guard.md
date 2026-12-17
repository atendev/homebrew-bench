---
id: 092
title: Add a test-time guard that lists any test over 10 s
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Ticket 025's 22 s target slipped because two 80 s tests were added by later tickets and nobody saw them. Add a script or a `verify-homebrew-bench` step that runs `RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time` (this works on the stable toolchain, ticket 088 used it) and lists any test over 10 s, so the next slow test shows up in its own ticket.

## Done when

- [ ] One command lists every test over 10 s in the lib and cli binaries, with its time, and exits 0 (a report, not a gate).
- [ ] The `verify-homebrew-bench` skill names it in the test-tier section, and `AGENTS.md` or the skill says when to run it (after a ticket that adds or changes a simulation test).

## Notes

- Source: surfaced by [Why cargo test lib and cli run far slower than ticket 006 measured](088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md), whose decision report (`assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`) and per-test times (`assets/088-per-test-times.md`) hold the measurements.
- Skills: `verify-homebrew-bench`.
- Run it under `nice -n 19` and the heavy-job lock, like every test run.
- Baseline: moves no numbers. No regen.

## Resolution

