---
id: 065
title: Split pre_cast and move the target rules to the rules side
type: task
mode: AFK
status: open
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


## Handoff

Branch `t3/split-pre-cast-target-rules`. Commits: cec71fc1 (the split) and a fix commit after it (HEAD).

Done:
- `engine/pre_cast.rs` (declaration, start, `lasts`, `ready`, `inner`, carried state), `engine/targets.rs` (`TargetCount`, `rules_out`, `check_action_targets`, `block_of`, `sections`) and `spell/scaling.rs` (scaling fns returning `Result<_, String>`, wrapped in `engine/scaling.rs`). `pre_cast.rs` keeps `PreCast`, `cast`, `targets`, and re-exports `lasts` and `Declaration`.
- Callers repointed (live.rs, tactics.rs, tactics/read.rs). cargo check clean; bench-core lib tests 1139 pass; other workspace tests pass; `baseline status` 0 stale.
- Equality pass: curve, panel, spells `--full --fights 1 --threads 4` byte-identical before/after; `bench spell fireball` identical. Scratch in `/tmp/claude-1000/eq/` (may be gone; before/after binaries `bench-before`, `bench-after`, script `run.sh`). The fix commit changed only `check_action_targets` (kept the card's actions/bonus/reactions `sections`), so rerun fireball and spells equality only if cheap.

Council: two seats (claude haiku, gemini-4-neon via delegate_task), auto mode. Round 1 dispatched on cec71fc1. Claude seat: DISAPPROVE 6, blocking `check_action_targets` used `stat_block::sections` (adds traits and legendary) — FIXED in the fix commit; minor (spell.rs scaled_effects+target_cap equal to `cast_effects(None)`, which only binds with a block) — rebut. Gemini seat: still running at handoff, thread titled "Council gemini seat 065 r1"; its verdict is unread. Rounds used: 1.

Left:
1. Read the gemini round 1 reply (task_status on its task, or t3_thread_read).
2. Round 2 audit with both seats on `/tmp/claude-1000/eq/065-r2.diff` (53 lines, the fix) plus ledger rows.
3. `deslop` pass (base `wayfinder/engine-overhaul-master`): check `engine/pre_cast.rs` for redundant imports (ModifierBearer etc. already in `use super::*`).
4. Decision report to `assets/065-split-pre-cast-and-move-the-target-rules-report.md`, resolution in this file, Decisions line, timing close, push. No Co-Authored-By.

Read first: engine/pre_cast.rs, engine/targets.rs, spell/scaling.rs, the fix commit diff.

Gemini round 1 reply (read at handoff): DISAPPROVE 6. (1) blocking: the tree on disk differs from the diff file, because the fix commit landed first. Stale, answered by the fix commit. (2) blocking: no before/after CLI evidence for a live start with `--pre-cast`. Run `bench start --pre-cast` with the before and after binaries (a long spell such as `mage-armor`-like homebrew, see pre_cast.rs tests for a fixture) and compare, or point to the pre_cast.rs tests that drive `live::start`. (3) minor: two TargetCount tests in cast_card.rs test `of` directly, so moving them to `engine/targets.rs` would suit. Rounds used: 1.
