# Ticket 050 decision report: live.rs tests, log lines, roster and command types out

Result: pure move. `live.rs` went from 3,667 lines to 864. Council: single seat (claude), APPROVE 8 in round 1.

## Decisions

1. **Where Applied and Held live.** Options: keep in the root, or make fields `pub(super)`. Chose root. Child modules see their parent's private items, so no visibility change was needed. Made by the implementer. Audit: approved.
2. **Visibility words.** Moved functions became `pub(super)`. `Command::reason` and `Command::user_dice` also became `pub(super)`, because the root calls them. `Command` and `LiveError` are re-exported with `pub use`, so `live::Command` and the CLI path are unchanged.
3. **Line ranges.** The ticket's line numbers were from commit 1177f6e. At the branch head the file had 3,667 lines, so ranges were re-found by function name: command and error types (`Command` through `From<EngineError>`), log lines (`prompt_line`, `event_line`, `assumption_tag`, plus `rule_tag` and `compact`), roster (`add_combatant`, `atomically`, `remove_combatant`, `forget_combatant`). `band_word`, `remaining_speed` and `roll_expression` stay in the root.
4. **Test layout.** `live/tests.rs` holds the shared imports and helpers, with 14 topic files in `live/tests/` (casts, summons, replay, initiative_assumptions, movement_and_prompts, overrides, legendary, lighting, reactions, saved_states, spell_windows, settings, homebrew, refolds). Helpers used by more than one topic (`STRIKER`, `GOBLIN`, `lines_of`, `old_state`, `reaction_spec`, `take`, `decline`, `swing`, `CASTER_FILE`) moved into `tests.rs`. Test bodies were dedented four spaces. Save files load through `CARGO_MANIFEST_DIR`, so their paths are unchanged.
5. **Imports.** Non-test modules use explicit imports; the root's now-unused imports were removed.

## Evidence

- Sorted bare test names before and after are identical (1,060 in bench-core lib, 101 in `live::`). `cargo test live::` passed 101.
- `git diff --color-moved=dimmed-zebra --color-moved-ws=allow-indentation-change`: the only non-moved lines are `mod`, `use` and `pub use` lines, import trims and `pub(super)` words.
- `bench` rebuilt unchanged. The `vb` live journey (start, move, attack, state, undo, attack, end-turn, replay, log, end) passed, and replay reported `matches: true`.

## Audit

Claude seat (single-mode): APPROVE 8, round 1.

Declined minor problem: the seat noted the journey log text was not in its evidence file. Declined: the journey ran and passed, and the move diff shows no log text changed.
