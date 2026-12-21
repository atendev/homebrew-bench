---
id: 098
title: Build sealed-off enclosures
type: task
mode: AFK
status: open
blocked_by: [084, 091]
claimed: false
---

## Question

Build the `seal` effect from 082: `size_max` with its seal-reach predicate (used by engine and planner), the shared "is this across a seal?" predicate on every targeting, area, zone, aura, delayed-effect and reaction path, clearing engagement and dropping zone membership, release placement (near, engaged with nobody), ending with the spell, the win-by-seal and draw results (`won_by_seal`), live refusals, loader checks, schema, CONTEXT.md terms (sealed off) and the ADR "Barrier and terrain spells without geometry" at the next free number.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [082 Barrier, cage and terrain spells](082-barrier-cage-and-terrain-spells.md) (decision and build list in its Resolution).
- Blocked by 084 (zones) and 091 (summons) because the seal drops zone membership and gates zone triggers, leaves summons out of the win check and lets the summon command cross.
- Engine version bump. No shipped entry, so no baseline regen.

**Note for 098** (from 119): `end_held` (`concentration.rs:27`) and `holds_by_concentration` must both cover seals.

## Resolution

<Filled in at close: the decision and the reason for it.>

Last child thread: thread:delegated-task:command%3Amcp%3A29f906af-5675-405e-8bd4-8625a85fac6c%3Adelegate-task%3A835f7c36-5d65-46de-a27b-7d7b00e90406 | branch t3/build-sealed-off-enclosures-4
