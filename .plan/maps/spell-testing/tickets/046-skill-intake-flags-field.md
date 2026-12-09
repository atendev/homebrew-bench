---
id: 046
title: "Skill: intake flags field"
type: task
mode: AFK
status: closed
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

The skill docs now write spell intake flags to `intake_flags` instead of `notes`, leaving the key out when there are none. A rewrite at intake or review moves flags out of an old file's `notes`, so a flag lives in one place, and `spell-batch.md` reads them from the report. It also sends an entry with flags still in `notes` back through intake steps 3 and 4, since its report would otherwise list none.

Decision report: [../assets/046-skill-intake-flags-field-report.md](../assets/046-skill-intake-flags-field-report.md).

Timing: wall 7m, active 6m, user 0s, wait 56s, blocked 0s | grill 55s, implement 1m, audit 1m (3 rounds), fix 1m | tools 68 (3 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $1.84 sonnet-5-5 + $0.01 haiku-5-5
