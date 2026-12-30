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

1. **The rule** (decided in auto mode). An area save from a foe that does not rank the caster first counts only when the caster is among the first `n` opponents that foe can affect, in the foe's threat order. `n` is the area's size count (small 2, medium 3, large 4). A foe that ranks the caster first still counts all its attack and save damage. The rule covers every area in the action, including one inside a Multiattack, such as the adult blue dragon's Shatter. In the 1,790 of 205,695 caster turns where the rule changes the estimate, the damage the caster really took implies a 0.983 chance of keeping concentration. Today's estimate averages 0.125 there and the new one 1.000. 1,263 of those turns are two level 1 dragon wyrmlings that never hit the caster and change no fight. The other 527, mostly giant apes, give 0.943 observed, 0.425 today and 1.000 new.
2. **One shared helper** (decided in auto mode). The estimate and the area planner read the same reach rule: threat order, skip the opponents the ability cannot affect, take the size count. An override of the counts moves both. The planner's own picks must not change.
3. **Four known biases are recorded, not fixed** (decided in auto mode). The caster's rank can rise after the cast, so the rule can count too little. ADR 0012 already names this one. A foe may shrink its area to spare its own side, so the rule can count too much. A foe may skip a sleeping opponent ranked above the caster, so it can count too little. Exact threat ties are broken by expected damage in the planner and not here.
4. **No exceptions** (decided in auto mode). Two of 100 panel members move: the giant ape group at level 11 gains 7.2 points and the white dragon wyrmling group at level 5 loses 0.2, one fight in 500. This keeps ticket 222: Line breaths still count whenever they could reach the caster.
5. **The hold chance gets its own ticket** (decided in auto mode). It has a similar gap and nobody has measured it.
6. **Rollout** (decided in auto mode). `POLICY_VERSION` goes up, with no `RULES_EPOCH` bump and no vintage step, because only batch planning moves. The full regen is shared with 241 if that changes anything, and with any planner ticket decided by the time 241 closes. Each change is measured on its own first.

Excluded: leaving it alone; counting each foe's likely action only (wins fall 0.60 points, 12.8 on the worst members, and the estimate's overall error grows); and counting an out-of-reach area at a part weight, which needs an invented number.

ADR 0012 carries a "decided, not yet built" line. The build ticket folds it into the keep paragraph and adds **Concentration keep** to `CONTEXT.md`.
