# 038 engine.rs: scaling, rolls and damage modules, decision report

## What moved
`engine.rs` fell from 4,215 to 3,316 lines. Three new files hold the moved blocks, each starting with `use super::*;`:

| File | Lines | Holds |
|---|---|---|
| `engine/scaling.rs` | 370 | `cast_level` to `add_targets`, `casts_in` to `target_cap`, `check_target_cap`, `CastContext` to `bind_effect` |
| `engine/rolls.rs` | 390 | `disposition` to `walk_speed` (dispositions, sight, lighting, modifier sums, the `pub(crate)` wrappers in that range) |
| `engine/damage.rs` | 148 | `apply_damage`, `soak_temp_hp`, `die_from_massive_damage`, `damage_applies`, `adjust_damage` |

## Decisions

1. **Resolve ranges to functions.** Question: the ticket's line numbers date from 1177f6e. Options: trust the numbers, or map to function names. Choice: names, per the map's Line numbers rule, found by listing `fn` lines at 1177f6e and in the current file. Made by the implementer. The old ranges ended exactly at the function boundaries named above.
2. **How to move.** Options: hand edits, or a script that cuts from a first function to a last function with its doc comments and attributes. Choice: a throwaway script, then a check that the sorted removed lines equal the sorted added lines once `pub(super) ` and the `use super::*;` header are stripped. The check came out empty. Made by the implementer.
3. **Root re-exports.** Options: named `use` lists, or globs. Choice: `pub use scaling::*;` (keeps `crate::engine::cast_level` and the other `pub` paths), `pub(crate) use rolls::*;` and `pub(crate) use damage::*;` (keep the `pub(crate)` paths that `tactics` and the tests use). Globs avoid a long list that later tickets would edit again. Made by the implementer. The first `use damage::*;` was private and broke `tactics` tests; it became `pub(crate)`.
4. **Visibility.** Every private top-level item moved as `pub(super)`. Two more words were needed: `Within::reaches` and the six `CastContext` fields, which `engine.rs` and `engine/tests/summon.rs` reach. Items already `pub` or `pub(crate)` kept their visibility. No logic edit.
5. **Items that stay.** `check_action_caps` and `check_step_caps` sit between two moved blocks but are not in the ticket's ranges, so they stay. The auditor called this a judgment call, not a defect.
6. **Equality pass.** The ticket asks for the curve equality pass. Choice: `bench baseline verify --sample 6 --seed 38` (18 rows across curve, panel and spell-lift) and `--table curve --sample 40 --seed 3838`, on the `fast` binary. All rows identical, none moved. A full re-simulation of the tables is a regen-sized job and was not run.
7. **Deslop.** The diff is a pure move, so there was nothing to remove.

## Evidence
- `cargo check -p bench-core --lib --tests`: no errors or warnings.
- `cargo test --workspace`: all pass; `bench-core` lib 1,059 passed, 2 ignored. No test file changed and no `#[test]` is in the new files, so names and count are unchanged by this ticket.
- `git diff --color-moved=zebra`: only moved blocks, the three `mod` lines, the three `use` lines and visibility words.

## Audit
Council in single mode (Claude seat; gemini and gpt out of quota). Round 1: APPROVE, 8.
Minor problems declined or answered:
- Moved bodies compared by eye only: answered by the sorted-line identity check above.
- Curve equality pass was a sample: answered by the second, 40-row sample and decision 6.
- The count of nine export wrappers could not be confirmed from the diff: count-only, visibility unchanged. Declined.
- `check_action_caps` and `check_step_caps` stay: decision 5. Declined.

## Surfaced
None.
