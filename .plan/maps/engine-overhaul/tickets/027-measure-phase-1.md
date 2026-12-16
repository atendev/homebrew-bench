---
id: 027
title: Measure phase 1
type: task
mode: AFK
status: open
blocked_by: [023, 024, 025, 026]
claimed: false
---

## Question

Phase 1 promised a far faster build, test run and regen. Measure it with the same commands the audits used, and write the before and after numbers side by side.

## Done when

- [ ] `assets/timings.md` has a before column (from the audits) and an after column, each row with its command and conditions, for: clean release build, release build after an engine edit, test build after an engine edit, full `cargo test` run, and the three `--fights 1 --threads 1` passes (curve, panel, spells) with their x100 estimates.
- [ ] Measured incremental cases are in the file: a version bump (expect zero rows), a change to one spell no curve fight casts, a change to one fixture, and `bench baseline verify --sample 40`.
- [ ] Each target is marked met or missed: `cargo test` at 30 s or less, a one-spell regen at 2 minutes or less, an edit-to-green loop at 40 s or less. Each miss is surfaced as a ticket.
- [ ] `git status --short data/baseline` is clean afterwards.

## Notes

- Skills: `verify-homebrew-bench`.
- Sources: section 2 and section 7 of both audits. They hold the exact commands (M3, M7, M8, M14 and the quality audit's measurement log).
- Measure the way the audit did: a `git archive` copy with its own target dir, one heavy job at a time under the lock and `nice -n 19`, and an edit that appends a dead function to `engine.rs`.
- Do the incremental cases in a scratch copy of `data/`, never in the repo's own.
- No full regen. The x100 estimate from the 1-fight passes is the same method the audit used, so the comparison is fair.
- This ticket's numbers feed [Split bench-core into crates?](069-split-bench-core-into-crates.md).
- Baseline: none.

## Resolution

