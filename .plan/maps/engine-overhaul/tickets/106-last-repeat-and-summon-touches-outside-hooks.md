---
id: 106
title: "Last repeat and summon touches outside hooks"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Ticket 068 moved the repeat and summon feature logic behind hooks but left three touches outside them: the summon vanish in `die_outright`, the turn-start arm in `repeat_save.rs` (about line 313), and the `pre_cast_spell` repeat touch in `cast.rs` (about line 53). Move each behind the matching hook, or say in the report why one must stay.

## Done when

- [ ] The three touches sit behind hooks in `engine/hooks.rs`, or the report names why not.
- [ ] Equality pass on all three tables and a canary sample passes.
- [ ] Tests unchanged and pass.
- [ ] Live journey passes.

## Notes

Skills: tdd, deslop, verify-homebrew-bench. Source: [068 report](../assets/068-feature-hooks-for-casts-and-damage-report.md). Baseline moves no numbers, no regen.

## Resolution

<Filled in at close: the decision and the reason for it.>
