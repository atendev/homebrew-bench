---
id: 159
title: Build Eyebite entry
type: task
mode: AFK
blocked_by: [158, 143]
---

## Question

Build the Eyebite entry per 117's Resolution, item 2 of "Tickets to add": the saver bar, marginal value, target ranking, dismissal, `--choose` on the live `repeat`, the entry and the ADR 0030 amendment.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [117 Eyebite retarget each turn](117-eyebite-retarget-each-turn.md) (scope under "Tickets to add").
- Regen ticket: regenerate only the spell-baseline rows `bench baseline status` names, once at the end. If it names more than the edited and new spells, stop and ask. Never run beside another regen ticket.
- From [190](190-build-stat-block-auras.md): 209 already widened `immunity_after_success` to stat block abilities (`check_immunity`, `effect.rs`), but not to spells, so this ticket must widen it for repeating spells.
- From [162](162-forced-dash-of-a-frightened-creature.md), 162's Panicked shape replaces 117's sketch: read "Notes for other tickets" there (`frightened` until end of next turn with `while` actions none; limits and value changes). Also touches `check_immunity`, like [209](209-build-save-immunity-on-stat-block-abilities.md).

## After the engine overhaul

209 already widened `immunity_after_success` for stat block abilities, not spells. Use 162's Panicked shape, not 117's.

## Resolution

<Filled in at close: the decision and the reason for it.>
