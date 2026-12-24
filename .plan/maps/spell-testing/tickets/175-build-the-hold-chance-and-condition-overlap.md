---
id: 175
title: Build the hold chance and condition overlap
type: task
mode: AFK
status: open
blocked_by: [172]
claimed: false
---

## Question

Build the hold chance `exp(-N(1-q))` on `ends_on_damage` and `until_save.on_damage` conditions, the highest-one rule for conditions landed by one roll, and the carried-factor subtraction, as policy v19.

## Notes

- Source: [160 Value of conditions that end on damage or overlap](160-value-of-conditions-that-end-on-damage-or-overlap.md) (report: ../assets/160-value-of-conditions-that-end-on-damage-or-overlap-report.md); the rules and known biases are under its Resolution.
- No `RULES_EPOCH` bump, no rules vintage step, no new ADR. Records: an ADR 0012 paragraph with the biases, and **Hold chance** in `CONTEXT.md`. Remove `wakes_at_once` and the `choice_variant` flag that feeds it; keep the nesting guard.
- `save_count_value` must value the whole list in each state (held, ended, converted).
- Tests: Sleep on a lone target with allies next is worth little, and its full single turn with no ally between; with another able opponent only an ally's area action discounts it; Sleep, Hypnotic Pattern and Hideous Laughter each count one turn; Poisoned plus Frightened counts 0.25, and Frightened on a Poisoned creature 0; `on_damage` with `advantage` holds less than `normal`, and both more than `ends_on_damage`; a Charmed top-ranked target is focused; a choice variant and a plain plan give one condition the same value; the `save_count` balance.
- Policy v19 stales every baseline row, so **the full regen needs the user's say-so**. Run one shared regen with [173](173-switch-the-dominate-spells-to-damage-triggered-saves.md) and [177](177-build-one-damage-event-per-source.md).
- [159](159-build-eyebite-entry.md) is not blocked by this; whichever lands second keeps the general carried rule.

## Resolution

<Filled in at close: the decision and the reason for it.>
