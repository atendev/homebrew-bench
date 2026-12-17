---
id: 011
title: Release-only regen entry point
type: task
mode: AFK
status: closed
blocked_by: [010]
---

## Question

A regen through a debug build is about 9x slower, and `cargo run` is a debug build. Part of the last batch's lost hours came from exactly that. Make a slow regen impossible to start by accident, and give every regen one entry point that follows the CPU rules.

## Done when

- [ ] `target/debug/bench baseline generate --out <scratch>` at the default fight count exits with an error that names the release binary. With `--allow-debug`, or at 5 fights or fewer, it runs (the tests need that).
- [ ] `scripts/regen.sh generate --fights 1 --out <scratch>` returns at once, the job survives the calling shell, and its log holds a timestamp on every `[done/total]` progress line.
- [ ] A second `scripts/regen.sh` call while one is running refuses and names the running job.
- [ ] `AGENTS.md` names the script as the only way to start a regen.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the brief for this map (release-only regen entry points), the gotchas in both audits. Added by the merge agent.
- Files: the baseline arms in `bench/src/main.rs`, a new `scripts/regen.sh`, `AGENTS.md`.
- The script: builds the release binary under the heavy-job lock, refuses when another regen holds the lock, then runs `nohup nice -n 19 target/release/bench baseline <args> --threads 4`, detached. It prints the log path and how to resume (the journal makes a rerun cheap).
- The harness kills background commands at 2 hours. `nohup` plus the journal from [Checkpoint journal and atomic writes](009-checkpoint-journal-and-atomic-writes.md) is what makes long runs safe.
- Baseline: moves no numbers. No regen.

## Resolution

Done. `refuse_debug_build(allow_debug, fights)` in `bench/src/main.rs` refuses a debug build at more than 5 fights unless `--allow-debug` is set, with an error that names the release binary. The curve, spell and panel generate arms call it after argument and path validation, and ticket 015 calls it too. `progress_line` prints every `[done/total]` line with an ISO UTC timestamp. `scripts/regen.sh <generate|panel> [args]` builds the release binary through `vb build` (heavy-job lock, `nice -n 19`), takes `target/.regen.lock`, writes `target/.regen.job` (pid, start, log, args), then detaches `nohup nice -n 19 target/release/bench baseline <args> --threads 4`. A second call refuses and names the running pid and log. `--threads` above 4 is refused, and `--allow-debug` is refused in the script. `AGENTS.md` and the verify skill name the script as the only way to start a regen. Scratch run: `scripts/regen.sh generate --fights 1 --out <scratch>` returned after the build with every log line timestamped. Council: APPROVE round 2 (claude 8, gemini 8). Report: [assets/011-release-only-regen-entry-point-report.md](../assets/011-release-only-regen-entry-point-report.md).

Timing: wall 7m, active 5m, user 0s, wait 1m, blocked 0s | setup 4m, audit 3m (1 round) | tools 40 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 105k | cost $1.08 sonnet-5-5 + $0.01 haiku-5-5
