---
id: 062
title: One rules module for math shared by the engine and the policy
type: task
mode: AFK
status: open
blocked_by: [042, 049, 053]
claimed: false
---

## Question

The policy re-implements rules the engine already has, so the planner can drift from the engine. Put each shared rule in one place that both read.

| Concept | Copies at 1177f6e |
|---|---|
| `damage_applies` | `engine.rs:3591-3598`; `tactics.rs:2927-2935` |
| `adjust_damage` | `engine.rs:3600-3606`; `tactics.rs:2937-2947` (f64) |
| Band cost | `engine.rs:2593-2602`; `tactics.rs:2958-2965` |
| `band_word` | `tactics.rs:2967`; `live.rs:1312` |
| `dice_average` | `tactics.rs:2950-2956`; `effect.rs:667` |
| `cast_slot` | `tactics.rs:2660-2667` re-derives `engine.rs:1612` and `:1773` |
| `all_abilities` | `batch.rs:435-443`; `party.rs:64`; `batch.rs:1196`; `engine.rs:3025-3029`; `engine.rs:3280-3285` |
| Uncommanded-summon check | `engine.rs:327, 579`; `tactics.rs:229, 324, 1127`; `batch.rs:946` |
| Initiative rank | five places |

## Done when

- [ ] Each concept has one implementation: a shared `rules` module, plus methods on `RangeBand`, `StatBlock::abilities()` and `SummonLink::is_uncommanded()`.
- [ ] Equality pass on all three tables after each consolidation, not only at the end.
- [ ] A canary sample passes at the end.
- [ ] Tests are unchanged and pass.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: Q10.
- Risk: policy scores feed the baseline. The policy's `adjust_damage` works in f64 and the engine's in integers. Where the two really differ, keep both behaviors behind one name and say so in the report. Do not round the policy's value to match the engine.
- Do one concept per commit, so a moved row points at its cause.
- Baseline: moves no numbers. No regen.

## Resolution

