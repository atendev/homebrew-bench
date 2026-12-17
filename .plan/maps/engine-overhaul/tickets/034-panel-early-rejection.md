---
id: 034
title: Panel early rejection
type: task
mode: AFK
status: closed
blocked_by: [019, 028]
---

## Question

[Early stopping for panel cells and the curve](028-early-stopping-for-panel-cells-and-the-curve.md) said yes to panel cells, behind a value floor. Its Resolution fixes the rule: check a cell after 10, 20, ..., 90 fights, and stop at the first check where the two-sided 99.9% Wilson interval (z = 3.291) on its win rate lies wholly outside the 40 to 80% band. Cells still in contention run all 100 fights.

## Done when

- [ ] Value floor first, before any code: run ticket 028's computation (its `assets/028-early-stopping-dp.py`) on the cells [Panel cells as stored rows](019-panel-cells-as-stored-rows.md) stores (real singles and groups, weighted by stored rounds if present, else by fights). If the expected saving is under 15 CPU-min or under 35% of the measured panel pass, close this ticket as not worth it, with a line in the map, and stop.
- [ ] The members chosen equal the committed panel exactly. If they differ, stop and report.
- [ ] A full panel pass into a scratch path is timed (about 43 CPU-min at the audit; expected about 23, ticket 028's proxy estimate) and recorded in `assets/timings.md`.
- [ ] Stored cell rows carry the fight count they actually ran, and the stale check and the canary both handle a cell that stopped early. The canary replays a stopped cell's k fights with nominal-count indices, demands bit equality, and demands that the rule stops at k (no earlier check rejects, and the check at k does). A cell that ran 100 has no check that rejects.
- [ ] The rule (confidence and check step) is an input to every panel cell's row fingerprint. Changing it stales panel cells only. No `RULES_EPOCH` bump.
- [ ] ADR 0020 has the note agreed in ticket 028.

## Notes

- Skills: `tdd`, `deslop`, `domain-modeling`, `verify-homebrew-bench`.
- Sources: A10 (panel part).
- Files: `spell_panel.rs:297-334` (`generate`), the cell store from ticket 019.
- Run a cell's fights in chunks in seed order, so a cell that goes the distance has exactly today's 100 fights. Chunks use the nominal 100 in the fight index (`fight_index(level, i, 100)`), so a stopped cell's fights are the first fights of today's run. Calling `run_fights` with the chunk size changes seeds for levels above 1.
- A stopped cell's partial rate lies outside the band, so `in_band` is false for it and the ranking and the spellcaster swap never read it. A cell stopped above the band has a rate above 0.80, so the existing `win_rate > 0.80` test still gives it its group cell. Check that nothing else reads a non-member's fight count.
- The ADR 0020 note's agreed wording is in the Resolution of ticket 028.
- "Each panel member fights 100 times in every row" (ADR 0020) stays true: members are cells that ran all 100.
- Baseline: one panel pass. The cell store changes (fewer fights in rejected cells). Members and lift rows must not move.

## Resolution

Built and audited in auto mode (single-mode council, Claude seat, 2 rounds, APPROVE 8). Full record in [the report](../assets/034-panel-early-rejection-report.md).

- **Value floor passed.** 028's computation on the 5,604 stored cells keeps 51.0% of fights (about 20 CPU-min of about 41 to 43), over both floors.
- **Built as agreed.** Chunks of 10 with nominal-count seeds (`batch::FightChunks`), Wilson z 3.291 rule in `spell_panel`, rule hashed into every panel cell's fingerprint (no `RULES_EPOCH` bump), stored cells carry the fights they ran, ADR 0020 bullet added.
- **Canary.** It now samples every stored cell, not just members, and replays a stopped cell by the rule; a tampered stop point shows as a `fights` difference.
- **One panel pass.** 5 min 33 s wall, 19.6 CPU-min, 286,210 of 560,400 fights. Members and lift rows byte-identical to the committed ones; `verify --sample 150` all reproduced.

Timing: wall 42m, active 42m, user 0s, wait 0s, blocked 0s | implement 14m, audit 28m (1 round) | tools 65 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 147k | cost $2.19 sonnet-5-5 + $0.01 haiku-5-5
