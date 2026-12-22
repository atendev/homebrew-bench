---
id: 098
title: "Fold the batch-only start channels into a batch-mode value on StartSpec"
type: task
mode: AFK
status: closed
blocked_by: [059]
claimed: true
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

`StartSpec` now carries `batch: Option<BatchMode>` (the reaction decider; `retarget_downed` follows from it). `Template::start` applies it after initiative, so the fight loop no longer touches `EncounterState` after `start`; `templates` and `start_spec` take the policy constants. `execute` returns a `PlanError { spent, error, fault }` and `Log::plan_failed` reads the fault from it, not from `state.reactions.fault`. The engine still writes that field while an error unwinds (`blame_reaction`); only `execute` reads it. No engine file touched. Equality: curve, spell-panel and spell-lift byte-identical at `--fights 1 --threads 4`; `bench batch` out folders and `--fight N` replays byte-identical on four monsters. `cargo test` 1223 pass, no test added or removed. No regen, no `RULES_EPOCH` bump. Council round 2 approved (claude 9, gemini 9; gpt out of quota). Report: `assets/098-fold-the-batch-only-start-channels-into-startspec-report.md`.

Timing: wall 24m, active 22m, user 0s, wait 2m, blocked 0s | setup 1m, implement 19m, audit 2m (1 round), fix 1m | tools 52 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 138k | cost $1.75 sonnet-5-5 + $0.01 haiku-5-5
