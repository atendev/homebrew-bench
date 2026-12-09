---
id: 065
title: Ignored assumption on a modeled ability does nothing
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

When a batch assumption marks a modeled ability as `ignored`, what should happen, given that today it does nothing?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Found while measuring [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md): an `--assume ...=ignored` on the Counterspell reaction left the counters in place, so the A/B had to use fixture copies instead. See the decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md).
- Open points: should `ignored` be refused for a modeled ability, or should it work, and what does the report show either way?

## Resolution

<Filled in at close: the decision and the reason for it.>
