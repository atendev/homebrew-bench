---
id: 049
title: "Policy: one score formula, one cast look-through, one area pick"
type: task
mode: AFK
status: open
blocked_by: [048]
claimed: false
---

## Question

The policy repeats its core logic by copy and paste. Give each piece one implementation, without moving a single decision.

| Repeated logic | Copies at 1177f6e (`tactics.rs`) |
|---|---|
| The score formula | 914, 1014, 1272, 1374, 1410, 1844. Make it `Weights::score` |
| Look through a cast to its effects | ten recursions: 270, 1152, 2671, 2723, 2792, 2852, 3012, 3023, 3036, 3057. Make one iterator |
| Area by size class | 975-979, 1785-1789, 2747-2751 |
| The area pick | `zone_repick` (2752-2788) re-implements `area_plan`'s pick (1790-1827) |

## Done when

- [ ] Each row of the table has one implementation. The report lists the old copies and the new one.
- [ ] Equality pass on all three tables. One moved row means stop.
- [ ] `cargo test -p bench-core --test movable_zone_repick` passes.
- [ ] Tests are unchanged and pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (tactics, "delete on the way").
- Risk: policy scores are floats and they drive decisions. Each shared function must do the same operations in the same order as the copy it replaces. If two copies differ in order, keep both orders behind one function and say so.
- A moved decision would need a policy version bump and a full rebuild. This ticket must not cause one.
- Leave `ability.id == "repeat"` (1218) for ticket 059.
- Baseline: moves no numbers. No regen.

## Resolution

