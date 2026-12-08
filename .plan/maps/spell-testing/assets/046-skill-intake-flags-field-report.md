# Decision report: Skill: intake flags field

Ticket: [046](../tickets/046-skill-intake-flags-field.md). Source decision: [027 report](027-intake-flags-on-spell-entries-report.md).

## Outcome

Docs only. `spell-intake.md` and `spell-batch.md` now follow the `intake_flags` field.

- Intake writes flags to `intake_flags`, not `notes`. With no flags, the key is left out.
- A rewrite at intake or review moves flags from an old file's `notes` into `intake_flags`, never copying, so a flag lives in one place.
- `spell-batch.md` reads the flags from the report.

## Implementer choices

- `spell-batch.md` sends an entry with flags still in `notes` back through intake steps 3 and 4. Without that, its report lists no flags.
- `code-review`'s Spec and Standards axes went into the council brief instead of a second set of reviewers.
- `domain-modeling`: `CONTEXT.md` and ADR 0021 already fit, so neither changed.
- No `CHANGELOG.md` line added. Line 16 records an earlier skill-doc change, so one is optional.

## Evidence

Release build: `bench spell` and `bench batch --test-spell` printed the `Flag:` line, and `lift.json` held the object.

## Audit

Council APPROVE at round 3, auto mode full. Scores: claude 9 (round 2), gemini 10, gpt 9. No open problems.

- Fixed: say to leave the key out when there are no flags (claude blocking, gemini and gpt minor).
- Declined (1): gpt minor, the doc does not say blankness is trimmed. "Blank" covers it and `bench spell` refuses a blank flag.
- Rebutted, dropped by claude in round 2:
  - Homebrew-only is unstated: intake writes only homebrew entries.
  - `data.homebrew_spells[].intake_flags` is unverified: command output showed it.

## Surfaced tickets

None.
