---
id: 239
title: Should the keep-concentration estimate count area attacks a foe would not aim at the caster?
type: grilling
mode: HITL
blocked_by: []
assets: [../assets/239-should-the-keep-estimate-count-area-attacks-not-aimed-at-the-caster-report.md, ../assets/239-keep-estimate-probe.patch]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T14:22:15Z
---

## Question

The keep-concentration estimate counts area attacks a foe would not aim at the caster. Should it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [236](236-why-the-caster-drops-hypnotic-pattern-against-giant-apes.md) (report: ../assets/236-why-the-caster-drops-hypnotic-pattern-against-giant-apes-report.md).

## Answer

No. A foe's area attack counts only when the foe's own area pick could reach the caster. All choices were made in auto mode. Nothing is built yet. Measurements: [239 report](../assets/239-should-the-keep-estimate-count-area-attacks-not-aimed-at-the-caster-report.md).

1. **The rule** (decided in auto mode). An area save from a foe that does not rank the caster first counts only when the caster is among the first `n` opponents that foe can affect, in the foe's threat order. `n` is the area's size count (small 2, medium 3, large 4). A foe that ranks the caster first still counts all its attack and save damage. In the 1,907 of 205,695 caster turns where the rule changes the estimate, the damage the caster really took implies a 0.930 chance of keeping concentration. Today's estimate averages 0.141 there and the new one 1.000.
2. **One shared helper** (decided in auto mode). The estimate and the area planner read the same reach rule: threat order, skip the opponents the ability cannot affect, take the size count. An override of the counts moves both. The planner's own picks must not change.
3. **Three known biases are recorded, not fixed** (decided in auto mode). A foe may shrink its area to spare its own side, so the rule can count too much. A foe may skip a sleeping opponent ranked above the caster, so it can count too little. Exact threat ties are broken by expected damage in the planner and not here.
4. **The adult blue dragon alone at level 9 loses 2.2 points, accepted with no exception** (decided in auto mode). That is 11 of 500 fights on one of 100 panel members. This keeps ticket 222: Line breaths still count whenever they could reach the caster.
5. **The hold chance gets its own ticket** (decided in auto mode). It has a similar gap and nobody has measured it.
6. **Rollout** (decided in auto mode). `POLICY_VERSION` goes up, with no `RULES_EPOCH` bump and no vintage step, because only batch planning moves. The full regen is shared with 241 if that changes anything, and with any planner ticket decided by the time 241 closes. Each change is measured on its own first.

Excluded: leaving it alone; counting each foe's likely action only (wins fall 0.63 points, 12.8 on the worst members, and the estimate's overall error grows); and counting an out-of-reach area at a part weight, which needs an invented number.

ADR 0012 carries a "decided, not yet built" line. The build ticket folds it into the keep paragraph and adds **Concentration keep** to `CONTEXT.md`.
