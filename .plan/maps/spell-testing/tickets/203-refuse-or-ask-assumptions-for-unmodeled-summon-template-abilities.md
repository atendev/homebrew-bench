---
id: 203
title: Refuse or ask assumptions for unmodeled abilities in a summon template
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Make `bench` refuse an `unmodeled` or agent-clause ability in a summon template, or ask for assumptions for it as batch does for spell clauses. Today only the skill text requires `modeled`, with leftovers in the spell's `agent_clauses`.

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Source: [095 Skill: summon spells](095-skill-summon-spells.md) (report: ../assets/095-skill-summon-spells-report.md). See "Abilities in a summon template".

## Resolution

Refuse. The loader rejects a summon template ability that is `unmodeled` or has `agent_clauses` (engine 0.1.109, ADR 0026), because the spell's own `agent_clauses` already get batch's assumption prompt. No SRD entry is affected; no epoch or vintage bump. A saved encounter carrying such a homebrew entry no longer loads.

Council: APPROVE in round 1 (claude 9, gemini 9). [Report](../assets/203-refuse-or-ask-assumptions-for-unmodeled-summon-template-abilities-report.md).

Timing: wall 13m, active 12m, user 0s, wait 39s, blocked 0s | implement 7m, audit 5m (1 round) | tools 30 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 135k | cost $0.81 sonnet-5-6 + $0.01 haiku-5-5
