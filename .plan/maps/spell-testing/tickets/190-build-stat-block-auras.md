---
id: 190
title: Build stat block auras
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Let a trait carry the `zone` effect as an always-on aura, per 180's Resolution.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [180 Stat block auras that act at the start of a turn](180-stat-block-auras-that-act-at-the-start-of-a-turn.md) (report: ../assets/180-stat-block-auras-that-act-at-the-start-of-a-turn-report.md); see its Resolution.
- Scope: the loader rules, registration when a creature joins, the per-bearer record, the `until_start_of_next_turn` duration, aura immunity, `while_able` and `needs_sight`, the ADR 0025 section and ADR 0005 bullet, and the monster intake text with the moment table. No fixture changes. The tests are listed under "Tickets to add" in the Resolution.
- No regen, vintage step or epoch bump. Check with `bench baseline status` and `bench baseline verify --sample 40 --threads 4`.

## Handoff

Branch `t3/stat-block-auras-auto-mode`, work commit 32d9bf41 (not wip; it builds and passes).

Done: the whole ticket scope (loader, registration at start/add/summon, per-bearer record, `until_start_of_next_turn`, aura immunity, `while_able`, `needs_sight`, ADR 0025 section, ADR 0005 bullet, intake text). Tests in `bench-core/src/engine/tests/auras.rs`. `cargo test` green (1295 lib), clippy shows only old warnings, `baseline status` clean, `verify --sample 40` passed, slow-tests none.

Left, in order:
1. `deslop` on the diff against `wayfinder/spell-testing-master`.
2. Council audit, round 1 (no round used yet). Early handoff at 182k, before dispatch.
3. Decision report to `../assets/190-build-stat-block-auras-report.md`, timing close, resolution, push, PR against `wayfinder/spell-testing-master`.

Judgment calls for the report and the seats:
- `immunity_after_success: true` was not refused anywhere before. Added the refusal 117 decided, except on an aura's direct save. 159 must widen it for repeating spells. A saved fight with `true` elsewhere would now fail to load.
- A delayed entry's `delay` still refuses `until_start_of_next_turn` (a clock, not a duration).
- A dead bearer that is revived gets no aura back.
- A downed bearer's roster is cleared at the next zone moment, not at the instant it drops.
- `bench add` has no direct test; only `raise_auras` is covered.
- No version or changelog bump (the master does it).

Read first: `bench-core/src/engine/zone.rs` (`raise_auras`, `aura_skips`, `refresh_lapse`), `bench-core/src/engine/duration.rs` (`end_at_turn_start`), `bench-core/src/stat_block.rs` (`check_aura`).
