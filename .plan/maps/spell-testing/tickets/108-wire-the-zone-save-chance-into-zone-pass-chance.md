---
id: 108
title: Wire the zone save chance into zone pass chance
type: task
mode: AFK
status: open
blocked_by: [084]
claimed: false
---

## Question

Wire the zone save chance into `tactics::zone_pass_chance`, which returns a 1.0 stub since 085.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [085 Build escape by action](085-build-escape-by-action.md) (report: ../assets/085-build-escape-by-action-report.md, Surfaced).
- Regen ticket: regenerate the spell baseline once at the end if any shipped entry moves. Never run beside another regen ticket.

## Resolution

