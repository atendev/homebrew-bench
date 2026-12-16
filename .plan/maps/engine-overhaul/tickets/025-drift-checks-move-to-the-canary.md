---
id: 025
title: Drift checks move from cargo test to the canary
type: task
mode: AFK
status: open
blocked_by: [003, 018]
claimed: false
---

## Question

Apply the decision from [Test tiers: what leaves cargo test](003-test-tiers.md). The calibration tests re-simulate committed rows in a debug build and take 36.5 s. Six tests assert that whole tables are current. Move the first kind to the canary and the second kind to one freshness gate per data file.

## Done when

- [ ] With the binaries built, `nice -n 19 cargo test` runs in about 20 s or less (178 s at the audit). Per-binary times are recorded; the calibration binary takes about 2 s.
- [ ] The three exact rows (the ogre's 20 cells, the sleep row, the hezrou panel member) are checked by `bench baseline verify --rows ...`, and that command is part of the verification skill's baselines journey.
- [ ] Nothing inside `cargo test` asserts that a whole table is current, apart from what ticket 003 chose to keep.
- [ ] The tier table and the "expected failures" paragraph in `.agents/skills/verify-homebrew-bench/SKILL.md` match the new state.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q4, the "slow", "fragile" and "drift-exact" lists of the quality audit, the "fragile", "golden numbers" and "heavy" lists of the architecture audit.
- Tests in `bench-core/tests/calibration.rs`:
  - `:148` `a_fixture_regenerates_to_its_committed_row` (36.5 s), `:124` `a_spell_regenerates_to_its_committed_rows` (21 s), `:76` (2.7 s): to the canary.
  - `:199` (`missing_spells`): to the verify step.
  - `:179` `spellcasting_fixtures_keep_their_difficulty_bands` (8.1 s): to the slow tier ticket 003 chose.
  - `:169` spends 40 fights to check that 20 levels exist: make it a structural check with no fights.
  - `:40, :52, :100, :218` and `cli.rs:712, :726`: one freshness gate per data file, in the place ticket 003 chose. The row-level behavior tests from tickets 012 to 014 stay.
- Baseline: moves no numbers. No regen.

## Resolution

