---
id: 048
title: "tactics.rs: summon, zone and plan modules"
type: task
mode: AFK
status: closed
blocked_by: [047]
---

## Question

Move the last planner clusters out of `tactics.rs`, leaving the entry points, `Ctx` and the value types in the root.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Summon, repeat and command | 856-926, 1025-1150 | `tactics/summon.rs` |
| Zone, including `zone_repick` | 927-1023, 2736-2789 | `tactics/zone.rs` |
| Dispatch: `plan_for`, `plan_for_inner` | 1152-1346 | `tactics/plan.rs` |

## Done when

- [x] `tactics.rs` holds only the entry points, `Ctx` and the value types (223-695 at 1177f6e): about 700 lines or fewer.
- [x] Lines 1218-1337 of `plan_for_inner` are one function, `strike_plan`. That extraction is its own commit, apart from the move commits.
- [x] Test names and pass count are unchanged.
- [x] Equality pass on all three tables, and `cargo test -p bench-core --test movable_zone_repick` passes.
- [x] The report lists every tactics file with its line count.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (tactics table, last steps).
- The `zone_pass_chance` stub (310-312) stays in the root, untouched. Spell-testing ticket 108 owns it.
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 13m, active 13m, user 0s, wait 0s, blocked 0s | implement 12m, audit 1m (1 round) | tools 38 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 89k | cost $0.80 sonnet-5-5 + $0.02 haiku-5-5
Closed. `tactics.rs` is 630 lines; summon, repeat and command moved to `tactics/summon.rs` (216), `zone_plan` to `tactics/zone.rs` (106), `plan_for` and `plan_for_inner` to `tactics/plan.rs` (174). The strike loop is `strike_plan`, its own commit. `zone_repick` was already in `area.rs` (ticket 047). Lib tests 1059 pass as before, `movable_zone_repick` passes, `verify --sample 15` ok on all three tables, no regen. Report: `assets/048-tactics-summon-zone-and-plan-modules-report.md`.
