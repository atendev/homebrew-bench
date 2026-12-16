---
id: 072
title: One test-support module and one data helper
type: task
mode: AFK
status: open
blocked_by: [023, 037, 045, 050, 052]
claimed: false
---

## Question

There is no shared test support. The same helpers and the same 14-field spec literal are copied across test modules, and some tests depend on which monster happens to be first in the panel. Build one test-support module and move the copies onto it.

## Done when

- [ ] One module (`cfg(test)`, plus a `testing` feature for integration tests) has builders for a fixture, a party, a `BatchSpec`, a `LiftSpec`, a panel and encounter states.
- [ ] Each helper below has one definition. The report gives the grep counts before and after.
- [ ] The spell-lift tests name their panel member or build a small synthetic panel. None uses `level(5).single[0]` or `level(3).group[0]`.
- [ ] After a full test run, no `bench-spell-book-*` file is left in the temp folder.
- [ ] The test count is unchanged and everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "shared test support" item of the architecture audit; the "disk reads", "temp files" and "panel membership" items of the quality audit.
- Copies at 1177f6e (find by name; the tests moved):
  - `fixture(id)`: `batch.rs:1804`, `spell_panel.rs:478`, `calibration.rs:10`, `movable_zone_repick.rs:22`.
  - The 14-field `BatchSpec` literal: `batch.rs:1808`, `calibration.rs:18`, `movable_zone_repick.rs:51`, `spell_panel.rs:515`.
  - `LiftSpec`: `spell_lift.rs:876`, `spell_baseline.rs:239`, `spell_report.rs:723`.
  - The committed panel, loaded inline about 13 times.
  - `homebrew()` 4 times, `duel` 3 times, and in `engine/tests`: `arena` 4, `hp` 5, `held` 4.
- Panel membership: `spell_lift.rs:894, 916, 932`. A panel regen silently changes what those tests test.
- Temp files: `spell.rs:1431`.
- The single data helper over the disk adapter came with ticket 023. Put it in this module.
- Baseline: none.

## Resolution

