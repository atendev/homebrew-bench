---
id: 095
title: Skill: summon spells
type: task
mode: AFK
status: closed
blocked_by: [091, 092, 093, 094]
claimed: false
---

## Question

Write the intake skill text for summon spells: writing a `summon` entry and its stat block template, `command`, repeat grants, the families (creature summon, repeat attack, conjure zone), and the refusal "form replacement is not modeled" for Shapechange, True Polymorph and Polymorph.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`. Edit `.agents/skills/homebrew-bench/`.
- Source: [081 Summon and conjure spells](081-summon-and-conjure-spells.md) (decision and build list in its Resolution).
- Docs only, no baseline regen.

## Resolution

Written. New `references/spell-summons.md` routes the four families (creature summon, repeat attack, conjure zone to `spell-zones.md`, form replacement refused) and covers the `summon` template, `command`, `repeat` and their flags. `spell-intake.md` refuses form replacement and long-cast summons; `live-mode.md` covers summon turns, `command` and `repeat`; `spell-batch.md` notes repeat credit and unvalued summon Hit Points. Docs only. Report: [../assets/095-skill-summon-spells-report.md](../assets/095-skill-summon-spells-report.md).

Timing: wall 13m, active 13m, user 0s, wait 0s, blocked 0s | setup 13m | tools 52 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 177k | cost $1.38 sonnet-5-6 + $0.02 haiku-5-5
