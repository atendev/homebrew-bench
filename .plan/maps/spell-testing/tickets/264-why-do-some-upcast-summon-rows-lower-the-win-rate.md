---
id: 264
title: Why do some upcast summon rows lower the win rate against groups?
type: research
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T21:46:31Z
---

## Question

Some upcast Giant Insect and Summon Dragon rows lower the win rate against groups, by up to 7 points. Why, and is it the spell, the planner or noise?

## Notes

- Skills: `research`, `diagnosing-bugs`.
- Source: [249](249-build-upcast-rows-for-summon-formulas.md) (report: ../assets/249-build-upcast-rows-for-summon-formulas-report.md).

## Answer

It is the planner. A summon cast skips the check that stops a caster from dropping a held control spell, so the caster frees four Hypnotic-Patterned enemies to summon an insect or a dragon. It is not the spell and not noise.

`plan_written` returns the summon plan before `breaks_own_concentration` runs, and the summon plan prices only held summons and repeats as lost. Running the check first turns every negative group lift of Giant Insect and Summon Dragon at slots 6 to 9 into 0 or more (worst was -7.2 points).

Excluded: noise (same-seed pairs, one group fixture 50 wins of 100 without the spell and 27 with it); the spell entries (the same spells with the check lose nothing against groups).

The fix is not committed: it changes fight outcomes and needs a regen. Recommended: the same ban every other concentration cast has, with a `summons` feature epoch bump (decided in auto mode).

Findings: [264 findings](../assets/264-upcast-summon-findings.md). Report: [264 report](../assets/264-why-do-some-upcast-summon-rows-lower-the-win-rate-report.md).
