---
id: 108
title: Wire the zone save chance into zone pass chance
type: task
mode: AFK
status: closed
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

`choose_escape` now multiplies in `Ctx::zone_pass_chance`: the chance of passing every zone save that would land the same condition again before the creature next acts (its own turn end, other casters' turns, its next turn start; one per spell per turn, under the engine's membership, `pick`, `turns`, `hold` and aura gates). Zones rules epoch 0 to 1, engine 0.1.110, 34 spell lift rows regenerated. Report: ../assets/108-wire-the-zone-save-chance-into-zone-pass-chance-report.md.

Timing: wall 27m, active 26m, user 0s, wait 1m, blocked 0s | implement 25m, audit 2m (1 round) | tools 49 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 166k | cost $1.36 sonnet-5-6 + $0.01 haiku-5-5
