---
id: 103
title: "Bind and scale effects nested in on_hit, on_failure and on_end lists"
type: task
mode: AFK
status: open
blocked_by: []
claimed: false
---

## Question

`bind_in_place`, `add_dice` and `add_modifier` never enter the `on_hit`, `on_failure` and `on_end` lists, and nothing else fills in the cast's DC, bonus or scaling for an effect nested there (ticket 102, pinned by `engine/tests/nested_binding.rs`). Fold the three over `Effect::children_mut()` so a nested effect is bound and scaled like a top-level one.

## Done when

- [ ] The three functions visit nested effects, and the 8 pinning tests in `nested_binding.rs` flip to the new behavior.
- [ ] `RULES_EPOCH` goes from 1 to 2 (ADR 0033), and the regen is budgeted: a full regen is about 46 min at `--threads 4` and needs the user's say-so.
- [ ] Tests pass.

## Notes

- Source: surfaced by [Do nested effects get the cast's DC, bonus and scaling?](102-do-nested-effects-get-the-casts-dc-bonus-and-scaling.md). Report: `assets/102-do-nested-effects-get-the-casts-dc-bonus-and-scaling-report.md`.
- No catalog spell nests an effect that needs binding today, so this may wait until a spell does. Not on the critical path.
- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.

## Resolution
