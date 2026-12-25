---
id: 211
title: Build Fear's lost turns
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build Fear's lost action as decided in [162](162-forced-dash-of-a-frightened-creature.md).

## Notes

- Skills: `tdd`, `code-review`.
- Regen ticket: regenerate the spell baseline once at the end (one stale row expected). Never run beside another regen ticket.

## Resolution

**Built as 162 decided.** `fear`'s Frightened condition has `while: [actions none]` and lasts `until_save` WIS tied to concentration, so a feared creature takes no action until a turn-end save succeeds. The agent clauses and the entry note carry what the engine leaves out. Spell intake has the forced-Dash rule, ADR 0034 has a bullet, and live mode has the two restore overrides and the cornered one, all driven with the real binary. No epoch, policy or vintage step.

One spell-lift row was stale and was regenerated: win lift -0.5 to +1.5 [-1.5, +4.5] at 100 fights a member, casts 38 to 487. A 500-fight probe on 0.1.113 repeats 162's figures: +5.4 as built, +12.1 in open ground. Report: [211 report](../assets/211-build-fears-lost-turns-report.md).

Timing: wall 24m, active 23m, user 0s, wait 1m, blocked 0s | setup 24m | tools 67 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 160k | cost $1.45 sonnet-5-6 + $0.01 haiku-5-5
