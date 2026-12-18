---
id: 098
title: "Fold the batch-only start channels into a batch-mode value on StartSpec"
type: task
mode: AFK
status: open
blocked_by: [059]
claimed: false
---

## Question

Ticket 053 found that the fight loop sets `reactions.decider` and `player_dice.retarget_downed` on `EncounterState` after `start`, and that the engine writes `reactions.fault` only so `Log::plan_failed` can read it. Fold `retarget_downed` and the `ReactionDecider` into a batch-mode value on `StartSpec`, and give `reactions.fault` an explicit return instead of a side channel.

## Done when

- [ ] The loop no longer pokes `EncounterState` after `start`; the batch mode arrives through `StartSpec`.
- [ ] `reactions.fault` reaches `Log::plan_failed` by an explicit return.
- [ ] Replay and report output are byte-identical to the binary before the change.
- [ ] Equality pass on all three tables. Test names and pass count are unchanged.

## Notes

- Source: surfaced by [batch.rs: fight loop, log and assumptions behind three interfaces](053-batch-fight-loop-log-and-assumptions-behind-three-interfaces.md); its report lists the side channels (about nine always-true `StartSpec` flags are set only by batch and `bench start`).
- Blocked by [Structured engine events and plan kinds](059-structured-engine-events-and-plan-kinds.md), which rewrites `tally_casts` and the event path this touches. Related: [Encounter settings replace the start flags](060-encounter-settings-replace-the-start-flags.md).
- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.

## Resolution
