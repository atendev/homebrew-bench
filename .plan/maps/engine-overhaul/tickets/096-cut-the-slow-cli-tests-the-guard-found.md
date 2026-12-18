---
id: 096
title: Cut the two slow cli tests the guard found
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

Ticket 092's guard (`scripts/slow-tests.sh`) found two cli tests at about 12 s each, and the child that built it measured on a busy machine, so the times may be high. Cut each to a fast twin or move it to the slow tier (`#[ignore]` with a one-line reason), and keep what each proves.

## Done when

- [ ] `scripts/slow-tests.sh` lists no cli test over 10 s on a quiet machine.
- [ ] Each cut test keeps the property it proves, and the cut is recorded with its before and after times.

## Notes

- Source: surfaced by [Add a test-time guard that lists any test over 10 s](092-a-test-time-guard.md), whose report (`assets/092-a-test-time-guard-report.md`) names the tests.
- Run the guard first and read the names from its output. Do not guess them.
- Skills: `verify-homebrew-bench`. Run every test under `nice -n 19` and the heavy-job lock.
- Baseline: moves no numbers. No regen.

## Resolution

Timing: wall 7m, active 7m, user 0s, wait 0s, blocked 0s | implement 7m | tools 7 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 59k | cost $0.24 sonnet-5-5

Already met. `scripts/slow-tests.sh` lists no test over 10 s (lib and cli). The slowest cli test, `a_level_selector_reruns_only_that_panel_level`, takes 6.39 s at load 5.2. Ticket 095's opt-level 2 removed the two 12 s tests. No code change. Report: `assets/096-cut-the-slow-cli-tests-the-guard-found-report.md`.
