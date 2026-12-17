---
id: 016
title: Incremental generation with a full rebuild option
type: task
mode: AFK
status: open
blocked_by: [010, 014, 083]
claimed: true
---

## Question

Give the reference data one generation interface in bench-core: plan the rows, compare fingerprints, run only the stale rows, and assemble the table from committed, journaled and fresh rows. `--full` re-runs everything, for a real rule change.

## Done when

- [ ] On an unchanged repo, `baseline generate`, `generate --spells` and `baseline panel` run zero fights and leave the files byte-identical. (The committed lift rows carry no fingerprints until ticket 018 stamps them, so for `generate --spells` the check holds on a table after `stamp-spells`, not on the committed file.)
- [ ] A test edits one fixture in a scratch data set: exactly that fixture's rows re-run, and the merged table's pooled cells equal `build_cells(fixtures)`.
- [ ] A test shows a row generated alone equals the same row from a full run, and that output is identical across thread counts.
- [ ] `--full --fights 1` gives rows byte-identical to the pass taken before this change (all three tables).
- [ ] The progress output says how many rows were reused and how many ran.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A1 (`regenerate(set, selector, mode)`), Q1, Q2, missing tests (a), (b) and (d) in the architecture audit. Conflict C5 in [merge notes](../assets/merge-notes.md).
- Files: `baseline.rs:400-513` (`run_fixture`, `generate`, `run_parallel`), `spell_panel.rs:297-334`, `spell_baseline.rs:103-151`, `bench/src/main.rs:1220-1287` (three generate arms that repeat spec building and progress closures).
- Change: one generator loop over row jobs for all three tables. Mode is incremental by default, or full. The selector is in the interface now; its CLI flags come in [Generator CLI: selectors, dry run and one job pool](017-generator-cli-selectors-dry-run-and-one-job-pool.md).
- The journal from ticket 009 is the crash safety. A killed full run resumes from it.
- Aggregates such as `CrCell` are always rebuilt from rows, never merged.
- Keep assembly in id order.
- From [Stale reasons stay in the file, per row](083-stale-reasons-stay-in-the-file-per-row.md): a partial per-cell regeneration must restamp the row's fixture hash together with its cells.
- Baseline: moves no numbers. No regen. The first real incremental run is ticket 018.

## Scope change from ADR 0033 (ticket 001)

`--full` is the response to an epoch or policy bump. A partial regen never repairs a canary failure caused by changed code.

## Resolution

Done. One generation interface in `bench-core/src/regen.rs` (`Regen`, `Mode`, `Selector`, `Fate`, `Generated`). The curve, spell panel and spell lift generators reuse current rows from the table at `--out`, run only missing or stale units (fixture, panel level, spell), rebuild aggregates from rows, and print `<table>: N rows reused from the committed table, M ran`. `--full` on `generate` and `panel` reruns everything. Tests cover one edited fixture (only its rows run, pooled cells equal `build_cells`), a row alone equals the full-run row, and thread counts 1, 2 and 3 agree. `--full --fights 1` rows are byte-identical to the 2027cdb binary on all three tables. Council APPROVE in round 4 (claude 8, gemini 9). Report: [decision report](../assets/016-incremental-generation-with-a-full-rebuild-option-report.md).

Deviation: done-when #1 holds for the lift table only after `stamp-spells`, because the committed lift rows carry no fingerprints until ticket 018. Ticket 018 must check the original wording on a real run.

Surfaced: Panel level currency ignores non-member fixtures (task, blocked-by this ticket).

Timing: wall 27m, active 24m, user 0s, wait 1m, blocked 0s | implement 20m, audit 4m (3 rounds), fix 1m | tools 95 (11 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $3.10 sonnet-5-5 + $0.02 haiku-5-5
