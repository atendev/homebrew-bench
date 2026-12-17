# Homebrew Bench

To test a D&D 5e homebrew monster or run a combat with the `bench` engine, read `.agents/skills/homebrew-bench/SKILL.md` and follow it.

Domain vocabulary lives in `CONTEXT.md`. Design decisions live in `docs/adr/`.

## Limit CPU use

Do not use every core. Prefix cargo commands with `nice -n 19`, for example `nice -n 19 cargo test`. `.cargo/config.toml` caps build jobs at 6 and test threads at 4; do not raise them. Pass `--threads 4` or lower to `bench baseline generate`. Slower runs are fine.

`scripts/regen.sh <generate|panel> [args]` is the only way to start a regen. It builds release under the lock, caps `--threads` at 4, runs detached, and refuses while another regen runs. A debug `bench baseline generate` or `panel` above 5 fights refuses.

## Build profiles

- `fast` for trying a change: `nice -n 19 cargo build --profile fast -p bench` gives `target/fast/bench`, an optimized, incremental build. `vb build` (`.agents/skills/verify-homebrew-bench/scripts/vb`) builds it by default.
- `release` for regeneration and final timings: `target/release/bench`, non-incremental. `VB_PROFILE=release vb build` builds it. `fast` and `release` give byte-identical rows.
- `dev` and `test` are incremental. `target/` grows with every fingerprint change, so run `scripts/clean-target.sh` (dry run by default) now and then. It caps each profile folder at 4 GB and skips a checkout while a build holds its lock.
