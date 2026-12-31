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
