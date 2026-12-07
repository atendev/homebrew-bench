---
id: 046
title: Skill: intake flags field
type: task
mode: AFK
status: open
blocked_by: [044, 045]
claimed: false
---

## Question

Update the skill docs for the `intake_flags` field, as decided in [Intake flags on spell entries](027-intake-flags-on-spell-entries.md). Blocked by Intake flags field on spell entries and Intake flags in batch reports and log headers.

## Notes

- Skills: `domain-modeling`, `code-review`.
- `spell-intake.md` writes `intake_flags` instead of `notes`, and moves flags from an old file's `notes` into `intake_flags` when it rewrites a file at intake or review, never copying them, so a flag lives in one place. `spell-batch.md` reads the flags from the report.
- Docs only. The skill must not write the key before [Intake flags field on spell entries](044-intake-flags-field-on-spell-entries.md) ships. The report side is [Intake flags in batch reports and log headers](045-intake-flags-in-batch-reports-and-log-headers.md).
- Decision report of the source ticket: [../assets/027-intake-flags-on-spell-entries-report.md](../assets/027-intake-flags-on-spell-entries-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
