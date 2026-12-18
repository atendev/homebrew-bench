---
id: 039
title: "engine.rs: concentration, summon, repeat-save and duration modules"
type: task
mode: AFK
status: closed
blocked_by: [038]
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

Done as a pure move. `engine.rs` loses 741 lines to `engine/concentration.rs`, `engine/summoned.rs` (named so to stay clear of `crate::summon`), `engine/repeat_save.rs` and `engine/duration.rs`. Moved blocks are byte-identical apart from `pub(super)` on formerly private functions. Lib 1,059 pass, calibration 7, cli 50; `baseline check --spells` 0 stale; `verify --sample 12` ok. No regen. Council: APPROVE, round 1, 9/10. Report: [039 report](../assets/039-engine-concentration-summon-repeat-save-and-duration-modules-report.md).

Timing: wall 10m, active 10m, user 0s, wait 0s, blocked 0s | implement 10m, audit 50s (1 round) | tools 28 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 96k | cost $0.98 sonnet-5-5
