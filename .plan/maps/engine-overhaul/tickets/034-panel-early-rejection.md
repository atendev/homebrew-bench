---
id: 034
title: Panel early rejection
type: task
mode: AFK
status: open
blocked_by: [019, 028]
claimed: false
---

## Question

Only if [Early stopping for panel cells and the curve](028-early-stopping-for-panel-cells-and-the-curve.md) said yes to panel cells. Otherwise close this ticket as out of scope with a line in the map.

Stop a panel cell once the interval chosen in ticket 028 lies wholly outside the 40 to 80% band. Cells still in contention run all 100 fights.

## Done when

- [ ] The members chosen equal the committed panel exactly. If they differ, stop and report.
- [ ] A full panel pass into a scratch path is timed (about 43 CPU-min at the audit; expected 10 to 15) and recorded in `assets/timings.md`.
- [ ] Stored cell rows carry the fight count they actually ran, and the stale check and the canary both handle a cell that stopped early.
- [ ] ADR 0020 has the note agreed in ticket 028.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: A10 (panel part).
- Files: `spell_panel.rs:297-334` (`generate`), the cell store from ticket 019.
- Run a cell's fights in chunks in seed order, so a cell that goes the distance has exactly today's 100 fights.
- "Each panel member fights 100 times in every row" (ADR 0020) stays true: members are cells that ran all 100.
- Baseline: one panel pass. The cell store changes (fewer fights in rejected cells). Members and lift rows must not move.

## Resolution

