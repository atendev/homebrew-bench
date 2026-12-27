# 089 Skill: zone spells at intake: decision report

Branch t3/zone-spells-intake-auto-mode. Docs only; no engine change, no baseline regen. Gate used: wayfinder-runner under wayfinder-master; the repo has no ticket-loop override.

## Decisions

1. **Where the text lives.** Options: grow spell-intake.md step 2, or a new reference. Chose a new `references/spell-zones.md`, linked from spell-intake.md step 2 and SKILL.md's spell-mode line (main thread). spell-intake.md already held two long zone bullets (`move`, `hold`, `spares`); they moved into the new file so each rule lives once. Step 3 gained one pointer line to the zone flag table.
2. **What counts as a zone.** Zone when the text acts at a moment after the cast; plain `area` when everything lands at the cast, even with a condition "until the spell ends" (this is Entangle's shape per 080); neither when the value is terrain or sight (main thread, from 080).
3. **Moments table.** Maps text phrases to the six moments. Says to read the pasted text, not the SRD spell it resembles, and add `appear` only when the text hurts creatures already inside (main thread, ADR 0025).
4. **Once-per-turn flag.** Text that allows more than one firing per initiative turn is written with the moments it names, reads as once per turn, and is flagged at `effects.<n>.zone.on` (080 decision). Text that already limits itself to once per turn needs no flag (claude seat minor, softened).
5. **`escape` at intake.** Check chosen from the named skill; `dc: spell` only in a save's `on_failure`; a printed DC stays out of the entry, as step 2 already requires for fixed numbers, so `escape` is left off, the sentence is an agent clause and it is flagged (main thread; the engine accepts `{fixed:N}`, but intake's standing rule keeps fixed numbers out). Escape models an action check only; other freeing text uses `until_save` or an agent clause. A plain "Strength check" maps to `strength_athletics` and is flagged as inferred. "Until the spell ends" is `duration: "concentration"` on a concentration spell; on a spell without concentration the text's own duration is written and flagged.
6. **Unmodeled parts.** One flag table: halved Speed, Difficult Terrain, obscurement, drift (dropped, zone stays where placed), shape-shift or granted action, triggers with no moment (leaving, moving within N feet, damage), freeing by anything but an action check, inferred values. A zone whose every effect lands in the table is refused at step 1; one with a modeled effect is accepted with the rest as agent clauses (080 "never a default" rule).
7. **`duration`.** A concentration zone needs none; a zone without concentration needs one or lasts until the encounter ends; minutes and up run only under `long_durations` (engine `rounds_of`).
8. **No `while` or `actions: none`.** 087 is not built, so the text says nothing about them and tells the agent to treat any sentence `bench schema spell` has no key for as an agent clause.
9. **Validation.** Three example entries (an aura with `spares`, a Black Tentacles-shaped placed zone with `escape`, and a caster-turn zone with `turns` and `pick`) loaded with `bench spell` from a debug build. Two appear in the skill text in compact form.

## Audit

Auto mode seated claude and gemini (copilot under 20 credits). Round 1: claude APPROVE 8, three minors; gemini never answered in 10 minutes and was cancelled, per the master's instruction, so the audit ran on the claude seat alone. Fixed two minors (the roster sentence and the once-per-turn exemption). Rebutted one (the step 1 and step 2 cross-references exist in spell-intake.md; examples validated). Round 2: claude APPROVE 9, no problems. Final: APPROVE, round 2, claude 9, gemini skipped (timeout), gpt skipped (quota). Minor problems declined: 0.

## Surfaced

- Neither live-mode.md nor spell-batch.md mentions zones. A follow-up skill ticket covers `bench zone enter|leave`, the aura revert rule, and how a batch report states the zone known limits.
