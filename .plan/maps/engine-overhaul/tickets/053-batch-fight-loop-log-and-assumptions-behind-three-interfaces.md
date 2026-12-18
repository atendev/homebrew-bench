---
id: 053
title: "batch.rs: fight loop, log and assumptions behind three interfaces"
type: task
mode: AFK
status: closed
blocked_by: [052]
---

## Question

Finish splitting `batch.rs` into three modules with small interfaces: a fight loop, a monster report and assumptions. The baseline, panel and lift generators then depend on the fight loop only, and stop pulling in report code.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| Fight loop | 832-1118 | `batch/fight.rs` |
| `Log` and `tally_casts` | 1119-1353 | `batch/log.rs` |
| Assumptions and `prepare` | 348-560, 742-761 | `batch/assumptions.rs` |

## Done when

- [ ] `baseline.rs`, `spell_panel.rs` and `spell_lift.rs` import the fight loop (`run_fights`, `replay_fight`, `Log`) and nothing from the report module. A grep proves it.
- [ ] The monster report (findings, HTML, SRD facts) consumes `FightResult`s and does not reach into the loop.
- [ ] Equality pass on all three tables. A sample fight replays to a byte-identical log.
- [ ] Test names and pass count are unchanged.

## Notes

- Skills: `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: Q11 (batch table), A11. Conflict C10 in [merge notes](../assets/merge-notes.md).
- Today's tangle: `batch.rs:602-606, 1525` reach into baseline, and `baseline.rs:388, 420, 425` reach into batch. `run` calls `render_html` at `:665`.
- `tally_casts` moves as it is. [Structured engine events and plan kinds](059-structured-engine-events-and-plan-kinds.md) rewrites it.
- Tests still call `Log::new`, `take_turn` and `decided` through `use super::*`. Ticket 078 retargets them.
- The batch-only side channels on `EncounterState` are fog in the map. Note what you learn about them in the report.
- Baseline: moves no numbers. No regen.

## Resolution

`batch.rs` (1,515 to 694 lines) split into `batch/fight.rs` (the fight loop, `pub mod`), `batch/log.rs` (`Log`, `tally_casts`) and `batch/assumptions.rs` (assumptions, `prepare`, findings), moved as they were with `pub(super)` and `use` changes only. `baseline.rs`, `spell_panel.rs` and `spell_lift.rs` import `run_fights`, `replay_fight`, `FightChunks` and `fight_index` from `batch::fight`; they still use `batch::cell`, `unresolved`, `resolve_assumptions` and the shared data types, which are not report code. Equality: a replayed fight (log included) and a full `ogre --levels 3-5` report directory are byte-identical to the pre-change binary; `baseline verify --sample 4` passes on all three tables; the 1,061 test names and count are unchanged. Council single-mode: APPROVE, round 2, score 8, four minor problems declined. The batch-only side channels on `EncounterState` (`reactions.decider`, `player_dice.retarget_downed` and `picks`, `reactions.fault`, the always-true `StartSpec` flags) are noted in the report. Report: `assets/053-batch-fight-loop-log-and-assumptions-behind-three-interfaces-report.md`.


Timing: wall 11m, active 11m, user 0s, wait 0s, blocked 0s | implement 3m, audit 7m (1 round) | tools 41 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 126k | cost $1.41 sonnet-5-5 + $0.01 haiku-5-5
