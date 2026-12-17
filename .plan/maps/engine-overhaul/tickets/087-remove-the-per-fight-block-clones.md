---
id: 087
title: Remove the per-fight monster and party block clones
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

The batch fight loop still clones the monster and party blocks twice per fight. [Batch-loop waste](030-batch-loop-waste.md) made the log lines lazy and the fixture parse once-only, and left these clones: `encounter::build` takes `Entrant`s by value, so `fight` builds a clone for it, and `encounter::add_snapshot` clones each block again. Let the encounter borrow or share the blocks so a fight copies nothing it does not change. Low priority: ticket 030 measured no change from the changes it did make.

## Done when

- [ ] Equality pass on all three tables.
- [ ] A sample fight replays to a byte-identical log: `bench batch ogre --levels 5 --fights 20 --seed 1 --out <scratch>`, then its `samples[].replay` command.
- [ ] The curve pass at 1 fight on 1 thread is timed before and after, and recorded in `assets/timings.md`. If it does not move, say so in the Resolution.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Source: surfaced by [Batch-loop waste](030-batch-loop-waste.md); its [decision report](../assets/030-batch-loop-waste-report.md) names both clone sites.
- Files: `bench-core/src/encounter.rs` (`build` near `:873`, `add_snapshot` near `:710`), `bench-core/src/batch.rs` (the `Entrant` build in `fight`). Find them with `grep -n`; line numbers drift.
- Overlap: [Prepared encounter template per matchup](031-prepared-encounter-template-per-matchup.md) may make this moot, because it builds the encounter once per matchup. Read 031 first and close this ticket if 031 removes both clones.
- Baseline: moves no numbers. No regen.

## Resolution
