---
id: 044
title: Intake flags field on spell entries
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the first slice decided in [Intake flags on spell entries](027-intake-flags-on-spell-entries.md): an `intake_flags` field on spell entries, with its checks and the cast card lines.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **Field.** `intake_flags`, a list of the monster `IntakeFlag { path, note }` type, optional (`serde(default)`, skipped when empty), with no kind enum. `deny_unknown_fields` stays. A doc comment says it is homebrew only and never blocks. `bench schema spell` derives the schema at run time, so nothing is checked in to regenerate.
- **Checks.** In `SpellEffect::check_source`, beside the `pasted_source` check, so every load path runs them: `SpellEffect::parse` and `check_homebrew_list`. `intake_flags` is refused on an entry whose `source` is not `homebrew`, so the effects-file hash does not move. A flag's `path` and `note` must be non-blank after trimming. `path` stays free text and need not resolve.
- **Fingerprint.** Still a hash of the entry as stored. An empty list serializes to nothing, so existing entries keep their fingerprints.
- **Cast card.** `bench spell` prints one `Flag: <path>: <note>` line per flag, after the engine's `Note:` lines.
- **Docs.** An ADR 0021 note on where flags live. Add a CHANGELOG entry and a patch version bump, and regenerate the stamped baselines with `--threads 4` or lower. Fight results and the effects-file hash stay the same, so only the version stamp should move.
- **Order.** The skill must not write `intake_flags` until this ships, because an engine without it refuses the key. That is why [Skill: intake flags field](046-skill-intake-flags-field.md) is blocked by this ticket. The next slice is [Intake flags in batch reports and log headers](045-intake-flags-in-batch-reports-and-log-headers.md).
- Decision report: [../assets/027-intake-flags-on-spell-entries-report.md](../assets/027-intake-flags-on-spell-entries-report.md).

## Resolution

Built as decided, engine 0.1.52. Spell entries take `intake_flags`; `check_source` refuses them on a non-homebrew entry and refuses a blank `path` or `note`; `bench spell` prints a `Flag:` line per flag after its notes and carries them in the card JSON. Entries without flags keep their fingerprints, and the baselines moved only their version stamp. `cargo test` passes 681 with 1 ignored. Council round 1 APPROVE (claude 8, gemini 10, gpt 9). See [the decision report](../assets/044-intake-flags-field-on-spell-entries-report.md).

Timing: wall 55m, active 54m, user 0s, wait 45s, blocked 0s | implement 52m, audit 2m (1 round) | tools 67 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 151k | cost $1.48 sonnet-5-5 + $0.01 haiku-5-5
