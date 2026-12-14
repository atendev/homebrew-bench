---
id: 085
title: Build escape by action
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the Condition `escape` key from 080: `{check: strength_athletics | dexterity_acrobatics | best, dc: spell}`. The creature spends its action on the check and ends only its own condition, using the stat block's `skills` entry or else the raw ability modifier. Add the live `escape` command and the batch rule (escape only when the condition factor 0.25 times the next-round plan value, the escape success chance and the chance of passing any zone save still due beats the best plan for the action).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [080 Persistent zone and aura spells](080-persistent-zone-and-aura-spells.md) (decision and build list in its Resolution).
- No shipped entry uses it, so no baseline regen.

## Resolution

Built. A Condition effect carries `escape: {check: strength_athletics | dexterity_acrobatics | best, dc: spell | {fixed: N}}`. `dc: spell` is bound to the save DC when the save fails and is refused outside a save's `on_failure`; a fixed DC under 1 is refused. The step spends the action, rolls d20 plus the stat block's skill entry (else the raw ability modifier), and ends only the actor's own condition on success. Live `escape` command and `bench escape ACTOR [--condition NAME]` undo and replay. Batch tries it first in the Action section when condition factor x next-round plan x check chance x zone pass chance beats the best plan. The zone pass chance is 1.0 until Build zones (084) lands. No engine or policy version bump and no baseline regen. Council round 1: claude 8, gemini 8 (gpt out of quota), four minor problems declined. Report: [085 report](../assets/085-build-escape-by-action-report.md).

Timing: wall 20m, active 17m, user 58s, wait 1m, blocked 0s | implement 15m, audit 3m (1 round) | tools 108 (6 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $3.40 sonnet-5-5 + $0.01 haiku-5-5
