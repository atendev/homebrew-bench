---
id: 131
title: "Silence the unused syn build-dependency warning"
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Ticket 128 added a `syn` build-dependency to `bench-core` with no build script, so every build now warns `unused build dependency syn`. Silence the warning and keep the shared artifacts.

## Done when

- [x] A build prints no such warning, and `cargo test -p bench-core` after `cargo test --workspace` still rebuilds nothing.

## Notes

Source: ticket 130.

## Resolution

`bench-core/Cargo.toml` now sets `[lints.cargo] unused_dependencies = "allow"`. The `syn` build-dependency stays, so the builds still share artifacts: `cargo test -p bench-core` after `cargo test --workspace` compiles nothing. The allow covers the whole package, because cargo has no per-dependency ignore.

[Report](../assets/131-silence-the-unused-syn-build-dependency-warning-report.md)

Timing: wall 9m, active 6m, user 0s, wait 2m, blocked 0s | implement 5m, audit 4m (2 rounds) | tools 41 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 107k | cost $0.72 sonnet-5-6 + $0.02 haiku-5-5
