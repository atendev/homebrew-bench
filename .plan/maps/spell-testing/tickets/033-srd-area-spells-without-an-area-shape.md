---
id: 033
title: SRD area spells without an area shape
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

What should batch do with SRD spells that hit an area but carry no Area effect? Surfaced by [Target caps on non-attack spells](021-target-caps-on-non-attack-spells.md): fireball, lightning-bolt, shatter and burning-hands are plain saves, so batch reads them as single-target.

## Notes

- Skills: `domain-modeling`, `grilling`.
- These four stay uncapped in [Build spell target caps](031-build-spell-target-caps.md), so a cast takes every id passed, but batch passes one id, so their measured lift counts one creature per cast.
- The question is whether to give them an Area shape (which the effect vocabulary already has), another batch treatment, or to record them as a known limit. Any change would move the curve, the panel and the spell baseline.
- Decision report of the source ticket: [../assets/021-target-caps-on-non-attack-spells-report.md](../assets/021-target-caps-on-non-attack-spells-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
