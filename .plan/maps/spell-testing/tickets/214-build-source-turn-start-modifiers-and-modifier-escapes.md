---
id: 214
title: Build source-turn-start modifiers and modifier escapes
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T12:03:54Z
---

## Question

Build everything in [165](165-phantasmal-force.md) except the entry: the `source_turn_start` target and modifier escapes ("Tickets to add" item 1).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- No regen. Never run beside [163](163-build-seal-escapes.md) or [167](167-build-save-escapes-and-switch-irresistible-dance.md): all three edit the same escape code, and later ones reuse what the first adds.
- In the target's valuation `keep^i` is 1-based (`keep`, then `keep^2`).

## Resolution

Built everything in 165 except the entry. A timed modifier can take `source_turn_start`, and either turn-start target can carry an `escape` with the new `intelligence_investigation` check. `bench escape` takes `--ability`. Batch values the escape and the caster's one firing as 165 says.

Two readings made while building: a `rounds: N` hold is valued at N-1 firings to the target, because the count ticks before the source's turn start fires; a `saving_throw` with two escapes in its `on_failure` is refused, a grapple included.

No shipped entry uses the keys, so no epoch, policy version or rules vintage moved. `bench baseline status` reads current and a 60-row `verify` sample matched. Report: [214 report](../assets/214-build-source-turn-start-modifiers-and-modifier-escapes-report.md).
