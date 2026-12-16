---
id: 016
title: Incremental generation with a full rebuild option
type: task
mode: AFK
status: open
blocked_by: [010, 014, 083]
claimed: false
---

## Question

Give the reference data one generation interface in bench-core: plan the rows, compare fingerprints, run only the stale rows, and assemble the table from committed, journaled and fresh rows. `--full` re-runs everything, for a real rule change.

## Done when

- [ ] On an unchanged repo, `baseline generate`, `generate --spells` and `baseline panel` run zero fights and leave the files byte-identical.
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

