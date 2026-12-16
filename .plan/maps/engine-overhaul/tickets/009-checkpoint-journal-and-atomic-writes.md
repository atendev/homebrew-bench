---
id: 009
title: Checkpoint journal and atomic writes
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Generation keeps every row in memory and writes once, at the end, with a plain `fs::write`. A run killed at 98% loses everything, and the harness kills background jobs at 2 hours. Make each finished row durable as it completes, resume from those rows, write the final table atomically, and cap the default thread count at 4.

## Done when

- [ ] A CLI test stops a `baseline generate --fights 1 --out <tmp>` run partway and runs it again. The second run reuses the journaled rows, and the final file is byte-identical to an uninterrupted run.
- [ ] A journal row whose inputs digest does not match the current run is ignored, not reused (test).
- [ ] The final table is written to a temp file and renamed. A kill during the write leaves the old file intact.
- [ ] `bench baseline generate --help` and `bench baseline panel --help` show a `--threads` default of 4, or the core count if lower.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A2, Q2 (checkpoint and atomic write), Q14 (thread default), A6 (thread cap), missing test (c) in the architecture audit. Conflicts C3 and C4 in [merge notes](../assets/merge-notes.md).
- Files:
  - `baseline.rs:442-485` (`run_parallel`): holds every result in a `Mutex<Vec>` until the end.
  - `bench/src/main.rs:1164-1170` (`write_reference`), `:1175` (threads default to every core), `:1230-1231, 1262-1263, 1286-1287` (the three end-of-run writes).
- Change:
  - As each row finishes, append one JSON line `{row id, inputs digest, result}` to `<out>.journal.jsonl`, beside the output. Add `*.journal.jsonl` to `.gitignore`.
  - On start, read the journal and skip rows whose id and digest match. Resume is automatic. `--discard-journal` starts clean.
  - Delete the journal after the final rename succeeds.
  - The inputs digest is the run's whole-file fingerprints plus fights and seed for now. [Curve cells carry fingerprints and status names stale rows](013-curve-cells-carry-fingerprints.md) swaps in the row fingerprint.
  - The progress line says how many rows were reused and how many ran.
- Keep assembly in id order (`baseline.rs:499-500`).
- Baseline: moves no numbers. No regen.

## Resolution

Built and audited (two-seat council, approved at round 2: claude 8, gemini 9). Each finished row is appended to `<out>.journal.jsonl` and reused on restart when its id and inputs digest match. The final table goes through `write_atomic` (temp, fsync, rename) and the journal is deleted after the rename. `--discard-journal` starts clean. `--threads` defaults to min(cores, 4). No baseline numbers moved.

Decision report: [009 report](../assets/009-checkpoint-journal-and-atomic-writes-report.md). Code in `bench-core/src/journal.rs`, `baseline::run_journaled`, and `bench/src/main.rs`.

Timing: wall 24m, active 22m, user 0s, wait 57s, blocked 0s | implement 16m, audit 4m (2 rounds), fix 1m | tools 71 (4 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 151k | cost $2.55 sonnet-5-5 + $0.02 haiku-5-5
