---
id: 049
title: "Policy: one score formula, one cast look-through, one area pick"
type: task
mode: AFK
status: closed
blocked_by: [048]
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

Timing: wall 29m, active 29m, user 0s, wait 0s, blocked 0s | implement 27m, audit 1m (1 round) | tools 56 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $2.07 sonnet-5-5 + $0.01 haiku-5-5

Each repeated-logic row now has one implementation, and no decision, policy version or row moved. Report: [assets/049-policy-one-score-formula-one-cast-look-through-one-area-pick-report.md](../assets/049-policy-one-score-formula-one-cast-look-through-one-area-pick-report.md).

- **Score formula:** `Weights::value` and `Weights::score` (`tactics/constants.rs`) replace the six plan-score copies and `buff_score`. Operations and order are those of the fullest copy; no copy differed in order.
- **Cast look-through:** one lazy `through_casts` iterator (`tactics/cast.rs`) serves ten sites: `bonus_marks_first`, `heals` and `heals_others`, `ac_bonus`, `flatten_save_effects`, `area_of`, `walk_attacks`, `only_self_teleports`, `top_zone`, `top_summons` and `top_modifiers`.
- **Area by size class:** `AreaCounts::of`. **Area pick:** `Ctx::area_pick`, shared by `area_plan` and `zone_repick`; the opponent tie-break stays in the callers.
- **Proof:** equality pass (curve, panel, spells at `--fights 1`) byte-identical after each row; `cargo test -p bench-core` and `movable_zone_repick` pass; `baseline verify --sample 8` verified 24 rows. No test changed.
- **Left alone:** other `bound_cast_effects` readers that compute values (`heal_amount`, `value.rs`, `reaction.rs`, concentration checks) and `ability.id == "repeat"` (ticket 059).
