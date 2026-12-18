---
id: 038
title: "engine.rs: scaling, rolls and damage modules"
type: task
mode: AFK
status: closed
blocked_by: [037]
---

## Question

Start splitting the production half of `engine.rs` with its three most self-contained clusters. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Pure scaling and binding (no `EncounterState`, about 365 lines) | 1592-1770, 1818-1897, 1968-1979, 2048-2141 | `engine/scaling.rs` |
| Dispositions, sight, lighting, modifier sums | 3608-3996 | `engine/rolls.rs` |
| Damage | 3399-3525, 3589-3606 | `engine/damage.rs` |

## Done when

- [x] The three files exist, each starting with `use super::*;`, and the listed functions are gone from `engine.rs`.
- [x] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [x] Test names and pass count are unchanged.
- [x] The curve equality pass is identical.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table, first three steps of its order).
- Resolve the ranges to function names first, as the map's Line numbers rule says. Earlier tickets edited this file.
- Moved functions become `pub(super)` and the root re-imports them. Keep outside paths working with `pub use`. The nine 3-line `pub(crate)` export wrappers at 3612-4175 move as they are; [An engine query interface for the policy](066-an-engine-query-interface-for-the-policy.md) replaces them later.
- No logic edits here. Duplicates and long functions are tickets 043 and 044.
- Baseline: moves no numbers. No regen.

## Resolution

Moved the three clusters into `engine/scaling.rs`, `engine/rolls.rs` and `engine/damage.rs` (each starts with `use super::*;`); `engine.rs` went from 4,215 to 3,316 lines. Root re-imports by glob: `pub use scaling::*;`, `pub(crate) use rolls::*;`, `pub(crate) use damage::*;`, so outside paths work unchanged. Moved private items became `pub(super)`, plus `Within::reaches` and the six `CastContext` fields. `check_action_caps` and `check_step_caps` stay (not in the ranges).

Proof: sorted removed lines equal sorted added lines after stripping `pub(super) ` and the headers; `cargo test --workspace` passes (bench-core lib 1,059, no test touched); `bench baseline verify` on 18 rows over all three tables and 40 curve rows: none moved. Council single-mode (claude seat): APPROVE 8, round 1, 4 minor problems declined or answered. Report: `assets/038-engine-scaling-rolls-and-damage-modules-report.md`.

Timing: wall 13m, active 13m, user 0s, wait 0s, blocked 0s | implement 5m, audit 7m (1 round) | tools 28 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 89k | cost $0.83 sonnet-5-5 + $0.01 haiku-5-5
