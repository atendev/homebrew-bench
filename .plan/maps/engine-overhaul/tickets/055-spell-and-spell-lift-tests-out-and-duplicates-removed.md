---
id: 055
title: "spell.rs and spell_lift.rs: tests out and duplicates removed"
type: task
mode: AFK
status: closed
blocked_by: [020, 025]
---

## Question

Two smaller files need lighter work. `spell.rs` is two thirds tests. `spell_lift.rs` copies three functions from elsewhere.

## Done when

- [x] `spell.rs`'s tests (557-1698 at 1177f6e) live in `spell/tests.rs`, moved in their own commit. The production half (1-556) is unchanged.
- [x] Each of these has one implementation: `check_assumptions` (`spell_lift.rs:549-563`), a copy of `batch::prepare` (`batch.rs:742-761`); `replay_command` (`spell_lift.rs:679-694`), a copy of `batch.rs:776-803`; `unmeasured_row` (`spell_lift.rs:497-518`), a copy of `measured_row` (`:458-477`).
- [x] `bench batch --test-spell sleep --fights 2 --out <scratch>` gives identical output and an identical replayed sample before and after.
- [x] The spells equality pass is identical. Tests pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (smaller files).
- `effect.rs` gets no type split. [One effect-tree walker](057-one-effect-tree-walker.md) is its fix.
- `spell.rs:363` (`check_target_count` calls `engine::cast_effects`, so the data layer depends on the engine) is handled in [Split pre_cast and move the target rules to the rules side](065-split-pre-cast-and-move-the-target-rules.md).
- `batch::prepare` lives in `batch/assumptions.rs` if ticket 053 has landed. Find it by name.
- Baseline: moves no numbers. No regen.

## Resolution

The tests (58) now live in `spell/tests.rs`, moved in their own commit; `spell.rs` keeps its production half. `check_assumptions`, `replay_command` and `unmeasured_row` were not literal copies. Each duplicated piece of logic now has one implementation: `batch::check_spell_clause_paths`, `batch::push_run_flags` and `batch::push_lighting_and_invocation` (shared with batch's own `prepare` and `replay_command`), and `empty_row` for `measured_row` and `unmeasured_row`. The outer functions stay because their behaviour differs; merging would change error order and batch's replay string. `bench batch --test-spell sleep --fights 2` output and replayed sample are identical before and after, and the spells table at `--fights 1 --threads 4` is byte-identical. No regen. Report: `assets/055-spell-and-spell-lift-tests-out-and-duplicates-removed-report.md`.

Decision line: spell.rs tests moved to `spell/tests.rs`; the duplicated logic in `spell_lift.rs` now has one implementation shared with `batch`, with `check_assumptions` and `replay_command` kept as thin callers because they are not copies. No number moved.

Timing: wall 14m, active 14m, user 0s, wait 0s, blocked 0s | setup 12m, audit 2m (1 round) | tools 42 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 103k | cost $1.12 sonnet-5-5 + $0.01 haiku-5-5
