---
id: 003
title: "Test tiers: what leaves cargo test"
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

A full `cargo test` takes 178 s. Six simulation tests take 78% of it, and 13 tests fail whenever a stamp moves. [Shrink the slow simulation tests](006-shrink-the-slow-simulation-tests.md) fixes what needs no decision. These points need the user:

1. **Drift checks.** May the tests that re-simulate committed rows and demand exact equality leave `cargo test` and run through `bench baseline verify` on the release binary? They are `calibration.rs:76` (2.7 s), `:124` (21 s), `:148` (36.5 s) and `:199`.
2. **A canary inside `cargo test`.** The architecture audit wants the canary run in tests at a small N. One curve cell costs about 2.4 s in a debug build (est.). One lift row costs minutes. Keep one curve cell, or none?
3. **Freshness gates.** Should "the committed table is current" be checked once per data file in the verification skill's doctor and the canary, and not in `cargo test`? Six tests check it today (`calibration.rs:40, 52, 100, 218`, `cli.rs:712, 726`).
4. **Slow tier.** `calibration.rs:179` (8.1 s, 270 fights) checks difficulty bands. Mark such tests `#[ignore]` and run them with a named command, or add a `slowtest` profile at opt-level 1? Measured for opt-level 1: the run takes 23 s but each edit build takes 3.4x longer.
5. **When the canary runs.** At every batch merge with a small sample, and fully before a release?

Recommended: 1 yes. 2 keep one curve cell. 3 yes. 4 `#[ignore]` and a named command, no new profile. 5 yes.

## Done when

- [ ] The five answers are recorded.
- [ ] The Resolution lists the changes to the tier table in `.agents/skills/verify-homebrew-bench/SKILL.md` section 6.
- [ ] The scope of [Drift checks move from cargo test to the canary](025-drift-checks-move-to-the-canary.md) is confirmed or corrected.

## Notes

- Skills: `grilling`.
- Sources: Q4, the Tests sections of both audits, A5. Quality audit section 6 question 4. Conflict C9 in [merge notes](../assets/merge-notes.md).

## Resolution

