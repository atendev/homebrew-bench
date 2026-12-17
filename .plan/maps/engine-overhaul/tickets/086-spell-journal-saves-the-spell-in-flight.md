---
id: 086
title: Spell journal saves the spell in flight
type: task
mode: AFK
status: open
blocked_by: [082]
claimed: false
---

## Question

The spell journal saves finished spells only. A `generate --spells` pass stopped partway loses the spell that was running: a two-spell pass stopped at 19 s left a journal with 0 rows. Save a spell's finished rows as they complete, so a resume skips them. Only worth running if long single-spell passes need it.

## Done when

- [ ] A test stops a spell pass after some of its rows finish and resumes it: the finished rows are not run again, and the final table is byte-identical to an uninterrupted run.
- [ ] The doc lines that say the journal saves finished spells only (verification skill, `features/baselines.md`) are corrected.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: surfaced by [Skills and docs for the new regen workflow](026-skills-and-docs-for-the-new-regen-workflow.md), whose decision report lists it.
- Files: `bench-core/src/journal.rs`, `spell_baseline.rs` (journal use near `:110`). Find them with `grep -n`.
- Overlap: 082 edits the same journal files. It blocks this ticket.
- Baseline: moves no numbers. No regen.

## Resolution

