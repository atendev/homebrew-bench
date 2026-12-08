---
id: 046
title: Skill: intake flags field
type: task
mode: AFK
status: open
blocked_by: [044, 045]
claimed: true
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

## Handoff

Branch `t3/spell-testing-intake-flags-auto`, the `wip:` commit holding this section. Not pushed.

**Done.** Both docs edited and council APPROVE at round 3 (last round used: 3), auto mode full: claude 9 (round 2), gemini 10, gpt 9. No open problems.

**Left, in order.**
1. Write `assets/046-skill-intake-flags-field-report.md` (skip unslop).
2. Fill `## Resolution`, run the Timing close, delete this section.
3. Commit, push without force, return DONE. No PR, no CI, leave `map.md` alone.

**Report facts.**
- Declined (1): gpt minor, doc doesn't say blankness is trimmed; "blank" covers it and `bench spell` refuses it.
- Fixed: claude blocking plus gemini and gpt minor, say to leave the key out with no flags.
- Rebutted, dropped by claude in round 2: homebrew-only unstated (intake writes only homebrew entries); `data.homebrew_spells[].intake_flags` unverified (command output showed it).
- Implementer choices: `spell-batch.md` sends an entry with flags still in `notes` back through intake steps 3 and 4, else its report lists none. `code-review`'s Spec and Standards axes went into the council brief, not a second set of reviewers. `domain-modeling`: `CONTEXT.md` and ADR 0021 already fit.
- Evidence: release build, `bench spell` and `bench batch --test-spell` printed the `Flag:` line; `lift.json` held the object.
- Optional: `CHANGELOG.md` line 16 records an earlier skill-doc change; this ticket added none.

**Surfaced tickets:** none.

**Read first:** this section, then `git diff master -- .agents`.
