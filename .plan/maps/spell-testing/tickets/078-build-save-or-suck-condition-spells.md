---
id: 078
title: Build save-or-suck condition spells
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Model the highest-ranked SRD spells that apply a condition on a failed saving throw, with repeat saves where the text has them: Banishment, Hideous Laughter, Irresistible Dance, Blindness/Deafness, Phantasmal Killer, Flesh to Stone, Eyebite, Divine Word, Maze, Bestow Curse, Color Spray and Sunbeam.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket, as above. Repeat-save and concentration-tied durations already exist (053, 057, 058).
- Leave out and surface any spell the vocabulary cannot express: the Maze escape check, the Flesh to Stone three-save count, Divine Word hit-point thresholds, Eyebite per-turn retargeting, and Phantasmal Killer disadvantage are the likely ones.

## Resolution

Six of the twelve spells are modelled in `data/spells/effects.json` with the existing vocabulary: Banishment (Incapacitated for concentration, cap 1; the demiplane removal is an agent clause), Hideous Laughter (Prone and Incapacitated, concentration-tied Wisdom repeat save, cap 1; the damage-triggered advantage save is an agent clause), Irresistible Dance (Charmed, Speed 0 and Disadvantage on attack rolls and Dexterity saves until a Wisdom repeat save, rolled free at turn end where the SRD spends an action), Blindness/Deafness (Blinded until its repeat save, cap 1; Deafened and the 1-minute cap are agent clauses), Color Spray (15-foot cone from self, blinds until the end of the caster's next turn) and Sunbeam (5-by-60-foot line from self, 6d8 radiant half on a save, blinds until the start of the caster's next turn; later Lines are an agent clause). Phantasmal Killer, Flesh to Stone, Eyebite, Divine Word, Maze and Bestow Curse stay out, each pinned by a test and surfaced as a later ticket. Engine 0.1.79; baseline regenerated once (curve moved only in `engine_version`, panel in `engine_version` and effects fingerprint, spell lift 108 spells with 6 new and no old row moved). Tests pass.

Council auto two-seat, `COUNCIL APPROVE | round 2 | claude 8 | gemini 8 | gpt skipped`. Two minor problems declined (Irresistible Dance Speed 0 approximation; Irresistible Dance test does not assert level, target count or save ability). Report: [../assets/078-build-save-or-suck-condition-spells-report.md](../assets/078-build-save-or-suck-condition-spells-report.md).

Timing: wall 15h23m, active 1h02m, user 14h17m, wait 3m, blocked 0s | implement 15h10m, audit 5m (2 rounds), gate 6m | tools 106 (8 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 146k | cost $3.53 sonnet-5-5 + $0.02 haiku-5-5
