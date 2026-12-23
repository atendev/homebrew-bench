---
id: 070
title: "Crate split: rules and policy"
type: task
mode: AFK
status: closed
blocked_by: [023, 053, 063, 064, 065, 066, 068, 069]
claimed: false
---

## Question

Only if [Split bench-core into crates?](069-split-bench-core-into-crates.md) said yes. Otherwise close this ticket as out of scope with a line in the map.

Cut the first two crates out of `bench-core`: `bench-rules` and `bench-policy`.

## Done when

- [ ] `bench-rules` holds encounter, stat_block, effect, spell, rng, the engine, summon, the reaction types, log and `ENGINE_VERSION`. `bench-policy` holds tactics and the planning half of pre_cast, and depends on `bench-rules` only through the query interface from ticket 066.
- [ ] `bench-rules` does not depend on `bench-policy`. Cargo would refuse a cycle, so a clean build proves it.
- [ ] After an edit to a policy file, `cargo build` does not recompile `bench-rules`. The time goes in `assets/timings.md`.
- [ ] Equality pass on all three tables. All tests pass and their count is unchanged.

## Notes

- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A8.
- Tests that cross the new line must move to a crate that sees both sides: `engine.rs:6902, 8776`, `engine/tests/summon.rs:185` and `engine/tests/zones.rs:691-897` use tactics. Find them by name; the files were split.
- `bench-core` stays for now as the home of everything not yet moved, and re-exports the two new crates so the CLI compiles unchanged.
- `.cargo/config.toml` limits stay. `cargo-dist` settings in the root `Cargo.toml` must still build the `bench` binary.
- Needs a quiet window against the `spell-testing` map.
- Baseline: moves no numbers. No regen.

## Resolution

Closed as out of scope: [Split bench-core into crates?](069-split-bench-core-into-crates.md) decided no.
