# 118 Batch the journal's sync_data: decision report

## Timing (cause proven)

`bench baseline generate --spells --fights 1 --threads 4 --out <scratch>`, fresh folder each run, release binary, under the heavy-job lock, 5 repetitions, wall ms. "before" is HEAD (`sync_data` per row), "after" is this change. Disk is the worktree/overlay disk; shm is `/dev/shm`.

| | disk | shm |
|---|---|---|
| before | 21604, 21228, 22321, 23470, 23269 (median 22321) | 8893, 8755, 8844, 8914, 8883 (median 8844) |
| after | 9195, 9280, 9171, 9363, 9380 (median 9280) | 8836, 8777, 8761, 8938, 8856 (median 8836) |

The per-row `sync_data` accounted for about 13 s of the disk wait (22.3 s to 9.3 s); the remaining 0.4 s over shm is not the journal. On shm the change is flat, as expected. All four output tables are `cmp`-identical. Committed tables untouched; `baseline status` and `status --spells` show 0 stale.

## Decisions

1. **Batch by count and time, plus phase end.** Options: one flush per N rows; per phase only; per N rows or T seconds. Chosen (main thread): flush after 256 unsynced rows, or when a row is appended 5 s after the last flush, and at the end of every `run_journaled` phase (finished or stopped), on `sync()`, and on drop. Per phase alone would leave a long phase (a spells pass) wholly unflushed.
2. **Guarantees from ticket 009.**
   - Table writes stay atomic: `write_atomic` (temp file, `sync_all`, rename) is unchanged.
   - Checkpointed rows survive a kill: each row is `write_all`ed to the file at once, so it sits in the OS page cache and survives a killed process (SIGKILL, panic, Ctrl-C). Drop and phase end flush the rest.
   - Covers fewer rows: only power loss or kernel crash. Rows since the last flush (at most 256 rows or about 5 s of rows, plus the open phase) may be missing. Safe because the journal is a local crash log, not a source of truth (ADR 0033): a missing row reruns, a torn or hole line is already dropped on open, and the final table is flushed before the journal is deleted.
3. **`finish` skips the flush** it would otherwise do on drop: the file is deleted next.
4. **Council.** Two seats (gpt out of quota). Round 1: claude 7 DISAPPROVE (blocking: no phase-boundary flush or test), gemini 8 APPROVE. Fixed with the phase-end `sync()` and a test. Round 2: claude 8 APPROVE, gemini 9 APPROVE.
5. **Declined minors (4).** `Drop` flush not provable in a test above the page cache; Windows handle ordering in `finish` (Linux-only repo); `sync()?` can mask a phase error when both fail (the flush failure is the worse fact); the timer is checked only on append (documented).

Tests: bench-core lib 1158 pass (3 new journal tests). No `RULES_EPOCH` change, no regen, no version bump.
