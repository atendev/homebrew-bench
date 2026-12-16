---
id: 053
title: "batch.rs: fight loop, log and assumptions behind three interfaces"
type: task
mode: AFK
status: open
blocked_by: [052]
claimed: false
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

