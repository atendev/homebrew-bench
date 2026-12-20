---
id: 102
title: "Do nested effects get the cast's DC, bonus and scaling?"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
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
