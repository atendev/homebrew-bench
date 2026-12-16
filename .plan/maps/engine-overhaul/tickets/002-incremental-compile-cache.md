---
id: 002
title: Incremental compile cache
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: false
---

## Question

May dev, test and a release-style `fast` profile keep cargo's incremental cache on, with a cleanup script, instead of `incremental = false`?

Facts:
- `Cargo.toml:47-50` turns it off, with the comment "otherwise grows to tens of GB in target/". That was a deliberate choice, so undoing it is the user's call.
- Measured cache size: 334 MB debug plus 122 MB release per `target/` folder. The audit's guess is that the tens of GB came from many worktrees, each with its own `target/`. Five worktrees exist now.
- Measured gain: a test build after an engine edit goes from 20.6 s to 5.6 s. A release build after an edit goes from 32.7 s to 3.8 s.

Options:
1. On everywhere, with a script that deletes `target/*/incremental` folders older than a few days and the targets of dead worktrees (recommended).
2. On in the main checkout only. Children in worktrees stay non-incremental.
3. Off. Then the crate split is the only compile-time lever left (see [Split bench-core into crates?](069-split-bench-core-into-crates.md)).

## Done when

- [ ] The choice is recorded.
- [ ] If on: the cleanup rule is stated (age limit, and who or what runs it).
- [ ] The Resolution says what [Dev and test build profiles](024-dev-and-test-build-profiles.md) must do.

## Notes

- Skills: `grilling`.
- Sources: Q5. Quality audit section 6 question 1 and assumption 1.
- A two-minute decision. It unblocks the biggest per-session saving for every later ticket.

## Resolution

