---
id: 093
title: Research a test opt-level for bench-core alone
type: research
mode: AFK
status: open
blocked_by: []
claimed: false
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

