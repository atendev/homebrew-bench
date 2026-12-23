---
id: 130
title: "Stop cargo test -p bench recompiling bench-core after a workspace test build"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

After a workspace test build, `cargo test -p bench` still recompiles `bench-core`. Find why and stop it, or record why it has to stay.

## Done when

- [ ] `cargo test -p bench` after `cargo test --workspace` does not rebuild `bench-core`, or the reason it must is written down.

## Notes

Source: ticket 128.

## Resolution
