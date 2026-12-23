---
id: 130
title: "Stop cargo test -p bench recompiling bench-core after a workspace test build"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

After a workspace test build, `cargo test -p bench` still recompiles `bench-core`. Find why and stop it, or record why it has to stay.

## Done when

- [x] `cargo test -p bench` after `cargo test --workspace` does not rebuild `bench-core`, or the reason it must is written down.

## Notes

Source: ticket 128.

## Resolution

Fixed. `bench-core` turns its `testing` feature on through a self dev-dependency, so `--workspace` and `-p bench-core` test builds used it and `-p bench` did not: two units. `bench/Cargo.toml` now asks for `testing` in `[dev-dependencies]`. After a workspace test build, `cargo test -p bench` compiles nothing. `fast` builds give the same binary and `Cargo.lock` is unchanged.

Limits: a plain `cargo build` no longer shares `bench-core` with a lone `cargo test -p bench`. Nothing tests that the sharing holds.

Report: [decision report](../assets/130-stop-bench-tests-recompiling-bench-core-report.md).

Timing: wall 11m, active 11m, user 0s, wait 0s, blocked 0s | implement 9m, audit 1m (1 round) | tools 27 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 99k | cost $0.59 sonnet-5-6 + $0.00 haiku-5-5
