---
id: 019
title: Panel cells as stored rows
type: task
mode: AFK
status: open
blocked_by: [018]
claimed: false
---

## Question

The panel measures 3,069 single cells and about 2,500 group cells (about 43 CPU-min) only to choose 54 members, and it stores only those members. So one fixture edit re-runs the whole panel. Store every measured cell as a row with its fingerprint, and derive the selection from the cells.

## Done when

- [ ] Every measured panel cell (fixture x level x shape) is stored with its wins, fight count and fingerprint, where ADR 0033 puts rows.
- [ ] The members chosen from the stored cells equal the committed panel exactly. If they differ, stop and report.
- [ ] A test edits one fixture in a scratch data set and sees only that fixture's panel cells re-run.
- [ ] After the commit, `bench baseline status --spells` reports zero stale rows. No lift row went stale, because no member changed.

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

