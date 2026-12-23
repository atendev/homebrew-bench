---
id: 074
title: Determinism checks replace golden outcome strings
type: task
mode: AFK
status: closed
blocked_by: [072]
---

## Question

Some tests pin exact fight outcomes as literals. They fail on any intended rule change, and they do not say what moved. Where the point is determinism, assert determinism. Where a golden value is worth keeping, route it through one helper that reports what moved.

## Done when

- [ ] `batch.rs:2688` (the outcomes of 16 ogre fights as one string) is a determinism check: run twice, compare.
- [ ] One helper compares a result with its recorded value and prints which rows or steps moved. The live replay goldens use it.
- [ ] Each softer golden below either asserts an invariant or goes through the helper. The report lists the choice for each.
- [ ] The test count change is explained. Everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "drift-exact" item of the quality audit, the "golden numbers" item of the architecture audit.
- Lines at 1177f6e (find by name; the tests moved):
  - Strict goldens kept as determinism canaries: the live replays at `live.rs:3019, 3056, 3073, 3517, 3707, 3755, 3781`.
  - Softer goldens: `batch.rs:1849, 1909, 1964, 1994, 3186`; `calibration.rs:179`; `cli.rs:119` (seed 11 puts the goblin first), `cli.rs:666`; `spell_lift.rs:932`; `spell_baseline.rs:223`; `movable_zone_repick.rs:86, 109`; the policy-value strings at `tactics.rs:3805, 3824, 3842, 3867, 4274, 4357`.
- The committed-row goldens in `calibration.rs` already moved to the canary in ticket 025.
- Baseline: none.

## Resolution

One helper (`testing::assert_unmoved`) names every moved row. Ogre string is a run-twice check; live replay goldens, calibration bands use the helper; tactics counter strings assert the formula. Report: `assets/074-determinism-checks-replace-golden-outcome-strings-report.md`.

Timing: wall 21m, active 21m, user 0s, wait 0s, blocked 0s | implement 16m, audit 5m (2 rounds) | tools 70 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 154k | cost $2.13 sonnet-5-5 + $0.02 haiku-5-5
