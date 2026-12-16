---
id: 047
title: "tactics.rs: area, heal and buff modules"
type: task
mode: AFK
status: open
blocked_by: [046]
claimed: false
---

## Question

Move three more planner clusters out of `tactics.rs`. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Area | 1772-1862, 2791-2825, 2893-2915 | `tactics/area.rs` |
| Heal | 1645-1771 | `tactics/heal.rs` |
| Buff, teleport and mark | 1347-1644, 554-567 | `tactics/buff.rs` |

## Done when

- [ ] The three files exist and the listed methods are gone from `tactics.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, `impl` headers and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] Equality pass on all three tables.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (tactics table).
- The copied code inside these clusters (the score formula, area by class) stays as it is. Ticket 049 removes the copies.
- Baseline: moves no numbers. No regen.

## Resolution

