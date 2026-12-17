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

- **Optimized binary only.** Use `target/fast/bench` to try a change (the `fast` profile: release code, incremental, rebuilds in seconds) and `target/release/bench` for regeneration and final timings (`VB_PROFILE=release`). `fast` and `release` give byte-identical rows on the curve equality pass. Never `cargo run` and never `target/debug/bench`: debug simulation is about 9x slower.
- **Isolation.** Never drive against the user's `~/.bench` or the repo's working directory. `vb run` sets `BENCH_HOME=<run>/scratch/home` and runs in `<run>/scratch/cwd`, so encounters, the index, reports and `./.bench/house-rules/` all stay inside the run. Pass `--out` to every `batch` and `baseline generate`.
- **CPU.** Prefix cargo with `nice -n 19`. `.cargo/config.toml` caps build jobs at 6 and test threads at 4; do not raise them. Pass `--threads 4` or lower to bench. Wrap every cargo build or test, and every bench run over a few seconds, in `flock target/.heavy-job.lock` (`vb run --heavy` does this). Check `uptime` first and wait while the 1-minute load is above 20 (`vb` waits for you).
- **Small runs.** `--fights 20` or fewer and one level for journeys. Never start a full baseline regen to verify something (see Baselines).
- **Never edit** `data/baseline/*.json` during verification. The baseline journey writes to a scratch `--out` and checks that `git status data/baseline` stays clean.

## 1. Launch

`bench` is a one-shot CLI: there is no server. Launch means the `fast` binary exists and is current (`VB_PROFILE=release $V build` for the release one).

```bash
$V build
```

It prints `... is current (bench 0.1.86)` when nothing under `bench/src`, `bench-core/src`, `bench-core/build.rs`, `data/` or the Cargo files is newer than the binary. Otherwise it runs `flock target/.heavy-job.lock nice -n 19 cargo build --profile fast -p bench` (about 5 s after one edit, about 54 s clean). Everything under `data/` is embedded at compile time, so a data edit also needs this rebuild before the binary sees it.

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
- `bench baseline status --spells` for the curve, spell panel and spell baseline, with the stale reasons. **On main today the spell baseline is STALE** with `["the engine is 0.1.86 and the spell baseline used 0.1.85","the spell effects file changed"]`. That is known and expected; the NOTE line says so. Any other stale line is news: report it.
- `git status --short data/baseline` is clean.
- No `bench baseline generate` or `panel` process is running. If one is, leave it alone and do not start heavy work.
- Load is at or below 20.

To spot-check the committed tables against the engine: `bench baseline verify --sample N [--seed S] [--table curve|panel|spells]` re-simulates N random committed rows per table at their stored fight count and exits non-zero naming every row that moved; `--rows "curve ogre level 3"` checks named rows and `--dry-run` lists rows and fights first. A curve cell or panel member takes under a second in release; a lift row takes about 6 s. It reads tables from `--tables` (default `data/baseline`) and writes nothing.

## 3. Drive

Each journey has a recipe file in [features/](features/README.md) with the exact `vb` commands and the JSON fields that prove it. Pick the journeys your change touches; run the monster batch journey for any engine change.

| Journey | Proves | File | Time |
|---|---|---|---|
| Monster batch | a stat block report, sample logs, byte-identical replay, parse and envelope errors | [monster-batch.md](features/monster-batch.md) | under 1 s |
| Live encounter | start, move, action, state, undo, end-turn, replay, log, end | [live-encounter.md](features/live-encounter.md) | under 1 s |
| Spell intake | `schema validate --spell`, cast card, SRD id clash, homebrew cast in a live fight and a batch | [spell-intake.md](features/spell-intake.md) | under 1 s |
| Spell lift | `batch --test-spell` rows, warnings, files, sample replay | [spell-lift.md](features/spell-lift.md) | under 1 s at 2 fights |
| Baselines | `baseline status --spells`, a tiny curve regen into scratch, fingerprints match committed, `data/baseline` untouched | [baselines.md](features/baselines.md) | about 5 s |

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

Build the test binaries first: `flock target/.heavy-job.lock nice -n 19 cargo test --no-run` (dev and test build incrementally: for `-p bench-core --lib` about 6 s after an edit, 31 s clean, 0.1 s when current). Run times below are for the run after that build, measured on this machine with 4 test threads. Cargo stops at the first failing test binary unless you pass `--no-fail-fast`.

| Tier | Command (prefix each with `flock target/.heavy-job.lock nice -n 19`) | Proves | Run time |
|---|---|---|---|
| Skill docs | `cargo test -p bench --test skill` | every command and flag in `.agents/skills/homebrew-bench/` exists in the CLI catalog; frontmatter, links and the `.claude` symlink | under 1 s |
| Core fast | `cargo test -p bench-core --lib` | 1,004 engine, tactics, live, batch, spell and store unit tests | about 15 s |
| One module | `cargo test -p bench-core --lib engine::` (or `tactics::`, `live::`, `batch::`, `spell_lift::`) | the module you touched | seconds |
| CLI | `cargo test -p bench --test cli` | the envelope, exit codes and CLI journeys through the debug binary | about 4 s, 1 expected failure |
| Calibration | `cargo test -p bench-core --test calibration` | committed baseline data regenerates exactly, and its stamps are current | about 37 s, 1 expected failure |
| Full | `cargo test --no-fail-fast` | everything | about 65 s, 2 expected failures |

No test is skipped. The spell lift, spell baseline and zone credit tests each run one row at 1 to 2 fights per member, and no test runs more than 20 fights in all (a member costs two fights, one control and one with the spell), so they fit in the fast tiers. Calibration is now the slow tier; it waits for the canary.

**Expected failures on main right now.** Both come from the stale `data/baseline/spell-lift.json`, not from a behaviour change:

- `baseline_check_with_spells_compares_the_embedded_spell_table` (`bench/tests/cli.rs`)
- `committed_spell_baseline_is_current_and_covers_every_srd_spell_row` (`bench-core/tests/calibration.rs`)

Any other failure is yours to explain. A newly red freshness test (calibration curve or panel stamps, `cli.rs` baseline status tests) means the committed data lags the engine; `bench baseline status --spells` is the source of truth for which table and why.

## 7. Baselines and regen

Three committed tables in `data/baseline/` are embedded in the binary: `curve.json` (monster difficulty curve), `spell-panel.json` (the panel of monsters spells are tested against) and `spell-lift.json` (SRD spell lift rows). Each carries stamps (engine version, policy version, input hashes).

A change needs a regen when, after `$V build`, `$V doctor` shows a table STALE that was current before. That happens when you change fight outcomes or stamped inputs: engine or tactics rules, `POLICY_VERSION`, the workspace version, `data/fixtures/`, `data/party/`, or `data/spells/effects.json`.

Do not regenerate inside a verification run. A full regen is about 3 CPU-hours (about 46 min wall at 4 threads), and a background job is killed at 2 hours. Each finished row is journaled to `<out>.journal.jsonl`, so a killed run resumes when you start the same command again (`--discard-journal` starts clean). Report the stale table and its reasons to the user or the parent agent instead. If a regen is approved, start each step with `scripts/regen.sh <generate|panel> [args]` (release build under the lock, `nohup`, `--threads 4`, a timestamped log in `target/regen/`, one regen at a time), in this order: `baseline generate` (curve) and `baseline panel`, then `baseline generate --spells` with no rebuild between (it reads `data/baseline/spell-panel.json` from disk, or the file named by `--panel`, and refuses a stale one), then rebuild. A regenerated table only takes effect in the binary after a rebuild; `baseline status --tables data/baseline` checks the files on disk without one. Run outside a checkout, a generator without `--out` fails and names the `data/baseline/` path it expected.

The baselines journey proves the generator itself without touching the committed files: a 1-fight curve into `out/curve.json` whose `inputs` must equal the committed ones, bar `engine_version` and `adopted_from`.

## Helpers

`scripts/vb` (run `$V help`):

| Command | Does |
|---|---|
| `$V build` | rebuild the release binary if any source or data file is newer |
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
- With `--output workspace`, encounters and the index go to `./.bench/` in the scratch cwd; without it they go to `$BENCH_HOME`. Both are inside the run.
- Monster batch ignores `--threads`; it runs single-threaded. `baseline generate` and `panel` default to 4 threads, or the core count if lower. Pass `--threads` to go lower.
- A monster casting a homebrew attack or save spell needs a spellcasting block; `knight` is refused, `mage` works.
- The batch tactics policy may never cast a homebrew spell (the mage prefers multiattack). To prove a cast, cast it in a live fight.
- `bench baseline check` still parses as a hidden alias of `status`; the catalog lists only `status`.
