---
id: 093
title: SRD summon entries
type: task
mode: AFK
status: closed
blocked_by: [091, 092, 193]
claimed: false
---

## Question

Add the SRD summon entries: Summon Dragon and Summon Giant Insect (`command: free`) and Animate Objects (`command: bonus_action`, Medium objects, count = spellcasting modifier). Check that each is cast in batch at its own level (no `never_cast` row). If one is not, surface a ticket to add a soak term to the planner.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Regen ticket: regenerate the spell baseline once at the end. Never run beside another regen ticket.

## Resolution

Added Summon Dragon (Fire), Giant Insect (Wasp) and Animate Objects (Medium objects) as `summon` entries. All three are cast in batch at their own level (116, 143 and 79 casts in 600 fights), so no soak-term ticket. The Slam upcast die is an `upcast_clause`. Two loader fixes were needed: templates are checked from the spell's own level, and an entry with no cast no longer opens the SRD book (it hung). Engine 0.1.105; three spell-lift rows added. No new slow tests. Report: [../assets/093-srd-summon-entries-report.md](../assets/093-srd-summon-entries-report.md).

Timing: wall 54m, active 54m, user 18s, wait 0s, blocked 0s | setup 54m | tools 71 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 161k | cost $1.50 sonnet-5-6 + $0.01 haiku-5-5
