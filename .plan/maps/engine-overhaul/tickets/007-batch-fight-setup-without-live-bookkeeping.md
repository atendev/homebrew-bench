---
id: 007
title: Batch fight setup without live bookkeeping
type: task
mode: AFK
status: open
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

