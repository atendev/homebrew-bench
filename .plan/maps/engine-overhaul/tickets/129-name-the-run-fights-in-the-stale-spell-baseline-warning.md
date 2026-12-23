---
id: 129
title: "Name the run fights in the stale spell baseline warning"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

The stale spell-baseline warning says a row's input changed when the run's `--fights` differs from the committed table's. Make it name the run's `--fights`.

## Done when

- [x] The warning names the fight count when that is the difference.

## Notes

Source: ticket 127.

## Resolution

A run whose `--fights` differs from the table's now warns `this run's --fights is N and the spell baseline used 100`. Peer rows are judged at the table's own fights and round cap, so they read as stale only when an input moved. No outcome or baseline data changed. Report: `../assets/129-name-the-run-fights-in-the-stale-spell-baseline-warning-report.md`. Council APPROVE in round 1.

Timing: wall 10m, active 9m, user 0s, wait 38s, blocked 0s | setup 10m | tools 35 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 127k | cost $0.79 sonnet-5-6 + $0.01 haiku-5-5
