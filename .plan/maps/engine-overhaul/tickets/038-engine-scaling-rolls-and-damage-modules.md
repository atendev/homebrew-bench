---
id: 038
title: "engine.rs: scaling, rolls and damage modules"
type: task
mode: AFK
status: open
blocked_by: [037]
claimed: false
---

## Question

Start splitting the production half of `engine.rs` with its three most self-contained clusters. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Pure scaling and binding (no `EncounterState`, about 365 lines) | 1592-1770, 1818-1897, 1968-1979, 2048-2141 | `engine/scaling.rs` |
| Dispositions, sight, lighting, modifier sums | 3608-3996 | `engine/rolls.rs` |
| Damage | 3399-3525, 3589-3606 | `engine/damage.rs` |

## Done when

- [ ] The three files exist, each starting with `use super::*;`, and the listed functions are gone from `engine.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] The curve equality pass is identical.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table, first three steps of its order).
- Resolve the ranges to function names first, as the map's Line numbers rule says. Earlier tickets edited this file.
- Moved functions become `pub(super)` and the root re-imports them. Keep outside paths working with `pub use`. The nine 3-line `pub(crate)` export wrappers at 3612-4175 move as they are; [An engine query interface for the policy](066-an-engine-query-interface-for-the-policy.md) replaces them later.
- No logic edits here. Duplicates and long functions are tickets 043 and 044.
- Baseline: moves no numbers. No regen.

## Resolution

