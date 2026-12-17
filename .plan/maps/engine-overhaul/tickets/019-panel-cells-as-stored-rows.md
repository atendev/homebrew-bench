---
id: 019
title: Panel cells as stored rows
type: task
mode: AFK
status: closed
blocked_by: [018]
claimed: true
---

## Question

The panel measures 3,069 single cells and about 2,500 group cells (about 43 CPU-min) only to choose 54 members, and it stores only those members. So one fixture edit re-runs the whole panel. Store every measured cell as a row with its fingerprint, and derive the selection from the cells.

## Done when

- [x] Every measured panel cell (fixture x level x shape) is stored with its wins, fight count and fingerprint, where ADR 0033 puts rows.
- [x] The members chosen from the stored cells equal the committed panel exactly. If they differ, stop and report.
- [x] A test edits one fixture in a scratch data set and sees only that fixture's panel cells re-run.
- [x] After the commit, `bench baseline status --spells` reports zero stale rows. No lift row went stale, because no member changed.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A1 (the panel-cell row kind and "one fixture: 9 panel cells"). The stored-cells requirement is added by the merge agent.
- Files: `spell_panel.rs:254-334` (`generate`, selection), `:113-125` (staleness), `data/baseline/spell-panel.json`.
- Filling the cell store needs one panel pass at 100 fights: about 36 to 43 CPU-min, about 10 min wall at 4 threads. Start it with `scripts/regen.sh`. It is journaled, so a kill costs little.
- This replaces the single panel-unit fingerprint from ticket 014.
- Baseline: one panel pass. Members and lift rows must not move.

## Scope change from ADR 0033 (ticket 001)

A cell's numbers changing without a membership change stales no lift row.

## Resolution

Every panel cell (fixture x level x shape, 3,069 single and 2,535 group, 5,604 in all) is stored in `PanelLevel.cells` with its wins, fights, deaths and `RowKey::Panel` fingerprint; the members are chosen from the stored cells by the unchanged `select`. After one panel pass at 100 fights (10 min 19 s wall), the file minus its cells equals the old file minus the old level `fingerprint` and `pool` (`jq -S` diff empty), so the members are identical, and `bench baseline status --spells` reports 0 stale of 6,820 rows and 0 stale of 453 lift rows. The level `fingerprint` and `pool` stamps are gone: a level is stale when a cell it needs is missing or stale, and a regen fights only those cells. Tests: an edited or new fixture runs only its own cells; a stale cell runs one cell. Council claude seat APPROVE 8, round 2 (single mode). Report: `assets/019-panel-cells-as-stored-rows-report.md`.
Timing: wall 35m, active 35m, user 0s, wait 0s, blocked 0s | implement 24m, audit 9m (1 round), record 54s | tools 34 (3 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 129k | cost $1.38 sonnet-5-5 + $0.01 haiku-5-5
