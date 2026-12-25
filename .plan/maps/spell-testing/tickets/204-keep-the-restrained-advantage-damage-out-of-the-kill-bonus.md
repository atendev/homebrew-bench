---
id: 204
title: Keep the Restrained Advantage damage out of the kill bonus
type: grilling
mode: HITL
status: closed
blocked_by: [196]
claimed: false
---

## Question

Should the Advantage term of the Restrained price be kept out of the kill bonus? It counts as damage, so a plan whose damage reaches the target's Hit Points gets the kill bonus even if part of that damage is later attacks.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [196 Build the Restrained price](196-build-the-restrained-price.md) (report: ../assets/196-build-the-restrained-price-report.md), "Known faults in the rule as built".

## Resolution

**Yes, along with every other part of a strike's damage that lands later.** The kill bonus is one round of the target's threat, given because the target will not act. Only damage the action deals now can earn it. Nothing is built here. Resolved in auto mode, 14 questions, by a sonnet grilling subagent. [Report](../assets/204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus-report.md).

No committed row shows the Restrained fault today: Entangle, Web and Black Tentacles are area or zone plans, which never give the bonus, and none of the 341 monster fixtures or the party files has an effect that lands Restrained. It reaches homebrew single-target spells, and it would reach Blindness/Deafness once *Build the condition horizon* prices Blinded the same way.

**The rule to build.**

1. `Value` gains `later`, kept apart from `damage`: `damage` becomes what this action deals now, and `later` what lands after it. Both are added and scaled together, so both carry the same hit, save and vintage factors. Every place that reads the whole damage today (score, cap, ranking, area and zone sums, `threat`) reads their sum. Keeping them apart avoids subtracting, which could round an exact kill below the target's Hit Points.
2. `later` holds four parts: the Advantage term; the value of modifiers a hit or failed save lands (`rider_value`); a delayed effect's whole expected damage when its delay is not `instant`, a save for half included; and `repeat_damage`. Ice Knife's burst is `instant`, so it stays. `dies`, `vanishes` and `drop_to_zero` count now.
3. One helper gives the kill test, `damage >= Hit Points`, on the value before the Hit Point cap. The first target, each extra target and `opportunity_value` all use it. An Opportunity Attack never carries the Advantage term, but it can carry a rider.
4. Nothing else changes. `later` still counts in the plan's expected damage, under the cap. The reason text drops "likely drops it" when the bonus goes.
5. The wake cost of *Cost of waking a held opponent* uses the same helper when it is built.

**Where.** The first commit of *Build the condition horizon*, before its attack share, Blinded and horizon commits. That ticket bumps `POLICY_VERSION`, which every row fingerprint reads, and regenerates every row. So this needs no feature epoch and no rules vintage step. Built apart from it, the rule needs its own `POLICY_VERSION` bump, because riders and delays are not tied to one feature. Amend ADR 0012's Restrained paragraph, which now says a Restrained on a nearly dead target can read as a kill.

**Tests.** A restraining strike whose total passes the target's Hit Points but whose own damage does not: no bonus, no "likely drops it", and the rest of the score unchanged. The same strike whose own damage passes them: both stay. One case each for a rider, a delayed effect, an `instant` delayed effect, `repeat_damage`, `drop_to_zero` an extra target and an Opportunity Attack with a rider.

**Probe in the build.** Give this commit its own quick probe, as the other three have, with all four parts together: Blindness/Deafness, Acid Arrow, Ice Knife, Bane and one homebrew single-target Restrained. Only one part at a time was measured here, and `repeat_damage` was not measured.

**Basis.** Correctness. The probe (3,000 fights a row) is a no-harm check: outside Blindness/Deafness no win lift moved by more than 0.002. Blindness/Deafness rose in all eight rows, most at party level 5, +0.008 to +0.019, with overlapping intervals.

Timing: wall 22m, active 21m, user 0s, wait 1m, blocked 0s | grill 16m, audit 5m (2 rounds) | tools 68 (11 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 178k | cost $2.69 opus-5-6 + $0.02 haiku-5-5 + $0.15 sonnet-5-5
