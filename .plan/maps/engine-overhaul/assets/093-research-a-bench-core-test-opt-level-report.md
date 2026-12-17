# 093 Research a test opt-level for bench-core alone: decision report

Base commit 824838d, debug profile (`debug = "line-tables-only"`), no Cargo.toml edits. Variants were set per command with `--config 'profile.dev.package.bench-core.opt-level=N'`, so the worktree Cargo.toml never changed. Each variant had its own `CARGO_TARGET_DIR` (`target-093-<variant>`, deleted afterwards).

## Which override worked

`[profile.dev.package.bench-core] opt-level = N` reaches bench-core's own tests. `cargo test` uses the `test` profile, which inherits `dev`, and the package override carries over: the lib test time dropped from 305 s to 115 s (N=1) and 44 s (N=2). The `bench` crate and every third-party dependency stay at opt-level 0. `[profile.test] opt-level` was not measured; it would also optimise `bench` and the dependencies, which is the cost ticket 024 rejected.

## Measurements

Each timing ran inside its own `flock heavy-job.lock` under `nice -n 19`, timing the command and not the lock wait. Clean build and incremental build are `cargo test --no-run -p bench-core --lib -p bench --test cli`. The incremental edit appends one comment line to `bench-core/src/lib.rs`. Test columns are the test harness's own "finished in" time, median of 3 runs (the first run included a rebuild in its wall time; the harness time excludes it).

| Variant | Clean build | Incremental build | `cargo test -p bench-core --lib` | `cargo test -p bench --test cli` |
|---|---|---|---|---|
| (a) debug as-is | 28.7 s | 5.2 s | 302-305 s | 89.8-93.6 s |
| (b) bench-core opt-level 1 | 62.1 s | 5.2 s | 115.3 s | 58.4-59.5 s |
| (c) bench-core opt-level 2 | 79.1 s | 5.7 s | 44.0-45.1 s | 51.7-52.3 s |

All runs passed (1060 lib tests, 50 cli tests, 1 ignored). Raw test times, three runs each:

- (a) lib 305.6, 304.9, 302.3 s. cli 89.8, 92.6, 93.6 s.
- (b) lib 115.3, 115.3, 115.3 s. cli 58.9, 58.4, 59.5 s.
- (c) lib 45.1, 44.0, 44.0 s. cli 52.2, 52.3, 51.7 s.

## Load and caveats

- Load average before and after each timing ran between 2.0 and 7.6. Other worktrees (another master's children, a debug `bench` panel at about 400% CPU) run heavy jobs without taking the lock, so the machine was never quiet. The three test passes agree within 3%, so the test numbers are stable. The clean build numbers come from one run each and are the least reliable; treat them as plus or minus 10 s.
- The baseline lib time is 305 s here, not the ~106 s ticket 088 recorded. The machine was about 2.8x slower for CPU-bound work today, and a `--profile fast` anchor measured in the same session shows it: fast lib took 35.5 s (35.7 and 35.5, load 3.5 to 3.7, 1060 tests) against 12.7 s in ticket 088, a factor of 2.8, the same as the debug factor (305 / 106 = 2.9). The debug-to-fast ratio is 8.6x here against 8x in 088, so the ratio carries over and the absolute numbers scale. The cli baseline matched expectation (about 90 s vs 88 s), since it depends more on process spawn and the panel. Opt-level 2 is 6.9x faster on the lib, and opt-level 1 is 2.6x faster.
- Scaled to ticket 088's conditions (divide by 2.8, an estimate and not a measurement): lib about 16 s at opt-level 2 and about 41 s at opt-level 1, against 12.7 s for `fast`.
- The incremental rebuild stays about 5 s in all three variants, because the edit recompiles only bench-core and `bench` at the cost of an opt-1 or opt-2 compile of one crate, which is small next to link time.
- The incremental edit was a comment line, so rustc reuses most codegen units; a real logic edit in a large bench-core module would recompile more and cost more at opt-level 2. This was not measured. The ticket that applies the change should time one real edit.
- `debug-assertions` and `overflow-checks` stay on, since only `opt-level` changes. Panic backtraces keep line tables but may show inlined frames at opt-level 2.
- The cli test is slow for a different reason (it runs the `bench` binary, which still links bench-core at the chosen level): the gain is 90 s to 52 s, then it flattens, because the rest is `bench` itself at opt-level 0 and process spawn cost.

## Decision

Answer to the question: opt-level 1 does not get the lib near 13 s (115 s measured, about 41 s scaled). Opt-level 2 on bench-core alone gets close: 44 s here against 35.5 s for `--profile fast` on the same day (1.24x of fast), about 16 s scaled against fast's 12.7 s.

Worth doing, at opt-level 2. Opt-level 1 costs 33 s of clean build for a 2.6x lib gain; opt-level 2 costs 50 s of clean build for a 6.9x gain (305 s to 44 s) and saves 38 s on the cli tests. Both leave incremental builds untouched, so the cost lands only on a clean build or a toolchain change, and the saving lands on every test run. Opt-level 2 repays its extra clean-build cost in the first lib test run. This is narrower than the opt-level 2 for every dependency that ticket 024 rejected, because only bench-core is optimised.

The clean build numbers are single runs (plus or minus 10 s), but the gap is far larger than that: even if opt-level 2 cost 90 s more to build clean, one lib test run saves 260 s. Exact change (surfaced to the master as the new task ticket "Set bench-core opt-level 2 in the dev and test profiles", with no ticket number yet):

```toml
[profile.dev.package.bench-core]
opt-level = 2
```

Before merging, the ticket must run `bench baseline verify --sample N` (and one `cargo test` pass) to confirm optimisation changes no fight outcome. Evidence so far: AGENTS.md states `fast` and `release` give byte-identical rows, and both are optimised builds of the same code, which suggests outcomes do not depend on opt-level. This report did not run `bench baseline verify`, so the ticket must prove it. No `RULES_EPOCH` bump is expected, but that is the ticket's check to make. The ticket should also update the AGENTS.md note on dev builds if it mentions test times, and check `scripts/clean-target.sh` still caps the dev folder.

## Decisions made

| Question | Options | Choice | By |
|---|---|---|---|
| How to reach bench-core's tests | `[profile.test] opt-level`, package override | `[profile.dev.package.bench-core]`, set by `--config` per command | main thread |
| How to read test time | wall time of the cargo command, harness "finished in" | harness time, because the first wall time included a rebuild | main thread |
| Which level to recommend | 1, 2, none | 2 | main thread; council round 2 APPROVE, claude 8/10, two minor problems (comment-only edit caveat added, 8x vs 8.3x rounding declined) |
