---
id: 251
title: Build pre-cast summons
type: task
mode: AFK
blocked_by: [249]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T21:46:31Z
---

## Question

Build what [202 Pre-cast summons](202-pre-cast-summons.md) decided. Its answer lists the rules, the docs to change in the same commit and the tests the build needs.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [202](202-pre-cast-summons.md) (report: ../assets/202-pre-cast-summons-report.md).
- One rules vintage step; no epoch bump or regen.

## Answer

Built as [202](202-pre-cast-summons.md) decided, in engine 0.1.139. A `long` summon is pre-cast in batch and live, and its creature is on the field from round 1, right after its caster, at the caster's range to each enemy. It takes no target. A summon a pre-cast would drop is refused with a reason. Older saves replay with no creature under the new `PreCastSummons` rules vintage. No epoch bump or regen: `bench baseline status` reads current.

A `--spell` run of a long copy of Summon Dragon worked in both `batch --test-spell` and `start --pre-cast` on the built binary. No test takes over 10 s.

Report: [251 report](../assets/251-build-pre-cast-summons-report.md).
