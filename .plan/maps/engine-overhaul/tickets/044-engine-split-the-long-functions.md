---
id: 044
title: "Engine: split the long functions"
type: task
mode: AFK
status: closed
blocked_by: [043]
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

Split done. `resolve_effect` 292 to 35 lines (one function per block arm in `resolve.rs`, the attack arm is `resolve_attack` in `attack.rs`), `move_combatant` 144 to 40, `resolve_action` 129 to 45, `apply_damage` 110 to 44. Bodies moved, not rewritten. Curve, panel and spells equality pass (`--full --fights 1 --threads 4`, release, before and after) byte-identical under `cmp`, which also shows RNG order unchanged; `bench baseline status` 0 stale. `cargo test --workspace` 1,220 passed. Council round 1 APPROVE (claude 8, gemini 10). Report: `assets/044-engine-split-the-long-functions-report.md`.

Timing: wall 14m, active 14m, user 0s, wait 0s, blocked 0s | implement 4m, audit 9m (1 round) | tools 45 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 128k | cost $1.51 sonnet-5-5 + $0.02 haiku-5-5
