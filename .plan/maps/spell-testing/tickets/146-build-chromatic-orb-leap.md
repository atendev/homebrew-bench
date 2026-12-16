---
id: 146
title: Build Chromatic Orb leap
type: task
mode: AFK
status: open
blocked_by: [138]
claimed: false
---

## Question

Build 139's `leap {"max": "cast_level" | N}` field on attack effects: trigger on matching damage dice (crit-doubled too), the chain, load refusals, planner exact chain value with a brute-force cross-check, `leap` events and `tally_casts` credit, live target naming, and the `chromatic-orb` entry. schema_version stays 1, with an engine minor bump. Bullets in ADR 0005 and 0014 and a CONTEXT term **Leap**; no new ADR.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [139 Chromatic Orb leap on matching dice](139-chromatic-orb-leap-on-matching-dice.md) (report: ../assets/139-chromatic-orb-leap-on-matching-dice-report.md) (Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.
- Blocked by 138 because both touch damage dice resolution (`explode` and `leap` refuse each other).

## Resolution

<Filled in at close: the decision and the reason for it.>
