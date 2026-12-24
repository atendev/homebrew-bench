---
id: 189
title: Why batch almost never casts Entangle
type: grilling
mode: HITL
status: closed
blocked_by: [88]
claimed: true
---

## Question

Entangle has 2 casts in 600 fights and lift 0 in its headline row (party level 1). Why does the batch planner almost never cast it, and should that change?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [088 Build the remaining zone entries](088-build-the-remaining-zone-entries.md) (report: ../assets/088-build-the-remaining-zone-entries-report.md), under "Declined minor problems".

## Resolution

The planner underprices Restrained, so Entangle loses to a free cantrip. Yes, it should change: price Restrained from constants the planner already has. Nothing is built here; a new regen ticket builds it.

Resolved in auto mode, 12 questions and one re-asked, by a sonnet grilling subagent. [Report](../assets/189-why-batch-almost-never-casts-entangle-report.md), [probe rows](../assets/189-restrained-pricing-probe.md).

**Why it is not cast.** `condition_factor` makes a landed Restrained worth 0.25 of the target's threat, for one turn. Against four pseudodragons that is about 0.25 x 4.8 threat x 0.7 fail chance x 3 targets = 2.5, and Fire Bolt scores 3.57 at no cost. The same planner prices the same Disadvantage at 0.5 of threat when a modifier gives it (`AC_POINT_VALUE` x `ATTACK_DISADVANTAGE_POINTS`), and gives nothing for the Advantage our side gets on attacks against the target. Two of the six panel members (swarm of venomous snakes, gray ooze) are also immune to Restrained, so they add 0 to the lift whatever the planner does.

**It is a pricing fault, not a weak spell.** In throwaway probe builds that pushed the planner to cast it more, Entangle's win lift rose to +0.070 (±0.023).

**The rule to build.**

1. A landed Restrained is worth `AC_POINT_VALUE` x `ATTACK_DISADVANTAGE_POINTS` = 0.5 of threat, set in `condition_factor`. Escapes and carried conditions read the same table, so they move with it. Blinded, Frightened, Poisoned, Prone and Grappled stay at 0.25.
2. It adds the same 0.5 x the expected attack damage the actor's side deals the target, only when the target is the actor's top-ranked opponent. This counts as damage, so the plan's Hit Point cap covers it. Allies focus one creature, so counting it on every caught target would count the same attacks up to three times.
3. Inside a nested `threat` read only the 0.5 factor counts.
4. Known biases for ADR 0012: Speed 0, Disadvantage on Dexterity saves and any round after the first are not priced.

**Measured** (400 fights per member, planner as it is, then with the rule):

| Spell (party level) | Casts | Win lift | Change in losing a party member |
|---|---|---|---|
| Entangle (1) | 16 to 2293 | 0.000 to +0.061 ±0.019 | 0.000 to -0.040 ±0.020 |
| Web (3) | 428 to 2664 | +0.012 ±0.007 to +0.088 ±0.021 | -0.010 ±0.007 to -0.106 ±0.021 |
| Black Tentacles (7) | 673 to 1320 | +0.017 ±0.007 to +0.006 ±0.013 | -0.025 ±0.008 to -0.020 ±0.013 |

Within each spell the control party's win rate did not move (0.596, 0.557 and 0.625). The Black Tentacles drop is within the intervals. The probe added the Advantage term to control, capped at Hit Points on its own; the build puts it in damage, so its numbers can differ a little.

**Rejected.** Forcing one cast in the spell batch: it would stop measuring what the planner does. A number fitted to the probe, such as 0.75. Raising the other 0.25 conditions: Fear got worse (-0.005 ±0.007 to -0.030 ±0.018), and giving Blinded the Advantage term made Color Spray lose more party members (+0.027 ±0.021). Counting conditions over the two-round buff horizon in the same build: it reprices every condition and moved the level 3 control party from 0.549 to 0.606.

**Tickets to add.**

- *Build the Restrained price* (AFK, regen, no blockers). The rule above, with an ADR 0012 paragraph.
  - Add a `restrained` feature to `RULES` (ADR 0036) at epoch 1, detected from an effect that lands Restrained, in place of a policy version bump. Only rows whose inputs land Restrained go stale. Then regen those rows and run `bench baseline verify --sample 40 --threads 4`. If the canary fails, bump `POLICY_VERSION`; that full regen needs the user's say-so. No rules vintage step, as with policy v19.
  - Report every moved spell row and curve cell, Web's casualty change included. Stop and ask if a spell's new win-lift interval falls wholly below its old one. Monsters that restrain were not measured here, so check their curve cells.
- *Value conditions over the buff horizon* (grilling, HITL, blocked by *Build the Restrained price*). A condition counts one turn and a modifier counts up to two. Include Blinded's Advantage term and why Color Spray gets worse when cast.
- *Faerie Fire's Advantage as a modifier* (AFK, regen, blocked by *Build the Restrained price*). Faerie Fire has 0 casts because its Advantage is only an agent clause. Model it as `attacks_against` with `advantage` on an opponent and price it with the same term.

Timing: wall 22m, active 22m, user 0s, wait 0s, blocked 0s | grill 19m, audit 1m (2 rounds), fix 51s | tools 56 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 179k | cost $2.73 opus-5-6 + $0.01 haiku-5-5 + $0.15 sonnet-5-5
