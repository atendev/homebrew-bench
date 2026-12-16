---
id: 040
title: "engine.rs: reaction and movement modules"
type: task
mode: AFK
status: open
blocked_by: [039]
claimed: false
---

## Question

Move the reaction and movement clusters out of `engine.rs`. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Reactions | 1479-1590, 1786-1791, 2351-2493, 2526-2591 | `engine/reaction.rs` |
| Movement | 2209-2349, 2593-2630, 3527-3587 | `engine/movement.rs` |

## Done when

- [ ] The two files exist and the listed functions are gone from `engine.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] The curve equality pass is identical, and the verification skill's live journey still passes (reaction windows are a live-mode surface).

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table).
- The crate has a top-level `reaction.rs` too (`crate::reaction`, 135 lines). [Reaction decider behind a rules-owned interface](064-reaction-decider-behind-a-rules-owned-interface.md) folds it away later. Do not merge the two here.
- `move_combatant` (2209-2349) moves whole. Ticket 044 splits it.
- Baseline: moves no numbers. No regen.

## Resolution

