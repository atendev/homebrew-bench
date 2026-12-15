---
id: 131
title: Credit zone damage and healing to the casting spell in batch stats
type: task
mode: AFK
status: open
blocked_by: [086]
claimed: false
---

## Question

Make `tally_casts` in `bench-core/src/batch.rs` credit a zone's damage and healing to the spell that cast the zone. Today it credits only a summon's spell or the caster's current cast, so `damage_per_cast` is 0.0 on all 7 spirit-guardians spell-lift rows.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [086 Build zone planning and Spirit Guardians](086-build-zone-planning-and-spirit-guardians.md) (report: ../assets/086-build-zone-planning-and-spirit-guardians-report.md).
- Check whether the fix moves the spell-lift baseline rows; if it does, it is a regen ticket and never runs beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>
