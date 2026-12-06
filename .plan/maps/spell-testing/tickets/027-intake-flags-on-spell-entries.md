---
id: 027
title: Intake flags on spell entries
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

Spell entries have no `intake_flags` field, so intake writes flags into `notes` as text. Do entries gain the field so reports can list the flags?

Decide:

- Whether entries gain a structured `intake_flags` field, and its shape
- Whether batch reports, the cast card and the replay header list the flags
- How existing homebrew entries and the fingerprint handle the new field (schema export, `deny_unknown_fields`)

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Skill: homebrew spell intake and live casting](010-skill-homebrew-spell-intake-and-live-casting.md) and [Spell entry fields](005-spell-entry-fields.md).
- [ADR 0021](../../../../docs/adr/0021-homebrew-spell-entries-written-by-the-agent.md) defines the intake flag.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

<Filled in at close: the decision and the reason for it.>
