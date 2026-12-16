---
id: 039
title: "engine.rs: concentration, summon, repeat-save and duration modules"
type: task
mode: AFK
status: open
blocked_by: [038]
claimed: false
---

## Question

Move four more clusters out of `engine.rs`. A pure move.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Concentration | 3997-4017, 4057-4128 | `engine/concentration.rs` |
| Summons | 288-338, 1445-1471, 2143-2207, 4019-4055 | `engine/summon.rs` |
| Repeat saves | 1149-1177, 3107-3272 | `engine/repeat_save.rs` |
| Durations | 2494-2525, 2675-2748, 2864-3020 | `engine/duration.rs` |

## Done when

- [ ] The four files exist and the listed functions are gone from `engine.rs`.
- [ ] `git diff --color-moved=zebra` shows only moved blocks, `mod` and `use` lines, and visibility words.
- [ ] Test names and pass count are unchanged.
- [ ] The curve equality pass and the spells equality pass are identical.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (engine table).
- The crate already has a top-level `summon.rs` (`crate::summon`). A child `engine/summon.rs` is legal but easy to confuse. Pick a clear name if it helps, and say which in the report.
- A real cycle crosses these files and is fine between sibling modules: `apply_damage` to `break_concentration` to `end_held` to `fire_on_end` to `resolve_effect`.
- [One effect-tree walker](057-one-effect-tree-walker.md) waits for this ticket, because it edits `tag_summon` and the scaling recursions in their new files.
- Baseline: moves no numbers. No regen.

## Resolution

