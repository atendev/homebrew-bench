---
id: 104
title: "Refuse a summon inside a zone at load (ADR 0026 amendment)"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

A summon inside a zone fires once per member's own firing, so the count follows the roster, not the cast (ticket 101, pinned by `engine/tests/zone_summon.rs`). ADR 0026 does not list a zone as a place a summon may sit, and no 5e spell summons from an aura each turn. Make the loader refuse a summon inside a zone and amend ADR 0026.

## Done when

- [ ] The loader refuses a zone whose inner effect holds a summon, with a clear error naming the spell.
- [ ] ADR 0026 is amended (use `domain-modeling`), and the pinning test becomes a refusal test.
- [ ] `bench baseline status` shows no stale row (no committed entry holds a zone summon, so no `RULES_EPOCH` bump and no regen).
- [ ] Tests pass.

## Notes

- Source: surfaced by [Summon inside a zone: should the zone fire it at every tick?](101-summon-inside-a-zone-should-the-zone-fire-it-at-every-tick.md). Report: `assets/101-summon-inside-a-zone-should-the-zone-fire-it-at-every-tick-report.md`.
- Skills: `tdd`, `domain-modeling`, `deslop`, `verify-homebrew-bench`.

## Resolution
