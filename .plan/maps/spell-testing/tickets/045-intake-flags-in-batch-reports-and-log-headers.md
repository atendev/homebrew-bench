---
id: 045
title: Intake flags in batch reports and log headers
type: task
mode: AFK
status: open
blocked_by: [044]
claimed: false
---

## Question

Build the second slice decided in [Intake flags on spell entries](027-intake-flags-on-spell-entries.md): show intake flags in batch and spell-lift reports and a flag count in log headers. Blocked by Intake flags field on spell entries.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Reports.** `HomebrewSpellRow` gains `intake_flags` (`serde(default)`, skipped when empty). JSON carries them, and `report.txt` and the HTML list each flag under its homebrew spell line. Listing them does not grade the spell.
- **Headers.** The batch fight log header (batch.rs:1098-1105), printed when `--fight <index>` replays one fight, and the live `SPELL` line get a count suffix, `..., fingerprint F, N intake flags`, not the full list. The suffix is left out when there are none, so existing log text is unchanged. The live line stays hidden from the public view.
- **Version.** The report JSON shape changes, so a patch bump, with the stamped baselines regenerated at `--threads 4` or lower. Add a CHANGELOG entry.
- Builds on [Intake flags field on spell entries](044-intake-flags-field-on-spell-entries.md).
- Decision report of the source ticket: [../assets/027-intake-flags-on-spell-entries-report.md](../assets/027-intake-flags-on-spell-entries-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
