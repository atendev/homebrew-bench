---
id: 167
title: Build save escapes and switch Irresistible Dance
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build a saving throw as an `escape` check and move Irresistible Dance onto it, per everything in 121's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [121 Irresistible Dance repeat save costs an action](121-irresistible-dance-repeat-save-costs-an-action.md), Resolution.
- Regen ticket: engine and policy version bumps. A policy bump stales every row (ADR 0033), so the full rebuild needs the user's say-so; share it with the batch's other policy changes. Never run beside another regen ticket, above all [Build seal escapes](163-build-seal-escapes.md).
- From [165](165-phantasmal-force.md): shares `EscapeCheck`, `choose_escape` and the concentration helper with [214](214-build-source-turn-start-modifiers-and-modifier-escapes.md). Whichever lands first adds them and the others reuse them. Never run 163, 167 and 214 side by side.

## Resolution

<Filled in at close: the decision and the reason for it.>
