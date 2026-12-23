---
id: 118
title: "Batch the journal's sync_data"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`bench-core/src/journal.rs` (line 114) calls `sync_data` after every appended row. At ticket 027's HEAD 2b229946 (pre-036, not re-measured at be49439d) a spells regen on the overlay disk waited about 26 s on disk against tmpfs; `sync_data` per row is the likely cause but was not timed alone. Time it, then batch it: one fsync per N rows or per phase. It must keep the checkpoint and atomic-write guarantees from ticket 009 (a crash loses no committed row and never leaves a torn table), and the report must say how.

## Done when

- [ ] The disk wait is timed on a spells regen with and without the per-row `sync_data`, so the cause is proven or named otherwise.
- [ ] The journal syncs once per N rows or per phase, and a test shows a resumed journal still loses no row that a phase boundary or a clean exit committed.
- [ ] Ticket 009's guarantees hold: checkpointed rows survive a kill, and table writes stay atomic. The report says which guarantee, if any, now covers fewer rows and why that is safe.
- [ ] Tables unchanged (`cmp` identical). Tests pass, and `bench baseline status` shows 0 stale after.

## Notes

- Source: surfaced by [Find where per-fight CPU went](108-find-where-per-fight-cpu-went.md). Findings: `assets/108-findings.md`. Report: `assets/108-find-where-per-fight-cpu-went-report.md`.
- Skills: `verify-homebrew-bench`, `deslop`.
- Baseline: should move no numbers. No regen. Ticket 009: [Checkpoint journal and atomic writes](009-checkpoint-journal-and-atomic-writes.md).

## Resolution
