---
id: 125
title: "Hold the import direction with a source-scan test"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Remove the five upward imports (`encounter.rs` to `live` and `pre_cast`, `party.rs` to `batch`, `batch.rs` and `batch/fight.rs` to `live`), then add a test that lists the allowed module edges (rules, policy, sim, live) and fails on a new one.

## Done when

- [x] The five upward imports are gone.
- [x] The test fails on a new edge. `rules_vintage` belongs to rules, and `pre_cast.rs` using `engine::pre_cast` is allowed.
- [x] No outcome change and no regen.

## Notes

Source: ticket 069 report.

## Resolution

The five upward imports are gone and `bench-core/tests/import_direction.rs` holds the direction.

- `StartSpec` and `Entrant` live in `encounter`; `Party` lives in `party`. `live` and `batch` re-export them.
- Encounter building and the party loaders return `EngineError`; `LiveError` and `BatchError` convert from it.
- The test gives every top-level module a layer (shared, rules, policy, sim, live) and lists the allowed layer edges. A new module fails until it has a layer. Only `pre_cast.rs` may import `engine::pre_cast` from above the rules. Test-only code is exempt.
- No outcome change: 1279 tests pass, `baseline status` 0 stale, `verify --sample 12 --seed 125` equal on 36 rows. No regen.

Decisions and declined problems: [report](../assets/125-hold-the-import-direction-with-a-source-scan-test-report.md). Council APPROVE in round 4 (claude 8, gemini 9).

Timing: wall 16m, active 13m, user 0s, wait 2m, blocked 0s | implement 7m, audit 5m (4 rounds), fix 3m | tools 51 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 158k | cost $1.33 sonnet-5-6 + $0.03 haiku-5-5
