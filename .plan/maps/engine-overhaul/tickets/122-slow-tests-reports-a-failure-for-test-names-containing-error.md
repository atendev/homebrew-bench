---
id: 122
title: "slow-tests.sh reports a failure when a test name contains error:"
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

`scripts/slow-tests.sh` reports "a build or test failed" whenever a test name contains `error:`, such as the `error::tests` module. How should its grep be anchored so passing test lines do not match?

## Notes

Source: ticket 080 report.

## Resolution

Anchor the cargo-error alternative to the start of the line: `^error(\[E[0-9]+\])?:`. Cargo prints compiler errors at column 0, while a passing test line starts with `test `, so names like `error::tests::x` no longer match. `... FAILED` test lines and real `error[E0xxx]:` / `error: could not compile` lines still do. Checked on synthetic output; the fix is script-only, so no test run was needed. Report: `assets/122-slow-tests-reports-a-failure-for-test-names-containing-error-report.md`.

Timing: wall 1m, active 57s, user 0s, wait 24s, blocked 0s | audit 1m (1 round) | tools 17 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 76k | cost $0.43 sonnet-5-5 + $0.01 haiku-5-5
