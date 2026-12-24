---
id: 185
title: Refuse unknown keys on damage entries
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Refuse an unknown key on a damage entry, so a `plus` written inside a damage list or another `plus` is an error instead of being silently dropped.

## Notes

- Source: [178 Build `plus` on damage effects](178-build-plus-on-damage-effects-and-the-slaying-bow.md) (report: ../assets/178-build-plus-on-damage-effects-and-the-slaying-bow-report.md).
- 178 only documented this in the intake text.

## Resolution

Damage entries and `damage` effects now refuse unknown keys, so a `plus` inside a damage list or another `plus` is a parse error (engine 0.1.101; no vintage step, no epoch, no stale rows). Report: ../assets/185-refuse-unknown-keys-on-damage-entries-report.md

Timing: wall 15m, active 15m, user 0s, wait 0s, blocked 0s | setup 12m, audit 2m (1 round) | tools 27 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 93k | cost $0.57 sonnet-5-6 + $0.01 haiku-5-5
