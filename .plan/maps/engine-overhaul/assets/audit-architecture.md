# Architecture audit: homebrew-bench engine (improve-codebase-architecture review)

Audited `main` at 1177f6e (engine 0.1.86, policy v18), 2026-12-16, read-only. Scope: `bench/`, `bench-core/` (source and tests), `scripts/`, and the baseline generation path that writes `data/baseline/`. Vocabulary: architecture terms from the codebase-design skill (module, interface, implementation, depth, seam, adapter, leverage, locality); domain terms from `CONTEXT.md` (baseline curve, spell panel, spell lift, lift row, control party, spell baseline, fixture, batch tactics policy). A companion HTML report with before/after diagrams sits at `/tmp/architecture-review-20261216-0545.html`. Section 7 holds the raw measurements; the appendix holds code evidence with file:line refs.

Shorthand used below: "full regen" = `bench baseline generate` (curve) + `bench baseline panel` + `bench baseline generate --spells`, all at the committed 100 fights. CPU-min = minutes of one core.

## 1. Summary

The ~6 hours of regen are mostly not slow code. They come from throwing away work: one whole-file stamp per data set, a crate-version stamp that changes on every merge, spell-table rows that re-run the same 13 control runs 390 times, live-mode bookkeeping paid on every batch fight, and runs that keep nothing when killed. One full regen in release costs about 184 CPU-min (spells 111, panel 43, curve 30). A spell change such as the holy-aura fix should cost about 10-20 CPU-seconds.

Ranked candidates (full entries in section 3):

1. **A1 Row-keyed reference data with incremental regen** (Strong, L). Give each curve cell, panel cell, control run and lift row a fingerprint of its real inputs, keep finished rows in a row cache, and re-simulate only rows whose inputs changed. Keep `--full` for real rule changes. A spell used by no fixture and not by the party re-simulates only its own lift rows (58 of 116 spells are like that), and stamp-only changes need no regen at all.
2. **A3 Share control runs across lift rows** (Strong, S). 390 fighting lift rows use only 13 distinct controls. About 48% of all spell-table fights are exact repeats: about 53 of 111 CPU-min.
3. **A4 Batch fight setup without live-mode bookkeeping** (Strong, S then M). `live::start` costs 0.9-1.8 ms per fight: two full state serializations and hashes, a snapshot clone and a digest, which batch then discards. That is 61-85% of a typical short curve fight, and about 8-15 CPU-min of the curve's 30.
4. **A2 Checkpoint and resume** (Strong, S). Write each finished row to an append-only journal as it completes. A killed run keeps its rows.
5. **A5 Rules epoch plus canary re-simulation** (Strong, S-M). Stop using the crate version as the invalidator, and prove reuse is safe by re-simulating a random sample of cached rows. This replaces the stamp-fragile tests.
6. **A6 One generator interface: subsets, one job pool, capped threads** (Strong, M). The CLI cannot run one monster, one spell or one level today. Its defaults also break the repo's CPU rule: `baseline generate` uses all cores, and a monster `bench batch` runs on one thread.
7. **A7 Move embedded reference data out of bench-core** (Strong, M). Every regen write to `data/` recompiles all 40k lines of bench-core and relinks every test binary.
8. **A9 Policy valuation hot path** (Worth exploring, M). The batch tactics policy holds 44-91% of sampled CPU in fights; `ranked_opponents_keeping` -> `bearer_value` dominates. It re-parses dice strings and uses SipHash maps in the hot loop.
9. A10 Early rejection in panel selection (Worth exploring); A8 crate split along real seams (Worth exploring, L); A11 split batch.rs by concern (Worth exploring); A12 fold shallow modules (Worth exploring).

**Top recommendation: A1, landing A2 and A5 as its first two slices, with A3 and A4 in parallel as independent quick wins.** A1 is the change the user asked for and the root cause of the cost: invalidation is whole-set today, so every change pays for everything. Measured evidence that A1 is safe: a curve row generated alone is identical to the same row from a full run (M15), and rows are identical across thread counts (M14). Per-row seeds already make rows independent, so A1 needs no regen to adopt and moves no numbers. A3 and A4 each take a day or two, move no numbers (verifiable with a 19-second `--fights 1` equality run), and cut every remaining full regen by roughly 40%. They should land before the ~35 spell-testing tickets start triggering regens.

## 2. Where the time goes

Measured with the release binary on this 16-core box, one heavy job at a time, under `nice -n 19`. Raw commands and numbers are in section 7. "Est." marks an extrapolation.

| What | How measured | Result |
|---|---|---|
| CLI start, `baseline check`, `check --spells` | M1 wall | 3 ms, 58 ms, 64 ms (negligible) |
| Curve fight, mean over all 341 fixtures x 20 levels | M3, 1 fight per cell, 1 thread | 2.66 ms; whole pass 19.2 s |
| Curve fixture row (20 cells), median / p90 / max | M3 | 42 / 98 / 183 ms per fight-unit (max ancient-blue-dragon) |
| Panel single fight / group fight (4 copies) | M7, 1 fight, 1 thread | 2.43 ms / 7.37 ms; whole pass 27.7 s |
| Spell-table pass at 1 fight per member | M8, 1 thread | 67.7 s for 116 spells (median spell 0.30 s, bane 3.46 s) |
| Spell-lift fight, mean (bane) | M9, linear in fights (1, 5, 20) | ~32 ms per fight (12x a curve fight) |
| Heaviest jobs: L17 group (stone-golem x4, young-bronze-dragon x4) | M10 | 128-137 ms per fight |
| `live::start` per batch fight | M12 probe | 0.87-1.80 ms; 61% of an L5 ogre fight, 85% of an L1 goblin fight, 5-11% of long L17 fights |
| Live-mode bookkeeping inside it (game_hash + tamper hash + bare + digest) | M12 probe | ~0.5-1.0 ms per fight, thrown away by batch |
| Allocations per fight | M12 probe | 9.9k-167k allocs, 1.2-15.1 MB per fight |
| CPU share in tactics policy | M13 pprof (relative only; 82-84% of samples lost to libc) | spell workload 91%, curve workload 44%; serde_json 33% of the curve workload |
| Thread scaling, real CLI | M14 | 1/2/4 threads: 19.19/9.13/4.68 s, linear; output identical |
| Est. full curve at 100 fights | M3 x 100 | ~30 CPU-min (7.6 min at 4 threads) |
| Est. full panel at 100 fights | M7 x 100 (group count estimated) | ~43 CPU-min |
| Est. full spell table at 100 fights | M8 x 100 (M9 confirms linear) | ~111 CPU-min; bane alone ~345 s on one thread |
| Est. one full regen | sum | ~184 CPU-min = ~3.1 CPU-hours; ~46 min wall at 4 threads; ~5x in debug |
| Repeated work in the spell table | M4 (data) | 390 fighting rows, 13 distinct controls: 226,200 of 468,000 fights repeat |
| Cells already unanimous in the curve | M5 (data) | 87% of 6,820 fixture cells are 100/100 or 0/100 |
| Spells that touch no curve row | M6 (data) | 58 of 116 effects entries are cast by neither the party nor any fixture |
| Regen history | git log data/baseline | 91 commits; 14 full regens, 5 hand-edited stamp-only commits; 4 full regens on 2026-12-15/16 |

How the ~6 hours of compute add up: about two full release regens (2 x 3.1 CPU-hours), or one regen through `cargo run` (debug, about 5x). Those match the batch-7 history: four full regens in two days, plus hand stamp edits.

Biggest wins (estimates, CPU-min per full regen unless noted):

| Win | Saving |
|---|---|
| A1 incremental regen, typical spell change (spell used by no fixture or party) | ~184 CPU-min -> ~0.2-0.5 CPU-min (only that spell's rows, controls cached) |
| A1 stamp-only change (version bump, doc-only, refactor with the epoch unchanged) | full regen or hand edit -> nothing |
| A1 change to one fixture | ~184 -> about 1 CPU-min (20 curve cells, 9 panel cells, lift rows only if it is a panel member) |
| A3 shared controls | spells 111 -> ~58 (-53) |
| A4 setup without bookkeeping | curve -8 to -15, panel ~-7, spells ~-4 to -7 (more with a prepared-state template) |
| A10 panel early rejection | panel 43 -> ~10-15 (est., most of 3,069 cells sit far outside the 40-80% band) |
| A9 policy hot path | unknown until a real profiler runs; plausibly 1.5-2x on long fights |
| A2 checkpoint | a killed run loses at most the in-flight rows, not 98% of a run |
| A6 thread cap and one job pool | removes the bane tail (~345 s on one thread) from a parallel spells run; follows the AGENTS.md cap |

A real rule change after A3 + A4 + A10 still needs a full regen, at about 184 -> ~95-110 CPU-min (~25-30 min wall at 4 threads), with checkpointing.

## 3. Candidates

### A1. Row-keyed reference data: per-row input fingerprints, a row cache and incremental regen
- **Files**: `bench-core/src/baseline.rs:33-42` (one `Fingerprints` per file), `:155-164` (`fingerprints_for`), `:205-225` (`stale_reasons`, whole-set), `:400-513` (`run_fixture`, `generate`); `spell_panel.rs:113-125` (panel staleness), `:297-334` (`generate`); `spell_baseline.rs:20-32,56-58,71-85,103-151`; `spell_lift.rs:567-602`; `lib.rs:38` (`ENGINE_VERSION = CARGO_PKG_VERSION`); `bench/src/main.rs:1172-1298` (`run_baseline`); `data/baseline/*.json`.
- **Problem**: The reference data module is shallow at its most important interface. Its staleness model is one stamp per file: a hash of all 341 fixtures, a hash of all 80 party blocks, policy, crate version, and for the panel and spell table a hash of the whole effects file. Any change anywhere stales every row, so a change to one spell re-simulates every monster (184 CPU-min instead of ~20 CPU-s). The crate version moves on every merge, which is why there are hand-edited stamp-only commits (d823112, 219fd41, 285eb14, d488468, 26eb21e). There is also a correctness gap: the curve's stamp ignores the effects file, although 23 fixtures and the party's caster (52 spells) cast spells. A spell change that moves curve rows is caught only by the version bump.
- **Solution**: Give the reference data module one deep interface, `regenerate(set, selector, mode)`, where set is curve, panel, controls or lift, selector names what to touch, and mode is `Incremental` (default) or `Full`. Behind it:
  - (a) A row key per unit of work: a curve cell (fixture x party level), a panel cell (fixture x level x shape), a control run (party level x control spell level x member x shape), a lift row (spell x party level x cast level).
  - (b) A row fingerprint over the row's real inputs only:
    - the canonical hash of the fixture,
    - the party blocks at that level,
    - the spell closure (effects entries of every spell the fixture, the party at that level or the tested spell can cast, followed through summons),
    - policy id, version and constants,
    - a rules epoch (A5),
    - seed, fights, max rounds, lighting and copies.
  - (c) A row cache, the source of truth, from which the embedded tables are assembled.
  - (d) A stale check that compares per-row fingerprints and names the stale rows.
  A version bump then changes no fingerprint. A holy-aura edit changes only holy-aura's lift rows. A party-caster spell change re-runs only the levels where the caster knows it.
- **Benefits**:
  - Locality: the invalidation rules live in one module, not in five stamp fields copied across three files and two test files.
  - Leverage: one interface serves the CLI, the tests and the future `verify` command.
  - Tests stop failing on stamps and assert behavior instead ("editing fixture X stales exactly X's 20 cells and the panel cells of X").
  - It makes the ~35 spell-testing tickets cheap: each regens only its spells' rows.
- **Strength**: Strong.
- **Behavior risk**: None. Seeds are already per row (`fixture_seed(base, id)` at baseline.rs:375; `member_seed` at spell_panel.rs:195), and M15 shows a row generated alone equals the full-run row. The first assembly can reuse committed rows only after fingerprints exist for them, so plan one full regen at the switch, or a backfill that computes fingerprints for the committed rows (the spell table is stale anyway).
- **Size**: L.
- **Dependencies**: A5 (rules epoch) for stamp-free version bumps. A2 is its first slice (the row cache doubles as the checkpoint journal). A6 supplies the CLI selectors. A3 makes controls cacheable rows.
- **ADRs**: Amends or supersedes ADR 0011 ("The curve goes stale when fixtures, party tables, the tactics policy or the engine change ... regenerated deliberately, with input fingerprints recorded"). The friction is real: whole-set staleness is the cost driver. Also amends ADR 0020's "Spell baseline" and "Spell baseline, as built" paragraphs (whole-table fingerprints, `SpellBaseline::stale_reasons`). ADR 0013 holds: the assembled tables stay embedded in the binary. Expect a new ADR, "per-row fingerprints and incremental regeneration", that supersedes the staleness part of 0011.

### A2. Checkpoint and resume through an append-only row journal
- **Files**: `baseline.rs:442-485` (`run_parallel` keeps every result in a `Mutex<Vec>` until the end); `bench/src/main.rs:1164` (`write_reference`, one write at the end), `:1230`, `:1262`, `:1286-1287`.
- **Problem**: Nothing is written until every row finishes. A run killed at the 2-hour harness limit at 98% lost everything.
- **Solution**: As each row finishes, append `{row key, fingerprint, result}` to a JSONL journal next to the output. Write the final table by atomic rename. On start, read the journal and skip rows whose key and fingerprint match. With A1, the journal is the row cache.
- **Benefits**: Locality: crash safety lives in the generator, not in every caller's script. Kills become cheap. The progress callback can show rows reused versus run.
- **Strength**: Strong.
- **Behavior risk**: None. Rows are independent (M15) and order-free (results are sorted by id).
- **Size**: S.
- **Dependencies**: None. It folds into A1.
- **ADRs**: None.

### A3. Share control runs across lift rows
- **Files**: `spell_lift.rs:567-602` (each job runs `member_fights(..., false)` for the control and `member_fights(..., true)` for the spell), `:355-391` (`batch_spec` builds the control from `control_party`); `spell_baseline.rs:117-141` (calls `spell_lift::run` once per spell); `spell_panel.rs:254-295` (the panel already ran these headline controls with the same member seeds).
- **Problem**: A control run depends only on party level, control spell level, member, shape, seed and fights, never on the tested spell. Yet the generator re-runs it for every lift row. The 390 fighting rows use 13 distinct controls: 226,200 of 468,000 spell-table fights are bit-identical repeats (M4).
- **Solution**: Add a control-run module keyed by (party level, control spell level, member id, shape, seed, fights), computed once per generator run or kept as A1 rows. `spell_lift::run` takes control records through its interface and runs only the spell side. A single homebrew `--test-spell` run reads the cached controls for its rows. Optionally the panel stores per-fight control outcomes (600 bits per level per shape) so headline controls never re-run.
- **Benefits**:
  - Leverage: one control run feeds about 30 rows.
  - Locality: pairing (ADR 0007 paired seeds) sits in one module.
  - Spell-lift tests stop building controls inline 13 times.
- **Strength**: Strong.
- **Behavior risk**: None. The controls are bit-identical by construction. Verify with an equality test of a lift row with and without the cache.
- **Size**: S.
- **Dependencies**: None. It fits A1 later.
- **ADRs**: ADR 0020 "The row's own control, as built": the control and its seed are unchanged and only the computation is shared, so add an "as built" note. No conflict.

### A4. Batch fight setup without live-mode bookkeeping
- **Files**: `batch.rs:832-918` (`fight`), `:841-866` (calls `live::start`, then clears `log` and `initial_snapshot` and resets the decider); `live.rs:321-493` (`start`: check_live_casts, snapshots, log lines, initiative, `state.initial_snapshot = Some(Box::new(state.bare()))` at :489, `write_entry` at :490); `live.rs:654-686` (`write_entry`: `game_hash()`, `update_tamper_hash()`, `digest::digest`); `encounter.rs:640-690` (`game_hash`, `bare`); `engine.rs:4176` (a full state serialization inside `engine::step`, used by start's initiative path, per the seam survey).
- **Problem**: Batch reaches across the seam into live mode for encounter setup and pays live-mode bookkeeping on every fight: two full `serde_json::Value` serializations of a 29-59 KB state plus SHA (~210-410 us each), a full clone for the replay snapshot (~40-80 us), and a digest (~26-45 us). `live::start` costs 0.9-1.8 ms with 9-21k allocations per fight. That is 61-85% of a typical curve fight, and serde_json is 33% of the curve workload's sampled CPU. Batch then undoes the live state (batch.rs:863-866). EncounterState also carries batch-only side channels (`player_dice.picks`, `retarget_downed`; encounter.rs:542-544).
- **Solution**: Move pure encounter setup into the rules module: build combatants, ranges and snapshots, roll initiative. Then `live::start` = setup + live bookkeeping, and batch = setup only. Step two: a prepared-state template per (monster, copies, party level), built once and cloned per fight (a clone is ~40-80 us), with only the RNG stream and initiative re-rolled per seed.
- **Benefits**:
  - Locality: live bookkeeping lives only in live.
  - Removes the batch -> live dependency, which blocks A8.
  - Curve and panel-single fights get ~30-55% cheaper.
  - Tests of setup target one rules interface instead of `live::start` plus undo.
- **Strength**: Strong.
- **Behavior risk**: Low. The initiative roll must draw the same RNG values in the same order (ADR 0007). Verify with `bench baseline generate --fights 1 --threads 4` before and after (4.7 s) and byte-compare the rows, as in M14.
- **Size**: S for skipping the hash, snapshot and digest in batch; M for the template.
- **Dependencies**: None. It is a prerequisite for A8.
- **ADRs**: ADR 0003 (one step function drives both modes) holds: only setup bookkeeping differs. ADR 0007 holds if the draw order is kept.

### A5. Rules epoch plus canary re-simulation
- **Files**: `lib.rs:38`; `baseline.rs:155-164,221-223`; `bench-core/tests/calibration.rs:40,52,100,218`; `bench/tests/cli.rs:712,726`; `tactics.rs:4377` (asserts `POLICY_VERSION == 18`).
- **Problem**: `engine_version` is the crate version, so every release-number bump marks all reference data stale even when no rule changed. The fix today is a hand edit of stamps. Tests then assert that stamps match, so main goes red on stamp drift. Two tests fail right now for exactly this reason, plus a real effects change.
- **Solution**: A `RULES_EPOCH` constant that people bump only for changes that can move fight outcomes. It feeds row fingerprints in place of the crate version. A canary, `bench baseline verify --sample N [--seed S]`, re-simulates N random cached rows at their stored fight count and demands bit equality. When code changed behavior without an epoch bump, the canary fails and names the rows that moved. Run the canary in tests at a small N, and fully before release.
- **Benefits**: Leverage: one cheap check guards every incremental regen. Tests assert behavior ("these rows reproduce"), not stamps. Version bumps stop touching `data/baseline/`.
- **Strength**: Strong.
- **Behavior risk**: None for numbers. It is a process rule: epoch bumps need review.
- **Size**: S-M.
- **Dependencies**: Pairs with A1.
- **ADRs**: Refines ADR 0011's "the engine change" trigger to "rules epoch change". Record it in the new ADR.

### A6. One generator interface: row selectors, one job pool, capped threads
- **Files**: `bench/src/main.rs:450-490` (BaselineAction: no subset flags), `:1175` (default threads = `available_parallelism`), `:1260` (`only: vec![]` hard-coded although `spell_baseline::GenerateSpec.only` exists, spell_baseline.rs:96-97,111-116), `:360-362` (a monster batch ignores `--threads`); `spell_baseline.rs:117-133` (parallel over spells, `threads: 1` inside); `baseline.rs:442-485`.
- **Problem**:
  - The CLI cannot regenerate one monster, one spell, one level or one panel cell, and `only` would replace the whole table, not merge.
  - Parallelism runs over spells or fixtures, so bane (~345 s on one thread) is the tail of a spells run.
  - The default is every core, against the AGENTS.md cap of 4.
  - A user's `bench batch <monster>` runs 2,000 fights on one thread.
- **Solution**: The generator interface takes a selector (`--fixture <id>...`, `--spell <id>...`, `--level <n>...`, `--stale-only` as the default with A1, `--full`). It flattens everything into one job list (row x member x shape) in one pool, and defaults threads to `min(4, cores)` or a config value. Use the same pool for `bench batch <monster>` across levels.
- **Benefits**: Leverage: subsets are how agents and the verification skill run cheap checks. Locality: one pool and one thread policy.
- **Strength**: Strong.
- **Behavior risk**: None. Seeds are per job (M14 shows identical output across thread counts).
- **Size**: M.
- **Dependencies**: Merging needs A1's row cache.
- **ADRs**: None. It follows the AGENTS.md CPU rule.

### A7. Move embedded reference data out of bench-core
- **Files**: `bench-core/build.rs:25-50` (`rerun-if-changed` on `data/{fixtures,spells,party,baseline}` and `include_str!` of every JSON); `bench-core/src/embedded.rs`; `spell.rs:445-449` (catalog reads embedded effects); `baseline.rs:142-170`.
- **Problem**: Reference data is compiled into the rules crate. Every regen write to `data/baseline/*.json`, and every effects edit, recompiles all of bench-core (~40k lines, half of it tests) and relinks every test binary, even though no Rust changed. The regenerated table is also invisible to `check` and the tests until that rebuild. Compile timings belong to the other auditor; this entry covers the seam that causes the rebuild.
- **Solution**: Embed the tables only in the `bench` binary crate (or a leaf `bench-data` crate that only `bench` depends on). bench-core takes data through a small `ReferenceData` interface: fixtures, party, effects and baseline text. There are two adapters: the embedded one in the binary, and a disk-reading one for tests and generators (which want the current files on disk anyway).
- **Benefits**: Two adapters justify the seam: embedded in production, disk in tests. A regen recompiles nothing in bench-core. Tests read the data they just wrote.
- **Strength**: Strong.
- **Behavior risk**: None.
- **Size**: M.
- **Dependencies**: Helps A8.
- **ADRs**: ADR 0013 holds (the data stays embedded in the `bench` binary, not in bench-core).

### A8. Split bench-core into crates along the real seams
- **Files**: the whole crate; blockers from the seam survey (appendix):
  - encounter -> reaction -> tactics cycle (encounter.rs:520, reaction.rs:88,101, engine.rs:2477-2479),
  - engine <-> pre_cast (engine.rs:158,274; pre_cast.rs:44,91,144,180),
  - engine <-> cast_card (engine.rs:1974),
  - batch <-> baseline (batch.rs:602-606,1525; baseline.rs:388,420,425),
  - spell_lift <-> spell_report and spell_lift <-> spell_baseline,
  - tactics using 16 engine `pub(crate)` items at ~29 sites.
- **Problem**: One crate means any edit (a tactics weight, a report string, a data file) rebuilds and relinks everything. The seams that would allow a split are blurred by cycles and cross-module `pub(crate)` reach.
- **Solution**: Split into `bench-rules` (encounter, stat_block, effect, spell, rng, engine, summon, reaction types, log), `bench-policy` (tactics, pre_cast planning), `bench-sim` (batch fight loop, baseline, panel, lift, spell table, reports) and `bench-live` (live, store, digest, cast_card). Data lives with the binary (A7). Move first:
  - (1) the reaction decider becomes a trait or callback owned by rules, with the policy as its adapter (two adapters: policy in batch, prompt in live);
  - (2) split pre_cast into declaration and start (rules) and cast and targets (policy);
  - (3) move TargetCount, rules_out and check_action_targets (cast_card.rs:15-123,277-300) into rules;
  - (4) take setup out of `live::start` (A4);
  - (5) fold spell_baseline into the lift generator (A12) to break its cycle.
- **Benefits**: Locality per crate. A tactics edit rebuilds policy, sim and the binary, not rules. Each crate's tests target its own interface.
- **Strength**: Worth exploring. Pay-off depends on the other auditor's compile numbers.
- **Behavior risk**: None.
- **Size**: L.
- **Dependencies**: A4, A7 and A12 first.
- **ADRs**: None contradicted.

### A9. Policy valuation hot path
- **Files**: `tactics.rs` `ranked_opponents_keeping`, `bearer_value`, `rider_value`, `rounds_left`, `action_value`, multiattack option scoring (profile names; use grep, the file is 6.5k lines); `tactics.rs:338,865,1108` (lookahead clones for escape, summon damage and commanded damage, nested and uncached); dice parsing `dice_average` with integer parsing in the hot loop.
- **Problem**: In contested panel fights, the batch tactics policy holds about 91% of sampled CPU and 44% in the curve workload. `ranked_opponents_keeping` -> `bearer_value`/`rider_value` alone is 66-76% (M13). Valuations are recomputed per option and per decision. Dice strings are re-parsed. Std `HashMap` SipHash and string id comparisons show in self time. A long L17 group fight allocates 15 MB in 167k allocations.
- **Solution**: Inside the policy module (interface unchanged: `tactics::choose`):
  - a per-decision valuation cache keyed by (bearer, modifier set), invalidated per step;
  - pre-parsed dice in stat blocks at load;
  - integer combatant indices in hot loops;
  - a faster hasher for hot maps.
  Before choosing among these, take a real profile with `perf` or `samply` (not installed; installing one is the user's call).
- **Benefits**: Depth: the same interface with more implementation inside. Locality: no caller changes. Long fights are what the spell table is made of.
- **Strength**: Worth exploring.
- **Behavior risk**: Medium. Changing float summation order can flip a tie and move numbers. Keep arithmetic order exact and verify with `--fights 1` byte equality (curve 19 s, spells 68 s). Any decision change is a policy version bump and a full regen.
- **Size**: M.
- **Dependencies**: None. Measure first.
- **ADRs**: ADR 0012 (deterministic batch tactics policy) holds.

### A10. Early rejection in panel selection (and, speculatively, fewer curve fights)
- **Files**: `spell_panel.rs:297-334` (3,069 single jobs plus group jobs, each 100 fights, only to choose 54 members); `baseline.rs:517-558` (`build_cells` pools by summing counts).
- **Problem**: The panel spends ~43 CPU-min measuring 3,069 fixture x level cells at 100 fights each, only to pick the 3 per shape nearest 60% wins. Most cells are far outside the 40-80% band; 87% of curve cells are unanimous (M5), and the panel's population looks similar.
- **Solution**: Run panel cells sequentially and stop a cell once a conservative interval (for example 99.9% Wilson) lies wholly outside the band. Cells that stay in contention get the full 100 fights, so stored members are unchanged. For the curve, stopping unanimous cells early would save ~45% of fight-rounds, but pooled cell rates sum wins over fights (baseline.rs:533-537), so unequal fight counts would re-weight pools and move bands.
- **Benefits**: Panel cost drops (est. 43 -> ~10-15 CPU-min). With A1, panel cells are rows too.
- **Strength**: Worth exploring for the panel; Speculative for the curve.
- **Behavior risk**: Panel: low; a borderline cell could flip selection, so check the new panel equals the committed one. Curve: moves numbers, needs a full regen and a calibration decision.
- **Size**: S (panel); M (curve).
- **Dependencies**: Best with A1.
- **ADRs**: Panel: consistent with ADR 0020 (selection by control win rate; members keep 100 fights, "Each panel member fights 100 times in every row" untouched). Curve: contradicts ADR 0011's pooling and calibration (fixed 100 fights per fixture cell, asserted by calibration.rs:40). Reopen only if the user wants it after A1-A4 land.

### A11. Split batch.rs by concern
- **Files**: `batch.rs` (3,202 lines): types 1-347; assumptions and findings 348-560; run, replay and invocation 561-831; fight loop 832-1166; fight Log 1167-1354; aggregation and party loading 1355-1512; HTML 1513-1733; SRD fact tables 1734-1787; tests 1800-3202.
- **Problem**: The fight loop, the user-facing monster report (HTML, findings, SRD XP tables) and assumption resolution share one module. The baseline, panel and lift generators depend on batch for `run_fights` and pull in report code, which is part of the batch <-> baseline cycle. Tests reach `Log::new`, `take_turn` and `decided` (past the interface).
- **Solution**: A fight-loop module (`run_fights`, `replay_fight`, Log) behind a small interface, a monster-report module (findings, HTML, SRD facts) that consumes `FightResult`s, and an assumptions module. Tests of the loop go through `run_fights` and `replay_fight`.
- **Benefits**: Locality: report edits do not touch simulation, and simulation tests do not see HTML. Enables A8's sim crate.
- **Strength**: Worth exploring.
- **Behavior risk**: None.
- **Size**: M.
- **Dependencies**: Helps A8.
- **ADRs**: None.

### A12. Fold shallow modules
- **Files**: `spell_baseline.rs` (no private functions; `generate` at :103-151 is a loop over `spell_lift::run`; cycle with spell_lift); `reaction.rs` (135 lines, 8 pub types that belong to engine, plus a decider that forwards to tactics; part of the rules -> policy cycle); `digest.rs:56-66` with `live::digest_of` (live.rs:581), two wrapper layers over `build`; nine 3-line `pub(crate)` export wrappers at engine.rs:3612-4175; engine.rs:1415-1422 forwarding to zone.
- **Problem**: These modules fail the deletion test: deleting them moves complexity rather than concentrating it, and two of them create cycles.
- **Solution**:
  - Fold spell_baseline into the lift generator (A3/A6).
  - Move reaction types into engine and the decider behind the A8 trait.
  - Collapse the digest wrappers.
  - Replace export wrappers with a deliberate engine query interface for the policy.
- **Benefits**: Fewer seams to cross and two cycles removed.
- **Strength**: Worth exploring.
- **Behavior risk**: None.
- **Size**: S.
- **Dependencies**: Precedes A8.
- **ADRs**: None.

## 4. Tests

Counts (test survey): 1,083 tests; about 19,750 test lines, half of bench-core: engine.rs 301 tests (lines 4199-9978), engine/tests 159, tactics.rs 183, live.rs 100, batch.rs 64, spell.rs 58, cli.rs 40. Not tested at all: reaction, override_path, config, paths, error, main.

**Fragile on stamps (delete or rewrite after A1/A5):**
- calibration.rs:40 (curve stamps + `fights_per_cell == 100`), :52 (panel inputs, effects and selection), :100 (spell table; failing now), :218 (`comparison.stale` must be empty).
- cli.rs:712 (curve reasons empty) and :726 (failing now; `committed == computed_now`).
- Indirect: `spell_baseline::generate` refuses a stale panel first (spell_baseline.rs:104), so calibration.rs:124 and spell_baseline.rs:208, 223, 234 and 260 fail whenever the panel lags. Test 260 expects a "nonesuch" error but the stale check fires first.
- Version literals: tactics.rs:4377 (`POLICY_VERSION == 18`; its name says 17) and batch.rs:1898 (log text "tactics v18 (").
- 12 tests load bench-core/tests/data saves with `VersionCheck::Require` (store.rs:151) and break on a minor version bump: live.rs:3019, 3042, 3056, 3073, 3173, 3179, 3188, 3517, 3707, 3755, 3781 and engine.rs:8156.
- Rewrite as behavior: "a synthetic table whose row X has a changed input reports exactly row X stale", "a version bump stales nothing", "an effects edit to spell S stales S's rows and the curve cells whose closure holds S". The canary (A5) replaces "committed table is current".

**Golden numbers** (about 11 strict, about 30 counting softer ones):
- Strict: batch.rs:2688 (16 ogre fights as one string), calibration.rs:148 (ogre's 20 committed cells), :76 (hezrou panel member), :124 (Sleep row), and the live replays live.rs:3019, 3056, 3073, 3517, 3707, 3755, 3781.
- Keep a few as determinism canaries behind one helper that reports which rows moved, and route calibration.rs:76/124/148 through the A5 canary so they read the row cache, not hard-coded committed files.

**Heavy (debug, 4 test threads):**

| Test | Fights |
|---|---|
| calibration.rs:148 | 2,000 |
| calibration.rs:124 | 1,200 |
| cli.rs:646 (Shatter, run twice through the debug binary) | 576 |
| spell_baseline.rs:223 | 504 |
| spell_lift.rs:956 | 384 |
| calibration.rs:179 | 270 |
| spell_baseline.rs:208 | 240 |

Move the row-regeneration checks into the release-mode canary, cut fights where a test asserts only that an event happens, and drop cli.rs:646's second run (spell_lift.rs:956/994 cover it). The other auditor owns test timings.

**Redundant CLI tests.** These CLI tests duplicate core tests:

| CLI test | Duplicates |
|---|---|
| cli.rs:384 | batch.rs:1875 |
| cli.rs:712 | calibration.rs:40 and :218 |
| cli.rs:726 | calibration.rs:100 |
| cli.rs:646 | spell_lift.rs:956 and :994 |
| cli.rs:408 | batch.rs:2051 |
| cli.rs:971 | batch.rs:2075 |
| cli.rs:769 | stat_block.rs:613 |
| cli.rs:746 | stat_block.rs:754 |
| cli.rs:950 | live.rs:1519 |
| cli.rs:283 | engine.rs:6348 |
| cli.rs:686 | embedded.rs:65 |

Make cli.rs the journey layer (one test per user journey in section 5) and keep the assertions at one level only.

**Past the interface:**
- engine tests call 29 private functions about 150 times (index_of 31, move_combatant 25, resolve_effect 17).
- tactics tests build the private `Ctx` (tactics.rs:3477) and call 21 private methods.
- batch tests construct `Log::new` 12 times and call `take_turn`, `execute` and `decided`.
- live tests call `apply`, `fold` and `event_line`; spell_lift tests call `member_fights` and `measured_row`.
- After A4/A11, retarget them at `engine::step_events` with a state builder, `tactics::choose` with built states, `batch::run_fights`/`replay_fight`, and the setup interface. Delete the shallow-function tests those replace (replace, don't layer).

**Shared test support:** there is none. Duplicated helpers:
- `fixture(id)` at batch.rs:1804, spell_panel.rs:478, calibration.rs:10 and movable_zone_repick.rs:22.
- The 14-field `BatchSpec` literal at batch.rs:1808, calibration.rs:18, movable_zone_repick.rs:51 and spell_panel.rs:515.
- `LiftSpec` built three times; the committed panel loaded inline about 13 times.
- `homebrew()` 4 times, `duel` 3 times, and in engine/tests `arena` 4, `hp` 5 and `held` 4 times.

Add one test-support module (cfg(test), plus a `testing` feature for integration tests) with builders for fixture, party, BatchSpec, LiftSpec, panel and states.

**Missing:**
- (a) Row generated alone == the same row in a full run, verified manually here (M15).
- (b) Thread-count invariance (M14).
- (c) Resume after kill.
- (d) Subset plus merge keeps `cells == build_cells(fixtures)` (the invariant calibration.rs:40 checks).
- (e) Passing-path CLI tests for `baseline generate`, `--spells` and `baseline panel`, at small fights in a temp dir with `--out`.
- (f) cli.rs:740 promises a missing-panel check it never makes (main.rs:1251 untested).
- (g) Editing one fixture or one spell moves exactly the right fingerprints.
- (h) Control-cache equality (A3).
- (i) Batch-setup equality before/after A4 (`--fights 1` byte compare).

## 5. Verification skill input

For a project-local `verify-*` skill that drives the real `bench` CLI as a user or an agent following `.agents/skills/homebrew-bench/` would.

**Surfaces that matter most:**
1. `bench batch <monster file|fixture slug>`: the homebrew monster report.
2. `bench batch --test-spell <id> [--spell <file>]`: spell lift with placement against the spell baseline.
3. Live mode: `bench start ...`, `bench action`, `bench move`, `bench respond`, `bench end-turn`, `bench undo`, `bench log`, `bench replay`, `bench zone enter|leave`.
4. `bench schema validate <file> [--spell <file>]`.
5. `bench baseline check [--spells]`.
6. `bench fixture list|show`, `bench party show --level <n>`.

**Cheapest build and launch:**
- Use `target/release/bench` only. Debug is ~5x slower, and `cargo run` is debug.
- Rebuild when stale: `flock target/.audit-heavy.lock nice -n 19 cargo build --release` (32.8 s incremental here).
- Set `BENCH_HOME=$(mktemp -d)` and run from a temp working directory. cli.rs does the same (cli.rs:15), and it keeps `~/.bench` and the repo clean.

**Read-only doctor:**
1. `bench --version` equals `[workspace.package] version` in Cargo.toml.
2. The binary's mtime is newer than every file under `bench/src`, `bench-core/src`, `bench-core/build.rs` and `data/`. Otherwise it is stale, and the embedded tables may be old too.
3. `bench baseline check --spells` reports `data.current`, `data.spell_panel.current` and `data.spell_baseline.current`, printing `reasons` for each. On main today: curve and panel current, spell baseline stale ("engine 0.1.86 vs 0.1.85", "effects file changed").
4. Data present: `data/baseline/{curve.json,spell-panel.json,spell-lift.json}`, `data/spells/effects.json`, 341 files in `data/fixtures/`, 80 in `data/party/standard/`.
5. `bench fixture list` shows 341.
6. With A1: the stale-row count per set.

**Journeys** (run each in a temp dir with `BENCH_HOME` set; confirm exact flags with `bench <cmd> --help` before scripting):
1. **Monster report.**
   - Run `bench schema validate ogre-variant.json`, then `bench batch ogre-variant.json --levels 1-20 --fights 100 --seed 42 --out ./r1`.
   - Evidence: the stdout JSON envelope has `status: ok`; `./r1/report.html` and `./r1/logs/` exist; the comparison has an empty stale list and an effective CR.
   - Single-threaded today: 2,000 fights take about 5-30 s depending on the monster.
   - Replay a sample fight with `bench batch ogre-variant.json --seed 42 --fight <index>`. Its log must match the sample log file.
2. **Determinism.**
   - Run the same batch twice with `--seed 42 --fights 20 --levels 5`. The two JSON outputs must be identical, apart from timestamps if any.
   - Run `bench baseline generate --fights 1 --threads 4 --out ./c.json` (~5 s). Its rows must be byte-identical to a `--threads 1` run (M14).
   - This backs up batch.rs:1875 and cli.rs:384.
3. **Spell lift.**
   - Run `bench batch --test-spell bless --threads 4 --fights 20 --out ./s1`. At 20 fights, bless takes about 15-20 s on 4 threads (est. from M8/M9).
   - Evidence: rows with lift, interval and placement; a "Thin data" warning below 100 fights; a "Stale spell baseline" warning while main is red.
   - Replay: `bench batch --test-spell bless --row <level> --member <fixture>:single --fight <i>`.
   - This replaces cli.rs:646's double run.
4. **Live encounter.**
   - Run `bench start <pc files or party slugs> monsters=<fixture>@far --seed 7`, then `bench action <actor> <action> --target <id>`, `bench end-turn`, `bench log`, `bench undo`, `bench replay`.
   - Evidence: each response carries the digest, `undo` restores the previous digest, and `replay` reproduces the state hash.
   - This backs up the live save-replay tests that are fragile on minor versions (live.rs:3019-3781).
5. **Baseline doctor and incremental regen (after A1/A6).**
   - Run `bench baseline check --spells`, then `bench baseline generate --spells --spell holy-aura --threads 4 --out ./lift.json`.
   - Evidence: only holy-aura rows run (progress shows N reused and M run); `check` then reports current, or names exactly the stale rows.
   - Today's form: confirm that `check --spells` lists the two stale reasons and that the two calibration and CLI tests fail for the same reason.

**Which tests these replace or back up:** journey 2 backs up batch.rs:1875 and cli.rs:384; journey 3 replaces cli.rs:646 and backs up spell_lift.rs:956/994; journey 4 backs up live.rs:3019-3781; journey 5 replaces calibration.rs:40/52/100 and cli.rs:712/726 once A1/A5 exist.

**Gotchas:**
- Debug versus release: ~5x.
- `baseline generate` and `panel` default to every core (main.rs:1175). Always pass `--threads 4` or fewer.
- A monster `bench batch` ignores `--threads`.
- `--spells` refuses to run when the panel is stale (spell_baseline.rs:104).
- A regenerated table only takes effect after a rebuild, because it is embedded at compile time (build.rs).
- Default report folder: `reports/<monster>-seed-<seed>/` under `~/.bench` or `./.bench`, depending on `config.toml` `output`. Always pass `--out`.
- Live mode writes encounter state under `$BENCH_HOME/encounters` (paths.rs:36), or under the workspace if `output = workspace`.
- `--seed` is refused with `--test-spell` and with `--spells` (paired seeds are fixed).
- Full regens run past 20 minutes: never run one inside the skill, use `--fights 1` or subsets.
- The harness kills background jobs at 2 hours, and nothing checkpoints until A2.
- The progress lines on stderr (`[done/total] id`) are the only per-row timing signal; timestamp them.

## 6. Assumptions and open questions

Assumptions:
- "6 hours of regen compute" means total CPU time. It matches about two full release regens (M3/M7/M8 extrapolation: ~3.1 CPU-hours each) or one debug regen. I did not see the original run logs.
- Panel group-job count at 100 fights is estimated (at 1 fight, every won single counted as "too easy": 2,603 group jobs).
- The pprof shares are relative. 82-84% of expected samples were dropped (libc/libgcc blocklisted, so malloc, free and memcpy time is missing). The tactics dominance in long fights is robust (91%), but the exact split inside tactics is not.
- The spell-closure count (M6) uses a regex for `spell_id` in fixture and party JSON. Spells reachable only through summon templates or other wording may be missed.
- I did not read the spell-testing map, per the brief.

Questions for the user:
1. Where should the row cache live? Committed row files in `data/baseline/` (reviewable, CI-checkable, assembled into the embedded tables; recommended), or a local cache outside git?
2. Who bumps the rules epoch (A5), and is "canary fails -> bump epoch or regen the named rows" acceptable as the rule?
3. Should a stamp-only change stop touching `data/baseline/` entirely (recommended)?
4. Is changing curve fight counts (A10, curve part) on the table at all? It moves numbers and needs an ADR 0011 amendment.
5. Install `perf` or `samply` for a real profile before A9? This is a system change, so it needs approval.
6. Should `bench batch <monster>` honor `--threads`, with default 4? It is user-facing and moves no numbers.
## 7. Measurement log and evidence notes

$S = /tmp/claude-1000/-home-aten-projects-homebrew-bench/ce6c20bb-d2f3-424c-9048-885db3416da6/scratchpad/runs (scratch outputs; may be cleared). Probe source: $S/../probe/src/main.rs.
### Raw measurements
Machine: 16 logical cores, shared; every heavy run under `flock target/.audit-heavy.lock nice -n 19`; release binary target/release/bench 0.1.86 rebuilt 05:09 (cargo build --release: 32.8 s, incremental on top of an earlier build). No perf/valgrind/gdb on the box: timings are wall clock from bash EPOCHREALTIME stamped on each `[done/total] id` progress line ($S/stamp.sh).
- M1 `bench --version`: 3.1 ms. `bench baseline check`: 58 ms. `bench baseline check --spells`: 64 ms. `bench fixture list`: 10 ms. -> process start, JSON parse of the 1.7 MB curve and fingerprint hashing are negligible.
- M2 `bench baseline check --spells` result on main: curve current; panel current; spell_baseline NOT current: reasons "the engine is 0.1.86 and the spell baseline used 0.1.85", "the spell effects file changed".
- M3 `bench baseline generate --out $S/curve-f1-t1.json --fights 1 --threads 1` (341 fixtures x 20 levels x 1 fight = 6,820 fights): wall 19.19 s; sum of per-fixture times 18.17 s; mean 2.66 ms per fight. Per fixture (20 fights): median 41.8 ms, p90 98.4 ms, max 183 ms (ancient-blue-dragon); next kraken 177, aboleth 156, storm-giant 141, ancient-brass-dragon 141, ancient-black-dragon 140, horned-devil 138, adult-brass-dragon 134, adult-black-dragon 133, pit-fiend 130, efreeti 125, planetar 124 ms. Top 10% of fixtures = 23% of time (no extreme tail).
  - ESTIMATE full curve at 100 fights: 1,817 CPU-s = 30 CPU-min; ~7.6 min wall at 4 threads, ~2-4 min at 16 if it scales. Heaviest single fixture row ~18 s at 100 fights.
- Git history: 91 commits touched data/baseline/; 14 say "regenerate", 5 are stamp-only ("bump ... stamps", "refresh ... fingerprint"): d823112, 219fd41, 285eb14, d488468, 26eb21e. Four full regens in two days: cd7dd46 (policy v15/0.1.81), 42bf4ba (v16/0.1.83), 93e0e77 (v17/0.1.84), 7b0bfff (v18/0.1.85).
- M4 (data analysis, no simulation) committed spell-lift.json: 453 rows = 302 measured + 88 never_cast + 63 not_measured. The 390 rows that fight use only 13 distinct controls (party_level, control_spell_level): (1,0)x11, (1,1)x23, (3,2)x29, (5,0)x11, (5,3)x33, (7,4)x36, (9,5)x39, (11,0)x11, (11,6)x47, (13,7)x47, (15,8)x47, (17,0)x11, (17,9)x45. Each row re-runs its control over its 6 panel members (3 single + 3 group of 4 copies) x 100 fights: 390 x 600 = 234,000 control fights where 13 x 600 = 7,800 suffice -> 226,200 redundant fights, ~48% of all spell-table fights. The 9 non-cantrip headline controls are also the panel's own control measurements (same member seeds, same control party), which the panel already ran but stores only as aggregates.
- M5 (data analysis) committed curve.json: 6,820 fixture cells; 5,468 (80%) are 100/100 wins with 0 deaths, 462 (7%) are 0 wins, 890 (13%) contested. By fight-rounds (rounds_median x fights, a cost proxy): unanimous-win 54%, unanimous-loss 12%, contested 34%. Near-decided (>=97 wins and <=1 death, or <=3 wins): 89% of cells, 71% of fight-rounds.
- M6 (data analysis) spell dependency closure: 23 of 341 fixtures reference a spell_id; the standard party casts 52 distinct spells across its levels; 58 of 116 effects entries are used by neither the party nor any fixture (holy-aura is one of them). A change to one of those 58 spells cannot move any curve row or panel cell, yet today it stales the whole panel and spell table (whole-file effects hash) and, via the engine version bump that ships with it, the whole curve.
- M7 `bench baseline panel --out $S/panel-f1-t1.json --fights 1 --threads 1`: wall 27.65 s. 3,069 single jobs: 7.46 s (2.43 ms/fight). 2,603 group jobs (4 copies; at fights=1 every won single counts as "too easy"): 19.17 s (7.37 ms/fight).
  - ESTIMATE panel at 100 fights: singles 3,069 x 100 x 2.43 ms = 746 CPU-s; groups ~2,500 x 100 x 7.37 ms = ~1,840 CPU-s; total ~2,590 CPU-s = ~43 CPU-min (group count at 100 fights is an estimate).
- M8 `bench baseline generate --spells --out $S/spells-f1-t1.json --fights 1 --threads 1` (embedded panel, 116 spells, 453 rows): wall 67.71 s; per spell median 0.30 s; top: bane 3.46 s, spiritual-weapon 1.49, bless 1.41, mass-healing-word 1.39, healing-word 1.39, inflict-wounds 1.39, cure-wounds 1.38, acid-arrow 1.37, hideous-laughter 1.36, spirit-guardians 1.34 s.
- M9 `bench batch --test-spell bane --threads 1 --fights N`: N=1 3.46 s, N=5 17.81 s, N=20 69.01 s -> linear, ~3.45 s per unit of N, no meaningful fixed cost. Bane = 9 rows x 6 members x 2 (control+spell) = 108 fights per unit -> ~32 ms per spell-lift fight (12x a mean curve fight). ESTIMATE bane alone at 100 fights: ~345 s single-threaded (the tail of any parallel spells run, since spells are the parallel unit).
  - ESTIMATE full spell table at 100 fights: 66.7 s x 100 = 6,670 CPU-s = ~111 CPU-min.
- M10 per job (bane, fights=5, 10 fights per job): by party level, seconds: L1 0.18, L3 0.36, L5 0.63, L7 2.87, L9 1.79, L11 2.28, L13 2.78, L15 2.59, L17 4.26. Top jobs: L17 stone-golem group 1.37 s (137 ms/fight), L17 young-bronze-dragon group 1.28, L7 weretiger-hybrid group 1.14, L17 vampire-vampire group 1.12, L15 mummy-lord group 1.09, L7 wereboar-hybrid group 0.93, L13 stone-giant group 0.87, L11 earth-elemental group 0.87 s. Panel members are by design the contested (40-80% win) fights, and the group shape fields 4 monsters + 4 PCs, so these are the longest fights in the system.
- SUMMARY (estimates from M3, M7, M8): one full regen in release = curve ~30 + panel ~43 + spells ~111 = ~184 CPU-min (~3.1 CPU-hours): spells 60%, panel 23%, curve 16%. At --threads 4 (the AGENTS.md cap) that is ~46 min wall if perfectly parallel; two full regens ~= the reported ~6 hours of compute; a debug (`cargo run`) regen is ~5x (about 15 CPU-hours).
- M11 probe (scratch crate linking bench-core 0.1.86 by path, release + line tables, CARGO_TARGET_DIR=target/audit-arch, counting global allocator; source at $S/probe/src/main.rs): LOAD batch::standard_party 9.5 ms; embedded_fixtures (341 parses) 14.1 ms; fingerprints_for first call 47.1 ms (fixture-set hash), cached 3.4 ms.
- M12 probe scenarios (per fight; live::start timed alone over 100 calls; components over 300 calls on a started state):
  | scenario | fight | rounds | allocs/fight | MB alloc/fight | live::start | start allocs | state JSON | clone | bare() | game_hash | digest | setup share |
  | curve L5 ogre x1 vs standard | 1,797 us | 1.9 | 15,309 | 1.8 | 1,099 us | 11,673 | 34 KB | 47 us | 50 us | 259 us | 26 us | 61% |
  | curve L17 ancient-blue-dragon x1 | 14,884 us | 9.0 | 105,272 | 8.2 | 1,651 us | 18,800 | 59 KB | 75 us | 79 us | 405 us | 26 us | 11% |
  | curve L1 goblin-warrior x1 | 1,021 us | 1.1 | 9,904 | 1.2 | 871 us | 9,231 | 29 KB | 37 us | 40 us | 213 us | 26 us | 85% |
  | panel L17 stone-golem x4 vs control | 34,086 us | 8.8 | 166,775 | 15.1 | 1,800 us | 20,929 | 59 KB | 76 us | 80 us | 413 us | 45 us | 5% |
  | panel L17 ancient-black-dragon x1 vs control | 17,217 us | 8.7 | 117,472 | 8.6 | 1,658 us | 18,724 | 59 KB | 81 us | 79 us | 406 us | 26 us | 10% |
  live::start pays game_hash + update_tamper_hash (two full serde_json serializations + SHA, ~2 x 210-410 us), bare() (~40-80 us) and digest (~26-45 us) per batch fight, then batch throws the results away. Most curve cells are 1-2 round wins (M5), so setup is most of a curve fight.
- M13 probe CPU profiles (pprof 0.15, 997 Hz; libc/libgcc/pthread/vdso blocklisted, so 82-84% of expected samples were dropped (time in malloc/free/memcpy or failed unwinds); shares below are of the samples kept and are relative indicators only):
  - spell workload (spell_lift::run bane, fights 3, threads 1, 10.9 s): tactics 90.9%; tactics ranked_opponents_keeping -> bearer_value -> rider_value 66-76% inclusive; rounds_left 16%; self: effect_value 5.1%, string eq 4.7%, SipHash (std HashMap) ~5.5%, integer parsing from_ascii_bytes_radix 2.3% + dice_average 2.1% (dice strings re-parsed in the hot loop), threat_unnested 1.8%; serde_json 2.5%; counting-allocator atomics 6.7% (probe overhead, shows allocation rate).
  - curve workload (baseline::generate 341 fixtures, fights 1, threads 1, 18.2 s): tactics 43.5%; serde_json 32.8% (EncounterState -> serde_json::Value serialize 12.9% inclusive, map insert 3.0% self, escaped string formatting 2.0%) = live-mode hashing in setup; sha2 2.4%; tactics ranked_opponents_keeping 24%, action_value 14%, multiattack option scoring 13%.
- M14 thread scaling, real CLI, `bench baseline generate --fights 1`: threads 1 19.19 s, threads 2 9.13 s (2.1x), threads 4 4.68 s (4.1x) -> linear to 4; output rows byte-identical across thread counts. (The probe's own scaling run, 86 fixtures x 20 x 4 fights: 17.26/10.32/6.24 s for 1/2/4 threads, is distorted by the probe's shared atomic allocation counters; ignore it.)
- M15 incremental-regen safety: probe generated only {ogre, kraken} at fights 1 with the default base seed; both rows are identical (serde JSON equality) to the same rows from the full 341-fixture run (M3). Per-fixture seeds (baseline.rs:375) make rows independent: a per-row regen cannot move numbers.

## Appendix: code and seam evidence

### ADR facts
- ADR 0011: curve goes stale when fixtures, party tables, tactics policy or engine change; committed table under data/baseline/ "regenerated deliberately, with input fingerprints recorded"; stale report says so.
- ADR 0013: all four datasets (fixtures, spells, party, baseline) embedded in the `bench` binary at compile time.
- ADR 0020: spell lift. "Each panel member fights 100 times in every row" (spell-testing ticket 013), paired seeds (ADR 0007). Interval = mean +/- 1.96 SE of paired differences. Spell baseline records effects-file hash, panel fingerprint, fight count, and the curve's four fingerprints (fixture set, party, policy, engine); `SpellBaseline::stale_reasons`. Generation refuses a stale panel.

### Pipeline facts (code read)
- ENGINE_VERSION = env!("CARGO_PKG_VERSION") (bench-core/src/lib.rs:38) = workspace version 0.1.86. Every version bump stales curve + panel + spell table. Recent commit d823112 "bump curve and panel stamps" = hand-edited stamps (stamp-only change).
- Curve fingerprint (baseline.rs:35-42, 155-164): ONE `Fingerprints {fixture_set (hash of ALL 341 fixtures), party (hash of whole 80-block party table), policy_id, policy_version, policy (constants hash), engine_version}` for the whole file. No per-row fingerprint. Curve fingerprint does NOT include the spell effects file, although fixtures and the party caster cast spells (only `missing_spells` per row). So an effects change that moves curve rows is only caught by an engine version bump.
- stale_reasons (baseline.rs:205-225) shared by curve, panel, spell table: whole-set comparison only.
- Curve generation (baseline.rs:400-513): unit of work = one fixture x levels 1..20 x 100 fights (`batch::DEFAULT_FIGHTS` = 100, batch.rs:30; max_rounds 20). Seed per fixture = sha256("{base}:{id}") (baseline.rs:375) and per fight derive_fight_seed(master, index) with index = (level-1)*fights+i (batch.rs:763) -> every row and cell is independently reproducible: incremental regen of one fixture gives bit-identical numbers to a full run. run_parallel (baseline.rs:442-485): std::thread::scope, atomic work index, 256 MiB stacks, results held in memory, sorted, written once at the end by the CLI -> no checkpoint/resume; a kill loses all rows.
- CLI (bench/src/main.rs:1172-1298): `baseline generate` [--spells] [--fights] [--seed] [--threads, default = ALL cores via available_parallelism], `baseline panel`, `baseline check|status [--spells]`. No subset flag for curve (no --fixture), panel (no --level/--fixture) or spells: spell_baseline::GenerateSpec has `only: Vec<String>` (spell_baseline.rs:96-97,111-116) but the CLI hard-codes `only: vec![]` (main.rs:1260), and `only` output would REPLACE the whole table, not merge.
- Spell table generation (spell_baseline.rs:103-151): parallel over 116 spells, each calls spell_lift::run with threads 1. spell_lift::run (spell_lift.rs:567-602) runs, per row and per panel member and shape, BOTH member_fights(control) and member_fights(spell). The control depends only on (party level, control_spell_level, member, shape, seed, fights), never on the tested spell -> recomputed identically for every spell sharing a row. Also a logged replay_fight per measured row for a sample whose log the table generator throws away (spell_lift.rs:612-627; spell_baseline.rs:137 keeps rows only).
- Per fight (batch.rs:832-918): clones monster + 4 PC stat blocks into entrants, calls live::start (live.rs:321-493) which does check_live_casts/unknown_casts per entrant, builds snapshots, formats START log lines, rolls initiative, then `state.initial_snapshot = Some(Box::new(state.bare()))` (a full EncounterState clone) and write_entry (live.rs:654-686): game_hash() (full serde_json::to_value of state + hash), update_tamper_hash() (another full serialization + hash) and digest::digest(state) (JSON digest). Batch then throws away log and initial_snapshot (batch.rs:864-865). All of it is live-mode bookkeeping paid once per batch fight.
- Batch turn loop uses engine::step_events directly (engine.rs:255), no per-step hashing. Per-step `log.line(format!(...plan.log_line()))` strings are built even when the log is disabled (batch.rs:970,983,995). engine end_turn_events/legendary_window clone the whole state (engine.rs:2638,2751) only when legendary uses are passed (live path); OA usage check clones whole state (engine.rs:2270).
- Embedded data: bench-core/build.rs emits rerun-if-changed on data/{fixtures,spells,party,baseline} and include_str!s every JSON into bench-core. Any regen write to data/baseline/*.json (or edit to effects.json) recompiles all of bench-core (40k lines) and relinks every test binary; the regenerated table is only visible to `check` and tests after that rebuild.

### Seam survey (subagent, read-only; file:line under bench-core/src)
- Cycles: encounter -> reaction -> tactics -> engine (engine.rs:2477-2479 calls the reaction decider; encounter.rs:520 holds Reactions with ReactionDecider::Policy(PolicyConstants); reaction.rs:88,101 call tactics::decide_reaction). engine <-> pre_cast (engine.rs:158,274; pre_cast -> tactics pre_cast.rs:180). engine <-> cast_card (engine.rs:1974 TargetCount; cast_card.rs:24). Rules-internal: engine<->spell (spell.rs:363), spell<->stat_block, effect<->stat_block, encounter<->spell (spell.rs:401). batch <-> baseline (batch.rs:602-606,1525; baseline.rs:388,420,425). spell_lift <-> spell_report, spell_lift <-> spell_baseline. No engine<->live cycle in prod.
- pub(crate) crossings: tactics->engine 16 items (~29 sites: aura_reading, escape_modifier, escape_dc, reaction_refusal, per_day_group_left, opportunity_eligible, opportunity_attack_candidates, Within, disposition_with, automatic_save_failure, save_disposition, mean_attack_bonus, mean_save_bonus, walk_speed, can_act, STOPS_ACTING; tactics.rs:15,336,968,2007-2072,2192-2208); tactics->encounter add_snapshot/new_combatant (tactics.rs:866-868); pre_cast->engine 3 (pre_cast.rs:44,91,144); spell_lift->batch 4; spell_panel->baseline 4; live->engine 2 (live.rs:745,786,1326); live->encounter 2 (live.rs:355,382). Nine 3-line pub(crate) wrappers exist only to export engine internals (engine.rs:3612-4175); engine.rs:1415-1422 forwards to zone.
- Deletion test: reaction.rs (135 lines, 8 pub types) fails: types belong to engine, decider forwards to tactics; deleting it removes the rules->policy cycle. spell_baseline.rs fails: no private fns, generate = loop over spell_lift::run. digest.rs partly shallow (live::digest_of -> digest/public_digest -> build).
- batch -> live::start (batch.rs:841) then undoes live bookkeeping (batch.rs:863-866): live::start also does a trial state.clone + full state serialization in engine::step (live.rs:891, engine.rs:4176), bare() snapshot (live.rs:489), two SHA hashes + digest (live.rs:661-682). EncounterState carries batch-only side channels player_dice.picks, retarget_downed (encounter.rs:542-544, batch.rs:1062). Comment live.rs:246 says batch leaves reaction_windows off; batch.rs:850 sets true (stale doc).
- tactics lookahead clones in prod: tactics.rs:338 choose_escape (per escapable condition), tactics.rs:865 summon_round_damage (per Summon option per choose call; ~2-4 per summoner turn), tactics.rs:1108 commanded_damage_of (per held summon, from command_plan tactics.rs:1132 at least twice per turn, and dismissal_cost tactics.rs:1044). Nested, nothing cached. Tactics never calls step/apply; 55 engine:: read calls.
- batch.rs regions: types 1-347; assumptions+findings 348-560; run/replay/invocation 561-831 (run calls render_html at 665); fight loop 832-1166 + Log 1167-1354; aggregation+party loading 1355-1512; HTML 1513-1733; SRD tables 1734-1787; tests 1800-3202. live.rs: types 28-287; start 321-493; execute/undo/replay/fold 496-688; apply 689-853; prompts/reactions 854-1066; log lines 1067-1150; add/remove combatants 1151-1390; tests 1391-3796. File IO in store.rs and main.rs:831-896.
- Tests ~19,750 lines (half the crate): engine.rs 5,780 lines/301 tests (4199-9978); engine/tests 2,796/159; tactics 3,427/183 (3077-6503); live 2,406/100; batch 1,403/64; spell 1,142/58. Past-interface tests: engine tests call 29 private fns ~150 times (index_of 31, move_combatant 25, resolve_effect 17); tactics tests build private Ctx (tactics.rs:3477) and call 21 private methods; batch tests build Log::new 12x and call take_turn/execute/decided; live tests call apply/fold/event_line; spell_lift tests call member_fights/measured_row.
- Split blockers to move first: (1) reaction decider -> trait/callback owned by rules; (2) split pre_cast: declaration/at_start/declared/ready/carried/lasts -> rules, cast/targets -> policy; (3) move TargetCount, rules_out, check_action_targets (cast_card.rs:15-123,277-300) into rules; (4) pull encounter setup out of live::start into rules; (5) rules takes summon, reaction, log, ENGINE_VERSION; (6) move cross-crate tests (engine.rs:6902,8776; engine/tests/summon.rs:185; zones.rs:691-897 use tactics; pre_cast.rs:233-456 uses batch+live). spell.rs:449 reads embedded data -> data change rebuilds rules.

### Test survey (subagent, read-only)
- 1,083 tests. Stamp-fragile: calibration.rs:40 (curve stamps + fights_per_cell==100), :52 (panel inputs/effects/selection), :100 (spell table, FAILING), :218 (comparison.stale empty), cli.rs:712 (curve reasons empty), cli.rs:726 (FAILING; committed == computed_now). Indirect: spell_baseline::generate refuses a stale panel first (spell_baseline.rs:104) so calibration.rs:124 and spell_baseline.rs:208,223,234,260 fail whenever spell-panel.json lags (260 expects a "nonesuch" error but stale check fires first). Version literals: tactics.rs:4377 asserts POLICY_VERSION == 18 (name says 17); batch.rs:1898 needs log text "tactics v18 (". 12 tests load bench-core/tests/data with VersionCheck::Require (store.rs:151): live.rs:3019,3042,3056,3073,3173,3179,3188,3517,3707,3755,3781; engine.rs:8156 -> fail on a minor version bump.
- Golden numbers (strict ~11): batch.rs:2688 (16 ogre fights string), calibration.rs:148 (ogre 20 cells vs committed), :76 (hezrou panel member), :124 (Sleep row), live replays 3019,3056,3073,3517,3707,3755,3781. Softer ~20 more: batch.rs:1849,1909,1964,1994,3186; cal:179; cli:119 (seed 11 puts goblin first); cli:666; spell_lift:932; spell_baseline:223; mzr:86,109; tactics policy-value strings 3805,3824,3842,3867,4274,4357.
- Heavy (debug build, 4 test threads): cal:148 2,000 fights; cal:124 1,200; cli:646 576 (Shatter, run twice, debug binary); spell_baseline:223 504; spell_lift:956 384; cal:179 270; spell_baseline:208 240; cal:76 100; spell_panel:483 60-120; spell_lift:994 96; batch:2344 60. Whole-dataset no-fight: cal:40, cal:100, cal:199 (341 fixtures + 22 fights), batch:2137, tactics:6069, fixtures.rs:7,124, stat_block:901, baseline:683.
- CLI: 40 tests, Command::new(env!("CARGO_BIN_EXE_bench")) (cli.rs:27,274), ~230 binary runs; Bench::new (cli.rs:15) temp BENCH_HOME + workdir, cleaned on drop; nothing written to repo. Duplicates: cli:384~batch:1875; cli:712~cal:40+218; cli:726~cal:100; cli:646~spell_lift:956+994; cli:408~batch:2051; cli:971~batch:2075; cli:769~stat_block:613; cli:746~stat_block:754; cli:950~live:1519; cli:283~engine:6348; cli:686~embedded:65.
- No shared test-support module. Duplicated helpers: fixture(id) batch:1804, spell_panel:478, cal:10, mzr:22 (+ disk loaders live:1397, cli:65, fixtures.rs:26,71,167,212); 14-field BatchSpec literal batch:1808, cal:18, mzr:51, spell_panel:515; LiftSpec spell_lift:876, spell_baseline:239, spell_report:723; committed panel loaded inline ~13x; homebrew() 4x; duel 3x; arena 4x, hp 5x, held 4x in engine/tests.
- Untested: reaction, override_path, config, paths, error, main. Missing: self-contained "row alone == row in full run" check; thread-count invariance; resume/checkpoint (none exists; write_reference writes once at end, main.rs:1164); subset+merge (CLI only: vec![] main.rs:1260); passing-path tests for `baseline generate`, `--spells`, `baseline panel`; cli.rs:740 name promises a missing-panel check it never makes (main.rs:1251 untested); no test that editing one fixture/spell moves the right stamp.

