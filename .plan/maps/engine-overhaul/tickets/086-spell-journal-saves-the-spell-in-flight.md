---
id: 086
title: Spell journal saves the spell in flight
type: task
mode: AFK
status: closed
blocked_by: [082]
---

## Question

The spell journal saves finished spells only. A `generate --spells` pass stopped partway loses the spell that was running: a two-spell pass stopped at 19 s left a journal with 0 rows. Save a spell's finished rows as they complete, so a resume skips them. Only worth running if long single-spell passes need it.

## Done when

- [x] A test stops a spell pass after some of its rows finish and resumes it: the finished rows are not run again, and the final table is byte-identical to an uninterrupted run.
- [x] The doc lines that say the journal saves finished spells only (verification skill, `features/baselines.md`) are corrected.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: surfaced by [Skills and docs for the new regen workflow](026-skills-and-docs-for-the-new-regen-workflow.md), whose decision report lists it.
- Files: `bench-core/src/journal.rs`, `spell_baseline.rs` (journal use near `:110`). Find them with `grep -n`.
- Overlap: 082 edits the same journal files. It blocks this ticket.
- Baseline: moves no numbers. No regen.

## Resolution

Done. A `generate --spells` pass journals each panel-member job as it finishes (`spell/<id>/job/<n>`), so a stopped pass resumes at the jobs it had not finished. The per-spell journal line is gone. A resumed job re-registers its control run with `ControlCache::adopt`, so the stored controls come out the same. The test truncates a one-spell journal to half its jobs, resumes, and checks that only the missing jobs ran and the table matches an uninterrupted run byte for byte. The verification skill and `features/baselines.md` now say jobs are saved as they finish. `N rows reused from the journal` counts jobs on a spell pass. Moves no numbers. Council single-mode claude, round 1, APPROVE 8. Report: `assets/086-spell-journal-saves-the-spell-in-flight-report.md`.

Timing: wall 17m, active 17m, user 0s, wait 0s, blocked 0s | implement 8m, audit 8m (1 round) | tools 27 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 111k | cost $0.97 sonnet-5-5 + $0.01 haiku-5-5
