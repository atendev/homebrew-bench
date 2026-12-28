---
id: 225
title: Follow up the batch 19 review findings
type: task
mode: AFK
blocked_by: []
claimed_by: wfm-spell-testing-master-1798449536
claimed_at: 2026-12-28T09:42:29Z
---

## Question

From the read-only thermo-nuclear review of batch 19. No bug is confirmed. Paths are under `bench-core/src/`.

Check these two first, each with a failing test before any fix:

1. `tactics/reaction.rs:194` and `tactics/turn_start.rs:35` read raw `save_success`, ignoring Legendary Resistance (`tactics/resist.rs:30`). ADR 0037 exempts hold lengths and zone plans, not clearly these.
2. A `MoveThenAttack` nested in a multiattack with a ranged attack may pass `tactics/plan.rs:92` and `engine/action.rs:664`, then be refused mid-action.

Then tidy, with no change in behaviour:

3. Pass the save context to the resistance prompt instead of setting `held_cast` and `later_targets` on `state.reactions` (`engine/decider.rs:192`, `engine/resolve.rs:119` and `:520`, `engine/reaction.rs:26`).
4. `SaveStakes` `eq` always returns true and reloads as `Concentration` (`engine/decider.rs:42`): carry the stakes beside the window.
5. A missing `held_cast` falls back to `Concentration`, so the holder never spends (`engine/reaction.rs:82`).
6. One function for `refuse_fear_approach` plus `unsourced_fear` (`engine/movement.rs:16`, `engine/resolve.rs:326`).
7. Name the prompt kinds once (`live/prompt.rs:126`, `live/history.rs:42`, `digest.rs:103`).
8. A `FailedSave` struct for the eight arguments of `resisted` (`engine/resist.rs:8`).

## Notes

- Skills: `tdd`, `codebase-design`, `code-review`.
- Items 3 to 8 overlap [221](221-tidy-how-magic-is-carried.md) on the save path. Do not run beside it.

## Resolution

<Filled in at close: the decision and the reason for it.>
