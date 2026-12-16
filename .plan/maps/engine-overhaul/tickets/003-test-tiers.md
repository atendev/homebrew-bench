---
id: 003
title: "Test tiers: what leaves cargo test"
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

A full `cargo test` takes 178 s. Six simulation tests take 78% of it, and 13 tests fail whenever a stamp moves. [Shrink the slow simulation tests](006-shrink-the-slow-simulation-tests.md) fixes what needs no decision. These points need the user:

1. **Drift checks.** May the tests that re-simulate committed rows and demand exact equality leave `cargo test` and run through `bench baseline verify` on the release binary? They are `calibration.rs:76` (2.7 s), `:124` (21 s), `:148` (36.5 s) and `:199`.
2. **A canary inside `cargo test`.** The architecture audit wants the canary run in tests at a small N. One curve cell costs about 2.4 s in a debug build (est.). One lift row costs minutes. Keep one curve cell, or none?
3. **Freshness gates.** Should "the committed table is current" be checked once per data file in the verification skill's doctor and the canary, and not in `cargo test`? Six tests check it today (`calibration.rs:40, 52, 100, 218`, `cli.rs:712, 726`).
4. **Slow tier.** `calibration.rs:179` (8.1 s, 270 fights) checks difficulty bands. Mark such tests `#[ignore]` and run them with a named command, or add a `slowtest` profile at opt-level 1? Measured for opt-level 1: the run takes 23 s but each edit build takes 3.4x longer.
5. **When the canary runs.** At every batch merge with a small sample, and fully before a release?

Recommended: 1 yes. 2 keep one curve cell. 3 yes. 4 `#[ignore]` and a named command, no new profile. 5 yes.

## Done when

- [x] The five answers are recorded.
- [x] The Resolution lists the changes to the tier table in `.agents/skills/verify-homebrew-bench/SKILL.md` section 6.
- [x] The scope of [Drift checks move from cargo test to the canary](025-drift-checks-move-to-the-canary.md) is confirmed or corrected.

## Notes

- Skills: `grilling`.
- Sources: Q4, the Tests sections of both audits, A5. Quality audit section 6 question 4. Conflict C9 in [merge notes](../assets/merge-notes.md).

## Resolution

Resolved in auto mode: the main thread asked the questions and a grilling subagent decided them over two rounds. Line numbers below are from 50fe082. Full reasoning is in [the decision report](../assets/003-test-tiers-report.md).

**1. Drift checks: yes, they leave `cargo test`.** `a_panel_member_regenerates_to_its_committed_numbers` (`calibration.rs:74`), `a_spell_regenerates_to_its_committed_rows` (`:122`) and `a_fixture_regenerates_to_its_committed_row` (`:146`) move to `bench baseline verify --rows <keys>` on the release binary. That command runs in the skill's baselines journey. One exception: the `missing_spells` loop in `modeled_spells_cast_and_missing_ones_are_named` (`:204`) stays in `cargo test`. `engine::missing_spells` is a pure function that runs in milliseconds. The loop walks the curve's fixture rows. It skips a fixture when the curve's `row_status` names any of that fixture's cells as stale, prints the skip the way the canary cell does (point 2), and compares the rest.

**2. Canary inside `cargo test`: keep one curve cell.** One test re-simulates the ogre's level 2 cell (100 fights, about 2.4 s debug, estimated) through the library and compares it with the committed cell bit for bit. If that row is stale (its fingerprint differs, for example after an epoch bump), the test skips the comparison and passes. It prints the row and the stale reason to stderr with `eprintln!`. Staleness has its own gate (point 3). A behavior change without an epoch bump keeps the fingerprint equal, so the comparison runs and catches it. The skip helper is `row_status` plus the print, which ticket 013's tests already cover, so it gets no test of its own unless it grows its own logic. If `baseline::generate` cannot target one level, 025 may add a level filter to its spec, with no change to the output.

**3. Freshness gates: they leave `cargo test`, and `bench baseline check` becomes the hard gate.**
- The whole-table "current" asserts leave: `:40`, `:50` and `:98`, the stale-row asserts in `:223`, the status asserts in `batch_compares_against_the_embedded_curve_outside_the_repo` (`cli.rs:717-718`) and the stale-reasons assert and the `committed == computed_now` assert in `baseline_check_with_spells_compares_the_embedded_spell_table` (`cli.rs:733` and `:735`). That second assert compares the table's recorded inputs with today's inputs, with no simulation, so it is a freshness check and belongs to `check`, not `verify`. The structural checks in those same tests stay, because they do not depend on stamps: the fixture count, `cells == build_cells`, `fights_per_cell == 100`, the panel's levels, shapes, 0.40 to 0.80 band and seeds, and the spell table covering every SRD spell's planned rows. The behavior in `:223` and `cli.rs:717` stays too.
- `bench baseline check [--spells]` stops being an alias of `status`. It compares fingerprints only, with no simulation, and exits non-zero with a new error code that names the stale rows per table. `status` stays a report that exits 0. The cli test that asserts `check == status` changes to assert the shared report, and that `check` exits 0 exactly when the same report shows every table current. That assertion holds whether or not the embedded tables are stale, so it brings no freshness failure back into `cargo test`. 025 proves the non-zero path without depending on the embedded tables' state, for example with a scratch table or through the library function the command calls.
- `vb doctor` keeps reporting stale tables as WARN, because stale data does not block a drive.
- No CI runs `cargo test`, so the master's batch merge is the only gate. A failed `check` blocks the merge. Stale rows are fixed only by the incremental regen from ticket 018, never by hand-editing stamps.

**4. Slow tier: `#[ignore]` and a named command, with no new profile.** `spellcasting_fixtures_keep_their_difficulty_bands` (`:184`, 270 fights, 8.1 s) gets `#[ignore = "slow tier: ..."]` and runs with `cargo test -p bench-core --test calibration -- --ignored`. The skill may list `--profile fast` as an optional speed-up and must note that it builds a separate test binary. Nothing else goes to the slow tier. `control_effects_on_both_sides_do_not_recurse_forever` (`:174`) becomes a structural check with no fights, as 025 already says.

**5. When the canary runs: at every batch merge, and in full before a release.** At each merge the master runs, in this order, stopping at the first failure:
1. `vb doctor`
2. `bench baseline check --spells`, a blocker
3. `cargo test`
4. the slow tier
5. `bench baseline verify --sample N` for each table

N is sized to a budget of about 2 minutes of wall time at 4 threads. The budget is a choice made here, not a measurement. Ticket 015 measures the cost of one cell, panel cell and lift row, and 025 writes N into the skill. The slow tier also runs in any ticket that touches tactics or spell rules. The full verify runs before a release. Where it runs (locally or on a GitHub runner) stays open in Not yet specified.

**ADR: none.** The tier table in the verification skill is the record. 025 adds one line to ADR 0033 saying that `cargo test` does not gate freshness and that `bench baseline check` does, pointing to the skill's section 6. Adding that line now would make it false until 025 lands.

### Changes to the tier table (`.agents/skills/verify-homebrew-bench/SKILL.md` section 6), for 025 to make

- **Calibration** row: "Proves" becomes "structural invariants of the committed tables, one canary curve cell (ogre, level 2) that reproduces bit for bit when its row is current, and `missing_spells` for current rows". It no longer says "regenerates exactly, and its stamps are current". The run time becomes what 025 measures. The estimate is about 3 s: the canary cell's 2.4 s plus milliseconds of structural checks, the 22 fights of `:204` and the 20-fight `:223`. Expected failures: none.
- New **Slow** row: `cargo test -p bench-core --test calibration -- --ignored`. It proves the spellcasting difficulty bands, takes about 8 s in debug, and runs at batch merges and in tactics or spell-rule tickets.
- New **Freshness** row: `bench baseline check --spells` on the release binary. It proves that no committed row is stale, takes milliseconds, and blocks every batch merge.
- New **Drift** row: `bench baseline verify --rows <ogre, sleep, the hezrou panel member>` and `--sample N`, release binary only. It proves that committed rows reproduce bit for bit, with the run time ticket 015 measures. `--rows` runs in the baselines journey and in any ticket that says "canary". `--sample N` per table runs at every batch merge. The full verify of every row runs before a release.
- **Full** row: the run time becomes what 025 measures. The estimate is about 22 s: lib 15.2 s plus cli 3.6 s plus calibration about 3 s.
- The "No test is skipped" sentence becomes "one test is `#[ignore]`d (the slow tier)". "Calibration is now the slow tier; it waits for the canary" is removed.
- The "Expected failures" paragraph and the "newly red freshness test" sentence are replaced by: "freshness is not a `cargo test` concern. `bench baseline check --spells` names the stale rows".
- The batch-merge order from point 5 is added to section 6 or section 7.

### Scope of [Drift checks move from cargo test to the canary](025-drift-checks-move-to-the-canary.md): corrected

- `blocked_by` becomes [003, 015, 018], because its Done-when uses `verify --rows` from 015.
- Done-when "about 20 s or less, calibration binary about 2 s" becomes "about 22 s or less, calibration binary about 3 s, measured and recorded". lib 15.2 s plus cli 3.6 s is already 18.8 s, and the canary cell adds about 2.4 s.
- Its note "`:199` (`missing_spells`): to the verify step" is wrong. The loop stays in `cargo test` and checks current rows only (point 1).
- Added to its scope: the canary cell test with the skip-and-print rule (point 2), the `check` and `status` split with its exit code and the change to the cli alias test (point 3), keeping the structural checks, the one-line pointer in ADR 0033, `#[ignore]` on `:184` with the slow-tier command (point 4), and the merge order and 015's measured N in the skill (point 5).
- Unchanged: it moves no numbers and needs no regen. It runs after 018, so the two tests that are red on purpose are never weakened while they are red.

Timing: wall 9m, active 7m, user 0s, wait 2m, blocked 0s | grill 3m, audit 5m (2 rounds) | tools 60 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 139k | cost $2.67 opus-5-5 + $0.02 haiku-5-5 + $0.13 sonnet-5-5
