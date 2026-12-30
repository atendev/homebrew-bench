---
id: 235
title: Build six-member spell panels that keep their members
type: task
mode: AFK
blocked_by: [234]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T12:03:54Z
---

## Question

Build 234's six decisions: up to six members per shape, kept while in the band (`bench baseline panel --repick` starts over), equal shape weights, plain mean, the leave-one-out report line, and the ADR 0020 and `CONTEXT.md` updates.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [234](234-stop-one-test-monster-swinging-a-levels-spell-ratings.md) (Answer, including its "For the build" paragraph; report: ../assets/234-stop-one-test-monster-swinging-a-levels-spell-ratings-report.md).
- Regen ticket: about 489,000 fights, roughly 12 minutes at 4 threads (estimate). `bench baseline status --spells` must first name every lift row that stores a control win rate stale. Never run beside another regen ticket.
