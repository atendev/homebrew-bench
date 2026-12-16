---
id: 048
title: "tactics.rs: summon, zone and plan modules"
type: task
mode: AFK
status: open
blocked_by: [047]
claimed: false
---

## Question

Move the last planner clusters out of `tactics.rs`, leaving the entry points, `Ctx` and the value types in the root.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Summon, repeat and command | 856-926, 1025-1150 | `tactics/summon.rs` |
| Zone, including `zone_repick` | 927-1023, 2736-2789 | `tactics/zone.rs` |
| Dispatch: `plan_for`, `plan_for_inner` | 1152-1346 | `tactics/plan.rs` |

## Done when

- [ ] `tactics.rs` holds only the entry points, `Ctx` and the value types (223-695 at 1177f6e): about 700 lines or fewer.
- [ ] Lines 1218-1337 of `plan_for_inner` are one function, `strike_plan`. That extraction is its own commit, apart from the move commits.
- [ ] Test names and pass count are unchanged.
- [ ] Equality pass on all three tables, and `cargo test -p bench-core --test movable_zone_repick` passes.
- [ ] The report lists every tactics file with its line count.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (tactics table, last steps).
- The `zone_pass_chance` stub (310-312) stays in the root, untouched. Spell-testing ticket 108 owns it.
- Baseline: moves no numbers. No regen.

## Resolution

