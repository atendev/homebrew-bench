---
id: 041
title: "engine.rs: cast, resolve and attack modules"
type: task
mode: AFK
status: open
blocked_by: [040]
claimed: false
---

## Question

Move the casting, effect resolution and attack clusters out of `engine.rs`. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Casting | 1258-1477, 1772-1783 | `engine/cast.rs` |
| Effect resolution | 753-1257, 1799-1816, 4178-4197 | `engine/resolve.rs` |
| Attack arm and `hit_riders` | 776-881, 722-749 | `engine/attack.rs` |

## Done when

- [ ] The three files exist and the listed functions are gone from `engine.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] Equality pass on all three tables.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table).
- The attack arm (776-881) sits inside `resolve_effect` (767-1058, 292 lines). A pure move cannot cut a function in half. Move `resolve_effect` whole into `resolve.rs`, and move only the free-standing attack helpers (722-749) into `attack.rs`. Ticket 044 extracts the attack arm.
- A real cycle crosses these files and is fine between sibling modules: `resolve_effect` to `cast_spell` to `commit_cast` to `resolve_effect`.
- Baseline: moves no numbers. No regen.

## Resolution

