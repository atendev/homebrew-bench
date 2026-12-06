---
id: 027
title: Intake flags on spell entries
type: grilling
mode: HITL
status: closed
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

Decided in auto mode: the main thread wrote the questions and a sonnet grilling subagent answered them. The full record is in [the decision report](../assets/027-intake-flags-on-spell-entries-report.md).

**Field.** Spell entries gain `intake_flags`, a list of the monster `IntakeFlag { path, note }` type, optional (`serde(default)`, skipped when empty). There is no kind enum: nothing reads flags by kind. `deny_unknown_fields` stays, so `intake_flags` becomes a known key. A doc comment on the field says it is homebrew only and never blocks. `bench schema spell` derives the schema from the type at run time (bench-core/src/schema.rs), and no spell schema export is checked in, so the field and its comment appear in the export with nothing to regenerate.

**Checks.** The flag checks live in `SpellEffect::check_source`, beside the `pasted_source` check, so every load path runs them: `SpellEffect::parse` (the effects-file catalog at spell.rs:155 and the `--spell` loader at spell.rs:240) and `check_homebrew_list` (spell.rs:217), which checks the entries a saved encounter state carries. `intake_flags` is refused on an entry whose `source` is not `homebrew`, so SRD entries can't carry flags and the effects-file hash does not move. A flag's `path` and `note` must be non-blank after trimming. `path` stays free text and does not have to resolve, because some flags point at absent or defaulted fields (a cantrip with no `scaling`, a fixed DC left out).

**Fingerprint.** It stays a hash of the entry as stored, flags included. An empty list serializes to nothing, so every existing entry keeps its fingerprint. Moving flags from `notes` into `intake_flags` changes that file's fingerprint, which is the fingerprint's job.

**Where flags show.**
- Batch and spell-lift reports: `HomebrewSpellRow` gains `intake_flags` (`serde(default)`, skipped when empty). JSON carries them; `report.txt` and the HTML list each flag under its homebrew spell line. Listing them does not grade the spell.
- Cast card: `bench spell` prints one `Flag: <path>: <note>` line per flag, after the engine's `Note:` lines.
- Replay header: the replay header is the batch fight log header (batch.rs:1098-1105), which `--fight <index>` prints when it replays one fight. It and the live `SPELL` line get a count suffix, `..., fingerprint F, N intake flags`, not the full list. The suffix is left out when there are none, so existing log text is unchanged. The fingerprint already pins the exact entry, and the report and cast card carry the list. The live line stays hidden from the public view.

**Existing entries.** No migration. Old files still parse and keep their fingerprints. The engine never parses `notes`. The skill moves flags from `notes` into `intake_flags` when it rewrites a file at intake or review, and never copies them, so a flag lives in one place. Until then, an old file's flags stay in `notes`, so its report, cast card and header count show no flags. The agent still reads `notes` at review.

**Version.** The report JSON shape changes, so the engine takes a patch bump. An engine version change marks the curve and spell baseline stale (baseline.rs:221-222), so each engine slice regenerates the stamped baselines in the same ticket, as earlier build tickets did. Fight results and the effects-file hash stay the same, so only the version stamp should move.

**Build tickets.** Three thin slices, engine before skill:

1. *Intake flags field on spell entries* (engine): the field, the homebrew-only and non-blank checks, the doc comment, the cast card's `Flag:` lines, the ADR 0021 note on where flags live, a patch bump and regenerated baselines. Blocked by nothing.
2. *Intake flags in batch reports and log headers* (engine): `HomebrewSpellRow` in the batch and spell-lift reports (JSON, `report.txt`, HTML), and the count suffix on the fight log header and the live `SPELL` line, with a patch bump and regenerated baselines. Blocked by slice 1.
3. *Skill: intake flags field* (docs): `spell-intake.md` writes `intake_flags` instead of `notes` and moves flags out of old `notes`; `spell-batch.md` reads the flags from the report. Blocked by slices 1 and 2.

The ordering is the compatibility rule. `deny_unknown_fields` stays, so an engine without slice 1 refuses a file that has `intake_flags`. The skill must not write the key until slice 1 ships, which is why slice 3 is blocked by it.

Timing: wall 7m, active 6m, user 0s, wait 1m, blocked 0s | grill 2m, audit 4m (3 rounds) | tools 72 (15 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $2.66 opus-5-5 + $0.01 haiku-5-5 + $0.14 sonnet-5-5
