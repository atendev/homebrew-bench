---
id: 128
title: "Stop cargo test -p bench-core recompiling after a workspace test build"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

After a workspace test build, `cargo test -p bench-core` recompiles (about 80 s once). Find why and stop it, or record why it has to stay.

## Done when

- [ ] `cargo test -p bench-core` after `cargo test --workspace` rebuilds nothing, or the reason it must is written down.

## Notes

Source: ticket 126.

## Resolution
