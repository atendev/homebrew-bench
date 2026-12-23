---
id: 131
title: "Silence the unused syn build-dependency warning"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Ticket 128 added a `syn` build-dependency to `bench-core` with no build script, so every build now warns `unused build dependency syn`. Silence the warning and keep the shared artifacts.

## Done when

- [ ] A build prints no such warning, and `cargo test -p bench-core` after `cargo test --workspace` still rebuilds nothing.

## Notes

Source: ticket 130.

## Resolution
