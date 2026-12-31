---
id: 265
title: A summon cast must not drop a held control spell
type: task
mode: AFK
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-31T02:32:31Z
---

## Question

Fix the planner so a summon cast runs `breaks_own_concentration` like every other concentration cast, as [264](264-why-do-some-upcast-summon-rows-lower-the-win-rate.md) found. Bump the `summons` feature epoch, decide the rules vintage step under ADR 0035 and regenerate the stale summon rows.

## Notes

- Skills: `tdd`, `diagnosing-bugs`, `code-review`.
- Source: [264](264-why-do-some-upcast-summon-rows-lower-the-win-rate.md) (report: ../assets/264-why-do-some-upcast-summon-rows-lower-the-win-rate-report.md, findings: ../assets/264-upcast-summon-findings.md).
- Regen ticket: never run beside another regen ticket.

## Answer

A summon cast now runs `breaks_own_concentration`, so a caster never drops a held control spell or a held modifier such as Haste to summon. The `summons` feature epoch is 2 and only the stale summon spell rows were regenerated (engine 0.1.141). No group lift of Giant Insect, Summon Dragon or Animate Objects is below zero now.

No rules vintage step: the policy answers reactions only in batch fights and replay runs recorded commands, so no save replays differently.

Excluded: pricing the lost hold in place of the ban, since every other concentration cast is banned too.

[Report](../assets/265-a-summon-cast-must-not-drop-a-held-control-spell-report.md).
