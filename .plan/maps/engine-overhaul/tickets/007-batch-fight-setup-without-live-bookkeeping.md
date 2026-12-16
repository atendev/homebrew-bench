---
id: 007
title: Batch fight setup without live bookkeeping
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Every batch fight is built through `live::start`. That pays for two full state serializations with hashes, a full clone for the replay snapshot, a digest and start log lines. Batch then throws all of it away. Measured: 0.9 to 1.8 ms per fight, which is 61% of a level-5 ogre fight and 85% of a level-1 goblin fight. Split pure encounter setup from live bookkeeping, and have batch call only the setup.

## Done when

- [ ] Equality pass on all three tables: rows byte-identical before and after.
- [ ] `bench-core/src/batch.rs` no longer calls `live::start`.
- [ ] Live mode is unchanged: the committed-save replay tests pass, and the verification skill's live journey (start, end-turn, replay) matches.
- [ ] `bench baseline generate --fights 1 --threads 1 --out <scratch>` is timed before and after (19.2 s at the audit). The numbers go in `assets/timings.md`. Expected: 25 to 50% less.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A4 (the small step), Q7 (first fix), missing test (i) in the architecture audit.
- Files:
  - `batch.rs:832-918` (`fight`). Lines 841-866 call `live::start`, clear `log` and `initial_snapshot`, and reset the decider.
  - `live.rs:321-493` (`start`). `:489` clones the state into `initial_snapshot`. `:490` calls `write_entry`.
  - `live.rs:654-686` (`write_entry`): `game_hash()`, `update_tamper_hash()`, `digest::digest`.
  - `encounter.rs:640-690` (`game_hash`, `bare`).
- Change: add `encounter::build(spec) -> EncounterState`, which builds combatants, ranges and snapshots, runs the cast checks and rolls initiative. `live::start` becomes `build` plus the snapshot, log, hashes and digest. Batch calls `build`.
- Risk: the initiative roll must draw the same RNG values in the same order (ADR 0007). The equality pass proves it.
- Leave the nine rule flags at `batch.rs:850-858` alone. [Encounter settings replace the start flags](060-encounter-settings-replace-the-start-flags.md) handles them.
- Baseline: moves no numbers. No regen.

## Resolution

Batch no longer calls `live::start`. `encounter::setup(&StartSpec)` builds snapshots, combatants, ranges and the cast checks. `encounter::build` is `setup` plus a direct `engine::step(RollInitiative)`, and refuses `PcDice::Ask`. `live::start` is `setup` plus the old initiative run, snapshot, log, hashes and digest. Equality pass: curve (`--threads 1` and `4`), panel and spells are byte-identical (`cmp`) between release binaries from 8f2df56 and the change, so the initiative roll draws the same RNG values in the same order. Live journey (start, move, action, undo, end-turn, state, replay, log) is byte-identical including state hashes. 1028 lib tests pass; only the two known stale spell baseline tests fail. `baseline generate --fights 1 --threads 1`: user CPU 19.3 s to 13.2 s (best of 3, 32% less). Numbers in `assets/timings.md`. Report: [assets/007-batch-fight-setup-without-live-bookkeeping-report.md](../assets/007-batch-fight-setup-without-live-bookkeeping-report.md).

Timing: wall 20m, active 19m, user 0s, wait 1m, blocked 0s | implement 17m, audit 3m (1 round) | tools 63 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 129k | cost $1.67 sonnet-5-5 + $0.02 haiku-5-5
