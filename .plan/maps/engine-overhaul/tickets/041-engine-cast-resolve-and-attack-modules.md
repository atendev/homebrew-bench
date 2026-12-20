---
id: 041
title: "engine.rs: cast, resolve and attack modules"
type: task
mode: AFK
status: closed
blocked_by: [040]
---

## Question

Move the casting, effect resolution and attack clusters out of `engine.rs`. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Casting | 1258-1477, 1772-1783 | `engine/cast.rs` |
| Effect resolution | 753-1257, 1799-1816, 4178-4197 | `engine/resolve.rs` |
| Attack arm and `hit_riders` | 776-881, 722-749 | `engine/attack.rs` |

## Done when

- [x] The three files exist and the listed functions are gone from `engine.rs`.
- [x] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [x] Test names and pass count are unchanged.
- [x] Equality pass on all three tables.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table).
- The attack arm (776-881) sits inside `resolve_effect` (767-1058, 292 lines). A pure move cannot cut a function in half. Move `resolve_effect` whole into `resolve.rs`, and move only the free-standing attack helpers (722-749) into `attack.rs`. Ticket 044 extracts the attack arm.
- A real cycle crosses these files and is fine between sibling modules: `resolve_effect` to `cast_spell` to `commit_cast` to `resolve_effect`.
- Baseline: moves no numbers. No regen.

## Resolution

Pure move done, `engine.rs` 2,013 to 1,264 lines. `attack.rs` holds `HitRider` and `hit_riders`; `resolve.rs` holds `resolve_effect` whole with its save, multiattack and nested-action helpers; `cast.rs` holds the cast cluster. Zebra diff shows only moved blocks, headers, `mod`/`use` lines and `pub(super)`. Lib tests 1,059 passed as before. Curve, panel and spells equality pass byte-identical; `verify --sample 8` passes. Report: `assets/041-engine-cast-resolve-and-attack-modules-report.md`.

Timing: wall 20m, active 20m, user 0s, wait 0s, blocked 0s | implement 14m, audit 5m (1 round) | tools 44 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 103k | cost $1.22 sonnet-5-5 + $0.01 haiku-5-5
