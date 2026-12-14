---
id: 075
title: Cast card warns when a target is gated out
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Make the cast card say so when a target is skipped because a saving throw's creature-type gate rules it out, instead of listing it as hit.

## Notes

- Found by [Batch planner pads a target the spell cannot affect](073-batch-planner-pads-a-target-the-spell-cannot-affect.md). The engine now logs a `no_effect` event for the skipped save; the card should read it.
- Skills: `tdd`, `codebase-design`.
- Not a regen ticket unless the card's text feeds a baseline; check first.

## Resolution

<Filled in at close: the decision and the reason for it.>
