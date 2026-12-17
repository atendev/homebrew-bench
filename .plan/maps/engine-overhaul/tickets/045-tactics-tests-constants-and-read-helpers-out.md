---
id: 045
title: "tactics.rs: tests, constants and read helpers out"
type: task
mode: AFK
status: closed
blocked_by: [025, 032]
---

## Question

`tactics.rs` has 6,503 lines, and 3,427 of them are an inline test module (183 tests, lines 3077 to 6503). Move the tests out, and with them the two clusters that depend on nothing else. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Tests | 3077-6503 | `tactics/tests.rs` plus topic files in `tactics/tests/` |
| Constants and `PolicyConstants` | 1-122 | `tactics/constants.rs` |
| Free helpers | 2600-3075 | `tactics/read.rs` |

## Done when

- [ ] `tactics.rs` has about 2,500 lines or fewer.
- [ ] The sorted list of bare test function names and the pass count are unchanged.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [ ] Equality pass on all three tables. The policy constants hash feeds every fingerprint: `bench baseline status --spells` still reports zero stale rows.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (tactics table, first two steps of its order).
- The entry points, `Ctx` and the value types (223-695) stay in the root. `Ctx`, `Value`, `Footing` and `BuffOutlook` have private fields that span clusters: keep them in the root, or give the fields `pub(super)`.
- The policy tests build the private `Ctx` at `tactics.rs:3477`. `use super::*` keeps that compiling.
- Needs a quiet window against the `spell-testing` map.
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 7m, active 7m, user 0s, wait 0s, blocked 0s | implement 4m, audit 2m (1 round) | tools 34 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 106k | cost $1.10 sonnet-5-5 + $0.01 haiku-5-5

Done as a pure move. `tactics.rs` fell from 6,528 to 2,588 lines. The inline test module became `tactics/tests.rs` (module imports, plus every test helper fn and const hoisted out of the topic files) and 13 topic files in `tactics/tests/` (policy, step_outs, counters, buffs, forced_moves, haste_and_marks, escapes_and_advantage, teleports, concentration_and_saves, debuffs, fills, summons_and_repeats, zones). Constants, `Weights`, `AreaCounts`, `PolicyConstants` and `fingerprint` went to `tactics/constants.rs` (re-exported with `pub use constants::*`). The 34 free helpers went to `tactics/read.rs` as `pub(super)`; `zone_repick` and `Ctx` and the value types stay in the root, so no field needed `pub(super)`.

- 183 tactics test names are identical sorted before and after; `#[test]` count over bench-core/src is 1060 at HEAD and now; lib run is 1060 passed, 0 failed.
- A trimmed-line multiset diff of old against new shows only visibility prefixes and `mod`/`use` lines.
- `bench baseline status` and `--spells` both report 0 stale rows.
- Root is 88 lines over "about 2,500"; moving more is outside the table (Ctx and scoring belong to later tickets).
- Council: single-mode, 3 rounds (7 DISAPPROVE, 7 APPROVE below gate, 8 APPROVE). Report: `assets/045-tactics-tests-constants-and-read-helpers-out-report.md`.
