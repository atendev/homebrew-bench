---
id: 099
title: "Use MONSTER_SIDE for the monsters literal in pre_cast.rs"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

The string `"monsters"` at `bench-core/src/pre_cast.rs:427` (find with `grep -n '"monsters"' bench-core/src/pre_cast.rs`) should use the `MONSTER_SIDE` constant (`batch::MONSTER_SIDE`), as ticket 054 did in `bench/src`.

## Done when

- [ ] The `"monsters"` literal is gone from `pre_cast.rs`; it uses `MONSTER_SIDE`.
- [ ] Tests pass. No regen, no outcome change.

## Notes

- Source: surfaced by [main.rs: one file per command group](054-main-one-file-per-command-group.md).
- Skills: `deslop`, `verify-homebrew-bench`.

## Resolution
