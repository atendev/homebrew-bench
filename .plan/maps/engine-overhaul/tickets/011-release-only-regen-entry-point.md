---
id: 011
title: Release-only regen entry point
type: task
mode: AFK
status: closed
blocked_by: [010]
claimed: true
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

Timing: wall 7m, active 5m, user 0s, wait 1m, blocked 0s | setup 4m, audit 3m (1 round) | tools 40 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 105k | cost $1.08 sonnet-5-5 + $0.01 haiku-5-5
