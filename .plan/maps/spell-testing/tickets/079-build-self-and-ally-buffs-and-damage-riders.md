---
id: 079
title: Build self and ally buffs and damage riders
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Model the highest-ranked SRD buffs and damage riders: Blur, Shield of Faith, Stoneskin, Hex, Hunter's Mark, Divine Smite, Holy Aura, Enlarge/Reduce and Vampiric Touch.

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Regen ticket, as above.
- Hex, Hunter's Mark and Divine Smite add damage on a hit. If the vocabulary has no on-hit rider, stop at those three and surface the gap, and model the rest.
- Holy Aura and Enlarge/Reduce are the most likely to need new effect kinds.

## Resolution

Three of the nine spells are modeled in `data/spells/effects.json` with one new modifier target. Shield of Faith (+2 AC, bonus action, capped at 1), Blur (self, disadvantage on attacks against the caster; the Blindsight and Truesight exception is an agent clause) and Holy Aura (advantage on all saves and disadvantage on attacks against each affected creature, no spell-level cap; the Fiend and Undead blinding save is an agent clause) are concentration modifiers. Blur and Holy Aura needed `ModifierTarget::AttacksAgainst` (advantage or disadvantage only, read in the attack disposition, valued by the planner as survival like +5 AC; ADR 0027). Hex, Hunter's Mark and Divine Smite (no on-hit rider), Stoneskin (no temporary resistance), Enlarge/Reduce (`damage_rolls` never read, no size) and Vampiric Touch (no repeat attacks or lifesteal) stay out, each pinned absent by a test and surfaced as a ticket. Engine 0.1.80; the curve moved only in `engine_version`, the panel in `engine_version` and its effects fingerprint, and the spell lift gains the 3 spells. 988 workspace tests pass.

Council auto single-seat, `COUNCIL APPROVE | round 1 | claude 8 | gemini skipped | gpt skipped`. The Gemini seat hung past 10 minutes and was cancelled, and the GPT seat was out of Copilot credits. Two minor problems declined. Report: [../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md](../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md).

Timing: wall 1h15m, active 1h13m, user 0s, wait 45s, blocked 0s | implement 1h11m, audit 1m (1 round) | tools 109 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 142k | cost $3.38 sonnet-5-5 + $0.01 haiku-5-5
