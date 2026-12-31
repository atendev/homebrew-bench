---
id: 263
title: Price Faerie Fire's Advantage from hit chances
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T07:38:00Z
---

## Question

Build the price rule [252](252-why-faerie-fire-is-cast-often-and-lifts-nothing.md) decided for an `attacks_against` modifier with `advantage` on an opponent. Its answer holds the rule, the tests and the acceptance check.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [252](252-why-faerie-fire-is-cast-often-and-lifts-nothing.md) (report: ../assets/252-why-faerie-fire-is-cast-often-and-lifts-nothing-report.md).
- Regen ticket: never run beside another regen ticket.

## Answer

Built as ticket 252 decided (engine 0.1.147). The planner now prices the Advantage on attacks against a foe as the real gain in our side's expected attack damage, read through `hit_chance`, and a cast that takes the Action leaves the caster's own attacks out of the first round. Restrained and Blinded keep their 0.5.

At 5000 fights per member Faerie Fire is cast 26468 times instead of 75151, and its win lift goes from +0.0007 [-0.0038, +0.0052] to +0.0126 [+0.0097, +0.0154]. Only its stored row was stale and regenerated; the 40-row canary passed. [Report](../assets/263-price-faerie-fires-advantage-from-hit-chances-report.md).

Excluded: a new policy version, rules epoch or rules vintage step, and any change to the Restrained and Blinded price.
