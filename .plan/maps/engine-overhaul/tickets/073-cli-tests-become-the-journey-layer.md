---
id: 073
title: CLI tests become the journey layer
type: task
mode: AFK
status: open
blocked_by: [054]
claimed: false
---

## Question

The 40 CLI tests run the debug binary about 230 times, and many re-test rules that core tests already cover. Make `bench/tests/cli.rs` the journey layer: one test per user journey, plus checks of the envelope and exit codes. Keep each rule asserted at one level only.

## Done when

- [ ] `cli.rs` has one test per journey (monster report, determinism, spell lift, live encounter, baseline doctor and incremental regen), plus envelope and exit-code checks.
- [ ] Each duplicate pair below is reduced: the core test keeps the rule, and the CLI test keeps the envelope and the exit code. The report lists what was cut.
- [ ] The count of binary runs is recorded before and after.
- [ ] `store.rs:258` tests what its name says, or is renamed.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "redundant" lists of both audits, missing test (f).
- CLI test and the core test it duplicates (lines at 1177f6e): `cli.rs:384` and `batch.rs:1875`; `:408` and `batch.rs:2051`; `:971` and `batch.rs:2075`; `:497` and `spell_lift.rs:980`; `:769` and `stat_block.rs:613`; `:746` and `stat_block.rs:754`; `:950` and `live.rs:1519`; `:283` and `engine.rs:6348`; `:686` and `embedded.rs:65`.
- Live rules re-tested through the binary: `cli.rs:103, 119, 133, 164, 229, 252, 300, 352, 950`. Keep the envelope and exit code only.
- "Replay reproduces the log" is tested six times: `batch.rs:1875` and `cli.rs:384, 451, 553, 595, 619`. Merge `cli.rs:451, 553, 595`.
- The journeys mirror the verification skill's. The skill drives the release binary by hand; these tests are the same paths in `cargo test`.
- Earlier tickets already changed `cli.rs:646, 712, 726, 740`.
- Baseline: none.

## Resolution

