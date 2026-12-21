---
id: 099
title: "Use MONSTER_SIDE for the monsters literal in pre_cast.rs"
type: task
mode: AFK
status: closed
blocked_by: []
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

Timing: wall 2m, active 2m, user 0s, wait 0s, blocked 0s | setup 2m | tools 4 (0 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 59k | cost $0.19 sonnet-5-5

Replaced the `"monsters"` literal in the pre_cast.rs test module with `crate::batch::MONSTER_SIDE`. 1218 tests pass, no outcome change. Other literals remain in encounter.rs (display-name match) and test fixtures; left alone. Report: [099 report](../assets/099-use-monster-side-for-the-monsters-literal-in-pre-cast-report.md).
