---
id: 122
title: "slow-tests.sh reports a failure when a test name contains error:"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`scripts/slow-tests.sh` reports "a build or test failed" whenever a test name contains `error:`, such as the `error::tests` module. How should its grep be anchored so passing test lines do not match?

## Notes

Source: ticket 080 report.

## Resolution

<Filled in at close: the decision and the reason for it.>
