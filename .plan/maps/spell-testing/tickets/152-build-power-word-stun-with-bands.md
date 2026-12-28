---
id: 152
title: Build Power Word Stun with bands
type: task
mode: AFK
blocked_by: [151]
---

## Question

Carry the repeat-save DC through a band and model Power Word Stun. Follow 118's Resolution, ticket item 2.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).
- Regen ticket: regenerate the stale curve, panel and spell rows once at the end (curve, then panel, then spells). Never run beside another regen ticket.

## After the engine overhaul

- The repeat-save DC still does not pass through a band (`check_repeat_dc_under`, `effect.rs`).
- The standard caster casts Power Word Stun (`data/party/standard-spells.json`), so curve and panel rows at its high levels go stale too, not only spell rows.

## Resolution

<Filled in at close: the decision and the reason for it.>
