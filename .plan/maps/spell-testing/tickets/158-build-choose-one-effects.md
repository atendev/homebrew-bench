---
id: 158
title: Build choose-one effects
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Build the `choose_one` effect per 117's Resolution, item 1 of "Tickets to add". Move Blindness/Deafness onto it. The check that refuses a choice in a `casting_time: reaction` spell goes at spell load, not in `check_block_casts` (a minor audit problem 117 declined).

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [117 Eyebite retarget each turn](117-eyebite-retarget-each-turn.md) (scope under "Tickets to add").
- Regen ticket: regenerate only the spell-baseline rows `bench baseline status` names, once at the end. If it names more than the edited and new spells, stop and ask. Never run beside another regen ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/choose-one-effects-auto-mode-2c` (from `-2b` at `f3b6d86`), the `wip:` commit before this one. No audit round yet (next is round 1). Phase: implement, nearly done.

**Done.** All engine, planner, live and data work (see `git diff d005944`). Batch `prepare` calls `check_block_casts` on monster and party. ADR 0005 bullet, intake and live-mode text, `CONTEXT.md` already had the term. Tests: `live/tests/choices.rs`, plus cases in `pre_cast.rs`, `batch/tests.rs`, `tactics/tests.rs`, `spell/tests.rs`. `cargo test --workspace` passes (lib 1122).

**Left, in order.**
1. `scripts/slow-tests.sh`.
2. `target/fast/bench baseline status` (JSON, large: print only `data.rows`, `data.spell_panel`, `data.reasons`; first look showed 2 `rows` keys, 5 `spell_panel` keys, 0 `reasons`). Regen only stale spell rows via `scripts/regen.sh` (stop if more than the edited ones). Judge `RULES_EPOCH` (no shipped row should change except Blindness/Deafness).
3. deslop, council audit (base `wayfinder/spell-testing-master`), report, PR, resolution, Timing close.

**Read first.** 117 Resolution; `bench-core/src/choice.rs`.
