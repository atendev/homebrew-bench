# Homebrew Bench

To test a D&D 5e homebrew monster or run a combat with the `bench` engine, read `.agents/skills/homebrew-bench/SKILL.md` and follow it.

Domain vocabulary lives in `CONTEXT.md`. Design decisions live in `docs/adr/`.

## Limit CPU use

Do not use every core. Prefix cargo commands with `nice -n 19`, for example `nice -n 19 cargo test`. `.cargo/config.toml` caps build jobs at 6 and test threads at 4; do not raise them. Pass `--threads 4` or lower to `bench baseline generate`. Slower runs are fine.

## Regenerating baseline tables

- Regen only the rows `bench baseline status` names stale. The generators reuse current rows; `--full` reruns everything (about 17 min at 4 threads, estimated) and needs the user's say-so.
- Start every regen with `scripts/regen.sh <generate|panel> [args]`: release build under the lock, detached, `--threads` capped at 4, one at a time. A debug `generate` or `panel` above 5 fights refuses.
- Never hand-edit `data/baseline/*.json`, its stamps or its fingerprints, and never stamp rows to hide drift. A stale table is fixed by a regen ticket. `bench baseline verify --sample N` is the canary.
- A change to fight outcomes that moves no fingerprinted input (engine or tactics rules) needs an epoch bumped (ADR 0036). If it can only move fights whose inputs use one feature in `RULES` (`bench-core/src/row_fingerprint/features.rs`), raise that feature's epoch there. Otherwise, or in any doubt, raise `RULES_EPOCH` in `bench-core/src/row_fingerprint.rs`. After a feature bump, regen the stale rows, then run `bench baseline verify --sample 40 --threads 4`. A version bump stales nothing.
- A change that can alter a live encounter's outcomes also adds a rules vintage step in the same commit (ADR 0035). It bumps `RULES_EPOCH` as well when batch outcomes move.
- The heavy-job lock is `$(git rev-parse --git-common-dir)/heavy-job.lock`, shared by every worktree: `flock` it around builds and tests (`vb build`, and so `scripts/regen.sh`, already does).

## Build profiles

- `fast` for trying a change: `nice -n 19 cargo build --profile fast -p bench` gives `target/fast/bench`, an optimized, incremental build. `vb build` (`.agents/skills/verify-homebrew-bench/scripts/vb`) builds it by default.
- `release` for regeneration and final timings: `target/release/bench`, non-incremental. `VB_PROFILE=release vb build` builds it. `fast` and `release` give byte-identical rows.
- `dev` and `test` build `bench-core` at `opt-level = 2` (`[profile.dev.package.bench-core]` in the root `Cargo.toml`; ticket 095): its lib tests run in about 10 s instead of 43 s, not counting two slow per-feature epoch tests in `row_fingerprint` that bring the run to about 18 s. They also set `lto = "off"` (ticket 124): a clean test build takes about 81 s and an incremental rebuild after a function-body edit about 15 s.
- `dev` and `test` are incremental. `target/` grows with every fingerprint change, so run `scripts/clean-target.sh` (dry run by default) now and then. It caps each profile folder at 4 GB and skips a checkout while a build holds its lock.

## Slow tests

After a ticket that adds or changes a simulation test, run `scripts/slow-tests.sh`. It lists every lib and cli test over 10 s and exits 0; name any new entry in the ticket (see the `verify-homebrew-bench` skill, section 6).
