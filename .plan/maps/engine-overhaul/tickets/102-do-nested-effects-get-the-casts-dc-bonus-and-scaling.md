---
id: 102
title: "Do nested effects get the cast's DC, bonus and scaling?"
type: task
mode: AFK
status: closed
blocked_by: []
---

## Question

`bind_effect`, `add_dice` and `add_modifier` skip the `on_hit`, `on_failure` and `on_end` lists. Do nested effects get the cast's DC, bonus and scaling elsewhere, or is this a latent gap? Read `assets/057-one-effect-tree-walker-report.md` first (decision 4).

## Done when

- [ ] The answer is written down, with a test that pins it.
- [ ] If it is a gap, the fix is surfaced as a rules change: `RULES_EPOCH` bumped (ADR 0033) and the regen budgeted in the ticket.
- [ ] Tests pass. No committed row moves unless the epoch is bumped.

## Notes

- Source: surfaced by [One effect-tree walker](057-one-effect-tree-walker.md).
- Skills: `deslop`, `verify-homebrew-bench`.

## Resolution

Nested effects do not get the cast's DC, bonus or scaling: a latent gap, and no row moves. `bind_effect`, `add_dice` and `add_modifier` never enter `on_hit`, `on_failure` or `on_end`, and nothing downstream fills in the DC. No catalog spell nests an effect that needs binding. Pinned by `engine/tests/nested_binding.rs`. The fix is a rules change, surfaced as a new ticket (RULES_EPOCH bump, full regen about 46 min, needs the user's say-so). Report: [102 report](../assets/102-do-nested-effects-get-the-casts-dc-bonus-and-scaling-report.md).

Timing: wall 13m, active 10m, user 0s, wait 2m, blocked 0s | implement 1m, audit 9m (4 rounds), fix 1m | tools 74 (17 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 127k | cost $1.67 sonnet-5-5 + $0.03 haiku-5-5
