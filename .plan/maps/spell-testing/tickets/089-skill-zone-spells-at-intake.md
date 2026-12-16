---
id: 089
title: Skill: zone spells at intake
type: task
mode: AFK
status: closed
blocked_by: [084, 085]
claimed: false
---

## Question

Write the intake skill text for zone spells: how to write a zone entry, the moments, `spares`, `escape`, and the intake flags for unmodeled parts (halved Speed, Difficult Terrain, obscurement, drift) and for text that triggers more than once per turn.

## Notes

- Skills: `writing-for-agents`, `domain-modeling`, `code-review`. Edit `.agents/skills/homebrew-bench/`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- Docs only, no baseline regen.

## Resolution

Zone intake text lives in a new `.agents/skills/homebrew-bench/references/spell-zones.md`, linked from spell-intake.md step 2 and step 3 and from SKILL.md; the zone bullets (`move`, `hold`, `spares`) moved there. It covers: zone versus area versus neither, the entry shape and keys, a moments table keyed on text phrases, once-per-turn flagging, `spares`, `pick`, `turns`, `escape` (action check only, printed DCs stay out as agent clauses), and one flag table for halved Speed, Difficult Terrain, obscurement, drift, shape-shift, triggers with no moment, and inferred values. It says nothing about `while` or `actions: none` (087 is not built). Example entries loaded with `bench spell`. Council round 2: claude 9 (round 1 was 8, two minors fixed, one rebutted); gemini timed out and was cancelled, gpt out of quota. Report: [089 report](../assets/089-skill-zone-spells-at-intake-report.md).

Timing: wall 5m, active 4m, user 0s, wait 45s, blocked 0s | implement 2m, audit 2m (2 rounds) | tools 46 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 128k | cost $1.34 sonnet-5-5 + $0.01 haiku-5-5
