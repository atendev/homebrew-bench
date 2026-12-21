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

Branch `t3/choose-one-effects-auto-mode-2b` (from `-1` at `a56e4a6`), the `wip:` commit before this one. No audit round yet (next is round 1). `cargo check --workspace --all-targets` is clean; no tests written or run. Phase: implement.

**Done.** Schema, load checks, `choice.rs`. Engine: `StepRequest::Action.choice`, transient `EncounterState.choice`, splice in `resolve_action`, `commit_cast` and `resolve_nested_action`, `choice` event. Planner: per-option variants in `plan_for_inner`, `Plan.choice`, `wakes_at_once`. Live: `Command::Action.choose`, CLI `--choose`, old-save fill in `fold` and `respond`. `pre_cast::ready` refusal, cast card note, `TargetCount::of`. Blindness/Deafness data moved, choice clause dropped.

**Left, in order.**
1. Batch start calls `check_block_casts` (`batch.rs`, or `batch/assumptions.rs` `prepare`).
2. ADR 0005 bullet; intake text in `.agents/skills/homebrew-bench/`; `CONTEXT.md` if missing.
3. Tests from 117 "Tickets to add" 1; update the `blindness-deafness` row at `bench-core/src/spell/tests.rs:475`; full test run; `scripts/slow-tests.sh`.
4. `bench baseline status`; regen only stale spell rows (stop if more than the edited ones). Judge whether `RULES_EPOCH` needs a bump (no shipped row should change except Blindness/Deafness).
5. deslop, council audit, report, PR, resolution, Timing close.

**Read first.** 117 Resolution; `choice.rs`; `tactics/plan.rs`; `engine.rs` `resolve_action`.
