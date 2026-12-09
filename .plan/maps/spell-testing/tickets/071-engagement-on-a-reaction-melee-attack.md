---
id: 071
title: Engagement on a reaction melee attack
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

A spell-cast reaction that makes a melee attack resolves even when the reactor is not engaged with the caster, because `resolve_effect` has no reach or engagement check. [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) values such an option as resolved and records the limit in ADR 0019. Should the engine refuse a reaction melee attack on a caster the reactor is not engaged with, as ADR 0017 reads position-worded rules, and if so what does the policy do with the refused option?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Read the Resolution of 067 ("Melee reaction on an unengaged caster") and the ADR 0019 as-built bullet, then ADR 0017.
- A refusal would change batch results, so a build ticket that follows is a regen ticket: do not batch it with other regen tickets.

## Resolution

<Filled in at close: the decision and the reason for it.>
