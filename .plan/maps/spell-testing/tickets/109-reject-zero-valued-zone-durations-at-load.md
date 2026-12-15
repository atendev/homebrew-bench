---
id: 109
title: Reject zero-valued zone durations at load
type: task
mode: AFK
status: closed
blocked_by: []
claimed: true
---

## Question

Make the loader reject a zone with a zero-valued duration. `check_zones` accepts one today, and the zone then ends at its first tick.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [084 Build zones](084-build-zones.md); its report, [../assets/084-build-zones-report.md](../assets/084-build-zones-report.md), lists the gap under Surfaced.
- No baseline regen.

## Resolution

`check_zones` refuses a zone `duration` of `rounds`, `minutes`, `hours` or `days` with value 0 ("a zone's duration must be 1 or more"), pinned by one test over the four units. Load-time only: no engine bump, no baseline regen. Report: [109 report](../assets/109-reject-zero-valued-zone-durations-at-load-report.md).

Timing: wall 10m, active 9m, user 0s, wait 43s, blocked 0s | implement 8m, audit 1m (1 round) | tools 30 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 86k | cost $0.70 sonnet-5-5 + $0.01 haiku-5-5
