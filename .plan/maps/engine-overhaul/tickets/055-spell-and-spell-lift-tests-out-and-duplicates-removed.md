---
id: 055
title: "spell.rs and spell_lift.rs: tests out and duplicates removed"
type: task
mode: AFK
status: open
blocked_by: [020, 025]
claimed: false
---

## Question

Two smaller files need lighter work. `spell.rs` is two thirds tests. `spell_lift.rs` copies three functions from elsewhere.

## Done when

- [ ] `spell.rs`'s tests (557-1698 at 1177f6e) live in `spell/tests.rs`, moved in their own commit. The production half (1-556) is unchanged.
- [ ] Each of these has one implementation: `check_assumptions` (`spell_lift.rs:549-563`), a copy of `batch::prepare` (`batch.rs:742-761`); `replay_command` (`spell_lift.rs:679-694`), a copy of `batch.rs:776-803`; `unmeasured_row` (`spell_lift.rs:497-518`), a copy of `measured_row` (`:458-477`).
- [ ] `bench batch --test-spell sleep --fights 2 --out <scratch>` gives identical output and an identical replayed sample before and after.
- [ ] The spells equality pass is identical. Tests pass.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (smaller files).
- `effect.rs` gets no type split. [One effect-tree walker](057-one-effect-tree-walker.md) is its fix.
- `spell.rs:363` (`check_target_count` calls `engine::cast_effects`, so the data layer depends on the engine) is handled in [Split pre_cast and move the target rules to the rules side](065-split-pre-cast-and-move-the-target-rules.md).
- `batch::prepare` lives in `batch/assumptions.rs` if ticket 053 has landed. Find it by name.
- Baseline: moves no numbers. No regen.

## Resolution

