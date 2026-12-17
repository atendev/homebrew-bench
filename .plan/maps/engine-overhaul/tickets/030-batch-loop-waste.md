---
id: 030
title: "Batch-loop waste: lazy log lines, clones and parses"
type: task
mode: AFK
status: closed
blocked_by: [007, 018]
claimed: true
---

## Question

The batch fight loop does work it then throws away. It formats every log line even when logging is off, clones the monster and party blocks twice per fight, and re-parses fixture JSON per job. Remove that waste without changing a result or a log.

## Done when

- [x] Equality pass on all three tables.
- [x] A sample fight replays to a byte-identical log: `bench batch ogre --levels 5 --fights 20 --seed 1 --out <scratch>`, then its `samples[].replay` command.
- [x] The curve pass at 1 fight on 1 thread is timed before and after, and recorded in `assets/timings.md`.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q13 (logging, per fight, per job), the pipeline facts in the architecture audit's appendix.
- Files:
  - `batch.rs:868-1016, 1104-1112`: `Log::line(format!(..))` formats even when logging is off, including `plan.log_line()` for every decision (`:970, 983, 995`). Check `enabled` first, or take a closure.
  - `batch.rs:834-839`: monster and party blocks cloned twice per fight.
  - `spell_lift.rs:349-357`: fixture JSON parsed again for every job.
- Blocked by 007 because both edit `fight`.
- Baseline: moves no numbers. No regen.

## Resolution

Closed. Per-decision and per-event log lines in `fight` and the legendary loop are built lazily (`Log::line_with`), and `LiftSpec::fixture` parses each embedded fixture once per process. Equality pass on curve, panel and spell-lift: byte-identical. Sample logs and a replay: byte-identical. Curve pass at 1 fight on 1 thread: 21.1 s base, 21.2 s new, no measurable change (`assets/timings.md`). The two per-fight monster and party clones stay: the second is in `encounter::add_snapshot`. See [report](../assets/030-batch-loop-waste-report.md).

Timing: wall 31m, active 31m, user 0s, wait 0s, blocked 0s | implement 22m, audit 2m (2 rounds), fix 6m | tools 28 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 91k | cost $0.83 sonnet-5-5 + $0.01 haiku-5-5
