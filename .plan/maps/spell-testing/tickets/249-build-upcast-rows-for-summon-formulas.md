---
id: 249
title: Build upcast rows for summon formulas
type: task
mode: AFK
blocked_by: [201]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T20:06:39Z
---

## Question

Build 201's decision: code, tests, docs and the 9-row regen (Giant Insect at slots 5 to 9, Summon Dragon at 6 to 9) in one ticket. Regen ticket: never run beside another one.

## Notes

- Skills: `tdd`, `code-review`.
- Source: [201](201-upcast-rows-for-summon-entries-that-scale-only-through-cast-level.md) (report: ../assets/201-upcast-rows-for-summon-entries-that-scale-only-through-cast-level-report.md).

## Answer

Built as 201 decided. A summon whose `count` or `stat_block` formula names `cast_level` now counts as an upcast rule, at any depth of the effects. `SpellEffect::has_upcast_rule` (`bench-core/src/spell.rs`) is the one test, used by `plan_rows` and the homebrew pre-cast check. No engine version, `RULES_EPOCH`, `POLICY_VERSION` or vintage change: the pre-cast change only accepts a declaration that was refused, so no saved fight replays differently (ADR 0035).

The regen added 9 rows (Giant Insect at slots 5 to 9, Summon Dragon at 6 to 9). All read "measured" and no other row changed. Win lift per new slot, in percentage points:

| Slot | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|
| Giant Insect | 0.0 | -2.3 | +0.7 | -2.8 | +2.4 |
| Summon Dragon | (headline) | 0.0 | +0.8 | +1.8 | +2.5 |

Excluded, as in 201: homebrew rows only, comparing the template at two slot levels, and a field the author sets.

Report: [249 report](../assets/249-build-upcast-rows-for-summon-formulas-report.md).
