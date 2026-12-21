---
id: 158
title: Build choose-one effects
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

Build the `choose_one` effect per 117's Resolution, item 1 of "Tickets to add". Move Blindness/Deafness onto it. The check that refuses a choice in a `casting_time: reaction` spell goes at spell load, not in `check_block_casts` (a minor audit problem 117 declined).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [117 Eyebite retarget each turn](117-eyebite-retarget-each-turn.md) (scope under "Tickets to add").
- Regen ticket: regenerate only the spell-baseline rows `bench baseline status` names, once at the end. If it names more than the edited and new spells, stop and ask. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>
