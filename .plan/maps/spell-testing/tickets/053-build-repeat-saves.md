---
id: 053
title: Build repeat saves
type: task
mode: AFK
status: open
blocked_by: [037]
claimed: true
---

## Question

Build the repeat saves decided in [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md), behind a new `settings.repeat_saves`.

## Notes

- Read the "Decisions" and "Build notes" in the Resolution of [Repeat save DC and modifier repeat saves](038-repeat-save-dc-and-modifier-repeat-saves.md) and follow them.
- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Blocked by [Build flat save bonuses](037-build-flat-save-bonuses.md), because both edit `process_repeat_saves`.
- Decision report of the source ticket: [../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md](../assets/038-repeat-save-dc-and-modifier-repeat-saves-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/repeat-saves-auto-mode`, base 1f66503. Exploration only, no code yet. No audit round run. Read first: ticket 038's Build notes, then these sites (`bench-core/src/`).

Left, in order:

1. Tests first, `engine.rs`: helpers `fx` 4216, `saver_with` 7073, `save_by` 7080, `clause_encounter` 7481 (for a `dc: 0` cast); repeat save tests near 7764-7920.
2. `effect.rs`: `dc` on `UntilSave` (288); walker beside `holds_triggering_attack` (695), `under_save` true only for direct `on_failure` elements.
3. Call it from `stat_block.rs` `refuse_roll_modifier` (464, covers traits) and `spell.rs` `checked_effects` (213) plus `delayed` (`effect` and `delay`).
4. `ConditionInstance.source_ability` (`encounter.rs:43`). `replace_all` on `ends_on_damage: false, started_round: 0 }` hits only condition literals; fix others by compiler. `UntilSave` literals: `engine.rs` 7184, 7789, 7914.
5. `settings.repeat_saves` (`encounter.rs:269`); set beside `flat_save_bonuses` in `batch.rs`, `live.rs` (238, 390, 1400, tests 3010), `bench/src/main.rs:648`.
6. `engine.rs`: copy `source_ability` at 656 only when on; record `save.dc` at 849; `process_repeat_saves` (2370): shared one-roll helper, grouped path when on (conditions, then modifiers by `bearer()`), roll all, remove by index, `fire_on_end`, save `state.rng`. Message `(no DC recorded, DC 10)`.
7. Docs: `CONTEXT.md`, ADR 0005, spell-intake reference, CHANGELOG (saves with a bare `until_save` stat block stop loading), version 0.1.56.
8. Regenerate curve, panel, spell lift (`--threads 4`); expect only `engine_version` to move.

Public view: leave DC visible (ADR 0006 hides no DCs).
