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

Branch `t3/lift-rows-control-fingerprints-2` (handoff 2). Audit rounds used: 0. Code is built, tests green except the two ticket-expected red ones.

**Done (committed):** all code, panel stamped via `bench baseline stamp-spells --panel` (hidden, last arm of `run_baseline`; logic is `spell_baseline::stamp_files`), `spell-lift.json` rewritten to version 2 with no top-level `fingerprints` and rows left unstamped, calibration.rs:52/:100 and cli.rs:726 rewritten onto per-row checks, `a_spell_regenerates_to_its_committed_rows` ignores `fingerprint`/`provenance`, new tests in `bench-core/tests/spell_row_fingerprints.rs` (effects, members, key order, same-members regen, control keys) plus rewritten `spell_baseline` unit tests. `cargo test --workspace` result: only `committed_spell_baseline_is_current_and_covers_every_srd_spell_row` (calibration.rs) and `baseline_check_with_spells_compares_the_embedded_spell_table` (cli.rs) fail, both because 453 of 453 lift rows are unstamped (expected; they go green in ticket 018). The `jq` diff of `spell-panel.json` ignoring level `fingerprint` is empty.

**Design notes for the audit:** panel level is the unit (`PanelLevel.fingerprint`); `baseline_use` takes `SpellRowStatus` of peer rows a placement reads (`SpellBaseline::peer_keys`, `read_rows_status`); `table_status` for the whole table; `stale_panel_levels` for the run warning.

**Left, in order:**
1. `deslop` on the diff against `wayfinder/engine-overhaul-master` (50fe082).
2. Check ADR/doc mentions of `fingerprints`/`SpellFingerprints` (`grep -rn SpellFingerprints docs .agents`) and `SKILL.md`/README text on `baseline check --spells` output; update if stale. Check `--test-spell` report counts stale rows (done via `baseline_use`).
3. Council audit (`council-audit`), up to five rounds; judge against `## Done when`.
4. Write `assets/014-lift-rows-and-control-runs-carry-fingerprints-report.md` (no unslop), run `wf-time.py close`, fill `## Resolution`, delete this section, commit, push without force, return DONE with the Decisions line.

Read first: `git diff --stat 50fe082`, `bench-core/src/spell_baseline.rs`.
