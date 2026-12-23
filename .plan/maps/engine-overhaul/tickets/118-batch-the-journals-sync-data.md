---
id: 118
title: "Batch the journal's sync_data"
type: task
mode: AFK
status: closed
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

Timing: wall 20m, active 20m, user 0s, wait 0s, blocked 0s | implement 12m, audit 7m (2 rounds) | tools 50 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 121k | cost $1.43 sonnet-5-5 + $0.01 haiku-5-5

The journal now flushes with `sync_data` once per 256 rows or 5 s, at the end of every `run_journaled` phase, and on `sync()` or drop, not per row. A spells regen (`--fights 1`, 5 runs each) on disk went from a median 22.3 s to 9.3 s; on `/dev/shm` it was 8.8 s both ways, so the per-row sync was the cause. All four output tables are `cmp`-identical, `status` shows 0 stale. Rows are written to the OS at once, so a killed process loses none; only power loss can lose the rows since the last flush, and they rerun. Table writes are unchanged. Report: `assets/118-batch-the-journals-sync-data-report.md`.
