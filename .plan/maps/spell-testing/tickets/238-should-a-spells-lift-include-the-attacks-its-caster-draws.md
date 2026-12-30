---
id: 238
title: Should a spell's lift include the attacks its caster draws?
type: grilling
mode: HITL
blocked_by: []
assets: [../assets/238-should-a-spells-lift-include-the-attacks-its-caster-draws-report.md, ../assets/238-hide-tested-spell-from-targeting.patch]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T13:43:12Z
---

## Question

A strong damage spell draws enemy attacks to the caster, which lowers the spell's lift. Should lift include those attacks, or should a spell be rated apart from them?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [236](236-why-the-caster-drops-hypnotic-pattern-against-giant-apes.md) (report: ../assets/236-why-the-caster-drops-hypnotic-pattern-against-giant-apes-report.md).

## Answer

Lift includes the attacks the caster draws, as it does today. Nothing in the engine or the tables changes. All choices were made in auto mode. Measurements: [238 report](../assets/238-should-a-spells-lift-include-the-attacks-its-caster-draws-report.md).

1. **Include them** (decided in auto mode). Lift measures the spell as played, and whom the foes attack is part of play. The question assumed drawn attacks lower lift, and that holds only for some spells. Hiding the tested spell from the foes' targeting in 141 rows of 32 hand-picked spells, mostly damage, moved win lift by +0.004 on average, 55 rows up and 44 down. The premise holds more often against groups (lift +0.014 when hidden) than against single monsters (-0.005). Heal at level 6 loses by drawing attacks (+0.078 as played, +0.161 hidden). Power Word Kill gains (+0.105 as played, +0.040 hidden).
2. **No separate figure in the report** (decided in auto mode). It would double the run for a number with no same-level comparison.
3. **Foes still read a spell before it is cast** (decided in auto mode). Both sides rank opponents by their ready abilities, in monster testing too. ADR 0020 names it as an assumption.
4. **Small threat gaps get their own ticket** (decided in auto mode). A foe always attacks the top rank. Against giant apes at level 11 the caster's 30.0 threat without a strong level 6 spell sits next to the striker's 30.2, so a strong one puts the caster first (32.7 with Fireball), and hiding the spell gains 0.185 there on average. Hiding it also changed 94 of 983 labels against same-level spells, dice noise included. That is a targeting question for all of batch, not a question about lift.

Excluded: rating a spell with foes blind to it, which hides a benefit as well as a cost, assumes foes that ignore a danger, and needs the whole spell table rerun; and reporting both figures.

Recorded in ADR 0020 and in the Spell lift entry of `CONTEXT.md`.
