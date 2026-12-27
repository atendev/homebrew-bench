# Thermo-nuclear code quality audit: homebrew-bench engine

Auditor: thermo-nuclear code quality review (read-only), run 2026-12-16 against `main` at 1177f6e (engine 0.1.86, policy v18). The whole workspace was treated as the change under review: `bench/`, `bench-core/` (source and tests), `scripts/`, and the baseline generation path that writes `data/baseline/`.

A second auditor (improve-codebase-architecture) ran at the same time and owns runtime and generation profiling. This report owns compile and test timings, and cites hot-loop code from reading only.

Findings are Q1 to Q16. Line refs are to HEAD. "Est." marks an estimate; every other number was measured (section 7).

## 1. Summary (ranked)

1. **Q1. One release stamp invalidates every data set.**
   - `ENGINE_VERSION` is the crate version (`bench-core/src/lib.rs:38`, `env!("CARGO_PKG_VERSION")`). It sits in every fingerprint, next to whole-file hashes of the fixture set, the effects file and the panel.
   - So any release, spell edit or fixture edit makes 682k curve fights, 307k panel fights and 544k spell fights stale at once.
   - The repo already hand-edits stamps to dodge this: commits d823112, 219fd41 and 285eb14, and merge 38c3921 hand-set the panel's effects hash. `main` is red because one table missed its hand bump.
   - Fix: per-row input fingerprints, a deliberate per-feature rules version instead of the crate version, and incremental regeneration. This is the user's top ask and by far the biggest time win.
2. **Q2. Generation has no checkpoint, resume or subset.**
   - `run_parallel` (`baseline.rs:442-485`) keeps every row in memory.
   - The CLI writes once, at the end (`main.rs:1230-1231, 1262-1263, 1286-1287`), with a non-atomic `fs::write` (`main.rs:1164-1170`). A kill at 98% loses everything.
   - `--only` exists in the core (`spell_baseline.rs:96-97`), but the CLI hard-codes `only: vec![]` (`main.rs:1260`).
3. **Q3. The spell table re-runs the same control fights for every spell.**
   - `spell_lift::run` runs the control and the spell for every job (`spell_lift.rs:589-602`).
   - The test at `spell_lift.rs:916-925` already proves the control does not depend on the spell.
   - Computing each control once cuts spell-table fights by about 49% (est.: 543,600 to about 279,600), with bit-identical numbers.
4. **Q4. Six simulation tests take 78% of the test run.**
   - A full `cargo test` takes 178 s even with the binaries already built.
   - Six debug-mode simulation tests take 255 s of the 327 s summed test time. Each one sets the wall time of its binary: 89, 47, 37, 32, 30 and 21 s. The other 970 tests take 8.7 s together.
   - Debug simulation is 9.1 to 9.5x slower than release on identical workloads.
   - Tiering and shrinking those tests takes `cargo test` to about 15 s (est.).
5. **Q5. `incremental = false` costs about 15 s on every edit-and-test cycle.**
   - Test binaries after an engine edit: 20.6 s without incremental, 5.6 s with it.
   - Release build after an engine edit: 32.7 s without, 3.8 s with (best case: an added function).
6. **Q6. Regeneration outputs are compile inputs.**
   - `bench-core/build.rs` embeds `data/baseline/*` (a 1.7 MB curve) into the engine crate, and the generators read the embedded panel.
   - So a panel regen needs a rebuild before a spell regen (`main.rs:1249-1252`).
   - Every regen recompiles bench-core in both profiles (about 33 s release plus 21 s test).
   - Tests then fail on stale committed data.
7. **Q7. Batch builds every fight through live mode, then throws the bookkeeping away.**
   - `batch::fight` calls `live::start` (`batch.rs:841-866`). It clones the whole state into `initial_snapshot` (`live.rs:489`) and serializes the whole state to JSON twice for hashes (`live.rs:660-674`, `encounter.rs:638-672`). Batch then clears both (`batch.rs:864-865`).
   - Batch also passes nine hand-written `true` rule flags (`batch.rs:850-858`). Their legacy-save booleans branch in about 42 production sites.
8. **Q8. Batch accounting parses engine prose.**
   - `tally_casts` and `heal_amount` read message text to credit spells (`batch.rs:1119-1121, 1247-1310`).
   - `pick_best` classifies plans by reason prefix (`tactics.rs:401-403`).
   - So rewording a log line silently moves spell-lift numbers.
9. **Q9. Eleven hand-written effect-tree walkers disagree** (`effect.rs:1007-1250`).
   - Some descend into `Zone.effect` and some do not, so a summon inside a zone may bypass `check_summons` (possible bug).
   - One `Effect::children()` replaces them all.
10. **Q10 and Q11. The giant files are half tests, and rules math is duplicated between engine and tactics.**
    - Production lines out of total: engine.rs 4,198 of 9,978; tactics.rs 3,076 of 6,503; live.rs 1,390 of 3,796; batch.rs 1,799 of 3,202.
    - Tactics re-implements engine rules, so the planner can drift from the engine.
    - Section 3 gives a concrete decomposition order for each file.

## 2. Where the time goes

### Measured

| Command (own target dir, nice 19, 6 jobs, 4 test threads) | What it measures | Result |
|---|---|---|
| `cargo build --release --timings` (clean) | Full release build | 42.7 s. bench-core 24.9 s (frontend 8.6 s, codegen 16.3 s), then `bench` bin 8.2 s; dependencies 9.6 s before bench-core starts |
| Append a function to engine.rs, then `cargo build --release` | Release edit loop | 32.7 s |
| Same, with `CARGO_INCREMENTAL=1` (primed) | Release edit loop, incremental | 3.8 s |
| `cargo test --no-run --timings` (clean) | Full test build | 28.6 s. Critical path: bench-core lib-test unit, 20.9 s |
| Append a function to engine.rs, then `cargo test --no-run` | Test edit loop | 20.6 s |
| Same, with `CARGO_INCREMENTAL=1` (primed) | Test edit loop, incremental | 5.6 s (5.4 s on a second edit) |
| `--config 'profile.test.debug="line-tables-only"'` | Debuginfo cost | Clean 25.5 s (-11%); edit 18.0 s (-13%) |
| `--config profile.test.opt-level=1` | Optimised test build | Clean 78.6 s (2.7x slower); edit 69.7 s (3.4x slower) |
| `cargo test --no-run`, nothing changed | No-op | 0.08 s |
| `cargo test --no-fail-fast` (binaries built) | Full test run, opt-level 0 | 178.4 s wall (394 s user). Binaries run one after another. |
| Each test binary run with `--report-time` | Per-binary wall, opt-level 0 | bench-core lib 95.0 s (1,005 tests); cli 48.2 s; calibration 36.5 s; install 0.5 s; the rest under 0.2 s. 1,083 tests; 2 fail on purpose |
| Same, with opt-level 1 | Per-binary wall, opt-level 1 | bench-core lib 10.6 s; cli 5.4 s; calibration 5.2 s; full `cargo test` 23.0 s (7.8x faster) |
| Per-test times | Concentration | 6 tests of 10 s or more: 254.7 s of 326.9 s summed (78%). 970 tests under 0.1 s: 8.7 s |
| `bench batch ogre --fights 100 --seed 1` (release) | 2,000 fights | 4.0 s; the same workload as a debug test takes 36.5 s (9.1x) |
| `bench batch --test-spell sleep --fights 100 --threads 1` (release) | 1,200 fights | 2.2 s; as a debug test, 21.0 s (9.5x) |
| `du -sh` of the incremental cache | Disk cost of incremental | 334 MB debug plus 122 MB release per target dir |

opt-level 2 was not completed: I stopped it to stay inside the time budget.

**Edit-to-green cycle** (edit build plus full run), opt-level 0 non-incremental: 199 s. With opt-level 1: 92.7 s. With incremental and opt-level 0, after the Q4 test tiering: about 21 s (est.).

### Fight counts (estimates from committed table sizes)

| Data set | Fights in a full regen |
|---|---|
| Curve: 341 fixtures x 20 levels x 100 | 682,000 |
| Panel: 3,069 cells x 100 | 306,900 |
| Spell table: 453 rows x 6 members x 2 (control and spell) x 100 | 543,600 |
| Spell table with controls computed once (Q3): 13 distinct controls (9 spell levels plus 4 cantrip levels) x 6 x 100, plus 271,800 spell fights | about 279,600 (-49%) |

Release fights average about 2 ms each for an ogre across levels 1 to 20, or a level-1 spell row. High-level panel rows are much heavier; those are the other auditor's numbers.

### Biggest wins

| Win | Finding | Expected saving |
|---|---|---|
| Per-row fingerprints, stamp-free data | Q1 | A version bump re-runs 0 fights instead of about 1.5M. A one-spell change re-runs that spell's rows only (about 600 to 1,200 fights with Q3), not 544k plus the curve and panel cascade. The last batch's roughly 6 h becomes minutes (est.). |
| Checkpoint and resume | Q2 | A killed run loses at most one row |
| Controls computed once | Q3 | -49% of spell-table fights (est.). Homebrew `--test-spell` runs about 2x faster if committed control outcomes are reused |
| Test tiering and shrinking | Q4 | `cargo test` from 178 s to about 15 s (est.) |
| Incremental dev and test builds | Q5 | Edit to test binaries: 20.6 s to 5.6 s. A fast release-style profile: 32.7 s to about 4 s |
| Generation reads from disk | Q6 | No forced rebuild between panel and spell regen; tests stop depending on regenerated data |

## 3. Findings

### Q1. Per-row input fingerprints instead of one global stamp

**Files.**
- `lib.rs:38`.
- `baseline.rs:33-42` (`Fingerprints`), `:130-164` (`fixture_set_hash` hashes every fixture; `fingerprints_for` adds `ENGINE_VERSION`), `:199-225` (`stale_reasons`).
- `spell_baseline.rs:20-32, 56-58, 71-84, 103-108`: the effects hash covers the whole file, and generate refuses a stale panel.
- `spell_panel.rs:115-119, 188`.
- `main.rs:1172-1298`.

**Problem.**
- A row's validity depends on a handful of real inputs: one fixture, the party at one level, the spell entries those creatures cast, the policy constants, the round cap, the fight count and the seed.
- The stored fingerprint is global instead, and it includes the release version. The result:
  - Every release makes all three tables stale.
  - A one-line spell edit (holy aura `bearer: self`) makes all 116 spells stale.
  - A panel change cascades into the spell table (`spell_baseline.rs:103-108`).
- People hand-edit stamps to dodge 6-hour regens: four such commits in two days. Hand bumps are never checked beyond three spot tests (calibration.rs:76, 124, 148), and a missed one is why two tests are red.
- Policy-version bumps are also decided by hand. ADR 0012: "No curve input carries a modifier that lands on an opponent and scores, so the policy stays v4 by the rule of tickets 078 and 093." That is a human computing a dependency fingerprint.

**Fix (code judo): delete the global stamp.** Each committed row stores a fingerprint of its own inputs:
- **Curve row:** the fixture block; the party blocks for levels 1 to 20; the effects entries of every spell the fixture or party casts; the policy constants and version; `fights`, `max_rounds` and the seed; and `RULES[f]` for each engine feature `f` the inputs use.
- **Panel cell and spell row:** the same recipe over their own inputs (the tested spell's entry, the control party, the members and their seeds).

`RULES` is a small table in code, for example `core`, `zones`, `summons`, `repeat_saves`, `reactions` and `counterspell`:
- It is bumped by hand only when combat behaviour changes.
- Bumping `core` re-runs everything: the explicit full rebuild the user wants to keep.
- The crate version leaves every fingerprint, so releases re-run nothing.

Supporting pieces:
- **Features used** comes from walking the inputs' effect trees with Q9's `children()`, so it cannot drift from the vocabulary.
- **Aggregates** such as `CrCell` (`baseline.rs:517-558`) are always rebuilt from rows.
- **Optional drift probe:** `bench baseline verify --rows N` re-simulates N random rows exactly (seeds are deterministic, ADR 0007) and diffs them against the committed rows. It catches a behaviour change that skipped its `RULES` bump, and replaces the slow exact-regen tests in calibration.rs.

**Payoff.**
- The largest speed win available.
- Deletes hand bumping, the policy-version rule of thumb and the panel-to-spell cascade.
- Staleness becomes a pure per-row function.

**Behaviour risk.**
- No numbers change: rows keep their seeds (`fixture_seed`, `baseline.rs:375-378`; panel members carry `seed`).
- It is a one-time format change of three JSON files. A migration pass stamps the existing rows, with no regen.

**Size:** L. **Depends on:** Q9. Pairs with Q2 and Q6.

**ADRs.** Amends 0011 and 0020 (fingerprints) and touches 0012. Expect a new ADR 0033 that supersedes their fingerprint paragraphs.

### Q2. Incremental, resumable, subset generation with atomic writes

**Files.** `baseline.rs:440-513`; `spell_baseline.rs:103-151`; `spell_panel.rs` generate; `main.rs:1164-1298`.

**Problem.**
- Generation is all or nothing: rows live in memory until the end, then a plain `fs::write` overwrites the committed file.
- The CLI cannot regenerate one spell, fixture or level.
- `--threads` defaults to every core (`main.rs:1175`), against AGENTS.md, which says 4.
- The three generate arms repeat spec-building and progress closures (`main.rs:1220-1287`).

**Fix.**
- One generator loop over `Row` jobs for all three tables: plan the rows, compare fingerprints (Q1), and run only the changed rows, or everything with `--all`.
- Append each finished row to `target/baseline-journal/<table>.jsonl`. `--resume` skips rows already journaled with the same fingerprint.
- Assemble the final table from committed, journaled and fresh rows, write it to a temp file, then rename.
- Add `--only <ids>`, `--levels <range>`, and `--dry-run`. The dry run prints the rows to re-run and the fight count, before anyone starts a 2-hour job.
- Default to `--threads 4`.

**Payoff.** A kill costs one row, partial regens become routine, and cost is visible before it is spent.

**Behaviour risk.** None: same seeds. Keep assembly in id order (`baseline.rs:499-500`).

**Size:** M. **Depends on:** Q1 for fingerprints, but the checkpoint and the atomic write can land first. **ADRs:** 0011, 0020.

### Q3. Compute each spell-lift control once

**Files.**
- `spell_lift.rs:354-399` (`batch_spec`, `member_fights`), `:589-602` (control and spell per job), `:916-925` (the independence test).
- `spell_baseline.rs:117-141`.

**Problem.** A row's control depends only on party level, control spell level, member, shape, fights, max rounds and seed. It is recomputed for every spell, so 13 distinct controls each run about 35 times.

**Fix.**
- First pass: compute controls, keyed by that tuple. Then pair every spell job with its cached control.
- Further: store per-fight control outcome bits (win, casualty) per member in `spell-panel.json`. Then `bench batch --test-spell` runs only the spell half.

**Payoff.** -49% spell-table fights (est.). User spell tests about 2x faster (est.).

**Behaviour risk.** None if the key is complete. Diff two spells' JSON with and without the cache.

`batch_spec`'s `shape` argument is unused (`spell_lift.rs:355`, which warns on every build). Shape lives in `member.copies`; drop the parameter so the cache key is honest.

**Size:** M. **ADRs:** 0020 (paired seeds unchanged).

### Q4. Tier and shrink the simulation tests

See section 4.
- Six tests take 78% of the run.
- The calibration "regenerates to its committed row" tests are drift checks. They belong in `bench baseline verify` (Q1), run by the regen workflow.
- The rest can prove the same behaviour with one row, one member and one or two fights.

**opt-level.** Measured: opt-level 1 cuts the run from 178 s to 23 s but makes every edit build 3.4x slower (69.7 s). So keep opt-level 0 with incremental as the default edit loop. Use opt-level 1 only in a separate slow-tier profile (for example `[profile.slowtest]` with `inherits = "test"` and `opt-level = 1`) if simulation tests must stay in `cargo test`.

**Size:** S to M. **Risk:** none.

### Q5. Incremental dev and test builds, and a fast release-style profile

**Files.** `Cargo.toml:47-50`: `[profile.dev] incremental = false`, with the comment "otherwise grows to tens of GB in target/".

**Problem.** Every engine edit costs 20.6 s before any test runs, and 32.7 s before an agent can try the release CLI. Incremental makes those 5.6 s and 3.8 s. Measured cache: 456 MB per target dir. The tens of GB most likely came from many worktrees, each with its own `target/` (assumption 1).

**Fix.**
- Remove `incremental = false`.
- Add `[profile.fast]` (`inherits = "release"`, `incremental = true`) for agents' edit-and-try loops.
- Keep `release` non-incremental for regeneration. A `regen` profile with LTO and `codegen-units = 1` is the runtime auditor's call.
- Add a cleanup script for `target/*/incremental` older than a few days.
- Optional: `debug = "line-tables-only"` on tests (-11 to 13%).

**Size:** S. **Risk:** none.

### Q6. Generation reads its inputs from disk; committed outputs stop being engine compile inputs

**Files.**
- `bench-core/build.rs:25-49`.
- `embedded.rs`.
- `main.rs:458, 476`: help text says "Rebuild `bench` after changing `data/` first".
- `main.rs:1249-1252`: spell generate reads the embedded panel.

**Problem.**
- `generate --spells` cannot see a freshly regenerated panel until the engine is rebuilt.
- Every regen output change recompiles bench-core in every profile: 24.9 s release, 20.9 s test.
- Freshness tests go red on stamp moves.

**Fix.**
- Generators take `--panel <path>` and `--from <path>`, defaulting to `data/baseline/...`.
- Embedding stays for shipped reads (ADR 0013 holds). Move the baseline tables out of the engine crate, either into the `bench` crate or a tiny `bench-data` crate passed into the engine as values. A regen then recompiles about 8 s of CLI (est.).

**Size:** M. **Risk:** none. **ADRs:** 0013 (clarify: embedding is for shipped reads, not generation inputs).

### Q7. Batch builds encounters through live mode; rule flags as boolean soup

**Files.**
- `batch.rs:832-918`, `:850-858`.
- `live.rs:236-270` (StartSpec's 11 flags), `:321-492`, `:489`, `:654-674`, `:429`.
- `encounter.rs:276-330`: `EncounterSettings` has `reaction_windows`, `spell_cast_windows`, `teleport_near`, `long_durations`, `round_durations`, `flat_save_bonuses`, `repeat_saves`, `end_of_turn_repeat_saves` and `delayed_effects`. Each is documented as "saves from before it existed leave it off".
- `main.rs:677-685`.

**Problem.**
- Per fight, batch pays for a state clone, two whole-state JSON serializations with hashes, and a log, then deletes them.
- Every rule change adds a boolean plus an `if settings.x { new } else { old }` branch. There are about 42 production sites: engine.rs 27, encounter.rs 6, engine/zone.rs 5, tactics.rs 2, live.rs 1, engine/delayed.rs 1.
- Batch always sets every flag to `true`, so the old branches exist only to refold old live saves.

**Fix.**
- Split `live::start` into `encounter::build(spec) -> EncounterState` (construction plus initiative) and a live wrapper that adds the snapshot, log and hashes. Batch calls `build`.
- Replace the StartSpec flags with `settings: EncounterSettings` and `EncounterSettings::current()`.
- Longer term: collapse the legacy booleans into one `rules_epoch`. Better still, refuse or upgrade saves older than a cut-off and delete the old branches (question 3 in section 6).

**Behaviour risk.**
- Batch numbers stay the same if the RNG calls keep the same order (initiative runs through `run_engine`). Diff a curve row to prove it.
- Collapsing the flags affects live refold of old saves only. Twelve committed-save tests cover that.

**Size:** M. **ADRs:** 0002, 0007; the flags cite 0005.

### Q8. Stringly-typed coupling

**Files.**
- `batch.rs:1119-1121`: `heal_amount` parses "regains N HP" out of the message built at engine.rs:967.
- `batch.rs:1176-1178`: hand-kept `ZONE_EFFECT_KINDS`.
- `batch.rs:1247-1310`: `tally_casts` matches " casts ", " repeats " and "ZONE ", and repeats its credit match at 1256, 1281 and 1304.
- `tactics.rs:401-403`: `pick_best` matches on the reason prefixes "heals" and "revives".
- `tactics.rs:1218`: `ability.id == "repeat"`.

**Problem.** The spell-lift damage and healing credit is a committed number, and it depends on log wording.

**Fix.**
- Give `EngineEvent` structured `amount`, `source_spell` and `cast_id` fields.
- Give `Plan` a `kind` enum.
- `tally_casts` then folds over fields.

**Risk.** Numbers must not move. Diff `--test-spell` output for spirit guardians, one summon spell and one repeat spell.

**Size:** M. **ADRs:** 0006, 0020.

### Q9. One effect-tree walker instead of eleven

**Files.**
- `effect.rs:1007-1250`.
- `engine.rs:1445-1471` (`tag_summon`); the `add_dice`, `add_modifier` and `bind_effect` recursions (engine.rs 1592-1770).
- `effect.rs:1255-1273`: `casts_in` walks serialized JSON, and engine.rs:1818-1820 serializes a StatBlock just to call it.

**Problem.** The walkers disagree on `Zone.effect`:
- `applies_condition`, `check_summons` and `holds_summon` skip it.
- `check_dice` and `roll_modifier_path` visit it.

So a summon inside a zone may bypass `check_summons` (possible bug; pin it with a test). Every new variant has to be added in eleven places.

**Fix.** Add `Effect::children()` and `children_mut()`; turn the walkers into folds; type `casts_in`. This is also the prerequisite for Q1's features-used list.

**Risk.** The zone cases may change validation results. Pin each walker's zone behaviour with a test first.

**Size:** M. **ADRs:** 0005.

### Q10. Rules math duplicated between engine and tactics

**Duplicates.**

| Concept | Copies |
|---|---|
| `damage_applies` | engine.rs:3591-3598; tactics.rs:2927-2935 |
| `adjust_damage` | engine.rs:3600-3606; tactics.rs:2937-2947 (f64) |
| Band cost | engine.rs:2593-2602; tactics.rs:2958-2965 |
| `band_word` | tactics.rs:2967; live.rs:1312 |
| `dice_average` | tactics.rs:2950-2956; effect.rs:667 |
| `cast_slot` | tactics.rs:2660-2667 re-derives engine.rs:1612 and :1773 |
| `all_abilities` | batch.rs:435-443; party.rs:64; batch.rs:1196; engine.rs:3025-3029; engine.rs:3280-3285 |
| Uncommanded-summon check | engine.rs:327, 579; tactics.rs:229, 324, 1127; batch.rs:946 |

Initiative rank also appears in five places.

**Fix.** One shared `rules` module, plus methods on `RangeBand`, `StatBlock::abilities()` and `SummonLink::is_uncommanded()`.

**Risk.** Low, but tactics scores feed the baseline. Run the drift probe on a sample after each consolidation.

**Size:** M.

### Q11. Decompose the giant files

**How to split (all files).**
- Copy the `engine/zone.rs` pattern: a root `foo.rs` plus children `foo/x.rs`, each starting with `use super::*;`.
- Moved functions become `pub(super)`, and the root re-imports them. `pub use` keeps external paths.
- Structs whose private fields span clusters stay in the root, or get `pub(super)` fields:
  - tactics: `Ctx`, `Value`, `Footing`, `BuffOutlook`;
  - live: `Applied`, `Held`;
  - batch: `Log`.
- Step 1 everywhere: move the inline test module into `foo/tests.rs` plus `foo/tests/<topic>.rs`. That needs no visibility changes and takes engine.rs from 9,978 lines to about 4,200. Compile time is unchanged: the tests stay in the lib-test unit.

**engine.rs (production 1-4198; tests 4199-9978).** Most clusters move to a child module; the API facade (1-287, `step` and `step_events`) and the kernel (4130-4176, plus `book_of` at 1793) stay in the root.

| Cluster | Lines | Destination |
|---|---|---|
| Pure scaling and binding: no `EncounterState`; a true leaf of about 365 lines and the first move | 1592-1770, 1818-1897, 1968-1979, 2048-2141 | `scaling.rs` |
| Action entry | 340-720, 1899-2046 | `action.rs` |
| Effect resolution | 753-1257, 1799-1816, 4178-4197 | `resolve.rs` |
| Attack arm and `hit_riders` | 776-881, 722-749 | `attack.rs` |
| Casting | 1258-1477, 1772-1783 | `cast.rs` |
| Reactions | 1479-1590, 1786-1791, 2351-2493, 2526-2591 | `reaction.rs` |
| Movement | 2209-2349, 2593-2630, 3527-3587 | `movement.rs` |
| Turn lifecycle | 181-246, 1314-1330, 2632-2673, 2750-2862, 3022-3105, 3274-3397 | `turn.rs` |
| Durations | 2494-2525, 2675-2748, 2864-3020 | `duration.rs` |
| Repeat saves | 1149-1177, 3107-3272 | `repeat_save.rs` |
| Damage | 3399-3525, 3589-3606 | `damage.rs` |
| Dispositions, sight, lighting, modifier sums | 3608-3996 | `rolls.rs` |
| Concentration | 3997-4017, 4057-4128 | `concentration.rs` |
| Summons | 288-338, 1445-1471, 2143-2207, 4019-4055 | `summon.rs` |

- **Order:** tests, scaling, rolls, damage, concentration and summon, repeat_save, duration, reaction, movement, cast, resolve and attack, action, turn.
- **Real cycles** (legal between sibling modules):
  - `resolve_effect` -> `cast_spell` -> `commit_cast` -> `resolve_effect`
  - `apply_damage` -> `break_concentration` -> `end_held` -> `fire_on_end` -> `resolve_effect`
- **Long functions:**
  - `resolve_effect` (767-1058, 292 lines): split per arm.
  - Also `move_combatant` (2209-2349), `resolve_action` (340-452) and `apply_damage` (3399-3511).
- **Internal duplicates:**
  - roll-adjust-apply damage, four copies: 1123-1144, 855-861, 883-891, 3264-3269;
  - save roll, three copies: 1070-1094, 3137-3154, 3466-3484;
  - take-a-reaction: 826-848 against 1495-1527;
  - twin duration matches: 2869-2889 and 2900-2920;
  - 16 hand-rolled `Stream::from_state` sites against `zone.rs:8` `on_stream`.

  **CAUTION:** `on_stream` commits the RNG on error and the hand-rolled sites do not. Batch keeps state after a failed plan, so unifying the two can shift fight results. Treat it as a rules change and bump `RULES` (Q1).

**tactics.rs (production 1-3076).** One `impl Ctx` spans 593-2599; split it into per-file `impl<'a> Ctx<'a>` blocks with `pub(super)` methods. Constants and `PolicyConstants` (1-122) move to `constants.rs`; the entry points, `Ctx` and the value types (223-695) stay in the root.

| Cluster | Lines | Destination |
|---|---|---|
| Threat | 696-855 | `threat.rs` |
| Summon, repeat and command | 856-926, 1025-1150 | `summon.rs` |
| Zone, including `zone_repick` | 927-1023, 2736-2789 | `zone.rs` |
| Dispatch: `plan_for`, `plan_for_inner` | 1152-1346 | `plan.rs` (extract 1218-1337 as `strike_plan`) |
| Buff, teleport and mark | 1347-1644, 554-567 | `buff.rs` |
| Heal | 1645-1771 | `heal.rs` |
| Area | 1772-1862, 2791-2825, 2893-2915 | `area.rs` |
| Valuation (the hub) | 1863-2187 | `value.rs` |
| Reaction economics | 2188-2599 | `reaction.rs` |
| Free helpers | 2600-3075 | `read.rs` |

- **Order:** tests, read, value, threat, reaction, area/heal/buff, summon/zone, plan.
- **Delete on the way:**
  - the score formula, copied six times (914, 1014, 1272, 1374, 1410, 1844): make it `Weights::score`;
  - ten look-through-cast recursions (270, 1152, 2671, 2723, 2792, 2852, 3012, 3023, 3036, 3057): make one iterator;
  - area-by-class, three copies (975-979, 1785-1789, 2747-2751);
  - `zone_repick` (2752-2788), which re-implements `area_plan`'s pick (1790-1827);
  - the `zone_pass_chance` 1.0 stub (310-312), whose comment wrongly says zones are unmodeled.

**live.rs (production 1-1390).**

| Cluster | Lines | Destination |
|---|---|---|
| Command and error types | 31-206 | `command.rs` |
| `start` (with Q7's split) | 321-493 | `start.rs` |
| History (execute, replay, undo, fold, `write_entry`) | 496-687 | `history.rs` |
| Override arm | 741-817 | `override.rs` |
| Prompts and `run_engine` | 850-1080 | `prompt.rs` |
| Log lines | 1081-1150, 1329-1339 | `lines.rs` |
| Roster | 1151-1328 | `roster.rs` |

- **Order:** lines, roster, prompt, history, override, start.
- **Also:**
  - the event-to-line loop has four copies (812-815, 918-921, 1240-1243, 1268-1271): make it `Applied::push_events`;
  - `run_engine` (897) discards `engine::step`'s full-state digest; use `step_events`.

**batch.rs (production 1-1799).**

| Cluster | Lines | Destination |
|---|---|---|
| Assumptions and `prepare` | 348-560, 742-761 | `assumptions.rs` |
| Fight loop | 832-1118 | `fight.rs` |
| `Log` and `tally_casts` (with Q8) | 1119-1353 | `log.rs` |
| Party loading | 1454-1512 | `party.rs`, with `pub use` for its 29 call sites |
| HTML report | 1517-1732 | `report_html.rs`, one function per section (`render_html` is 176 lines) |
| SRD tables | 1735-1799 | `srd.rs`, alongside `baseline::cr_word` |

**Order:** report_html, srd, party, log, fight, assumptions.

**main.rs.**

| Cluster | Lines | Destination |
|---|---|---|
| CLI definitions, `BatchArgs` | 37-508, 897-917 | `cli.rs` |
| Encounter commands | 627-703, 811-895 | `encounter_cmd.rs` |
| Batch commands | 933-1131 | `batch_cmd.rs` |
| Reference and baseline commands | 1133-1322 | `reference_cmd.rs`, one function per baseline arm |
| Schema commands | 1324-1404 | `schema_cmd.rs` |

Duplicates to remove:
- `write` (1116-1118) duplicates `write_text` (978-980).
- The log-write loops at 1037-1045 and 1113-1126.
- The `Invocation` literals at 1011-1018 and 1092-1099.
- The missing-panel errors at 993-997 and 1249-1252.
- The progress closure, four copies.
- The string "monsters" at 623, which should be `MONSTER_SIDE`.

**Smaller files.**
- **spell.rs:** production 1-556 is cohesive. Move its tests (557-1698) out. `check_target_count` calls `engine::cast_effects` (363): the data layer depends on the engine.
- **effect.rs:** do Q9, not a type split.
- **spell_lift.rs:** production 1-695 stays. Its duplicates:
  - `check_assumptions` (549-563) copies `batch::prepare` (742-761);
  - `replay_command` (679-694) copies batch.rs:776-803;
  - `unmeasured_row` (497-518) copies `measured_row` (458-477).

**Risk:** none for pure moves. **Size:** L, in about 25 small PRs. Do Q7 to Q9 before or alongside the files they touch.

### Q12. Feature logic scattered through generic engine paths

**Files.**

| Where | Feature logic |
|---|---|
| `resolve_action` | repeat and summon (engine.rs:352-384, 414) |
| The attack | hit-reaction window (822-851) |
| Reactions state | counterspell handshake through `state.reactions` (1038-1046, 1508-1518) |
| Band handling | `teleport_near` rewrite (994-1005) |
| `commit_cast` | zone, repeat and summon branches (1393-1401, 1362-1365, 1402) |
| `finish_turn` | summon and repeat resets (2654-2659) |
| `start_next_turn` | zone and delayed hooks (2785-2857) |
| `apply_damage` | summon vanish and an inline concentration save (3466-3491) |
| `break_concentration` | clears repeat (4010) |
| tactics | summon gating (229-231, 324-326); dismissal and repeat adjustment on every plan (1177-1186) |

**Fix.** Per-feature hooks (`on_turn_start`, `on_turn_end`, `on_damage`, `on_cast_committed`) in summon.rs, zone.rs, delayed.rs and repeat_save.rs, called from a fixed list.

**Risk.** Hook order must match today's inline order, or RNG use shifts. Diff curve rows.

**Size:** L. **Depends on:** Q11.

### Q13. Hot-loop waste found by reading (the runtime profiler should confirm)

- **State clones:**
  - `engine.rs:2270` clones the whole state only to test `spend_usage`. Use a pure `can_spend` instead.
  - `engine.rs:2638` (transactional step) and `:2751` (legendary scratch).
  - `tactics.rs:338` and `:1108`.
  - `tactics.rs:862-866`: summon valuation deserializes the summon's stat block from `serde_json::Value` and clones the whole state on every evaluation. Cache the parsed block.
- **Logging:** `Log::line(format!(..))` formats even when logging is off (batch.rs:868-1016, 1104-1112), including `plan.log_line()` for every decision. Check `enabled` first, or take a closure.
- **Per fight:** monster and party blocks are cloned twice (`batch.rs:834-839`), on top of the Q7 costs.
- **Per job:** fixture JSON is re-parsed (`spell_lift.rs:349-357`). Minor.

**Size:** S to M each.

### Q14. CLI baseline path hygiene

In `main.rs:1164-1298`:
- `--threads` defaults to every core; default it to 4.
- The write is non-atomic; use a temp file and rename.
- Default `--out` paths are relative to the current directory; resolve them against the workspace root, or refuse when `data/baseline` is missing.
- The "rebuild first" help goes away with Q6.
- The `Status` JSON is about 45 lines of nested `json!`; use a typed `StatusReport`.

**Size:** S.

### Q15. Warnings on every build, and dead stubs

- `thiserror` is an unused dependency of bench-core.
- `spell_lift.rs:355` has an unused `shape` parameter.
- `tactics.rs:310-312` is a stale stub.
- engine.rs:4076-4080 is an orphaned doc comment.

Do these first: a clean build makes new warnings visible. **Size:** S.

### Q16. Hand-edited data stamps are unchecked

Folded into Q1. Until Q1 lands, forbid hand-editing stamps in the repo rules. With per-row fingerprints, `status` can say exactly which rows are stale, and a hand bump becomes pointless.

## 4. Tests

### Slow tests (measured: debug, 4 threads)

| Test | Time | What it does | Action |
|---|---|---|---|
| `spell_baseline.rs:223` `a_real_zone_cast_is_credited_with_its_damage_per_cast` | 88.9 s | Spirit guardians, 7 rows x 6 x 2 x 6, to show damage > 0 | Rewrite: one member, one row, 1 to 2 fights via `member_fights` (pattern at spell_lift.rs:932) |
| `cli.rs:646` `batch_test_spell_writes_the_lift_rows_and_replays_a_sample` | 46.8 s | Shatter, 8 rows x 6 x 2 x 3, run twice | Rewrite: a one-row spell (sleep) with `--fights 2`, run once; keep the file and replay contract checks |
| `calibration.rs:148` `a_fixture_regenerates_to_its_committed_row` | 36.5 s | Ogre 100 x 20, exact JSON | Move to `bench baseline verify` (Q1) or an `#[ignore]` slow tier |
| `spell_lift.rs:956` `a_whole_run_returns_one_row_per_plan_and_replays_its_sample` | 31.5 s | Shatter, 8 rows x 6 x 2 x 4 | Rewrite: one-row spell, 1 fight. Row planning is already pinned at :721 and :733. Make the replay assertion unconditional (it sits in an `if let`) |
| `spell_baseline.rs:208` `generate_gives_each_spell_its_rows_without_member_detail` | 30.0 s | Sleep and magic missile | Merge with :234 into one sleep test with 1 fight; check magic missile's row count through `plan_rows` |
| `calibration.rs:124` `a_spell_regenerates_to_its_committed_rows` | 21.0 s | Sleep, 1,200 fights, exact | Move, as :148 |
| `calibration.rs:179` `spellcasting_fixtures_keep_their_difficulty_bands` | 8.1 s | 9 runs x 30 | Move to the slow tier |
| `tactics.rs` `every_capped_srd_spell_the_planners_can_plan_casts_at_each_level_without_a_refusal` | 6.8 s | Plans, no fights | Keep |
| `spell_lift.rs:994` | 3.5 s | | Cut to 1 fight |
| `calibration.rs:76` | 2.7 s | Panel member exact | Move |
| `batch.rs:1994` `when_haste_ends_the_striker_loses_its_next_turn` | 2.1 s | 40 long fights | Rewrite as a constructed-state `take_turn` test (pattern at batch.rs:2742). Haste is pinned at engine.rs:7366-7475 |

Each binary's wall time is set by its slowest test. After these changes (est.):

| Binary | Now | After |
|---|---|---|
| bench-core lib | 95 s | about 10 s |
| cli | 48 s | about 3 s |
| calibration | 36.5 s | about 2 s |
| `cargo test` | 178 s | about 15 s |

### Fragile: fail on a stamp or regenerated data with no behaviour change (13)

| Test | What it checks |
|---|---|
| `calibration.rs:100` (failing) | Full `SpellFingerprints` against what the binary computes |
| `cli.rs:726` (failing) | `baseline check --spells` returns `reasons == []` and `committed == computed_now` |
| `calibration.rs:40` | Curve fingerprints and `fights_per_cell == 100` |
| `calibration.rs:52` | Panel inputs and effects hash |
| `calibration.rs:218` | No stale reasons |
| `cli.rs:712` | Curve status reasons |
| `spell_baseline.rs:208, 223, 234, 260`; `calibration.rs:124` | Blocked by the stale-panel refusal although they test something else. `:260` expects a "nonesuch" error but gets the stale-panel error |
| `batch.rs:1898`; `tactics.rs:4377` | A pinned policy-version literal; `:4377` is named "17" but asserts 18 |

Fixes:
- Keep one freshness gate per data file, in the doctor and verify step, not in every `cargo test`.
- Build fresh panel fingerprints inside the spell_baseline tests.
- Format the version from `POLICY_VERSION`.
- Delete `tactics.rs:4377`.

**The two red tests need a real regen.** `spell-lift.json` lags on `engine_version` (0.1.85) and on the effects hash: 71bccf… committed against 90c14e… computed now.

### Drift-exact tests and tests tied to panel membership

- **Exact against committed data:** `calibration.rs:76, 124, 148` (JSON equality) and `calibration.rs:199` (`missing_spells`). Move them to verify.
- **Exact outcome string:** `batch.rs:2688` pins the outcomes of 16 fights. Replace it with a determinism invariant: run twice, compare.
- **Panel membership:** `spell_lift.rs:894, 916, 932` use `level(5).single[0]` and `level(3).group[0]`, so a panel regen silently changes what they test. Pin a named member or build a synthetic panel.

### Brittle golden text, internals and disk reads

- **Golden text.** About 300 tests assert text of 30 or more characters, 167 of them by exact equality. 44 tests use exact float equality, 31 of those on tactics scores. Examples:
  - `batch.rs:1892/1901-1904`: four sentences of policy prose in the HTML report.
  - `spell_report.rs:565, 586`: 14 exact phrases.
  - `tactics.rs:4397-4415`: the constant `0.25` is hard-coded.
  - `cli.rs:746, 769, 839`: error prefixes.

  After Q8, assert on structured fields where the prose is incidental.
- **Internals.** 335 tests (31%) call private functions:
  - engine.rs: 106 of 301 (`index_of` 72, `resolve_effect` 51, `move_combatant` 29);
  - engine/tests: at least 101 of 159, which also use helpers from engine.rs's test module (engine.rs:4278);
  - tactics.rs: 88 of 183.

  Q11's `use super::*` scheme keeps them compiling. Tests that call `resolve_effect` directly skip the slot, cap and economy checks; prefer `step`.
- **Disk reads.** About 230 tests read `data/` from disk through eight or more helpers: live.rs:1397, spell.rs:562, tactics.rs 3424/3711/4436/4663/5634, engine.rs:6626, cast_card.rs:468, party.rs, stat_block.rs:901, and cli.rs `data()`. Replace them with one helper over `embedded::*`.
- **Temp files.** `spell.rs:1431` leaks `bench-spell-book-*` files in the temp dir.

### Redundant

- **End-to-end lift runs:** spell_lift.rs:956; cli.rs:646 (run twice); spell_baseline.rs:208 and :234; calibration.rs:124.
- **Freshness, checked three times per file:** see the fragile list above.
- **Batch refusals tested in both core and CLI:** batch.rs:2051 with cli.rs:408; batch.rs:2075 with cli.rs:971; spell_lift.rs:980 with cli.rs:497. Keep the core test, and cut the CLI one to envelope and exit code.
- **Live rules re-tested through the binary:** cli.rs:103, 119, 133, 164, 229, 252, 300, 352 and 950. Keep only envelope and exit-code checks.
- **"Replay reproduces the log", six times:** batch.rs:1875; cli.rs:384, 451, 553, 595, 619. Merge cli.rs:451, 553 and 595.
- **Haste re-proved statistically:** batch.rs:1964 and 1994 duplicate engine.rs:7366-7475.
- **Fixture and party counts, six places:** fixtures.rs:82, embedded.rs:65, party.rs:79, cli.rs:686, batch.rs:1828, calibration.rs:40.

### Shallow

- `schema.rs:87, 94, 101`, `live.rs:3689`, `batch.rs:2105` and `tactics.rs:3423` assert only `is_ok()` or non-empty.
- `calibration.rs:169` spends 40 fights to check that 20 levels exist.
- `cli.rs:740` and `store.rs:258` don't test what their names say.

### Latent

12 tests load committed 0.1.x saves with `VersionCheck::Require` (live.rs:3019-3781, engine.rs:8156). The first 0.2.0 release turns them all red. Decide the save policy (question 3) first.

### Missing

- **Never run by any test:** `baseline generate` and `baseline panel` (`write_reference`, the summary, default paths, the thread default).
- **After Q2:** a CLI test that runs `--only sleep --fights 1 --out <tmp>`, then kills the run and resumes it.
- **Branches with no test:**
  - per-row fingerprint invariants (Q1);
  - `SpellPanel::stale_reasons`, effects and members branches (spell_panel.rs:115-119);
  - the `effects_hash` key-order claim (:188);
  - `fixture_set_hash` on a content change;
  - no-CR exclusion (baseline.rs:402, spell_panel.rs:306);
  - `embedded()` parse errors;
  - `run_parallel` error ordering;
  - `embedded: false` branches;
  - each walker's zone behaviour (Q9).

## 5. Verification skill input

### Surfaces

| Surface | Commands and notes |
|---|---|
| Monster batch (main journey) | `bench batch <fixture-slug or stat-block.json>`, with `--levels`, `--fights`, `--seed`, `--out`, `--fight <index>` (replay), `--assume`, `--assumptions`, `--spell`, `--lighting` and `--party` |
| Spell lift | `bench batch --test-spell <id> [--spell file]`. Replay with `--row`, `--member <id>:single\|group` and `--fight`; `--threads` defaults to 4 |
| Live | `bench start`, `action`, `move`, `end-turn`, `respond`, `state`, `log`, `replay`, `undo`, `override`, `end`. `start` takes combatants as `[side=]path[@near\|far]`; a bare fixture slug works for monsters, but party members need a file |
| Reference reads | `bench fixture list\|show`, `bench party show --level N`, `bench spell <id>`, `bench schema monster\|spell\|validate <file>`, `bench help --json` |
| Baseline | `bench baseline status\|check [--spells]`, `generate [--spells]`, `panel` |
| Envelope | Every command prints `{"schema_version":"1","status":"ok"\|"error", "data" or "error":{code,message}}` on stdout. Progress goes to stderr as `[done/total] label` |

### Build and launch
- Build once with `nice -n 19 cargo build --release`: 42.7 s clean, 32.7 s after an engine edit, about 4 s with the Q5 fast profile.
- Run `target/release/bench` directly. Never `cargo run`: it is 9 to 10x slower.
- Always set `BENCH_HOME=<tmp>/home` and use `<tmp>/cwd` as the working directory, so `~/.bench` and the repo stay untouched.

### Doctor (read-only)
1. Compare `command -v bench` with `target/release/bench`. The installed `~/.bench/bin/bench` may be older.
2. `bench --version` must equal `[workspace.package] version` (0.1.86).
3. The binary must be newer than everything under `bench-core/src`, `bench/src`, `bench-core/build.rs` and `data/{fixtures,spells,party,baseline}`. All four data roots are embedded at compile time.
4. In `bench baseline status --spells`, `data.current`, `data.spell_panel.current` and `data.spell_baseline.current` must all be true; otherwise print the reasons. Today it reports the spell table stale with `["the engine is 0.1.86 and the spell baseline used 0.1.85", "the spell effects file changed"]`.
5. The three `data/baseline` files must parse, with matching `engine_version` and `policy_version`. After Q1, report "rows with a stale fingerprint: N" instead.
6. `git status --short data/baseline` must be clean.
7. No `bench baseline` process may be running, and the load must be under the repo's limit.

### Journeys
Run every journey with `BENCH_HOME=<tmp>/home` and the working directory `<tmp>/cwd`.

**J1. Monster batch with byte-identical replay.**
1. Run `bench batch ogre --levels 5 --fights 20 --seed 1 --out <tmp>/j1`. It takes about 0.1 s.
2. Check the result:
   - `status` is `ok`.
   - `data` has `effective_cr`, `comparison`, `report_path`, `log_paths`, `samples`, `master_seed`, `engine_version` and `warnings`.
   - `<tmp>/j1/report.html` and `<tmp>/j1/logs/ogre-level-5-fight-<index>.txt` exist.
3. Run `data.samples[].replay` and diff its log against the file in `logs/`. The diff must be empty.

This backs up cli.rs:384/451/553/595/619 and batch.rs:1875.

**J2. Spell lift, small.**
1. Run `bench batch --test-spell sleep --fights 2 --threads 2 --out <tmp>/j2`.
2. Check the result:
   - `data.rows[0].status` is `measured` or `never_cast`.
   - The row has `win_lift.{mean,low,high,fights}`, `control_win_rate` and `casts`.
   - While the table is stale, `warnings` names "Stale spell baseline".
   - `text_path` and `report_path` exist.
3. Replay one sample and diff it.

This replaces the 46.8 s cli.rs:646.

**J3. Live round trip.**
1. Save `data.members[1]` from `bench party show --level 5` as `striker.json`.
2. Run `bench start ogre party=striker.json --seed 7 --output workspace`. Expect `data.encounter` to be `ogre-1`, and the first message to be `START encounter ogre-1 (seed 7, pc dice engine, lighting unspecified, engine 0.1.86)`. It writes `./.bench/encounters/ogre-1.json` and `.log`, plus `$BENCH_HOME/index`.
3. Run `bench state`. `data.digest.active_turn` should be set.
4. Run `bench end-turn`. Expect `ok`.
5. Run `bench replay`. Expect `matches == true` with `first_divergence` null and equal recorded and running versions.
6. Run `bench end`.

This backs up the live CLI cluster.

**J4. Homebrew intake gate.**
1. Build a stat block from `bench fixture show ogre` with a new id plus one text-only ability.
2. Run `bench schema validate <file>`. Expect `ok`.
3. Run `bench batch <file> --levels 5 --fights 5 --seed 1`. Expect an error naming the unresolved ability id.
4. Add `--assume abilities.<id>=ignored`. Expect `ok`, with `data.standing_assumptions` populated and `samples[].replay` containing `--assume`.

This backs up cli.rs:408.

**J5. Doctor and partial regen.** The partial regen needs Q2.
1. Run the doctor's step 4 (`bench baseline status --spells`).
2. After Q2, run `bench baseline generate --spells --only sleep --fights 1 --out <tmp>/lift.json --dry-run`, then run it again without `--dry-run`. Only the sleep rows should change.
3. Stop a run with `timeout 5`, rerun it with `--resume`, and confirm the journaled rows are skipped.

This replaces cli.rs:712 and 726.

### Gotchas
- **Debug builds:** 9 to 10x slower than release. The skill should refuse `cargo run`.
- **Embedded data:** changes under `data/` need a rebuild before the binary sees them. `generate --spells` reads the embedded panel (until Q6).
- **Stamps:** a red freshness test means the data lags, not necessarily that behaviour changed. `baseline status` is the source of truth.
- **Long runs:**
  - `baseline generate` defaults to every core; pass `--threads 4`.
  - A full regen takes hours and is killed at 2 hours with nothing saved (until Q2).
  - Use `nohup` and the shared lock.
  - Never start a full regen to verify something.
- **Where files land:**
  - Batch reports: `reports/<monster>-seed-<seed>/` under the output directory (`--output home|workspace`, default from `config.toml`), or `--out`.
  - Encounters: `./.bench/encounters/` (workspace output), otherwise `$BENCH_HOME` or `~/.bench`.
  - Index: `$BENCH_HOME/index`.
  - Baseline commands: `data/baseline/*.json`, relative to the current directory, unless `--out` is given.
- **Seeds:** always pass `--seed`; without it each run uses fresh entropy.
- **Party ids:** `bench start` does not accept party ids. Write the member to a file first.

## 6. Assumptions and open questions

1. **Assumption:** the "tens of GB" of incremental data came from many worktrees each with its own `target/`, not from one target dir. Measured: 456 MB per dir.
   - **Question:** may agents keep incremental on and clean it up with a script, instead of disabling it?
2. **Assumption:** a per-feature `RULES` table, bumped by hand, is an acceptable switch for deliberate partial or full rebuilds. It is owned the way `POLICY_VERSION` is today. The alternative, "any engine change re-runs everything", brings back today's cost.
3. **Question:** should old live saves keep refolding under old rules (the nine legacy booleans)? Or may the engine refuse or upgrade saves older than a cut-off (Q7)? This also decides the latent 0.2.0 failure of 12 tests.
4. **Question:** may the calibration drift checks leave `cargo test` and become a `bench baseline verify` step plus a slow CI tier?
5. **Question:** should `--test-spell` reuse committed control outcomes (Q3, second half)? That makes it about 2x faster, but ties it to the committed panel's per-fight data.
6. **Measurement conditions:** a shared 16-core machine at nice 19, with 6 jobs and 4 test threads, while the other auditor was also running (load average 1 to 7). Treat absolute times as ±10%. Ratios are reliable.
7. **Not measured:**
   - full regen times (the other auditor owns them);
   - the runtime cost of Q7 and Q13 (found by reading only);
   - opt-level 2 for tests (stopped to save time);
   - whether an LTO `regen` profile helps.

## 7. Measurement log

**Setup.**
- Source: a `git archive HEAD` copy at `target/audit-quality/src`.
- Target dirs: `tgt`, `tgt-inc`, `tgt-lt`, `tgt-o1` and `tgt-o2` under `target/audit-quality/`. All were deleted after the audit.
- Every heavy command ran as `flock target/.audit-heavy.lock nice -n 19 ...`, after a load check.
- Each "edit" appended a dead `fn audit_probe_N()` to the copy's `engine.rs`.
- Toolchain: rustc and cargo 1.100.1 stable.
- `.cargo/config.toml`: `jobs = 6`, `RUST_TEST_THREADS = 4`.

| Step | Command | Wall | User | Notes |
|---|---|---|---|---|
| release_clean | `cargo build --release --timings` | 42.7 s | 176.2 s | bench-core 24.92 s (frontend 8.61, codegen 16.31) starting at 9.60 s; bench bin 8.15 s; toml_edit 4.0, clap_builder 3.9, zerocopy 3.4, syn 2.9 |
| test_clean | `cargo test --no-run --timings` | 28.6 s | 95.9 s | bench-core lib-test 20.86 s; bench-core lib 11.51 s (frontend 6.96, codegen 4.55); bench bin 2.87 s |
| test_noop | `cargo test --no-run` | 0.08 s | 0.06 s | |
| release_edit | append fn, `cargo build --release` | 32.7 s | 121.5 s | |
| test_edit | append fn, `cargo test --no-run --timings` | 20.6 s | 64.1 s | lib-test 20.55 s, lib 11.42 s, each test binary about 1 s |
| test_build_json | `cargo test --no-run --message-format=json` after a dev edit | 19.3 s | 37.7 s | |
| run_* | `RUSTC_BOOTSTRAP=1 <exe> -Z unstable-options --report-time --format json --test-threads=4` | lib 95.0 s; cli 48.2 s; calibration 36.5 s; install 0.49 s; movable_zone_repick 0.13 s; fixtures 0.10 s; skill 0.01 s | | 1,083 tests, 2 failed (the known two), 1 ignored |
| test_full | `cargo test --no-fail-fast` | 178.4 s | 394.3 s | |
| inc_test_prime / edit | `CARGO_INCREMENTAL=1 cargo test --no-run` | 31.6 s / 5.6 s | 104.1 s / 10.5 s | second edit 5.4 s |
| inc_release_prime / edit | `CARGO_INCREMENTAL=1 cargo build --release` | 43.1 s / 3.8 s | 183.9 s / 2.5 s | |
| incremental size | `du -sh` | 334 MB debug, 122 MB release | | |
| lt clean / edit | `--config 'profile.test.debug="line-tables-only"'` | 25.5 s / 18.0 s | 83.0 s / 52.4 s | |
| o1 clean / edit | `--config profile.test.opt-level=1` | 78.6 s / 69.7 s | 403.3 s / 344.4 s | |
| o1 runs | same, per binary | lib 10.6 s; cli 5.4 s; calibration 5.2 s; install 0.5 s | | full `cargo test --no-fail-fast` 23.0 s |
| o2 | `--config profile.test.opt-level=2` | stopped before it finished | | |
| release ogre | `bench batch ogre --fights 100 --seed 1` | 4.0 s | 4.0 s | 2,000 fights |
| release sleep | `bench batch --test-spell sleep --fights 100 --threads 1` | 2.2 s | 2.2 s | win_lift mean 0.1317 [0.0856, 0.1777], control 0.5967, casts 988 |
| small batch | `bench batch ogre --levels 5 --fights 20 --seed 1` | 0.085 s | | |
| status | `bench baseline status --spells` | instant | | curve and panel current; spell table stale (engine 0.1.85, effects changed) |

**Slowest tests** (debug, seconds):

| Time (s) | Test |
|---|---|
| 88.94 | `spell_baseline::a_real_zone_cast_is_credited_with_its_damage_per_cast` |
| 46.78 | `cli::batch_test_spell_writes_the_lift_rows_and_replays_a_sample` |
| 36.53 | `calibration::a_fixture_regenerates_to_its_committed_row` |
| 31.50 | `spell_lift::a_whole_run_returns_one_row_per_plan_and_replays_its_sample` |
| 29.98 | `spell_baseline::generate_gives_each_spell_its_rows_without_member_detail` |
| 20.99 | `calibration::a_spell_regenerates_to_its_committed_rows` |
| 8.13 | `calibration::spellcasting_fixtures_keep_their_difficulty_bands` |
| 6.83 | `tactics::every_capped_srd_spell_…` |
| 3.48 | `spell_lift::a_run_places_its_measured_rows_…` |
| 2.69 | `calibration::a_panel_member_regenerates_…` |
| 2.50 | `spell_panel::generate_fights_groups_only_…` |
| 2.44 | `pre_cast::a_round_duration_ends_…` |
| 2.08 | `cli::batch_refuses_homebrew_spell_clauses_…` |
| 2.06 | `batch::when_haste_ends_the_striker_loses_its_next_turn` |

Distribution: 19 tests took 1 s or more (291.0 s in total), 8 took 5 s or more (269.7 s), and 6 took 10 s or more (254.7 s). The 970 tests under 0.1 s took 8.7 s together. Total: 326.9 s.

**Git evidence.**
- d823112: "baseline: bump curve and panel stamps to engine 0.1.86".
- 219fd41: "baseline: refresh the spell lift effects fingerprint".
- 285eb14: "baseline: refresh the spell panel effects fingerprint".
- 38c3921 (a merge) changed `spell-panel.json`'s effects hash from 71bccf… to 90c14e… without a regen.
- `spell-lift.json` still records engine 0.1.85 and effects 71bccf….
