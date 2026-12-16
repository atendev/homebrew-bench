---
id: 014
title: Lift rows and control runs carry fingerprints
type: task
mode: AFK
status: open
blocked_by: [008, 013]
claimed: true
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


## Handoff

Branch `t3/lift-rows-control-fingerprints`, WIP commit (uncompiled, never built). Audit rounds used: 0. Context hit 160k in the first thread.

**Design (decided, written in code):**
- Lift `Row` gains `fingerprint`/`provenance` (optional, skipped when None). Unstamped reads stale. `PanelLevel.fingerprint` = hash of its members' panel-cell fingerprints (the "one unit" is per level, so generation can leave out one level).
- `spell_baseline.rs` rewritten: `rows()` builds `Rows` for the spell side; `SpellBaseline.row_status/read_status`, `SpellRowStatus`, `stamp_rows`, `stamp_panel`; `fingerprints` field and `SpellFingerprints` are gone; `TABLE_VERSION` 2; `generate` leaves out stale panel levels (`left_out`, `LiftSpec.skip_levels`) instead of refusing.
- `spell_panel.rs`: `stale_levels`, `level_fingerprint`, `panel_rows`; `stale_reasons(&Fingerprints)` kept (no engine/effects compare) so main.rs status arm compiles.
- `spell_lift.rs`: `ControlKey` wraps `RowKey::Control`; `ControlCache::keys()`.

**Left, in order:**
1. `nice -n 19 cargo build` and fix errors: `spell_baseline::generate`/tests (old tests use `fingerprints_for`, `stale_reasons`), `spell_report::baseline_use` (takes `SpellRowStatus` of the peer rows read, keep fights/max_rounds/lighting/assumption reasons), `spell_lift.rs:~679-690` (call new baseline_use; add stale-panel-level warning), LiftSpec literals needing `skip_levels: vec![]` (spell_report:734, spell_lift:391, spell_baseline tests, main.rs:1037/1118), `Row` literals, `PanelLevel` literals.
2. `row_fingerprint.rs` KNOBS: add `spell_lift::LiftSpec.skip_levels` as `Use::Key`.
3. `bench/src/main.rs`: `spell_baseline_status`/`SpellStatus` onto `rows {total, stale}`, `stale_rows`; spell generate arm's `journal_digest()` now returns Result; hidden `StampSpells` as last arm of `run_baseline` (`--panel`, `--lift <id>`, `--because`, print returned lines). Do not touch the status arm, `CurveStatus`, `baseline.rs`, `curve.json` (ticket 083).
4. Rewrite `calibration.rs:52`, `:100` (stay red), `cli.rs:726` onto per-row checks; make `a_spell_regenerates_to_its_committed_rows` ignore `fingerprint`/`provenance`.
5. Tests: effects branch, members branch, key order leaves effects hash unchanged, same-members panel regen stales no lift row, control keys. Put them in a new file.
6. Stamp `spell-panel.json` via the command (backfill rule); leave `spell-lift.json` rows unstamped; check `jq` diff ignoring fingerprint fields is empty.
7. deslop, council audit, report to `assets/014-...-report.md`, close with wf-time, resolve, push.

Read first: `bench-core/src/spell_baseline.rs`, `row_fingerprint.rs:240-330`, ADR 0033.
