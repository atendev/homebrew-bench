---
id: 044
title: "Engine: split the long functions"
type: task
mode: AFK
status: open
blocked_by: [043]
claimed: false
---

## Question

Four engine functions are too long to read or test in parts. Split each by extracting its arms into named functions. Extract, do not rewrite.

| Function | Lines at 1177f6e | Split |
|---|---|---|
| `resolve_effect` | 767-1058 (292 lines) | one function per effect arm; the attack arm (776-881) goes to `engine/attack.rs` |
| `move_combatant` | 2209-2349 | by phase |
| `resolve_action` | 340-452 | by phase |
| `apply_damage` | 3399-3511 | by phase |

## Done when

- [ ] None of the four is longer than about 120 lines, or the report says why one must be.
- [ ] Equality pass on all three tables.
- [ ] Tests are unchanged and pass.
- [ ] RNG calls happen in the same order as before. The report says how that was checked.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (long functions).
- Feature logic that sits inside these functions (summon, zone, repeat, concentration) stays where it is. [Feature hooks for turn start and turn end](067-feature-hooks-for-turn-start-and-turn-end.md) and the ticket after it move it out.
- Baseline: moves no numbers. No regen.

## Resolution

