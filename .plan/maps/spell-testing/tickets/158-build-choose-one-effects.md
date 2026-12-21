---
id: 158
title: Build choose-one effects
type: task
mode: AFK
status: closed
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

`choose_one` is built as 117 item 1 describes, and Blindness/Deafness is on it (`blinded` first). An ability with a choice is checked and planned as one ordinary variant per option. A reaction spell with a choice is refused at spell load; a choice reached from a trait, reaction, legendary action or `on_hit` is refused in `check_block_casts`, which batch now calls. Only the 8 Blindness/Deafness lift rows were stale; their values did not change, and `RULES_EPOCH` was not bumped. PR #75. Decision report: [../assets/158-build-choose-one-effects-report.md](../assets/158-build-choose-one-effects-report.md).

Timing: wall 1h07m, active 41m, user 0s, wait 0s, blocked 0s | setup 21m, implement 12m, audit 6m (2 rounds) | tools 139 (9 subagent) | limits 0, compactions 0, handoffs 4 | ctx peak 188k | cost $5.47 sonnet-5-5 + $0.83 opus-5-5
