---
id: 093
title: Research a test opt-level for bench-core alone
type: research
mode: AFK
status: closed
blocked_by: []
---

## Question

In `--profile fast` the lib tests take 12.7 s against 106 s in debug (8x faster), but ticket 024 rejected `opt-level = 2` for every dependency because of compile time. Does `[profile.test] opt-level = 1` (or a package override for `bench-core` alone) get the lib near 13 s at a small compile cost? Measure clean and incremental build time and test time for opt-level 1 and 2 on `bench-core` only, and say whether it is worth it.

## Done when

- [ ] Measured: clean build time, incremental rebuild time after a one-line edit in `bench-core`, and lib and cli test time, for the debug baseline and for opt-level 1 and 2 on `bench-core` only.
- [ ] A recommendation with the numbers, and a new ticket if it is worth doing. This ticket changes no code.

## Notes

- Source: surfaced by [Why cargo test lib and cli run far slower than ticket 006 measured](088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured.md), whose decision report (`assets/088-why-cargo-test-lib-and-cli-run-far-slower-than-ticket-006-measured-report.md`) and per-test times (`assets/088-per-test-times.md`) hold the measurements.
- Skills: `verify-homebrew-bench`.
- Run every build and test under `nice -n 19` and the heavy-job lock, and note the load average with each timing.
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 1h17m, active 1h17m, user 0s, wait 0s, blocked 0s | setup 1h13m, audit 3m (1 round) | tools 36 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 91k | cost $0.82 sonnet-5-5 + $0.01 haiku-5-5

Worth doing at opt-level 2, not 1. Setting `[profile.dev.package.bench-core] opt-level = 2` cut the lib tests 305 s to 44 s (6.9x) and the cli tests 90 s to 52 s, for a clean build of 79 s against 29 s. Incremental rebuild stays about 5 s. Opt-level 1 gave 115 s and 59 s at a 62 s clean build. The same day `--profile fast` took 35.5 s on the lib, so opt-level 2 is within 1.24x of fast. Absolute times were 2.8x slower than ticket 088's because the machine was loaded; the ratios match. Full table, load averages and caveats: `assets/093-research-a-bench-core-test-opt-level-report.md`. New ticket surfaced: set the opt-level 2 override and prove no outcome moves.
