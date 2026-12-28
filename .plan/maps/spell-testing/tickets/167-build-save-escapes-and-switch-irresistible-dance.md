---
id: 167
title: Build save escapes and switch Irresistible Dance
type: task
mode: AFK
blocked_by: []
---

## Question

Build a saving throw as an `escape` check and move Irresistible Dance onto it, per everything in 121's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [121 Irresistible Dance repeat save costs an action](121-irresistible-dance-repeat-save-costs-an-action.md), Resolution.
- Regen ticket: engine version bump, no `POLICY_VERSION` bump expected (the new planner paths are reachable only through the changed entry, ADR 0036). Regenerate the rows `bench baseline status` names. Never run beside another regen ticket, above all [Build seal escapes](163-build-seal-escapes.md).
- From [165](165-phantasmal-force.md): shares `EscapeCheck`, `choose_escape` and the concentration helper with [214](214-build-source-turn-start-modifiers-and-modifier-escapes.md). Whichever lands first adds them and the others reuse them. Never run 163, 167 and 214 side by side.

## After the engine overhaul

- `roll_repeat_save` (`engine/repeat_save.rs`) now takes `magical` and `stakes`, so the escape save must honour both Magic Resistance and Legendary Resistance.
- Fear now uses `while`, as Stinking Cloud does, so a fix to it also needs a `RulesVintage` step (ADR 0035).

## Resolution

<Filled in at close: the decision and the reason for it.>
