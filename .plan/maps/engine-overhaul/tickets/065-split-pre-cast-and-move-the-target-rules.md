---
id: 065
title: Split pre_cast and move the target rules to the rules side
type: task
mode: AFK
status: closed
blocked_by: [042, 048]
claimed: true
---

## Question

Three more import cycles tie the rules side to modules above it. Cut each by moving the rule parts down.

| Cycle | Sites at 1177f6e | Cut |
|---|---|---|
| engine and pre_cast | `engine.rs:158, 274`; `pre_cast.rs:44, 91, 144, 180` | declaration, start and the carried state go to the rules side; choosing the cast and its targets goes to the policy side |
| engine and cast_card | `engine.rs:1974`; `cast_card.rs:15-123, 277-300` | `TargetCount`, `rules_out` and `check_action_targets` go to the rules side |
| spell and engine | `spell.rs:363`: `check_target_count` calls `engine::cast_effects` | the data layer stops calling the engine |

## Done when

- [ ] No engine and pre_cast cycle, no engine and cast_card cycle, and `spell.rs` does not import the engine. A grep in both directions proves each.
- [ ] Equality pass on all three tables.
- [ ] `bench spell fireball` prints an identical cast card before and after. A live start with `--pre-cast` behaves as before.
- [ ] Tests pass. Tests that moved with the code keep their names.

## Notes

- Skills: `codebase-design`, `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A8 (pre-moves 2 and 3), Q11 (the `spell.rs` layering note), the seam survey.
- `pre_cast.rs` has 547 lines. Its tests at 233-456 use batch and live; they move to wherever those are visible.
- ADR 0022 and ADR 0024 describe pre-cast behavior. Nothing in them changes.
- Baseline: moves no numbers. No regen.

## Resolution

Split `pre_cast` into `engine/pre_cast.rs` (declaration, start, carried state) and the policy `pre_cast.rs`. `TargetCount`, `rules_out`, `check_action_targets` moved to `engine/targets.rs`. Spell scaling moved to `spell/scaling.rs`, so `spell.rs` no longer calls the engine. The three cycles are cut and the tables are byte-identical. Report: `assets/065-split-pre-cast-and-move-the-target-rules-report.md`.

Timing: wall 27m, active 25m, user 0s, wait 1m, blocked 0s | implement 18m, audit 5m (3 rounds), fix 38s, record 2m | tools 95 (7 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $2.89 sonnet-5-5 + $0.02 haiku-5-5
