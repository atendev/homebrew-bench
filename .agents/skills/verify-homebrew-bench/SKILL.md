---
name: verify-homebrew-bench
description: Prove a change to the homebrew-bench engine or CLI works by driving the real release `bench` binary in an isolated run folder with saved evidence, and pick the right `cargo test` tier. Use after editing bench-core, bench, data/, or the homebrew-bench skill; before claiming a fix or feature works; when a test or `bench baseline status` goes red; or when deciding whether a change needs a baseline regen.
---

# Verify homebrew-bench

The product is the `bench` CLI (`bench/src/main.rs`, engine in `bench-core/`). Users reach it through the agent skill `.agents/skills/homebrew-bench/`. A change is proven when the release binary, driven the way that skill drives it, gives the expected JSON, and the evidence is saved under `.bench/verify/<run-id>/`. Tests back this up; they do not replace it.

All commands below run from the repo root. `vb` is `.agents/skills/verify-homebrew-bench/scripts/vb` (also reachable through `.claude/skills/verify-homebrew-bench/`). Set it once per shell:

```bash
V=.agents/skills/verify-homebrew-bench/scripts/vb
```

## Rules

- **Optimized binary only.** Use `target/fast/bench` to try a change (the `fast` profile: release code, incremental, rebuilds in seconds) and `target/release/bench` for regeneration and final timings (`VB_PROFILE=release`). `fast` and `release` give byte-identical rows on the curve equality pass. Never `cargo run` and never `target/debug/bench`: a debug-built curve pass is about 1.7 to 1.8x slower.
- **Timing a per-fight claim.** Time it at `--fights 5` or more per cell, never at `--fights 1` alone. A 1-fight curve pass takes about 2.2 s at 4 threads (7.7 s at 1), of which about 0.8 s (2.4 s at 1) does not scale with fights (a straight line through the 1 and 5 fight times), and that share hides per-fight changes, so ticket 027 reported "no change" against savings that were real (ticket 108). A `--fights 1` timing may be reported as fixed cost only, never as a per-fight result.
- **Isolation.** Never drive against the user's `~/.bench` or the repo's working directory. `vb run` sets `BENCH_HOME=<run>/scratch/home` and runs in `<run>/scratch/cwd`, so encounters, the index, reports and `./.bench/house-rules/` all stay inside the run. Pass `--out` to every `batch` and `baseline generate`.
- **CPU.** Prefix cargo with `nice -n 19`. `.cargo/config.toml` caps build jobs at 6 and test threads at 4; do not raise them. Pass `--threads 4` or lower to bench. Wrap every cargo build or test, and every bench run over a few seconds, in `flock "$(git rev-parse --git-common-dir)/heavy-job.lock"` (`vb run --heavy` does this). The lock sits in the git common dir, so every worktree of this repo takes the same one. Check `uptime` first and wait while the 1-minute load is above 20 (`vb` waits for you).
- **Small runs.** `--fights 20` or fewer and one level for journeys. Never start a full baseline regen to verify something (see Baselines).
- **Never edit** `data/baseline/*.json` during verification. The baseline journey writes to a scratch `--out` and checks that `git status data/baseline` stays clean.

## 1. Launch

`bench` is a one-shot CLI: there is no server. Launch means the `fast` binary exists and is current (`VB_PROFILE=release $V build` for the release one).

```bash
$V build
```

It prints `... is current (bench <version>)` when nothing under `bench/src`, `bench-core/src`, `bench/build.rs`, `data/` or the Cargo files is newer than the binary. Otherwise it runs `flock "$(git rev-parse --git-common-dir)/heavy-job.lock" nice -n 19 cargo build --profile fast -p bench` (about 5 s after an engine edit, 8 s after a tactics edit, 52 s clean). Everything under `data/` is embedded at compile time, so a data edit needs this rebuild before `batch` and live mode see it. The `baseline` commands run from a checkout read `data/` from disk and need no rebuild.

## 2. Doctor

Run it first, and again whenever anything looks off. It is read-only.

```bash
$V doctor
```

Exit 0 means nothing blocks a drive. It reports:

- `OK version ... matches Cargo.toml`: `bench --version` equals `[workspace.package] version`.
- `OK binary is newer than ...`: otherwise FAIL with the newer files; run `$V build`.
- The three `data/baseline/*.json` files, `data/spells/effects.json` and `data/party/standard-spells.json` exist.
- `bench fixture list` count equals the files in `data/fixtures/` (341 today). A mismatch means a stale embed.
- `bench baseline status --spells` for the curve, spell panel and spell baseline: `current`, how many rows are stale of the total (curve and spell baseline), and the reasons. A stale line is news: the rows it names are the ones to regen (section 7).
- `git status --short data/baseline` is clean.
- No `bench baseline generate` or `panel` process is running. If one is, leave it alone and do not start heavy work.
- Load is at or below 20.

To spot-check the committed tables against the engine: `bench baseline verify --sample N [--seed S] [--table curve|panel|spells]` re-simulates N random committed rows per table at their stored fight count and exits non-zero naming every row that moved; `--rows "curve ogre level 3"` checks named rows and `--dry-run` lists rows and fights first. A curve cell or panel member takes under a second in release; the sleep lift row takes about 1.2 s. It reads tables from `--tables` (default `data/baseline`) and writes nothing.

## 3. Drive

Each journey has a recipe file in [features/](features/README.md) with the exact `vb` commands and the JSON fields that prove it. Pick the journeys your change touches; run the monster batch journey for any engine change.

| Journey | Proves | File | Time |
|---|---|---|---|
| Monster batch | a stat block report, sample logs, byte-identical replay, parse and envelope errors | [monster-batch.md](features/monster-batch.md) | under 1 s |
| Live encounter | start, move, action, state, undo, end-turn, replay, log, end | [live-encounter.md](features/live-encounter.md) | under 1 s |
| Spell intake | `schema validate --spell`, cast card, SRD id clash, homebrew cast in a live fight and a batch | [spell-intake.md](features/spell-intake.md) | under 1 s |
| Spell lift | `batch --test-spell` rows, warnings, files, sample replay | [spell-lift.md](features/spell-lift.md) | under 1 s at 2 fights |
| Baselines | `baseline status --spells`, a tiny curve regen into scratch, fingerprints match committed, `data/baseline` untouched | [baselines.md](features/baselines.md) | about 18 s |

The shape of every drive:

```bash
$V new my-change                          # prints the run id and makes it current
$V run batch -- batch ogre --levels 5 --fights 20 --seed 1 --out out/batch
$V check batch '.status=="ok" and .data.effective_cr != null'
$V sh batch-files -- 'test -s out/batch/report.html'
$V clean
```

How `bench` answers, so you can read evidence cold:

- Every parsed command prints one JSON object on stdout: `{"schema_version":"1","status":"ok","data":{...}}`, exit 0. On a refusal it prints `{"status":"error","error":{"code":...,"message":...}}` and exits 1.
- A command that does not parse (unknown flag, missing argument) prints plain text on stderr, nothing on stdout, and exits 2. Use `vb run --expect-exit 2`.
- `bench help --json` is the command catalog. Check flags there before scripting a new journey. `bench <cmd> --help` prints plain text.
- Progress for long runs goes to stderr as `[done/total] label`.
- Always pass `--seed` to monster batches and `start`; without it each run uses fresh entropy. `--seed` is refused with `--test-spell` and `baseline generate --spells` (their seeds are fixed).

Proof standards: drive the real CLI path a user's agent would take, not internal functions. Capture the action and the resulting state (for example `undo` then the digest). Check side effects on disk (report files, logs, encounter files) as well as the JSON. When a journey fails because a precondition is missing, record the failure and the reason; never weaken the check to make it pass.

## 4. Evidence

Everything lands in `.bench/verify/<run-id>/evidence/` (`.bench/` is gitignored):

- `run.txt`: run id, start time, git commit and dirty count, binary version.
- `NN-<step>.cmd`, `.out` (stdout), `.err` (stderr), `.exit`, `.time` for every `vb run` and `vb sh`.
- `checks.tsv`: one row per exit-code check and per `vb check`, with PASS or FAIL, the jq filter and a note.
- `kept/`: files copied out of scratch with `vb keep <path>`, for example `vb keep out/batch/report.html`.
- `summary.txt`: written by `vb clean`, with the pass and fail counts and every FAIL line.

When you report a result, cite the run id, the PASS and FAIL counts from `summary.txt`, and the step files that show the key fields.

## 5. Cleanup

```bash
$V clean
```

It deletes `<run>/scratch/` (the run's `BENCH_HOME`, working directory, reports, encounters) and keeps `<run>/evidence/`. Run it after every attempt, failed ones too. bench starts no background processes, so there is nothing to kill. If you started a `baseline generate` with `nohup`, stop it by its own PID, never by process name.

## 6. Test tiers

Build the test binaries first: `flock "$(git rev-parse --git-common-dir)/heavy-job.lock" nice -n 19 cargo test --no-run` (dev and test build incrementally: about 81 s clean, 14 to 15 s after a function-body edit in the engine or tactics, 0.1 s when current; `-p bench-core --lib` alone about 76 s clean). A `-p bench-core` or `-p bench` test command reuses that build. A plain `cargo build` does not share `bench-core` with it, because test builds turn on the `testing` feature. Run times below are for the run after that build, measured on this machine with 4 test threads. Cargo stops at the first failing test binary unless you pass `--no-fail-fast`.

| Tier | Command (prefix each with `flock "$(git rev-parse --git-common-dir)/heavy-job.lock" nice -n 19`) | Proves | Run time |
|---|---|---|---|
| Skill docs | `cargo test -p bench --test skill` | every command and flag in `.agents/skills/homebrew-bench/` exists in the CLI catalog; frontmatter, links and the `.claude` symlink | under 1 s |
| Core fast | `cargo test -p bench-core --lib` | 1,190 engine, tactics, live, batch, spell and store unit tests | about 18 s (10 s without the two slow per-feature epoch tests in `row_fingerprint`) |
| One module | `cargo test -p bench-core --lib engine::` (or `tactics::`, `live::`, `batch::`, `spell_lift::`) | the module you touched | about 1 s or less; `spell_lift::` about 6 s |
| CLI | `cargo test -p bench --test cli` | the envelope, exit codes and CLI journeys through the debug binary | about 5 s |
| Calibration | `cargo test -p bench-core --test calibration` | structural invariants of the committed tables, one canary curve cell (ogre, level 2) that reproduces bit for bit when its row is current, and `missing_spells` for current rows | under 1 s |
| Slow | `cargo test -p bench-core --test calibration -- --ignored` | the spellcasting fixtures keep their difficulty bands (270 fights). `--profile fast` runs it in 0.7 s but first builds a separate test binary, about 35 s | about 1 s |
| Slow, fingerprint | `cargo test -p bench-core --lib -- --ignored row_fingerprint` | a spell edit moves exactly the rows that can cast it (synthetic world and four real spells) | about 4 s |
| Freshness | `target/release/bench baseline check --spells` (no `cargo test`) | no committed row is stale; it names the stale rows per table and exits 2 with `stale_baseline` | under 1 s |
| Drift | `target/release/bench baseline verify --rows ...` and `--sample N` (release binary only) | committed rows reproduce bit for bit | the three exact rows about 2 s; `--sample 15` 11 to 17 s |
| Full | `cargo test --no-fail-fast` | everything but the slow tier | about 28 s at 4 threads (lib 18 s, cli 5 to 6 s, calibration 0.5 s, the other test binaries under 4 s together, plus cargo) |

**Slow-test report.** `scripts/slow-tests.sh [seconds]` runs the lib and cli test binaries with `RUSTC_BOOTSTRAP=1 cargo test ... -- -Z unstable-options --report-time` under `nice` and the heavy-job lock, and lists every test over 10 s (or the seconds you pass), slowest first, with its time. It is a report: it exits 0. Run it after a ticket that adds or changes a simulation test, and name any new entry in that ticket (ticket 025's time target slipped because two very slow tests went in unseen). Times are for the `test` profile on a quiet machine; a busy machine inflates them, so rerun before blaming a test.

The slow tier is three `#[ignore]`d tests in `bench-core`: the calibration band test and two `row_fingerprint` closure tests. `bench/tests/cli.rs` (two) and `bench/tests/install.rs` (one) have ignored tests of their own. The spell lift, spell baseline and zone credit tests each run one row at 1 to 2 fights per member, and no test runs more than 20 fights in all (a member costs two fights, one control and one with the spell), so they fit in the fast tiers. Drift is `bench baseline verify` (section 7); nothing in `cargo test` asserts that a whole table is current.

**Expected failures.** None on a current main. Freshness is not a `cargo test` concern: `bench baseline check --spells` names the stale rows (section 7). Any `cargo test` failure is yours to explain.

**Merge order.** At a batch merge, run these in order and stop at the first failure:

1. `$V doctor`
2. `bench baseline check --spells` (a blocker)
3. `cargo test`
4. the slow tier
5. `bench baseline verify --sample 15` (11 to 17 s measured at 4 threads on a quiet machine over three seeds: 45 rows, 20130 to 20180 fights; the budget is about 2 minutes, so N can go well above 15)

The slow tier also runs in any ticket that touches tactics or spell rules. A ticket that raises a feature epoch in `RULES` (ADR 0036) regens its stale rows, then runs `bench baseline verify --sample 40`: a mismatch means the change reached rows outside the feature, so raise `RULES_EPOCH`. The full verify (`bench baseline verify --sample 100000`, every row, so it costs far more than the sample) runs before a release.

## 7. Baselines and regen

Three committed tables in `data/baseline/` are embedded in the binary: `curve.json` (monster difficulty curve), `spell-panel.json` (the panel of monsters spells are tested against) and `spell-lift.json` (SRD spell lift rows). Every row carries a fingerprint over its inputs (fixture, party, spell closure, policy, knobs and the rules epoch, ADR 0033). The crate version is not an input, so a version bump stales nothing.

A change needs a regen when, after `$V build`, `bench baseline check --spells` fails with `stale_baseline` (`status --spells` prints the same report and exits 0; its `rows.stale` and `stale_rows` name the rows, and `$V doctor` shows the counts). Regen exactly the rows it names, never the whole table. A change that moves fight outcomes without moving any input (an engine or tactics rule) stales nothing: bump an epoch in the same change (ADR 0036). If it can only move fights whose inputs use one feature in `RULES` (`bench-core/src/row_fingerprint/features.rs`), raise that feature's epoch, and the rows that use it name themselves stale. Otherwise, or in any doubt, raise `RULES_EPOCH` in `bench-core/src/row_fingerprint.rs`, and every row does. Then run the canary, `bench baseline verify --sample N`, to catch drift the fingerprints cannot see.

Do not regenerate inside a verification run. Report the stale rows to the user or the parent agent. If a regen is approved, start it with `scripts/regen.sh <generate|panel> [args]` (release build under the lock, detached, `--threads` capped at 4, a timestamped log in `target/regen/`, one regen at a time). Without `--full` a generator reuses the current rows in `--out`, runs only the missing or stale ones and prints how many rows it reused and how many ran. `--fixture`, `--spell` and `--level` limit a run to chosen rows and `--dry-run` lists what would run. `--full` reruns everything (about 17 min at 4 threads, estimated from 1-fight passes) and needs the user's say-so. Each finished row is journaled to `<out>.journal.jsonl` (on a spell pass, each finished panel-member job, so a stop inside a spell loses none of its finished jobs), so a killed run resumes when you start the same command again (`--discard-journal` starts clean). Order: `baseline generate` (curve) and `baseline panel`, then `baseline generate --spells`, which reads `data/baseline/spell-panel.json` from disk (or `--panel`) and leaves a stale panel level out. No rebuild is needed between tables. `baseline check --tables data/baseline` checks the files on disk; the binary sees them after a rebuild. Outside a checkout, a generator without `--out` fails and names the `data/baseline/` path it expected.

The baselines journey (features/baselines.md) proves the generator without touching the committed files: status and check, a `--dry-run`, a one-spell run into a scratch `--out`, a stop and resume, `verify --rows` on the three exact rows (the ogre's 20 cells, the sleep row, the hezrou panel member) and `verify --sample`.

## Helpers

`scripts/vb` (run `$V help`):

| Command | Does |
|---|---|
| `$V build` | rebuild the `fast` binary (`VB_PROFILE=release` for release) if any source or data file is newer |
| `$V doctor` | the read-only checks above; exit 0 when nothing blocks |
| `$V new <label>` | create `.bench/verify/<date>-<label>/` and make it current; `VB_RUN=<run-id>` overrides |
| `$V run [--heavy] [--expect-exit N] <step> -- <bench args>` | run bench in the scratch cwd with evidence capture; FAIL when the exit code differs (default 0) |
| `$V sh <step> -- '<shell>'` | run a shell string in the scratch cwd with capture; it sees `$BENCH`, `BENCH_HOME`, `$VB`, `$VB_REPO` |
| `$V check <step> '<jq filter>' [note]` | `jq -e` the step's latest stdout; logs PASS or FAIL |
| `$V out <step>` | path of the step's latest stdout file |
| `$V keep <path>` | copy a scratch file into `evidence/kept/` |
| `$V cwd` | print the scratch working directory |
| `$V fixture <name>` | path of a shipped input in `scripts/fixtures/` (`ember-bolt.json`, a level 1 homebrew attack spell) |
| `$V clean` | delete scratch, write `summary.txt`, keep evidence |

Step names are reused for lookup: `vb check` and `vb out` read the latest file for that name.

## Gotchas

- `bench start` takes combatants as `[side=]path[@near|far]`. A bare fixture slug works for monsters; party members need a file, so write one with `bench party show --level N` first.
- `bench end` requires `--reason`.
- With `--output workspace`, encounters go to `./.bench/` in the scratch cwd; without it they go to `$BENCH_HOME`. The index is always in `$BENCH_HOME`. Both are inside the run.
- Monster batch, `baseline generate` and `panel` default to 4 threads, or the core count if lower. Pass `--threads` to go lower.
- A monster casting a homebrew attack or save spell needs a spellcasting block; `knight` is refused, `mage` works.
- The batch tactics policy may never cast a homebrew spell (the mage prefers multiattack). To prove a cast, cast it in a live fight.
- `bench baseline check` is no longer an alias of `status`: it prints the same report but exits 2 with `stale_baseline` when any table has a stale row. Use `status` to read a report you expect to be stale.
