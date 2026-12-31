---
id: 254
title: Build the swallow effect
type: task
mode: AFK
blocked_by: [098, 253]
---

## Question

Build the `swallow` effect in the engine and live play as 232 decided, with the tests it lists. No shipped entry changes.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [232](232-swallowed-creatures.md), "Tickets to add" item 2 (report: ../assets/232-swallowed-creatures-report.md).
- No regen.
- From [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md): its first build ticket lands `teleport.needs_sight`. If that is merged, reuse the key and add only the refusal while swallowed. If this ticket comes first, land the key as 258 describes it. Once `must_see` exists, test that a swallowed, Blinded caster is refused a sight spell on its swallower but can still attack it.
