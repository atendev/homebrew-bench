---
id: 128
title: "Stop cargo test -p bench-core recompiling after a workspace test build"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

After a workspace test build, `cargo test -p bench-core` recompiles (about 80 s once). Find why and stop it, or record why it has to stay.

## Done when

- [x] `cargo test -p bench-core` after `cargo test --workspace` rebuilds nothing, or the reason it must is written down.

## Notes

Source: ticket 126.

## Resolution

Fixed. `cargo test -p bench-core` after `cargo test --workspace` now compiles nothing.

**Cause.** `bench` depends on `clap` with `derive`, and `clap_derive` turns on `syn`'s `full` and default features. A workspace build gives `serde_derive` that bigger `syn`. `-p bench-core` does not build `clap_derive`, so `syn` got fewer features, and `syn`, `serde_derive`, `serde`, `toml`, `schemars` and `bench-core` were built a second time (84 s).

**Fix.** `bench-core/Cargo.toml` has `[build-dependencies] syn = { version = "3", features = ["full"] }`. `bench-core` has no build script, so cargo builds nothing for the entry and only takes its features. A dev-dependency does not work: resolver 2 keeps proc-macro features apart from normal ones.

**Proof.** In an empty target folder, `cargo test --workspace --no-run` compiled 63 crates, then `cargo test -p bench-core` compiled none and passed 1,214 tests (3 ignored).

**Cost.** A clean `-p bench-core` test build takes the same time (80 and 83 s before, 81 and 81 s after). The `fast` build units are the same with and without the entry, so rows cannot move.

**Limits.** If `serde_derive` moves to a new `syn` major, or `clap_derive` changes the features it asks for, the recompile comes back and nothing fails. `cargo test -p bench` after a workspace build still rebuilds `bench-core` and `bench` (29 s): `bench-core`'s `testing` feature is off there. Surfaced as a new ticket.

Timing: wall 17m, active 15m, user 0s, wait 1m, blocked 0s | implement 12m, audit 3m (2 rounds), fix 2m | tools 33 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 108k | cost $0.77 sonnet-5-6 + $0.01 haiku-5-5
