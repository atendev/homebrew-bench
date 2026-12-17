---
id: 021
title: Monster batch honors --threads
type: task
mode: AFK
status: closed
blocked_by: [004, 017]
---

## Question

Only if [User-facing batch speed defaults](004-user-facing-batch-speed-defaults.md) said yes. Otherwise close this ticket as out of scope with a line in the map.

`bench batch <monster>` ignores `--threads` and runs its 2,000 fights on one thread. Run its levels through the job pool from ticket 017, with the default the user chose.

## Done when

- [x] `bench batch ogre --fights 100 --seed 1 --threads 4 --out <a>` and the same with `--threads 1 --out <b>` produce identical JSON, report and logs.
- [x] Timed against the 4.0 s the audit measured. The number goes in `assets/timings.md`.
- [x] The lines "Monster batch ignores `--threads`" are corrected in `.agents/skills/verify-homebrew-bench/` (`SKILL.md` and `features/monster-batch.md`).
- [x] `cargo test -p bench --test skill` passes, so the `homebrew-bench` docs match the command catalog.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: A6, architecture audit section 6 question 6.
- Files: `bench/src/main.rs:360-362`, `batch.rs:561-831` (run, replay, invocation).
- Seeds are per fight (`derive_fight_seed`, `batch.rs:763`), so thread count cannot change a result. Sample replay commands must still reproduce their logs.
- Baseline: moves no numbers. No regen.

## Resolution

`bench batch <monster>` honors `--threads` (default `min(cores, 4)`, thread count in no output). `batch::run_with_threads` spreads the fights over the ticket 017 pool (`baseline::run_parallel`); `batch::run` keeps one thread for its other callers. Threads 4 and 1 give byte-identical reports and logs. Ogre, 100 fights per level: 0.82 s at 4 threads, 2.6 s at 1 (audit measured 4.0 s on an older build). The "ignores `--threads`" lines are corrected. No number moved. Report: `assets/021-monster-batch-honors-threads-report.md`.

Timing: wall 17m, active 17m, user 0s, wait 0s, blocked 0s | implement 3m, audit 58s (3 rounds), fix 12m | tools 31 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 91k | cost $0.83 sonnet-5-5 + $0.01 haiku-5-5
