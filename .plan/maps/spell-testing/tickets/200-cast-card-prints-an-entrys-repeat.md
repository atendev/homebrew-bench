---
id: 200
title: Cast card prints an entry's `repeat`
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Make the cast card print an entry's `repeat`, its action cost included, so live mode does not have to name the six SRD spells with a repeat.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [095 Skill: summon spells](095-skill-summon-spells.md) (report: ../assets/095-skill-summon-spells-report.md). See "How live names a repeat's action cost".
- Then replace the named list in `.agents/skills/homebrew-bench/` with a pointer to the card.

## Resolution

The cast card prints a `Repeat:` line with the Action or Bonus Action cost, the `bench action <caster> repeat <target-id>...` command and the cast level, and its JSON carries `repeat` (engine 0.1.108). The live-mode and intake skill text points to the card instead of naming the six SRD spells. Card output only: no outcome moves and no row goes stale. [Report](../assets/200-cast-card-prints-an-entrys-repeat-report.md).

Timing: wall 26m, active 26m, user 0s, wait 0s, blocked 0s | setup 25m, audit 32s (1 round) | tools 31 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 118k | cost $0.73 sonnet-5-6 + $0.01 haiku-5-5
