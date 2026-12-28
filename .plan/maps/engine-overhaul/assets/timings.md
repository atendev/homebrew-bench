# Timings

Debug test binaries, 4 test threads, built first with `cargo test --no-run`, machine load 5 to 8 from other jobs.

## 006 Shrink the slow simulation tests

| Run | Command | Before | After |
|---|---|---|---|
| bench-core lib tests | `nice -n 19 cargo test -p bench-core --lib` | 122.7 s (1,005 tests), 95 s in the audit | 13.5 to 18.0 s (1,004 tests); final run 15.2 s |
| bench cli tests | `nice -n 19 cargo test -p bench --test cli` | 61.0 s (1 known red) | 3.6 to 5.4 s (1 known red); final run 3.6 s |
| Full run | `nice -n 19 cargo test --no-fail-fast` | about 178 s (SKILL.md figure) | about 65 s of test time (cli 3.6, lib 15.2, calibration 41.1, rest under 5); 88 s wall with an incremental build |

Fights in the rewritten tests, counting a control fight and a spell fight for each panel member as two (a panel level has 3 single and 3 group members): zone credit 2; whole spell-lift run 12 plus one replay; merged spell baseline 16 (a generate run and a direct run, each on a panel cut to 4 members); burst warning 20 (two runs of 5 members); cli 12 plus one replay. Only the two known reds fail: `baseline_check_with_spells_compares_the_embedded_spell_table`, `committed_spell_baseline_is_current_and_covers_every_srd_spell_row`.

## 024 Dev and test build profiles

cargo 1.100.1 (2026-11-05), release-style builds with the `bench` bin. The machine was shared with two other build children, so each cell carries the 1-minute load average (`uptime`) at the start of the run. Runs at load above 10 were repeated once (the `repeat` rows), except the `opt-level = 2` row, which was rejected on its edit build alone: 26.1 s at load 8.9 against 5 to 6 s, so a repeat could not change the call. Each setting was built in its own `target/m-<name>/` folder with `--config` overrides, in the order below.

- Test build = `nice -n 19 cargo test -p bench-core --lib --no-run`. Test run = `nice -n 19 cargo test -p bench-core --lib` after that build (1,004 tests, 4 threads).
- Edit build = append `#[allow(dead_code)] fn timing_probe_N() -> u32 { N }` to `bench-core/src/engine.rs`, then rebuild. Restore build = revert that edit and rebuild.
- Fast and release builds = `cargo build --profile fast -p bench` and `cargo build --release -p bench`, same edit.
- Every command ran under `flock target/.heavy-job.lock`.

### Test builds (dev profile), seconds

| Setting | Clean build | Edit builds | Restore build | Test run | `target/m-*` size |
|---|---|---|---|---|---|
| Old: `incremental = false`, full debuginfo | 27.6 (load 3.4) | 38.9 (3.7), 23.6 (7.9), 20.8 (9.1); repeat 20.7 (8.9), 23.7 (7.7) | 40.4 (8.5); repeat 27.3 (7.7) | 94.3 (5.6, load spiked to 48 during the run); repeat 26.6 (8.4) | 141 MB |
| Incremental on | 72.4 (19.1); repeat 35.4 (7.5), 50.4 (5.7) | 6.3 (12.6), 5.4 (12.1), 5.1 (11.0); repeat 6.0 (7.4), 4.8 (7.5) | 5.0 (10.7); repeat 4.7 (7.2) | 19.8 (11.5); repeat 14.0 (6.9) | 316 MB |
| Incremental on + `debug = "line-tables-only"` | 55.5 (12.1); repeat 31.9 (5.9), 48.5 (6.0) | 9.3 (10.9), 6.7 (10.9), 6.6 (10.3); repeat 6.1 (6.6), 5.1 (6.5) | 8.9 (10.3); repeat 4.8 (6.3) | 23.0 (10.9); repeat 15.8 (6.0) | 258 MB |
| Incremental on + line tables + `[profile.dev.package."*"] opt-level = 2` | 182.8 (10.9) | 22.6 (18.2), 25.5 (12.1), 26.1 (8.9) | 17.9 (16.4) | 37.4 (18.9) | 260 MB |

Reading the table:
- **Incremental: edit build 22 s to 5.5 s, a 4x gain** (old edit builds 20.7 to 23.7 s at load 7 to 9, the 38.9 s first edit at load 3.7 was a cold one; incremental 4.8 to 6.3 s). The 2x gate passes, so [Incremental compile cache](../tickets/002-incremental-compile-cache.md) stands. The ticket's 20.6 s to 5.6 s expectation holds on cargo 1.100.1.
- **Test run**: 14.0 s with incremental against 26.6 s without. The two runs sat at different load (6.9 against 8.4), so read it as no regression, not a gain.
- **`line-tables-only` kept.** The clean build is 3 to 10% faster (31.9 against 35.4 s, 48.5 against 50.4 s, back-to-back at load 5.7 to 6.0), edit builds and test runs match within noise (5.1 to 6.7 against 4.8 to 6.3 s), and `target/` is 18% smaller (258 against 316 MB). Backtraces keep file and line.
- **Dependencies at `opt-level = 2` rejected.** The edit build is 4 to 5x slower (22.6 to 26.1 s against 5 to 6 s), the clean build is 3x slower, and its test run (37.4 s at load 18.9, not comparable with the 14 to 23 s runs at load 6 to 11) gives no sign of a gain.

### Release-style builds, seconds

| Profile | Clean build | Edit builds | `target/m-*` size |
|---|---|---|---|
| `fast` (`inherits = "release"`, `incremental = true`) | 87.3 (16.5); as landed 53.9 (7.6) | 6.0 (9.7), 4.5 (10.0), 4.4 (10.9); repeat 4.2 (7.1), 4.7 (6.7) | 111 MB |
| `release` | 106.1 (10.5); as landed 89.8 (8.0) | 86.0 (10.0), 75.2 (6.0), 65.4 (11.7); repeat 82.4 (6.5), 55.7 (7.9) | 100 MB |

Edit build of the optimized CLI: 55.7 to 86.0 s on `release` against 4.2 to 6.0 s on `fast`, 12x or more. The audit measured 32.7 s for the release edit on a quiet machine, so the ratio against a quiet release build is nearer 7x; the absolute `fast` figure matches the audit's 3.8 to 4 s.

### As landed (Cargo.toml edited, no `--config`)

| Run | Seconds (load) |
|---|---|
| Test build, clean | 30.6 (7.5) |
| Test build after an engine edit | 10.5 (6.3, first edit after the clean build), 6.9 (7.1) |
| Restore build | 5.2 (7.5) |
| Test run, 1,004 tests | 14.6 (7.6) |
| `fast` clean build | 53.9 (7.6) |
| `release` clean build | 89.8 (8.0) |
| Folder sizes after those builds (`du -sh`) | debug 258 MB, fast 221 MB, release 100 MB |

### `fast` and `release` give byte-identical curve rows

`bench baseline generate --out <scratch>/curve-<profile>.json --fights 1 --threads 4`, one run with each binary (built from the same clean commit), seed default. Both files are 1,664,300 bytes with sha256 `53731e9ecd8a288da62a95808311c18a02328cb631fdd6e5432efff9b873560e`, and `cmp` reports them identical. The `fast` run took 9 s (load 6.7) and the `release` run took 5 s (load 7.6). `data/baseline/` stayed clean.

### `scripts/clean-target.sh`

- Dry run on the main checkout (`/home/aten/projects/homebrew-bench`, read-only): `debug` 5.5 GB, **over the 4 GB cap**, planned deletions `debug/build` (5.5 GB) and `debug/incremental` (8.5 KB); `release` 132 MB, within the cap. Idle worktrees were all under 3 days or had no `target/`.
- Lock guard checked: with `flock target/debug/.cargo-lock` held, `--yes` printed `SKIPPED: build in progress` and deleted nothing.
- First `--yes` run, on this worktree only (the other children were building, so no other checkout was touched), forced with `--cap-gb 0` because no profile folder was near 4 GB. Sizes are the script's first version (apparent bytes); the script now reports disk usage like `du -sh`, shown in the second column set.

| Profile folder | Before (script, bytes) | After (script, bytes) | Before (`du -sh`) | After (`du -sh`) |
|---|---|---|---|---|
| `debug` | 594 MB | 0 B | 258 MB | 19 KB |
| `fast` | 470 MB | 17 MB | 221 MB | 5.9 MB |
| `release` | 233 MB | 17 MB | 100 MB | 6.0 MB |

  The binaries at the top of `fast` and `release` stayed. Freed 1.3 GB (apparent). The size after a day of use is still open for the master to add at the next batch merge.

## Batch fight setup without live bookkeeping

`batch::fight` calls `encounter::build` instead of `live::start`, so a batch fight no longer pays for two state serializations with hashes, the replay-snapshot clone, the digest and the start log lines.

`bench baseline generate --fights 1 --threads 1 --out <scratch> --discard-journal`, release binaries built from 8f2df56 (before) and from the change (after), same machine, two sibling children building at the same time (load 10 to 16), so wall time is noisy and user CPU time is the figure to read. Three alternating runs each:

| Binary | Run 1 | Run 2 | Run 3 |
|---|---|---|---|
| before, real / user | 30.9 s / 21.5 s | 24.3 s / 19.3 s | 67.8 s / 27.8 s |
| after, real / user | 22.0 s / 15.0 s | 21.9 s / 14.8 s | 16.3 s / 13.2 s |

Best of three, user CPU: 19.3 s before and 13.2 s after, 32% less. Median, user CPU: 21.5 s before and 14.8 s after, 31% less. A first unloaded pass after the change took 18.4 s real, against 19.2 s at the audit. Equality pass at `--fights 1`, curve (`--threads 1` and `--threads 4`), panel and spells: `cmp` reports every file identical between the two binaries.

## Ticket 008: run each control once per generator run

`bench baseline generate --spells --fights 1 --threads 1 --out <scratch>`, release binaries built from 8f2df56 (before) and from this branch (after), seed default, run under `flock target/.heavy-job.lock` while two sibling children built (load average about 9). Wall time is inflated by lock waits, so user CPU time is the figure to read.

| Run | Wall | User CPU |
|---|---|---|
| Before | 1m19.7s | 1m11.7s |
| After | 0m57.2s | 0m43.3s |

User CPU fell by 40% (expected about 45%; the audit's quiet-machine figure for before was 67.7 s). An earlier pair, run on a busier machine, gave 2m13.6s before and 0m53.6s after wall. Both spell-lift.json files are byte-identical in both pairs, and `bench batch --test-spell bane --fights 2 --threads 2` gives identical stdout.

## Ticket 084: baseline check on the fast build

`bench baseline check`, `target/fast/bench` built from 0032b2f, best of five wall: 146 ms (runs 146 to 183 ms; another child was building, load about 6; startup alone, `--version`, is 2 ms). No before/after pair: the ticket was closed with no code change. `check` is an alias of `status` and reads all 6,820 rows by design; the subset path (`compare`) already hashes only the asked levels.

## Ticket 015: bench baseline verify, one row at its stored 100 fights

`bench baseline verify --rows "<row>" --threads 1`, `target/fast/bench` built from this branch, committed tables from `data/baseline`, run once each under `flock target/.heavy-job.lock`, wall time including process start and table load. Every row reproduced. Each row is stored at 100 fights: a curve cell fights 100 times, a panel member 100 times, and a lift row 100 times per panel member, which is 1,200 simulated fights (6 members with the spell, plus the same 6 as controls).

| Row | Wall |
|---|---|
| curve giant-venomous-snake level 4 | 0.16 s |
| panel cloaker single level 3 | 0.26 s |
| lift fireball at level 3 for party level 5 (100 per member, 1,200 simulated) | 6.5 s |
| lift fire-bolt for party level 5 (100 per member, 1,200 simulated) | 7.1 s |

A sample of two rows per table (`--sample 2 --seed 1 --threads 4`) took 31.6 s, mostly the two lift rows that fight the whole panel. A lift row fights every panel member with the spell and once more as a control, so its cost is set by the panel at its party level.

## Ticket 021: monster batch honors --threads

`bench batch ogre --fights 100 --seed 1 --threads <n> --out <dir>` (levels 1-20, 2,000 fights), `target/fast/bench` built from this branch under `nice -n 19`, wall time of the whole process, three runs each, alternating, taken after the load fell (1-minute load 1.5 to 1.9 at the runs, from `/proc/loadavg`; 4 cores allowed to this job, other children idle).

| Threads | Runs | Wall |
|---|---|---|
| 4 | 0.82 s, 0.83 s, 0.82 s | 0.82 s |
| 1 | 2.61 s, 2.62 s, 2.59 s | 2.6 s |

The audit measured 4.0 s for the single-threaded batch on an older build under load; this build runs the same batch in 2.6 s on 1 thread, and 4 threads is 3.2 times faster than 1 thread on the same build. `--threads 1` and `--threads 4` write byte-identical reports and logs (`diff -r`) and the same stdout apart from the output path.

### 032 lookahead clones

Release binary, run inside the heavy-job lock, load average about 3. Median of 3 runs, base binary at 2bde031 against the change.

| Command | Base | After |
| --- | --- | --- |
| `bench batch --test-spell pack-call --spell <homebrew summon, 2 wolves, level 3 concentration> --fights 5 --threads 1` (14 casts) | 0.696 s | 0.676 s |
| `bench batch ogre --fights 100 --levels 5 --seed 7 --threads 1` | 0.253 s | 0.256 s |

Both are inside run-to-run noise (runs spread 0.61 to 0.74 s). No SRD spell summons, so the summon timing uses a throwaway homebrew spell. The ogre fixture is the only monster fight tried, and it triggers few opportunity attacks. Equality pass (`panel`, `curve`, `--spells` at `--fights 1 --threads 4`, base against after): all three files byte-identical (`cmp`).

### 030 batch-loop waste

Curve pass, `bench baseline generate --fights 1 --threads 1 --out <scratch>`, release binary, each run inside the shared heavy-job lock, 1-minute load 1.6 to 4.2 at the start. Base binary built from the branch base, new binary from this change.

| Build | Runs | Wall |
|---|---|---|
| base | 21.8 s, 21.1 s, 20.15 s | 21.1 s (median) |
| new | 21.23 s, 21.14 s, 21.4 s | 21.2 s (median) |

No measurable change: table passes run with logging off and the curve fixtures are parsed once per member, so the removed work is small next to the fights. The gain is for runs that keep logs (`bench batch` with sample logs) and for lift jobs, which parse each panel fixture once per process now.

### 033 LTO regen profile

Release binaries built from this branch (a566047, no source change) into one `--target-dir` per profile, `nice -n 19`, build jobs 6, each build and each timed pass under `flock heavy-job.lock`. The variants came from `CARGO_PROFILE_RELEASE_*` environment variables, so `Cargo.toml` is untouched. `plain` is the committed `release` profile (cargo's default `lto = false`, 16 codegen units); `thin` sets `lto = "thin"`; `fat` sets `lto = "fat"` and `codegen-units = 1`. Passes: `bench baseline generate`, `bench baseline panel` and `bench baseline generate --spells`, each `--fights 1 --threads 4` into a fresh scratch folder. Three repeats per pass, interleaved profile by profile. 1-minute load at each pass: 1.8 to 3.7 (under the 20 limit), other children idle.

| Profile | Build | curve | panel | spells | Sum of medians |
|---|---|---|---|---|---|
| plain | 46.7 s | 5.9 s (5.9, 5.9, 5.6) | 49.5 s (52.4, 49.5, 44.9) | 18.0 s (18.0, 17.9, 18.2) | 73.4 s |
| thin | 49.0 s | 5.6 s (6.1, 5.6, 5.4) | 46.3 s (54.5, 46.3, 44.9) | 17.5 s (17.6, 17.5, 17.3) | 69.4 s (-5.4%) |
| fat, 1 codegen unit | 176.5 s | 5.2 s (5.6, 5.1, 5.2) | 45.8 s (45.8, 44.8, 47.2) | 16.6 s (16.8, 16.5, 16.6) | 67.6 s (-8.0%) |

Best of three, summed: plain 68.4 s, thin 67.6 s (-1.2%), fat 66.5 s (-2.9%). The panel pass swings 45 to 54 s between repeats of the same binary, larger than the gap between profiles. `fat` is 3.8 times slower to build and its best case is 8.0% faster, so it misses the 10% bar. `thin` at 5.4% also misses it.

Rows: for each pass, the nine output files (three profiles, three repeats) have one sha256 per pass, so every profile writes byte-identical rows (`sha256sum` then `uniq -c`: curve 9 files, hash 8e997afec841; panel 9 files, 90dcd63989d9; spells 9 files, 054bd8b01803). No `data/baseline/` file was touched.

Verdict: no `[profile.regen]`; `release` stays the regen profile.

### 031 prepared encounter template

Release binaries, base built from 66369b1 and new from this change, each run under `flock heavy-job.lock` (1-minute load 4.6 to 8.8, other children running). `--fights 1 --threads 4`, three repeats, base then new in turn.

| Pass | Base | New |
|---|---|---|
| curve (`baseline generate`) | 5.88, 5.77, 5.49 s | 6.78, 5.81, 6.07 s |
| panel (`baseline panel`) | 55.8, 48.4, 47.3 s | 54.0, 50.2, 49.0 s |
| spells (`baseline generate --spells`) | 17.1, 17.4, 17.4 s | 16.9, 17.3, 17.2 s |

No change at 1 fight per cell: each template is cloned once, so there is nothing to share. The gain shows with more fights per matchup: `bench batch ogre --levels 1-2 --fights 1000 --seed 7 --threads 1`, base 2.09, 2.03, 2.04 s, new 1.75, 1.70, 1.70 s (about 16% faster).

Equality: all nine 1-fight output files (3 passes x 3 repeats) are byte-identical to the base (`cmp`). `bench batch ogre --levels 5 --fights 20 --seed 1`: `logs/` identical (`diff -r`); `bench batch ogre --seed 1 --fight 80 --fights 20` replay identical. `bench batch --test-spell fireball --fights 5 --threads 1`: whole output folder identical.

### 019 panel cells

One panel pass to fill the cell store: `scripts/regen.sh panel` (release, `--threads 4`, 100 fights, `nice -n 19`), 3,069 single and 2,535 group fights-of-100 cells, from 08:16:06Z to 08:26:25Z. Wall 10 min 19 s, matching the ticket's 10 min estimate. After this, a fixture edit re-runs only that fixture's cells (up to 9 levels x 2 shapes) instead of the whole panel.

### 034 panel early rejection

Panel pass after the change: `scripts/regen.sh panel` (release, `--threads 4`, `nice -n 19`), all 5,604 cells rerun because the rule joined every cell fingerprint. 09:01:32Z to 09:07:05Z, wall 5 min 33 s; process CPU 19 min 37 s. Before (ticket 019 pass, same command, not under this change): wall 10 min 19 s, about 41 to 43 CPU-min. Fights run: 286,210 of 560,400 (51.1%). Load average 4.2 (other worktrees idle or light). Canary sample after: `target/fast/bench baseline verify --table panel --sample 150 --seed 11 --threads 4`, 7,890 fights, all reproduced.

### 025 drift checks to the canary

Debug test binaries built first with `cargo test --no-run`, then `nice -n 19 cargo test --no-fail-fast` (4 test threads), machine load 3 to 4 from other jobs unless noted. Before = master-branch start 8b8a614 in its own worktree and target folder; after = this branch.

| Binary | Before | After |
|---|---|---|
| calibration | 15.85 s (10 tests) | 1.7 s (7 tests, 1 ignored); slow tier alone 5.4 s |
| bench-core lib | 106.2 s (1,052 tests) | 105.1 s; 105.5 s again at load 0.3 |
| bench cli | 106.6 s (50 tests) | 101.3 s |
| rest (verify 3.7, spell_row_fingerprints 5.3, install, skill, fixtures, zone) | about 9.5 s | about 9.5 s |
| Whole `cargo test` | about 240 s of test time | about 215 s |

The ticket's 22 s target is not met, and not because of a test left in this ticket's scope: lib and cli alone take about 105 s each in this checkout (ticket 006 recorded 15.2 s and 3.6 s), the same before and after. The calibration binary fell from 15.85 s to 1.7 s, under the 3 s target.

Release binary, 4 threads, `bench baseline verify`: the three exact rows (`--rows`, 22 rows, 3,300 fights) 2.1 s; `--sample 5 --seed 1` 32.6 s (15 rows, 7,000 fights, load 4.8); `--sample 15 --seed 1` 61.3 s (45 rows, 21,000 fights, load under 1).

### 037 engine.rs inline tests into topic files

Timing: wall 8m, active 8m, user 0s, wait 0s, blocked 0s | implement 7m, audit 55s (1 round) | tools 22 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 91k | cost $0.71 sonnet-5-5 + $0.01 haiku-5-5

### 088 why cargo test lib and cli are slow

Research only, no code. Debug test profile, 4 threads, `nice -n 19`, heavy-job lock, load 3 to 4. Details in `088-per-test-times.md`.

| Run | Time |
|---|---|
| bench-core lib, 1,056 tests | 106.4 s (one test 80.7 s) |
| bench cli, 50 tests | 88.0 s (one test 88.0 s) |
| lib at 49840b2 (ticket 008 merged) | 93.3 s |
| lib / cli, `--profile fast` | 12.7 s / 42.3 s |
| lib / cli, one lib test and three cli tests skipped | 38.3 s / 19.5 s |

### 020 stored control outcomes for spell tests

`target/release/bench batch --test-spell sleep --fights 100 --threads 1`, `nice -n 19`, two runs each, byte-identical output. Stored controls: 964 ms and 958 ms. `--live-control`: 1,440 ms and 1,613 ms. About 36% less wall time, not the half the ticket guessed: the spell half and startup remain. Baseline regen of the 78 control rows (7,800 fights) ran through `scripts/regen.sh generate --spells` in the earlier thread. Full `cargo test --workspace`: bench-core lib 269 s, bench cli 86 s.

### 046 tactics value threat and reaction modules

Pure move, no numbers move. `cargo test -p bench-core --lib tactics` (183 tests): 5.5 s after build. `VB_PROFILE=release vb build`: 48 s. `bench baseline verify --sample 15` per table (curve, panel, spells), 4 threads: all 15 rows reproduced each.

### 053 batch fight loop log and assumptions

`cargo test -p bench-core --lib` (dev profile, `nice -n 19`): 1,061 tests in 48.3 s. `batch::` alone: 66 tests in 2.8 s. `--profile fast` build of `bench` after the move: 48 s (clean worktree, 53 s).

### 038 engine scaling rolls and damage modules

Pure move, no numbers move. `bench-core --lib` (dev profile, `nice -n 19`): 1,059 tests in 40.5 s; `cargo check` of lib and tests about 1 min cold. `vb build` (fast profile): 48 s. `bench baseline verify --sample 6` (18 rows over all three tables): about 30 s; `--table curve --sample 40`: about 20 s.

### 047 tactics area heal and buff modules

Pure move, no numbers move. `cargo test -p bench-core --lib` (dev profile, `nice -n 19`): 1,059 passed, 2 ignored, 40 s. `vb build` (fast): 49 s. `bench baseline verify --sample 8` per table, 4 threads: 24 rows, 10,820 fights, ok.

### 095 bench-core opt-level 2

Timing: wall 16m, active 16m, user 0s, wait 0s, blocked 0s | implement 12m, audit 3m (1 round) | tools 19 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 74k | cost $0.50 sonnet-5-5 + $0.00 haiku-5-5
Load 3 to 6 (uptime) during runs. Lib 9.4 s (was 43.0 s), cli 8.1 s, logic-edit rebuild 11 s (comment-only 5 s).

### 039 engine.rs concentration, summon, repeat-save and duration modules

Pure move, no numbers move. `cargo test -p bench-core --lib` (dev profile, `nice -n 19`): 1,059 passed, 2 ignored, 9 s. `vb build` (fast): 48 s cold. `bench baseline check --spells`: 0 stale. `bench baseline verify --sample 12`: 36 rows, ok.

### 048 tactics.rs summon, zone and plan modules

Pure move plus `strike_plan` extraction, no numbers move. `cargo test -p bench-core --lib` (dev profile, `nice -n 19`): 1,059 passed, 2 ignored, about 10 s. `vb build` (fast): 53 s. `bench baseline verify --sample 15` per table, 4 threads: 45 rows ok.

### 096 cut the two slow cli tests the guard found

Already met, no code change. `scripts/slow-tests.sh` at 10 s: none. At 4 s: one test, `a_level_selector_reruns_only_that_panel_level`, 6.39 s. Load 5.2 (uptime) with tickets 039 and 048 running.

### 022 baseline tables leave bench-core

After `touch data/baseline/curve.json` (lock held, load about 3 to 5 by `uptime`, other children building): `cargo build --release -p bench` 10.9 s, compiles only `bench`, no `Compiling bench-core`. `cargo test --no-run --workspace` 1.1 s, compiles only `bench`. Fast profile: 0.84 s. Before (ticket's figures, not re-measured): about 33 s release, 21 s test. Full workspace `cargo test`: 1,153 passed. Outside-repo `bench baseline status --spells` and `bench batch ogre` answer from embedded tables; `bench baseline verify --sample 8`: 24 rows ok; status: 0 stale.

### 040 engine.rs reaction and movement modules

Pure move, no numbers move. Curve equality pass (`baseline generate --fights 1 --threads 4`, scratch `--out`, `nice -n 19`): base release plus new release, 1m53s wall together, 38 s user, load about 4.6 (uptime) with sibling tickets running. Release build 48 s each. `cargo test -p bench-core --lib`: 1,059 passed, 2 ignored, 9 s. `scripts/slow-tests.sh`: none over 10 s.

### 049 policy: one score formula, cast look-through, area pick
- Equality pass (curve, panel and spells at `--fights 1 --threads 4`, release binary, one core-set of 4 threads): about 2 minutes of wall time per pass, run four times (base plus three rows). Release build after a tactics edit: about 40 s.

### 055 spell.rs and spell_lift.rs tests out and duplicates removed

No time claim. `cargo test -p bench-core --lib` (dev, `nice -n 19`): 1,059 passed, 2 ignored, about 9 s. `baseline generate --spells --fights 1 --threads 4` (spell table, fast build): 18.5 s wall, 62 s user, unchanged by the edit (pre-change binary 99.7 s wall while sharing the lock queue, 61.4 s user).

### 063 fold spell_baseline into the lift generator and collapse the digest wrappers

Pure move, no numbers move. Spells equality pass (`baseline generate --spells --fights 1 --threads 4 --allow-debug`, fast profile, scratch `--out`, `nice -n 19`): base 19 s wall, after 19 s wall (lock held, siblings idle at the time); `cmp` identical. `bench baseline status --spells` and `bench batch --test-spell sleep --fights 2 --threads 1` stdout identical. `cargo test --workspace`: 1,153 passed, 2 ignored. Fast build of both sides: about 1 minute each.

### 023 fixtures, party and effects behind a reference-data interface

No recompile after an effects.json edit. Command: `touch data/spells/effects.json`, then `flock heavy-job.lock nice -n 19 cargo build --release -p bench` and `cargo test --workspace --no-run`. Other tickets shared the lock; times are cargo's own "Finished in".
- After: release prints only `Compiling bench`, 10.75 s. `test --no-run` prints only `Compiling bench`, 1.28 s. No `Compiling bench-core`.
- Before (HEAD, scratch worktree): release recompiles `bench-core` then `bench`, 39.7 s. `test --no-run` recompiles both, 1 m 30 s (that tree's test profile was cold, so only the `bench-core` line is the point).
- Equality pass (`baseline panel|generate [--spells] --fights 1 --threads 4`, scratch `--out`, release, one run per binary): panel 68 s before, 75 s after; curve 95 s before, 16 s after; spells 18 s before, 50 s after (lock waits vary). All three `cmp` identical.
- Edit seen with no rebuild: fireball `8d6` to `8d8`, `bench baseline status --spells` reported 5456 stale rows at once; restored, 0 stale. `verify --sample 4` verified 12 rows, 5410 fights.

### 057

No time claim. Equality pass (`baseline generate --fights 1 --threads 4`, curve about 2 min under the release `regen.sh` build; spells and curve again on the fast build, both tables in 26 s wall): `cmp` identical before and after. `cargo test -p bench-core --no-fail-fast`: 1,064 lib tests pass, about 9 s.

### 098

No time claim. Equality pass (`baseline generate`, `panel`, `generate --spells`, `--fights 1 --threads 4 --full`, fast build, before and after): curve, panel and lift `cmp`-identical. `bench batch` out folders and `--fight N` replays on ogre, adult-red-dragon, lich and mage identical.

### 067

No time claim. Equality pass (`baseline panel|generate [--spells] --fights 1 --threads 4`, fast binary before and after, scratch `--out`): `cmp` identical for all three tables. `cargo test -p bench-core` 1142 pass, about 9 s.

### 068

No time claim. Equality pass (`baseline panel|generate [--spells] --fights 1 --threads 4`, fast binary at HEAD before and after, scratch `--out`): panel, curve and lift byte-identical (`cmp`). `baseline verify --sample 20`: 60 rows, 0 moved. `cargo test -p bench-core -p bench` pass.

### 072

No time claim. Test-support refactor, no numbers moved. Slow-tests: none over 10 s. Workspace tests: lib 1142 pass, about 9 s.

### 061

No time claim. Flag-to-vintage collapse, no numbers moved. Workspace tests: lib 1148 pass, about 9 s. No test over 10 s added.

### 106

No time claim. Hook move, no numbers moved. Workspace tests: lib 1148 pass, about 9 s. No test over 10 s added.

### 107

No time claim. Docs and test-comment change, no numbers moved. Workspace tests: saved_states 9 pass. No test over 10 s added.

### 005

No time claim. Cleanup only, no numbers moved. Workspace tests: lib 1147 pass, about 9 s. No test over 10 s added.

### 027 Measure phase 1

HEAD 2b229946 (version 0.1.88), cargo and rustc 1.100.1. Method: a `git archive` copy with its own `target/`, every heavy command under `flock <git-common-dir>/heavy-job.lock nice -n 19`, jobs 6, test threads 4. Timed with a small Python wrapper (wall, user and sys CPU of the child). Load: the machine was otherwise idle (`top`: 90% idle, no other cargo or bench process; the one-minute load at the start of each run is in the Load column and is mostly the previous step of this ticket's own runs). The cgroup caps the container at 8 CPUs (`cpu.max 800000/100000`), so jobs 6 is not throttled.

Before = the audits (architecture M3/M7/M8/M14, quality section 7), a quiet 16-core machine. Edit = append `#[allow(dead_code)] fn timing_probe_N() -> u32 { N }` to `bench-core/src/engine.rs`, then rebuild.

| Row | Command | Before (audit) | After (HEAD) | Load | Note |
|---|---|---|---|---|---|
| Clean release build | `cargo build --release` | 42.7 s | 50.5 s | 3.3 | 18% slower than the audit (+20% against the 41.9 s the 0.1.86 control took the same day, load 2.0), so the growth is HEAD's added code, not the machine |
| Release build after an engine edit | `cargo build --release`, edit | 32.7 s | 41.2 s | 3.8 | `release` stays non-incremental, as designed |
| `fast` clean build | `cargo build --profile fast -p bench` | n/a (no such profile) | 50.5 s | 1.1 | |
| `fast` build after an engine edit | same, edit; two edits | n/a (incremental release 3.8 s) | 3.9 s, 3.9 s | 3.5 | |
| Clean test build | `cargo test --no-run` | 28.6 s (the 0.1.86 control built clean here the same day: 28.6 s, `027-raw-timings.log`) | 102.4 s; rerun in a fresh target dir 101.0 s (load 1.2) | 4.4, 1.2 | `bench-core` builds at `opt-level = 2` since ticket 095. The rerun on a quiet machine confirms it: AGENTS.md's 65 to 80 s is out of date (user CPU 465 s) |
| No-op test build | `cargo test --no-run` | 0.08 s | 0.1 s | 7.4 | |
| Test build after an engine edit | `cargo test --no-run`, edit; three edits | 20.6 s | 9.2 s, 8.6 s; restore 8.7 s | 7.4 | non-incremental before, incremental now; 2.3x faster. AGENTS.md says about 11 s |
| Full test run, tests only | `cargo test --no-fail-fast`, after a build | 178.4 s wall, 394 s user (audit quality section 7, binaries built, run one after another) | 21.1 s, 20.1 s; rerun for the per-binary split: 19.6 s, 19.8 s | 5.0, 4.7 | 1,228 tests pass, 0 fail, 6 ignored, the same binaries as the audit (lib, cli, install, skill, verify, calibration, fixtures, movable_zone_repick, spell_row_fingerprints, doc-tests). The binaries run one after another, each with a test-thread pool of 4. Split from the rerun (`027-raw-timings.log`, `## added after council round 2`): lib 1,147 tests 8.96 s, cli 37 tests 6.26 s, verify 1.07 s, spell_row_fingerprints 1.11 s, calibration 0.45 s, install 0.43 s, the rest under 0.1 s each; their sum is about 18.4 s and the other 1 s is process start. The workloads differ by one test: the audit's 36.5 s `a_fixture_regenerates_to_its_committed_row` moved to `bench baseline verify` (ticket 025), and the lib now has 1,147 tests against the audit's 1,005, so the speedup is not from fewer tests, but one 36.5 s test is no longer in `cargo test`. The step-by-step path: the audit's 178.4 s (before ticket 006) became about 65 s after ticket 006 (that ticket's own measurement, section above); the same-day control, 0.1.86 commit 8f2df56, which already contains ticket 006 (opt-level 0, 1,027 lib tests, built clean in a `git archive` and run with `cargo test --no-fail-fast`), took 63.1 s wall here (lib 25.0 s, calibration 33.0 s, cli 3.2 s; its one cli and one calibration test fail, the run still completes); HEAD takes 19.6 to 21.1 s. The same-machine controls of the clean builds, passes and bane batch match the audit within 1 to 10%, so the audit's figures are comparable and the 178.4 s to about 20 s gain (8.9x) holds, split as: ticket 006 about 178 to 63 s; tickets 025 and 095 about 63 to 20 s, of which 32.6 s is the calibration test that moved to the canary (ticket 025) and the lib drop from 25.0 s (1,027 tests) to 8.96 s (1,147 tests) is ticket 095's opt-level 2 for bench-core. The cli binary went the other way, 3.19 s (40 tests, 1 failing) to 6.26 s (37 tests), and that is unexplained (the control's cli binary has one failing test and HEAD's none, so the two are not exactly like for like; the cli tests spawn the `bench` binary; it goes into the surfaced research ticket). Load at the start of the control and rerun full runs was not recorded; the machine was otherwise idle. The target (`cargo test` at 30 s or less) is judged on what `cargo test` runs now |
| Full test run right after a restore build | same | 178.4 s (build excluded, as above) | 35.3 s | 6.4 | includes about 9 s of rebuild |
| Edit-to-green loop | edit `engine.rs`, then `cargo test --no-fail-fast` (build and all tests) | about 199 s (a sum of the audit machine's 20.6 s edit build and 178.4 s run, not a measured loop; no control loop was run on this machine) | 32.3 s; the restore loop 38.9 s | 4.7, 4.2 | |
| Curve, 1 fight, 1 thread | `bench baseline generate --out <scratch> --fights 1 --threads 1` | 19.19 s wall, 18.17 s user | 24.1 s wall, 18.9 s user (disk); 20.0 s wall, 19.2 s user (tmpfs) | 2.3 | 6,820 fights. x100: 1,817 CPU-s (audit); 1,890 to 1,920 CPU-s now |
| Panel, 1 fight, 1 thread | `bench baseline panel --out <scratch> --fights 1 --threads 1` | 27.65 s wall | 97.6 s wall, 37.6 s user (disk); 24.2 s wall, 22.9 s user (tmpfs) | 3.1, 1.3 | x100: about 2,590 CPU-s (audit); on tmpfs about 2,290 CPU-s now, on disk about 3,760 CPU-s. The disk run costs more user CPU and far more wall (overlay filesystem writes); the pre-journal control binary shows the same penalty (below), so the penalty is not the journal (cause not pinned down). Compare same-medium runs |
| Spells, 1 fight, 1 thread | `bench baseline generate --spells --out <scratch> --fights 1 --threads 1` | 67.71 s wall | 95.5 s wall, 65.2 s user (disk); 69.3 s wall, 63.4 s user (tmpfs) | 1.6 | x100: 6,670 CPU-s (audit); 6,340 to 6,520 CPU-s now (-4%) |

Same-day control: a clean `git archive` build of 8f2df56 (0.1.86, before tickets 007 and 008) on this machine, same commands, `--threads 1`, no journal (it has none).

| Control run | Wall | User | HEAD user | Change |
|---|---|---|---|---|
| curve, 1 fight | 21.8 s | 18.3 s | 18.9 s | +3% |
| panel, 1 fight, disk | 91.2 s | 41.8 s | 37.6 s | -10% |
| panel, 1 fight, tmpfs | 26.1 s | 26.0 s | 22.9 s | -12% |
| curve, 1 fight, tmpfs | 18.3 s | 18.3 s | 19.2 s | +5% |
| spells, 1 fight | 67.2 s | 65.6 s | 65.2 s | 0% |
| `bench batch --test-spell bane --fights 5 --threads 1` (twice) | 17.8 s, 17.7 s | 17.8 s, 17.7 s | 18.9 s, 19.1 s | +7% (audit: 17.81 s) |

Reading: per-fight CPU is unchanged from the audit, same medium against same medium. Phase 1 did not make a single fight cheaper. Against the same-day control no pass moved by more than 12% (curve +3% disk, +5% tmpfs; panel -10% disk, -12% tmpfs; spells 0%). Against the audit's stored numbers the panel on disk is +45% in user CPU (3,760 vs 2,590 CPU-s) and the curve +4 to 6%; the disk control binary shows the same panel penalty (41.8 s user), so it is the medium and the machine, not HEAD. On disk, every HEAD pass also shows wall time above user time (curve 24.1 vs 18.9 s, panel 97.6 vs 37.6 s, spells 95.5 vs 65.2 s); the control shows it for the panel (91.2 vs 41.8 s) and a little for the curve (21.8 vs 18.3 s, against HEAD's 24.1 vs 18.9 s), but not for its spells pass (67.2 vs 65.6 s), and no tmpfs control was run for spells. That disk wall overhead is unexplained and goes into the surfaced research ticket. Tickets 007 and 008 reported 32% and 40% less user CPU; neither shows at HEAD on this machine (curve +3%, spells 0% against the control). The gains of phase 1 are in how much work a regen does (rows reused, controls shared), not in the speed of a fight.

#### Incremental cases

Raw log labels: `A_` version bump, `B_` holy-aura, `C_` banishment (the raw log's `C_build_bane` and `C_regen_bane_t4` are banishment: the first edit missed bane's entry and hit the next spell), `D_` bane, `E_` spider. Regens use `--threads 4`; the spider regens take about 1 s because the spider's fights are one or two rounds long. `status` and dry-run outputs are copied into the raw log under `## captured output`.

Run in the scratch copy with its own `data/` (the repo's `data/baseline` stayed clean: `git status --short data/baseline` prints nothing). Release binary, tables at 100 fights.

| Case | What changed | Stale after | Work to regen | Time |
|---|---|---|---|---|
| Version bump | workspace version 0.1.88 to 0.1.89 | 0 rows in all three tables; `generate`, `panel` and `generate --spells` dry-runs: 0 rows, 0 fights | none | rebuild 41.1 s (load 2.2) |
| One spell no curve fight casts (holy-aura) | one agent clause in `data/spells/effects.json` | 1 spell row (lift holy-aura at level 8 for party level 15); curve and panel current | 6 units, 600 fights | rebuild 11.3 s; regen `generate --spells --threads 4` 4.3 s (10.0 s user) |
| A heavier spell (banishment, 6 rows) | one agent clause | 6 rows | 36 units, 3,600 fights | rebuild 11.2 s; regen 17.4 s (59.6 s user) |
| The costliest spell (bane, 9 rows; the audit's M9 worst case) | its name | 9 rows | 54 units, 5,400 fights | rebuild about 11 s; regen 87.2 s (304.7 s user), 4 threads |
| One fixture (spider) | hit points average 1 to 2 | 20 curve rows, then 9 panel cells; no lift row | curve 1 unit, 2,000 fights, regen 1.1 s; panel 9 units, 900 fights, regen 0.6 s | rebuild about 11 s; afterwards all tables current, 0 stale lift rows |
| Canary | `bench baseline verify --sample 40 --threads 4` | 0 moved | 120 rows, 53,930 fights (seed 1797943848) | 132.1 s wall, 496 s user (first run; not timed in the raw log). Logged rerun, a different random sample: 120 rows, 54,010 fights (seed 1797945363), 160.5 s wall, 609.6 s user, load 3.95 at start (right after a release build), 0 moved, rc 0 |

Bane's regen is 5,400 fights, half the audit's 10,800 (controls are shared now), at 56 ms per fight (user), against the audit's 32 ms per fight at one thread. The regen has no same-command control (the 0.1.86 binary has no stored-control path), and the batch control above is +7%, so the gap from 32 ms to 56 ms per fight is not explained. It is the measured cost of the worst-case one-spell regen (met either way) and goes into the surfaced research ticket.

#### Targets

| Target | Measured | Verdict |
|---|---|---|
| `cargo test` at 30 s or less | 19.6 to 21.1 s (35.3 s when it also rebuilds after a restore) | met |
| A one-spell regen at 2 minutes or less | 4.3 s (holy-aura), 17.4 s (banishment), 87.2 s (bane, the worst case) at 4 threads | met |
| Edit-to-green loop at 40 s or less | 32.3 s; the restore loop 38.9 s | met, thin margin on the second |

Nothing is missed. Surfaced from the numbers: clean release build is 18% slower and the clean test build 3.6x slower than the audit (not targeted); per-fight CPU did not move.

### 035 Profile the policy and pre-parse dice

HEAD 3d316f04 (0.1.88), release build, `nice -n 19` under the heavy-job lock, threads 1 for the timed runs, load 1.3 to 4.2 at the start of each run (machine otherwise idle). No code changed, so there is no after: the numbers below are the before the next ticket compares against.

| Row | Command | Time | Note |
|---|---|---|---|
| Bane, 5 fights, 1 thread (the ticket's command) | `bench batch --test-spell bane --threads 1 --fights 5` | 18.99 s wall, 18.73 s user (twice: 18.99 s, 18.99 s; load 0.8) | audit 17.81 s; 027 section 18.9 s. No after: nothing changed |
| Bane, 3 fights, 1 thread | `bench batch --test-spell bane --threads 1 --fights 3` | 11.78 s wall, 11.78 s user | probe build 16.1 s (timers) |
| Curve, 1 fight, 1 thread | `bench baseline generate --fights 1 --threads 1` | 23.3 s wall, 19.1 s user | probe build 30.0 s |
| Three tables, `--fights 1 --threads 4` | curve / panel / spells | 6.3 s / about 10 s / 25.2 s wall | the equality inputs, before binary |
| `bench baseline verify --sample 20 --threads 4` | canary | 66.8 s wall, 60 rows verified | |

Dice parsing: 12.5 ns per `dice_mean` call, 31.0M calls in the bane run (3.3% of wall), 37.9M in the curve (2.5% of user CPU, 2.0% of wall). Details in `035-policy-profile.md`.

### 076 Engine tests go through step

Timing: wall 38m, active 35m, user 0s, wait 2m, blocked 0s | implement 23m, audit 14m (2 rounds) | tools 93 (5 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 155k | cost $3.09 sonnet-5-5 + $0.01 haiku-5-5

### 078 Batch, live and lift tests go through their interfaces

Timing: wall 47m, active 39m, wait 8m | implement 16m, audit 11m (2 rounds), fix 2m, record 10m, handoff 6m | tools 111 (8 subagent) | handoffs 1 | ctx peak 162k | cost $3.47 sonnet-5-5 + $0.02 haiku-5-5

### 077 Policy tests go through choose

Timing: wall 29m, active 29m, user 0s, wait 0s, blocked 0s | implement 24m, record 4m | tools 47 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 127k | cost $1.46 sonnet-5-5 + $0.01 haiku-5-5

### 036 Policy valuation cache and hot maps

Base d748dd42, release build, `nice -n 19` under the heavy-job lock, only child running, load 2.9 to 4.3 at the start of each run.

| Row | Command | Before | After |
|---|---|---|---|
| Bane, 5 fights, 1 thread (the ticket's command) | `bench batch --test-spell bane --threads 1 --fights 5` | 18.94, 19.04, 19.01 s wall (user 18.6 to 18.8 s) | 3.52, 3.10, 2.96 s wall (user 2.7 to 3.2 s): about 6.3x on the median |
| Equality inputs | curve / panel / spells, `--fights 1 --threads 4` | `cmp` identical | `cmp` identical |
| Canary | `bench baseline verify --sample 20 --threads 4` | | 60 rows verified, 19.8 s wall |

Release build after a tactics edit: 51 s. Allocations per fight were not measured.

Timing: wall 16m, active 14m, user 0s, wait 1m, blocked 0s | implement 12m, audit 4m (2 rounds) | tools 53 (5 subagent) | ctx peak 131k | cost $1.57 sonnet-5-5 + $0.01 haiku-5-5

### 108 Where per-fight CPU went

Release binaries built from `git archive` copies (sources touched; the first set reused stale binaries and was discarded), `nice -n 19` under the heavy-job flock, `--threads 1`, output on `/dev/shm` unless noted, machine idle (load 1 to 3). Command: `bench baseline generate --out /dev/shm/b108/c.json --fights N --threads 1`. User CPU in seconds. Full table and reading in `108-findings.md`.

| Binary | N=1 | N=5 |
|---|---|---|
| 8f2df56 (0.1.86) | 18.14, 18.18 | 90.01 |
| bd6f7c4f / 49840b2b / fac3f614 (007 / 008 / 013) | 12.5 / 12.5 / 12.5 | 61.93 (fac3f614) |
| 0fcf1ad2 / e78d82d9 | 13.1 / 13.0 | 63.04 (e78d82d9) |
| 3aa174d9 (021) | 16.4 to 16.8 | 64.98 |
| 08b11df1 | 16.3 | 65.82 |
| 758a5ec3 (031) | 19.05 | 63.14 |
| 6ad5781f / d748dd42 | 19.2 to 19.5 / 19.2 to 19.4 | 65.98 (d748dd42) |
| be49439d (HEAD) | 12.3 to 12.9 | 35.94 |

`bench batch --test-spell bane --fights 5 --out <disk scratch>`: d748dd42 18.76, 18.62 s user at 1 thread, 19.91, 19.54 at 4 threads; be49439d 3.17, 3.20 at 1 thread, 3.44, 3.32 at 4.

`bench baseline panel --out <path> --fights 1 --threads 1` (wall / user / blocking context switches): be49439d disk 65.53 / 16.89 / 5,681, tmpfs 9.09 / 9.00 / 22; 8f2df56 disk 90.09 / 41.72 / 5,681, tmpfs 26.36 / 26.29 / 10.

cli tests: `cargo test -p bench --test cli` finished in 3.19 s (8f2df56, 42 tests) and 6.53 s (be49439d, 38 tests).

Audit round 1 additions (108): curve, `--fights 1 --threads 1`, tmpfs, user s: e78d82d9 12.88, 13.03; 47ff54f3 (021 merge, rebuilt; the earlier copy had the md5 of e78d82d9) 16.80, 16.95, 16.32; the same source with `run_parallel` inline at one thread 12.73, 12.56 (`vcsw` 1 against about 380). Micro-benchmark, 341 scoped spawns with a 256 MiB stack: 22 ms. Bane batch, `--fights 5 --threads 1`, user s: 8f2df56 17.99; fac3f614 17.23; d748dd42 19.01, 18.83. Spell-only regen `generate --spells --spell bane --fights 5 --threads 1`, d748dd42: 19.17, 19.61.

Audit round 2 additions (108): spells, `generate --spells --fights 1 --threads 1`, tmpfs, own-era panel, user s: 8f2df56 64.96; 49840b2b 33.68; fac3f614 33.70; e78d82d9 35.04; 47ff54f3 57.35; 47ff54f3 inline 43.91; 3aa174d9 58.22; 08b11df1 58.71; 758a5ec3 60.06; d748dd42 61.20; be49439d 27.26. Bane at d748dd42, 1 thread: batch 20 fights 71.15, spell-only regen 20 fights 71.63. Bane batch 5 fights: e78d82d9 17.67; 47ff54f3 17.67; inline 17.25. (A binary run with a newer panel than its era, as e78d82d9 and 3aa174d9 first were, finishes in 3 s without work: discard.)

Audit round 4 check (108): d748dd42 scratch release build, `batch --test-spell bane --fights 20 --threads 1 --output workspace`, flock, nice 19: default 71.25 s wall, 71.00 s user; `--live-control` 71.11 s, 70.84 s. Stderr of a 5-fight default run: "54 of 54 control runs ran live: an input of the stored row changed". 54 cells x 20 = 1,080 spell fights, plus 1,080 live controls: 33 ms per fight over 2,160.

### 116 Slim the three slowest regen-selector cli tests

Debug test binary (`cargo test -p bench --test cli`, 4 test threads, bench-core at opt-level 2), run under the heavy-job flock with `nice -n 19`, load 3 to 5. Tests in the three named files read `--report-time` per test. Each binary row is three runs.

| | Binary wall (s) | `baseline_check_fails_only…` | `spells_selector_merges…` | `a_level_selector_reruns…` |
|---|---|---|---|---|
| Before (20a2f54e) | 5.59, 5.62, 5.52 | 4.89 | 2.99 | 1.48 |
| After | 4.39, 4.21, 4.18 | 3.11, 3.16, 3.06 | 2.13, 1.99, 1.93 | 1.19, 1.09, 1.06 |

The 6.5 s, 4.9 s and 3.0 s in the ticket were taken under load from other tickets (the 6.39 s of ticket 096's note was at load 5.2); the level test measured 1.5 s here at load 3 to 5, so the pairing there saves 0.3 s and nothing more was worth cutting. Before: binary wall three runs, per-test times one run. The 0.63 s to 0.49 s comparison is `bench baseline status --tables <dir>` (no `--spells`) on the full and on a three-fixture curve copy, one run each.

Where the time goes: each `baseline status`, `check` and `generate --dry-run` call recomputes every row fingerprint (0.5 s curve, 1.0 s with `--spells`), whatever the table file holds. Trimming the table copy did not help (0.63 s to 0.49 s). So the fix is fewer serial calls, not smaller fixtures: calls that read the same input and do not depend on each other now run as a pair on two threads (`Bench::run_pair`), and a dry run reads the committed copy while the real run writes a second copy. Same commands, same assertions, same CPU; two processes at a time. `scripts/slow-tests.sh` printed `Tests over 10s: none` for the lib and cli binaries. Six repeats of the four selector tests at 4 threads all passed (3.0 to 3.7 s), so the paired processes do not collide: each writes only its own `--out` file.

### 122 slow-tests.sh error: grep

Timing: wall 1m, active 57s, user 0s, wait 24s, blocked 0s | audit 1m (1 round) | tools 17 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 76k | cost $0.43 sonnet-5-5 + $0.01 haiku-5-5

### 121 A corrupt fixture file panics instead of returning an error

Timing: wall 5m, active 4m, user 0s, wait 35s, blocked 0s | implement 1m, audit 3m (1 round) | tools 25 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 99k | cost $0.81 sonnet-5-5 + $0.01 haiku-5-5

### 075 Assert structured fields instead of prose

Test-assert edits only, no speed change measured. Full `cargo test` after the change: 1272 pass, 0 fail, under the heavy-job flock with `nice -n 19`.

Timing: wall 32m, active 29m, user 0s, wait 2m, blocked 0s | setup 9m, audit 17m (3 rounds), fix 4m | tools 119 (11 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $3.27 sonnet-5-5 + $0.04 haiku-5-5

## 115: per-cell fixed cost of the curve

Release binaries, base 8b8bd30b against the change (`run_parallel` runs a one-thread call made from a worker on that worker). `nice -n 19`, heavy-job flock, output in a scratch folder (overlay disk, not tmpfs), 16 cores, shared machine, 1-minute load 2 to 5. `bench baseline generate --fights N --threads T` (spells: `--spells`, committed panel).

| Pass | Fights | Threads | Base wall / user s | Change wall / user s |
|---|---|---|---|---|
| curve | 1 | 4 | 3.27, 3.48 / 11.4, 12.0 | 2.33, 2.30, 2.37 / 8.3, 8.0, 8.1 |
| curve | 5 | 4 | 9.53, 9.81 / 35.8, 35.4 | 8.16, 8.05 / 31.3, 30.9 |
| curve | 1 | 1 | 13.4, 13.0 / 12.3, 11.9 | 8.3, 8.0, 9.2 / 8.0, 7.7, 8.6 |
| curve | 5 | 1 | 36.5, 37.2 / 35.3, 36.2 | 30.2, 31.1 / 30.0, 30.7 |
| spells | 1 | 4 | 9.51, 9.27 / 25.8, 26.4 | 7.12, 7.37 / 22.8, 23.6 |
| spells | 1 | 1 | 33.1, 32.6 / 27.2, 27.0 | 22.4, 22.6 / 21.5, 21.7 |
| spells | 5 | 4 | 21.41, 21.47 / 74.1, 74.6 | 14.98, 14.94 / 54.5, 54.4 |
| spells | 20 | 4 | 55.4, 54.6 / 206.3, 206.5 | 50.5, 49.8 / 193.5, 190.9 |
| panel | 1 | 4 | 3.58, 3.60 / 9.9, 10.0 | 3.55, 3.40 / 9.9, 9.6 |

- Per-call worker thread at 4 threads (the regen setting): inline helps. A curve pass has 341 one-thread `run_fights` calls, each made from a worker. At 1 fight the change saves about 1.0 s wall and 3.5 s user per pass (about 10 ms user per call), at 5 fights about 1.5 s wall and 4.5 s user. Spells: 2 s wall at 1 fight, 6.5 s wall at 5, 5 s wall at 20. The spells saving does not grow steadily with the fight count (about 3, 20 and 15 s user at 1, 5 and 20 fights); why is not isolated. The panel makes no nested call and does not move.
- Spells 8.9 s: does not reproduce, so there is no gap left to recover. 108 had 021 run inline at 43.91 s user against 35.04 s for the commit before 021. Rebuilt both from `git archive` into separate folders (`e78d82d9`, and `47ff54f3` with `run_parallel` inline at one thread; binaries differ by md5), each on its own panel, spells, 1 fight, 1 thread, three alternating runs, load 2 to 5: `e78d82d9` 45.62, 45.84, 45.18 user s; `47ff54f3` inline 45.05, 46.03, 44.51; the two tables `cmp` identical. So inline 021 costs nothing over its parent, and the 35.04 s reading is the one that does not hold (why it read low is not known). Also at HEAD, a temporary build with `run_fights` as a plain serial loop matched the change: serial 21.95, 21.59, 21.52 user s; change 21.56, 21.35, 21.42.
- 031 share: temporary timers, curve, 1 fight, 1 thread, three runs, cumulative over 6,820 cells: `prepare` 1.35 to 1.36 s, `Template::start` 1.14 to 1.16 s, of which the state clone 0.18 to 0.19 s. `prepare` (setup) and the rest of `start` (initiative) are not 031's cost: before 031 every fight ran both inside `build`. At one fight per cell the template adds only the clone, about 2% of the pass, so it is left alone.
- Production fight count: `generate --spells --spell bane --fights 100 --threads 4`, load 5 to 6, base then change, twice: 230.8 / 905.3 and 230.9 / 904.1 (base), 226.3 / 888.9 and 224.7 / 885.3 (change), wall / user s. About 2% to 3%. A fresh output file also runs every control (242,400 fights in all), so these do not compare with 027's bane regen (5,400 fights, stored controls) or 108's `batch --test-spell bane` times.
- Equality at 1 fight, 4 threads: curve, panel and spells tables `cmp` identical between base and change; the bane row at 100 fights too.
- Verification of the change: `nice -n 19 cargo test` 1,276 passed, 0 failed; `bench baseline status` 0 stale; `bench baseline verify --sample 5 --threads 4` (seed 1798017328) reproduced all 15 rows.

### 069 Edit builds by kind of edit, and thin-local LTO

HEAD 42bd4883 (0.1.89), cargo 1.100.1, `git archive` copy with its own `target/`, every command under the heavy-job lock and `nice -n 19`, jobs 6, 1-minute load 2.4 to 7.4. Three repeats per cell. Fast = `cargo build --profile fast -p bench`. Test = `cargo test --workspace --no-run`. The `pub fn` rows are cargo's "Finished in"; the others are wall time. Raw: `069-raw-timings.log`.

| Edit | Fast build | Test build | Fast, `lto = "off"` | Test, `lto = "off"` |
|---|---|---|---|---|
| `bench/src/main.rs`, new `pub fn` (bench crate only) | 0.9 to 1.0 s | 1.2 s | - | - |
| `engine.rs`, new private `fn` (027's probe) | 4.0 s | 9.9 to 10.0 s | - | - |
| `live.rs`, new `pub fn` | 4.4 to 4.8 s | 9.7 to 10.0 s | - | - |
| `engine.rs`, new `pub fn` | 7.7 to 8.3 s | 13.7 to 14.1 s | - | - |
| `tactics.rs`, new `pub fn` | 8.2 to 8.6 s | 14.4 to 15.3 s | - | - |
| `effect.rs`, new `pub fn` | 12.4 to 13.3 s | 18.4 to 19.3 s | - | - |
| `tactics/value.rs`, function body | 8.1 s | 21.8 to 22.2 s | 5.2 to 5.4 s | 11.1 to 11.7 s |
| `engine/turn.rs`, function body | 4.5 s | 36.3 to 39.1 s | 4.1 to 4.3 s | 13.2 to 14.0 s |

- 027's 3.9 s and 9 s reproduce, but its probe is a dead private function that generates no code. A real edit on the test build costs 2 to 4 times that. `AGENTS.md`'s "about 11 s after a logic edit" is out of date.
- `rustc -Ztime-passes` on the `tactics.rs` probe, fast: 3.6 s of 7.7 s is `LLVM_thinlto`, rustc's default LTO between one crate's own codegen units. On `effect.rs`: 7.7 s of 11.3 s.
- `lto = "off"` elsewhere: clean fast build 42.3 s (53.0 s default), clean test build 84.6 s (118 s default, at load 6.0 against 4.4), lib test run 9.6 s wall in both (user CPU 36.9 s off, 34.5 s default, one warm run each). The fast binary gets slower: curve at 1 fight, 4 threads 2.64 to 2.70 s (2.22 to 2.27 s), spells 8.7 to 8.8 s (6.9 s). The two tables have the same sha256 under both settings.
- Not measured: a split crate, the full `cargo test` run with `lto = "off"`, and the `release` profile.

### 124 Turn off thin-local LTO for dev and test builds

HEAD fc75b79d (0.1.89), cargo and rustc 1.100.1, this worktree, fresh `target/m-thin` and `target/m-off`. thin = the dev profile before this ticket, off = `CARGO_PROFILE_DEV_LTO=off`. Jobs 6, test threads 4, `nice -n 19`, each step under the heavy-job lock and started only with no other live cargo, rustc or bench process (none seen before or after any step, so no step waited). 1-minute load at the start of counted steps 1.4 to 6.9 (warm-ups up to 8.9), mostly the previous step of this run. thin and off alternate order between rounds. Raw: `124-raw-timings.log`, harness `124-measure.py`.

Commands: build = `cargo test --workspace --no-run`, run = `cargo test --workspace --no-fail-fast` on built binaries (one warm-up each, not counted). Edits are function bodies, as in 069: `half_on_success { 0.5 }` in `tactics/value.rs` (policy), `death_saves.successes >= 3` in `engine/turn.rs` (engine). Each repeat times the edit build and the restore build.

| Measure, wall median (range) | thin (before) | off (after) | Change |
|---|---|---|---|
| Clean test build, 2 runs | 109.3 s (107.3 to 111.4) | 81.2 s (80.5 to 81.8) | -28.1 s |
| Full `cargo test`, 3 runs | 17.5 s (17.0 to 17.6), user 57 s | 19.4 s (18.7 to 19.6), user 64 s | +1.9 s |
| Build after a policy body edit, 6 builds | 32.0 s (30.3 to 33.1) | 14.8 s (13.7 to 15.4) | -17.2 s |
| Build after an engine body edit, 6 builds | 37.2 s (36.4 to 38.7) | 14.2 s (13.5 to 15.1) | -23.0 s |

The lib test binary alone (`bench-core` unittests, run directly, 3 runs each, alternating, load 0.8 to 2.7): thin 8.4 s (8.3 to 8.4), off 9.5 s (9.3 to 9.5), 1,186 passed, 2 ignored.

All 8 full runs: 1,276 passed, 0 failed, 6 ignored. Kept: the run is 1.9 s slower and an edit build saves 17 to 23 s. With `lto = "off"` written into `Cargo.toml`, `cargo test --no-run` over `target/m-off` finished in 0.05 s, so the committed profile is the one measured. `fast` and `release` do not inherit from `dev`.

### 126 Test-tier and build times in the verify skill

HEAD f6d28a39 (0.1.89), cargo and rustc 1.100.1, this worktree. Jobs 6, test and bench threads 4 or lower, `nice -n 19`, every step under the shared heavy-job lock, started only with no other live cargo, rustc or bench process (every row ends `after=quiet`), 1-minute load 0.8 to 8. Raw: `126-raw-timings.log` (label, wall s, user s, sys s, exit, load), harness `126-measure.sh`, steps `126-steps.sh`. Wall medians.

| Measure | Result |
|---|---|
| `cargo build --profile fast -p bench` | clean 52 s; after an engine body edit 5 s, a tactics body edit 8 s; current 0.1 s |
| `cargo test -p bench-core --lib --no-run` | clean 76 s; engine edit 8 s, tactics edit 10 s; current 0.1 s |
| `cargo test --no-run` | clean 81 s; engine edit 9.5 s, tactics edit 11 s; current 0.1 s. A later `-p bench-core` run compiled again (about 80 s, once) |
| `cargo test --no-fail-fast` | 19.7 s, 1,276 passed (lib 9.6 s, cli 5.0 s, calibration 0.5 s) |
| Tiers, runs 2 and 3 | skill 0.1 s; lib 9.8 s (1,186 tests); `engine::`, `tactics::`, `live::`, `batch::` 0.4 to 1.0 s; `spell_lift::` 5.7 to 6.0 s; cli 4.7 s; calibration 0.6 s; calibration `--ignored` 1.0 s (`fast` profile 0.65 s after a 35 s build); `row_fingerprint` `--ignored` 3.6 s |
| `baseline check --spells`; `status --spells` | 0.39 s; 0.38 s |
| `verify --rows` (22 exact rows); one curve cell; hezrou panel member; sleep lift row | 1.5 s; 0.18 s; 0.25 s; 1.2 s |
| `verify --sample 15`, seeds 1 to 3 | 17.1, 11.1, 16.7 s; 45 rows, 20,130 to 20,180 fights |
| Curve, 1 fight; 5 fights, at 4 threads | 2.2 s; 7.8 s (release) |
| Curve, 1 fight; 5 fights, at 1 thread | 7.7 s; 29.0 s |
| Curve, 1 fight, 4 threads, `target/debug/bench` against release | 4.06 s against 2.30 s (1.8x); at 5 fights 13.1 s against 7.63 s (1.7x) |
| `generate --spells --spell bane --fights 20 --threads 1` | 10.0 s for 2,160 fights (4.6 ms a fight) |
| `bane bless` at 20 fights, 4 threads | full 4.4 s; stopped at 2 s (exit 124, table untouched); resume 3.5 s |
| Journey steps (vb): sleep lift; one-spell bane regen; canary `--sample 3` | 0.23 s; 1.5 s; 6.8 s |
| Verify journeys, bench steps and checks | monster batch, live, spell intake, spell lift under 1 s each; baselines 18 s (14.2 s scripted plus the 3.5 s resume run) |

Not measured: a full regen (AGENTS.md: about 46 min) and `verify --sample 100000`, whose "an hour or more" was dropped from the skill.

### 128: `-p bench-core` after a workspace test build

`nice -n 19`, heavy-job flock, cargo 1.100.1, 16 cores, shared machine, 1-minute load 4.9 to 6.5 for the clean runs.

| Command | Before | After |
|---|---|---|
| `cargo test --workspace --no-run`, then `cargo test -p bench-core --no-run` | 84 s, rebuilds `syn` up to `bench-core` | 0 s, nothing compiled |
| `cargo test -p bench-core --no-run` into an empty target folder (two runs each, alternating) | 83 s, 80 s (49 crates) | 81 s, 81 s (49 crates) |

### 130: `-p bench` after a workspace test build

`nice -n 19`, heavy-job lock held, `test` profile, cargo 1.100.1, load average about 5 to 7, empty scratch target folders.

- Before: `cargo test -p bench --no-run` after `cargo test --workspace --no-run` compiled `bench-core` and `bench` in 32.0 s.
- After: the same command compiles nothing (0.07 s).
- `cargo test --workspace --no-run` from empty, after: 1 m 29 s.
- Cold `cargo build -p bench` after the test builds, after: 33.0 s for `bench-core` and `bench`.

### 081 Close out: final column

HEAD 9497cc30 (0.1.89), cargo and rustc 1.100.1, 2026-12-23. Method as in 027: a `git archive` copy with its own `target/`, each command under the heavy-job lock and `nice -n 19`, jobs 6, test threads 4, 8 CPUs (`cpu.max 800000/100000`). Harness `081-measure.py`, raw log `081-raw-timings.log`. Other projects ran on the machine: a `bun test` at 130 to 170% of one core through most of the first run, at times `tsc`, `node` or `python3`. The 1-minute load at the start of counted steps was 1.8 to 9.4. Builds and tests were run a second time; both runs are listed.

| Row | 027 | 081 | Load at start |
|---|---|---|---|
| Clean release build | 50.5 s | 62.0 s (disturbed), 52.5 s | 1.8, 2.0 |
| Release build after the 027 probe edit | 41.2 s | 46.1 s, 44.7 s | 5.6, 4.9 |
| `fast` clean build | 50.5 s | 55.8 s, 54.6 s | 6.5, 6.0 |
| `fast` build after the probe edit | 3.9 s, 3.9 s | 4.2, 4.0 s; 4.3, 4.2 s | 5.8 to 7.6 |
| Clean test build | 101 to 102 s | 84.3 s, 88.5 s | 5.4, 6.7 |
| No-op test build | 0.1 s | 0.2 s | 6.5, 7.8 |
| Test build after the probe edit | 9.2, 8.6 s | 10.3, 9.8, 10.1 s; 9.3, 9.1, 9.1 s | 4.9 to 7.8 |
| Full `cargo test --no-fail-fast`, after a build | 19.6 to 21.1 s | 29.4, 27.6, 28.4 s; 28.5, 26.9, 27.6 s | 3.4 to 5.2 |
| Edit-to-green loop (probe edit, then `cargo test`) | 32.3 s; restore 38.9 s | 41.1, 37.2 s; restore 40.8, 39.4 s | 3.4 to 5.0 |
| Curve, 1 fight, 1 thread, disk; tmpfs | 24.1 s; 20.0 s | 8.2, 8.0 s; 8.0, 8.2 s | 2.8 to 5.1 |
| Panel, 1 fight, 1 thread, disk; tmpfs | 97.6 s; 24.2 s | 10.2, 10.2 s; 9.9, 9.7 s | 3.1 to 5.0 |
| Spells, 1 fight, 1 thread, disk; tmpfs | 95.5 s; 69.3 s | 23.3, 23.3 s; 22.5, 22.5 s | 3.0 to 4.5 |

User CPU of the passes: curve 7.8 to 8.1 s, panel 9.5 to 9.8 s, spells 22.4 to 22.9 s. x100 estimate: about 800, 960 and 2,260 CPU-s, against the audit's 1,817, about 2,590 and 6,670. The panel's disk penalty seen in 027 is gone.

A function-body edit beside the probe (`half_on_success { 0.5 }` in `tactics/value.rs`, `death_saves.successes >= 3` in `engine/turn.rs`, three repeats, edit and restore):

| Edit | `cargo test --no-run` | `cargo build --profile fast -p bench` |
|---|---|---|
| Probe (dead private fn in `engine.rs`), edit and restore | 8.9 to 10.3 s | 4.0 to 4.3 s |
| Policy body | 14.1 to 15.2 s | 9.1 to 9.3 s |
| Engine body | 14.1 to 15.3 s | 4.7 to 5.9 s |

Incremental cases, scratch `data/`, release, 4 threads, load 1.9 to 4.4:

| Case | Stale rows | 027 regen | 081 regen (rebuild) |
|---|---|---|---|
| Version bump 0.1.89 to 0.1.90 | 0; dry runs 0 fights | none | none (41.6 s) |
| holy-aura, one clause | 1 spell row | 4.3 s | 2.0 s (11.4 s) |
| banishment, one clause | 6 spell rows | 17.4 s | 5.1 s (11.6 s) |
| bane, its name | 9 spell rows | 87.2 s | 8.8 s (11.3 s) |
| spider, average hit points 1 to 2 | 20 curve rows, then the panel | 1.1 s, 0.6 s | 1.0 s, 0.5 s (11.4 s) |
| `verify --sample 40` | 120 rows, 0 moved | 132.1 s, 160.5 s | 47.4 s |

Targets from 027:

| Target | 081 | Verdict |
|---|---|---|
| `cargo test` at 30 s or less | 26.9 to 29.4 s | met, thin margin |
| One-spell regen at 2 minutes or less | 2.0 to 8.8 s | met |
| Edit-to-green loop at 40 s or less | 37.2 to 41.1 s with the probe edit | **missed**: 2 of 4 loops were over 40 s. A function-body edit builds in 14 to 15 s, so its loop is about 43 s (a sum of two measured steps, not a measured loop) |

The test run is what grew. The lib binary takes 17.7 to 18.7 s run alone at load 1.3 to 3.6, against 8.96 s in 027 and 9.6 s in 126. Two `row_fingerprint` tests added by ticket 058 take 15.3 s and 8.2 s (`--report-time`). The raw log holds the `--report-time` run (17.58 s) and the lib line of a full `cargo test` (17.76 s); the other lib-only runs, including the 10.0 to 10.2 s ones without the two tests, were not saved to a file.

The `--full` figure in `AGENTS.md` and the verify skill is an estimate: about 4,020 CPU-s (800 + 960 + 2,260) over 4 threads is about 17 min. No full regen was run.

Checks on the repo's own tables: `baseline check --spells` exit 0 (0 of 6,820 curve rows and 0 of 532 spell rows stale, panel current). `baseline verify --sample 100 --threads 4`: 300 rows (100 per table), 135,580 fights, seed 1798035963, all verified, 93 s at load about 4.

## 132: per-feature epoch tests

HEAD ff1c5a0a plus the ticket's change, 2026-12-23, `test` profile, jobs 6, test threads 4, `nice -n 19`, heavy-job lock, other sessions on the machine.

| Row | Before | After | Load at start |
|---|---|---|---|
| `bench-core` lib test binary alone | 19.7, 19.1 s | 11.6, 12.0, 11.8 s | 1.5 before; 3.9 to 5.9 after |
| The two epoch tests (`--report-time`) | 16.6 s, 8.8 s (serial) | 1.3 s, 2.5 s (4 threads) | 1.5; 7.0 |
| `cargo test --no-fail-fast` after a build | not measured | 22.0, 22.0 s | 5.6, 5.9 |
| Edit-to-green probe (dead private fn in `engine.rs`, then `cargo test`) | 37.2 to 41.1 s (081) | edit 31.2, 33.5 s; restore 31.6, 33.1 s | 5.4 to 6.8 |

`scripts/slow-tests.sh`: no test over 10 s.

## 135: discarded state digest in `Template::start`

HEAD ded3ffcb before, the same plus the one-line change after, 2026-12-28, `release` profile, `nice -n 19`, heavy-job lock, load 2 to 5. `bench baseline generate --fights N --threads T --out <scratch>` (full curve), before and after alternating.

| Fights per cell, threads | Before (s, wall) | After (s, wall) | Change (median) |
|---|---|---|---|
| 1, 1 | 8.07, 8.05, 8.28 | 7.60, 7.21, 6.90 | -11% (fixed cost included) |
| 5, 1 | 31.77, 30.79, 29.86 | 25.21, 25.19, 24.18 | -18% |
| 100, 4 (one run each) | 144.6 (574 s user) | 115.9 (460 s user) | -20% |

## Ticket 114: hot maps off SipHash (2026-12-28)

Release binaries before and after, five alternating runs each, `nice -n 19`, heavy-job lock held, final tree. Load 1.8 to 4.8.

| Command | before | after |
|---|---|---|
| `bench batch --test-spell bane --fights 5 --threads 1` | 2.44 to 2.49 s | 2.32 to 2.39 s |
| `bench baseline generate --fights 5 --threads 4` | 6.49 to 6.74 s | 6.19 to 6.72 s |
