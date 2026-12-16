---
id: 014
title: Lift rows and control runs carry fingerprints
type: task
mode: AFK
status: closed
blocked_by: [008, 013]
claimed: false
---

## Question

Do for the spell side what ticket 013 did for the curve. Lift rows and control runs get row fingerprints, the spell table's stale check becomes per row, and generation stops refusing the whole table when the panel's stamp moved.

## Done when

- [ ] `data/baseline/spell-lift.json` and `spell-panel.json` are in the new format. A `jq` diff that ignores fingerprint fields is empty.
- [ ] A lift row is stale only when one of its own inputs changed: its spell entry or closure, its six panel members, its control, the party at its level, the policy, the epoch or the fight settings. Tests cover the effects branch and the members branch, and the claim that key order does not change the effects hash.
- [ ] A panel regen that picks the same members stales no lift row (test). The whole-table refusal at `spell_baseline.rs:104` is gone.
- [ ] `calibration.rs:52`, `:100` and `cli.rs:726` are rewritten onto the per-row check with the same meaning. The two that are red today stay red for the same reason: the spell rows really are stale.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: A1, A3 (controls as keyed rows), Q1, the fragile and missing test lists of both audits.
- Files: `spell_baseline.rs:20-32, 56-58, 71-85, 103-151`, `spell_panel.rs:113-125, 188`, `spell_lift.rs:567-602`, `calibration.rs:52, 100`, `cli.rs:726`.
- Backfill rule (ADR 0033, point 5):
  - `spell-panel.json`'s stamp is current on `main`. Stamp the panel as one unit for now. [Panel cells as stored rows](019-panel-cells-as-stored-rows.md) splits it into cells.
  - `spell-lift.json`'s stamp is stale. Leave every lift row unstamped, which reads as stale. [First incremental regen turns main green](018-first-incremental-regen-turns-main-green.md) decides row by row.
- Add the dev-only command that stamps named rows from current inputs without simulating. Ticket 018 uses it. It is the per-row form of a hand-edited stamp, so it must print what it stamped and why.
- Control runs are keyed rows in memory here. Storing them is ticket 020.
- Do not weaken the two red tests. They turn green in ticket 018.
- Baseline: formats change. No number moves. No regen.

## Scope change from ADR 0033 (ticket 001)

The same adoption rule for the panel. Generation refuses one level, when a panel cell deciding its membership is stale, not the whole table on the panel stamp. The `--test-spell` report counts stale rows among those it reads.

## Resolution

Resolved. Lift rows carry a row fingerprint (`Row.fingerprint`, `provenance`); the spell table is version 2 with no table-level `fingerprints`. Staleness is per row: `row_status`, `read_status` (the peer rows a placement reads) and `table_status`. Control runs are keyed `RowKey::Control` rows in `ControlCache`. The panel is stamped per level (`PanelLevel.fingerprint`); `generate` leaves a stale level out (`left_out`) instead of refusing the table, and `bench baseline status` and `--test-spell` name stale levels and rows. `calibration.rs` and `cli.rs` checks now use the per-row status. Hidden `bench baseline stamp-spells [--panel] [--lift <spell>] --because <why>` stamps without fighting and prints each stamp. Committed lift rows stay unstamped (453 of 453), so the two spell freshness tests stay red until [First incremental regen turns main green](018-first-incremental-regen-turns-main-green.md). `jq` diffs of both data files, ignoring fingerprint, provenance and version, are empty. Council: APPROVE, round 3, claude 8, gemini 9, gpt skipped. Report: `assets/014-lift-rows-and-control-runs-carry-fingerprints-report.md`.

Timing: wall 32m, active 30m, user 0s, wait 58s, blocked 0s | setup 6m, implement 16m, audit 8m (2 rounds) | tools 136 (7 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 162k | cost $4.67 sonnet-5-5 + $0.02 haiku-5-5
