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

Branch `t3/choose-one-effects-auto-mode`, WIP commit before this one. No audit round yet (next is round 1). `cargo check -p bench-core` passes; no tests written or run. Tag for Timing: implement.

**Done.** `Effect::ChooseOne`, `splice`/`chosen`/`variants`/`first_choice`/`check_choices` in `effect.rs`; spell and stat block load checks (per variant), reaction spell and scaling refusals; new `choice.rs` (`reach`, block rules, wired into `check_block_casts`); `value.rs` takes the best option; `resolve.rs` errors on an unspliced choice.

**Left, in order.**
1. Engine: `choice: Option<String>` (serde default) on `StepRequest::Action`; transient `#[serde(skip)]` field on `EncounterState` (like `by_spell`); `resolve_action` requires/refuses it via `choice::reach`, emits an event with the id, splices top effects. Also splice in `commit_cast` (per written element, so `rolled` indexes hold) and `resolve_nested_action`.
2. Planner: wrap `plan_for`/`plan_for_inner` to plan each option with a spliced book (spliced spells first in `homebrew`) and block; `Plan.choice`, ties keep first; `batch/fight.rs` passes it. In variant only, `ends_on_damage` is worth 0 without another opponent able to act (one helper).
3. Batch start calls `check_block_casts`; `pre_cast::ready` refuses choice spells.
4. Live: `Command::Action.choose`, CLI `--choose`, unknown/missing lists options; `live/history.rs` `fold` fills first option (also a stored held request in `respond`); cast card prints options; `TargetCount::of` handles top-level choice.
5. Blindness/Deafness onto `choose_one` (blinded first), clause dropped; ADR 0005 bullet; intake text.
6. Tests listed in 117's "Tickets to add" 1; regen only stale rows.

**Read first.** 117 Resolution; `choice.rs`; `engine.rs` `resolve_action`; `engine/cast.rs`; `tactics/plan.rs`.
