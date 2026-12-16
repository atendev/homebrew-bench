---
id: 045
title: "tactics.rs: tests, constants and read helpers out"
type: task
mode: AFK
status: open
blocked_by: [025, 032]
claimed: false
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

