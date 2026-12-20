---
id: 040
title: "engine.rs: reaction and movement modules"
type: task
mode: AFK
status: closed
blocked_by: [039]
---

## Question

Move the reaction and movement clusters out of `engine.rs`. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Reactions | 1479-1590, 1786-1791, 2351-2493, 2526-2591 | `engine/reaction.rs` |
| Movement | 2209-2349, 2593-2630, 3527-3587 | `engine/movement.rs` |

## Done when

- [x] The two files exist and the listed functions are gone from `engine.rs`.
- [x] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [x] Test names and pass count are unchanged.
- [x] The curve equality pass is identical, and the verification skill's live journey still passes (reaction windows are a live-mode surface).

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table).
- The crate has a top-level `reaction.rs` too (`crate::reaction`, 135 lines). [Reaction decider behind a rules-owned interface](064-reaction-decider-behind-a-rules-owned-interface.md) folds it away later. Do not merge the two here.
- `move_combatant` (2209-2349) moves whole. Ticket 044 splits it.
- Baseline: moves no numbers. No regen.

## Resolution

Moved the reaction cluster (15 functions plus `Ineligible`) into `engine/reaction.rs` and the movement cluster (`move_combatant`, `band_change_cost`, `set_band`, `apply_forced_move`) into `engine/movement.rs`. `engine.rs` went from 2589 to 2015 lines. Ranges were resolved to function names and cut by script. The move commit holds only `mod`/`use` lines and `pub(super)` words (46 non-moved diff lines); `engine.rs` re-imports reaction with `pub(crate) use` so `tactics/reaction.rs` still reaches `opportunity_eligible` and `opportunity_attack_candidates`. The top-level `reaction.rs` is untouched.

Proof: lib tests 1,059 passed, 2 ignored (unchanged); curve equality pass byte-identical (4,463,753 bytes); live-encounter journey passes and an ogre leaving an engaged striker opens the Opportunity Attack prompt. No regen. Council: single-mode, APPROVE 8/10, round 1. Report: [040 report](../assets/040-engine-reaction-and-movement-modules-report.md).

Timing: wall 22m, active 22m, user 0s, wait 0s, blocked 0s | implement 15m, audit 36s (1 round), record 6m | tools 35 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 100k | cost $1.00 sonnet-5-5 + $0.01 haiku-5-5
