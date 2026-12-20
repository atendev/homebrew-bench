---
id: 022
title: Baseline tables leave bench-core
type: task
mode: AFK
status: closed
blocked_by: [018]
---

## Question

`bench-core/build.rs` embeds `data/baseline/*` (a 1.7 MB curve) into the engine crate. So every regen write recompiles all of bench-core in both profiles (about 33 s release plus 21 s test) and relinks every test binary, although no Rust changed. Embed the three tables in the `bench` binary crate instead, and pass them into the engine as values.

## Done when

- [ ] After `touch data/baseline/curve.json`, `nice -n 19 cargo build --release` does not print `Compiling bench-core`. The time is recorded (expected about 8 s against 33 s).
- [ ] The same holds for `cargo test --no-run` (21 s today).
- [ ] From a folder outside the repo, the built binary still answers `bench baseline status --spells` and a `bench batch` comparison from its embedded tables (ADR 0013).
- [ ] bench-core tests that need the committed tables read them from disk through one helper.
- [ ] ADR 0013 has one line saying the data is embedded by the binary crate, for shipped reads.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: Q6 (second half), A7 (first step). Conflict C7 in [merge notes](../assets/merge-notes.md).
- Files: `bench-core/build.rs:25-50`, `bench-core/src/embedded.rs`, `baseline.rs:142-170`, the embedded accessors in `spell_panel.rs` and `spell_baseline.rs`, a new `build.rs` in `bench/` or a leaf `bench-data` crate that only `bench` depends on.
- Shape: bench-core takes the tables through a small reference-data interface. Ticket 023 widens the same interface to fixtures, party and effects, so name it for that.
- The verification skill's doctor checks that the binary is newer than `data/`. Keep that check true.
- Baseline: moves no numbers. No regen.

## Resolution

Baseline tables now embed in `bench/build.rs` and reach bench-core as `embedded::ReferenceData` through `install()`; tests read them from disk with `embedded::install_from_disk()`. Touching `curve.json` rebuilds only `bench` (release 10.9 s, test 1.1 s). No numbers moved. Ticket 023 widens `ReferenceData`. The verify doctor scans `bench/build.rs` too. Report: [022 report](../assets/022-baseline-tables-leave-bench-core-report.md).

Timing: wall 15m, active 15m, user 0s, wait 0s, blocked 0s | implement 15m, audit 32s (1 round) | tools 22 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 86k | cost $0.72 sonnet-5-5 + $0.01 haiku-5-5
