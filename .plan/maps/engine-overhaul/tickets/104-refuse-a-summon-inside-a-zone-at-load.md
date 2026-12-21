---
id: 104
title: "Refuse a summon inside a zone at load (ADR 0026 amendment)"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

A summon inside a zone fires once per member's own firing, so the count follows the roster, not the cast (ticket 101, pinned by `engine/tests/zone_summon.rs`). ADR 0026 does not list a zone as a place a summon may sit, and no 5e spell summons from an aura each turn. Make the loader refuse a summon inside a zone and amend ADR 0026.

## Done when

- [x] The loader refuses a zone whose inner effect holds a summon, with a clear error naming the spell.
- [x] ADR 0026 is amended (use `domain-modeling`), and the pinning test becomes a refusal test.
- [x] `bench baseline status` shows no stale row (no committed entry holds a zone summon, so no `RULES_EPOCH` bump and no regen).
- [x] Tests pass.

## Notes

- Source: surfaced by [Summon inside a zone: should the zone fire it at every tick?](101-summon-inside-a-zone-should-the-zone-fire-it-at-every-tick.md). Report: `assets/101-summon-inside-a-zone-should-the-zone-fire-it-at-every-tick-report.md`.
- Skills: `tdd`, `domain-modeling`, `deslop`, `verify-homebrew-bench`.

## Resolution
The loader refuses a summon inside a zone: `Effect::check_summons` has a `Zone` arm, so the error reads `spell <id>: a summon may not sit inside a zone: ...`, at any nesting depth. ADR 0026 "Where a summon may sit" has one added sentence. `engine/tests/zone_summon.rs` is now three refusal tests. No committed entry holds a zone summon (scan of `data/` found none); `bench baseline status` (all tables, `--spells`) shows 0 stale rows, so `RULES_EPOCH` is unchanged and nothing is regenerated. Workspace tests pass (lib 1140). Council round 1, two seats: claude 8, gemini 8. Report: `assets/104-refuse-a-summon-inside-a-zone-at-load-report.md`.

Decision line: the loader refuses a summon inside a zone (ADR 0026 amended); no row moves, no epoch bump.

Timing: wall 12m, active 12m, user 0s, wait 40s, blocked 0s | implement 11m, audit 1m (1 round) | tools 31 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 99k | cost $0.87 sonnet-5-5 + $0.01 haiku-5-5
