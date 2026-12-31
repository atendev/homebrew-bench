---
id: 256
title: Switch the SRD swallowers and engulfers
type: task
mode: AFK
blocked_by: [255, 231]
---

## Question

Move the Behir, Kraken, Purple Worm, Remorhaz, Tarrasque, Giant Toad, Shambling Mound, Water Elemental and Invisible Stalker to the new keys through the importer, remove the matching clauses and put `needs_sight` on Misty Step.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [232](232-swallowed-creatures.md), "Tickets to add" item 4 (report: ../assets/232-swallowed-creatures-report.md).
- Regen ticket: never run beside another regen ticket.
- From [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md): leave `needs_sight` on Misty Step to 258's shipped-spell ticket. A save reads SRD entries from the binary, so all those keys land at once behind the `ShippedSight` vintage step. If this ticket merges first, a swallowed creature can still use Misty Step until then.
