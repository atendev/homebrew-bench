---
id: 047
title: "tactics.rs: area, heal and buff modules"
type: task
mode: AFK
status: closed
blocked_by: [046]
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
- Also covers [tactics.rs: move buff valuation into value.rs](097-tactics-move-buff-valuation-into-value-rs.md): move `bearer_value`, `rider_value`, `modifier_term`, `buff_score`, `extra_action_value` and `mark_per_round` into `tactics/value.rs`. Ticket 097 is claimed with this one; close it too (status closed, delete its claimed line, Resolution says folded into 047).
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | implement 2m, audit 2m (1 round) | tools 18 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 83k | cost $0.58 sonnet-5-5 + $0.01 haiku-5-5

Done on branch t3/tactics-area-heal-buff-modules. `area.rs` (`area_plan`, `zone_repick`), `heal.rs` (`heal_plan`, `revived_threat`, `heal_amount`) and `buff.rs` (`extra_action_source`, `teleport_plan`, `modifier_plan`, `rank_buff_bearers`) exist; ticket 097's six methods went to `value.rs`, which wins over `buff.rs`. Pure move with `pub(super)` visibility and two re-exports. 1,059 lib tests pass; `baseline verify --sample 8` ok (24 rows). Council single-mode, round 1, score 9. Report: assets/047-tactics-area-heal-and-buff-modules-report.md.
