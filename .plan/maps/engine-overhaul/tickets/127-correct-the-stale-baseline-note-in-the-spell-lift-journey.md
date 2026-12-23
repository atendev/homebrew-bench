---
id: 127
title: "Correct the stale-baseline note in the spell-lift journey"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

The spell-lift journey in the verify-homebrew-bench skill says its warning means `main` is stale. Ticket 126 found the warning comes from the 2-fight run. Correct the note.

## Done when

- [x] The note matches what a run of the journey shows.

## Notes

Source: ticket 126.

## Resolution

The journey's `Stale spell baseline` warning comes from `--fights 2` differing from the 100 the committed rows were measured at, not from a stale `main`: it shows at 2, 20 and 101 fights and not at 100, while `baseline status --spells` is current. `features/spell-lift.md` now says so. Report: `../assets/127-correct-the-stale-baseline-note-in-the-spell-lift-journey-report.md`. Council APPROVE in round 1.

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | implement 4m, audit 43s (1 round) | tools 23 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 99k | cost $0.54 sonnet-5-6 + $0.01 haiku-5-5
