---
id: 072
title: One test-support module and one data helper
type: task
mode: AFK
status: open
blocked_by: [023, 037, 045, 050, 052]
claimed: true
---

## Question

There is no shared test support. The same helpers and the same 14-field spec literal are copied across test modules, and some tests depend on which monster happens to be first in the panel. Build one test-support module and move the copies onto it.

## Done when

- [ ] One module (`cfg(test)`, plus a `testing` feature for integration tests) has builders for a fixture, a party, a `BatchSpec`, a `LiftSpec`, a panel and encounter states.
- [ ] Each helper below has one definition. The report gives the grep counts before and after.
- [ ] The spell-lift tests name their panel member or build a small synthetic panel. None uses `level(5).single[0]` or `level(3).group[0]`.
- [ ] After a full test run, no `bench-spell-book-*` file is left in the temp folder.
- [ ] The test count is unchanged and everything passes.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "shared test support" item of the architecture audit; the "disk reads", "temp files" and "panel membership" items of the quality audit.
- Copies at 1177f6e (find by name; the tests moved):
  - `fixture(id)`: `batch.rs:1804`, `spell_panel.rs:478`, `calibration.rs:10`, `movable_zone_repick.rs:22`.
  - The 14-field `BatchSpec` literal: `batch.rs:1808`, `calibration.rs:18`, `movable_zone_repick.rs:51`, `spell_panel.rs:515`.
  - `LiftSpec`: `spell_lift.rs:876`, `spell_baseline.rs:239`, `spell_report.rs:723`.
  - The committed panel, loaded inline about 13 times.
  - `homebrew()` 4 times, `duel` 3 times, and in `engine/tests`: `arena` 4, `hp` 5, `held` 4.
- Panel membership: `spell_lift.rs:894, 916, 932`. A panel regen silently changes what those tests test.
- Temp files: `spell.rs:1431`.
- The single data helper over the disk adapter came with ticket 023. Put it in this module.
- Baseline: none.

## Resolution


## Handoff

Branch `t3/test-support-data-helper`, wip SHA d0059386. Tag `wfm-engine-overhaul-072-1797930422`. Audit rounds used: 0 (no council yet). Counts before: `.plan/maps/engine-overhaul/assets/072-counts-before.txt`. `#[test]` count 1229 before and after.

Done: `bench-core/src/testing.rs` (feature `testing`, self dev-dependency in bench-core/Cargo.toml). It holds `data`, `fixture`, `standard_party`, `batch_spec`, `lift_spec`, `committed_panel`, `panel_with`, `member`, `TempDir`, `homebrew_spell`, `hp`, `arena`, plus `test_stat_block/test_encounter/test_combatant` moved from engine/tests.rs. Copies moved: fixture, BatchSpec and LiftSpec literals, panel loads, temp dirs (all TempDir, self-cleaning), hp/held/arena/homebrew/duel (duel renamed `claw_duel` in tactics, `caster_duel` in live; held renamed `is_restrained`/`holds`).

Left, in order:
1. Full `cargo test --workspace` (flock heavy-job lock, nice) had 1 failure group in spell_lift tests: `a_row_computed_with_a_shared_control_equals_the_row_with_its_own` (spell_lift.rs ~1056) gets 0 measured rows, expected 1. `panel_with(&["ogre"], &[])` replaces the old first-member panel; pick a member that gets measured at level 3 (old first single at level 3 was `salamander`; level 5 `hezrou`), or give panel_with the old ids. The other two failures (committed_panel with "ogre") were fixed in the wip commit; rerun to confirm. Also `one_member_panel`.
2. Rerun workspace tests, confirm no new `bench-test-*` or `bench-spell-book-*` files in /tmp (old ones from before are stale; clear only new).
3. Final grep counts into the report; `scripts/slow-tests.sh`; deslop with base `wayfinder/engine-overhaul-master`; council audit (2 seats), up to 5 rounds.
4. Decision report in assets, timing close, resolution in ticket, delete this section, commit, push, return DONE.

Read first: bench-core/src/testing.rs, spell_lift.rs tests (~990-1200).
