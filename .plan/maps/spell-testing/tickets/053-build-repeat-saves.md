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

Branch `t3/build-repeat-saves-auto-mode`, code at 8afcc06. Code and tests done; `cargo test` passes. No audit round run (next is round 1). Second thread; phase was `implement`.

Done: `until_save.dc`, `ConditionInstance.source_ability`, `settings.repeat_saves` (set by `bench start` and batch), DC binding in `resolve_save`, grouped repeat saves, load check (`Effect::check_repeat_dc`, stat blocks and spell `effects`/`delayed`), engine and load tests.

Left, in order:

1. `live.rs` tests: add `repeat_saves` asserts to `an_old_state_leaves_long_durations_off_and_a_new_one_records_it` (~3000-3018); add a replay test with the setting off (state with an `until_save` condition set by override, replay matches), model `replay_matches_and_finds_divergence` (~1583).
2. Docs: "Repeat save" term in `CONTEXT.md`, ADR 0005, spell-intake reference, CHANGELOG (a saved encounter or homebrew file with a bare `until_save` stops loading), version 0.1.56.
3. Regenerate curve, panel, spell lift (`--threads 4`); expect only `engine_version` to move; name any cell that does.
4. Council audit, report, resolution (Surfaced: repeat save timing; concentration-plus-save duration; convert SRD entries to `until_save`, per ticket 038 decision 8).

Public view: leave DC visible (ADR 0006 hides no DCs).
