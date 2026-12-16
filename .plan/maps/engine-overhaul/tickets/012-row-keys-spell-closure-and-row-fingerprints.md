---
id: 012
title: Row keys, spell closure and row fingerprints
type: task
mode: AFK
status: open
blocked_by: [001]
claimed: true
---

## Question

Build the recipe that says what one row of reference data depends on, as a pure module with no file-format change yet. A row is a curve cell (fixture x party level), a panel cell (fixture x level x shape), a control run (party level x control spell level x member x shape) or a lift row (spell x party level x cast level). Follow ADR 0033 wherever it differs from this ticket.

## Done when

- [ ] A test shows: editing one fixture changes the fingerprints of exactly that fixture's 20 curve cells and its panel cells, and nothing else.
- [ ] A test shows: editing one spell entry changes the fingerprints of that spell's lift rows and of the cells whose spell closure holds it, and nothing else. The closure follows summon templates.
- [ ] The crate version is not an input. A test or the type signature proves a version bump changes no fingerprint.
- [ ] The same inputs give the same fingerprint whatever the JSON key order.
- [ ] No table, file or CLI output changes. All existing tests pass except the two known red.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`.
- Sources: A1 (parts a and b), Q1 (the recipe), A5 (the epoch), missing test (g) in the architecture audit. Conflicts C1, C2 and C16 in [merge notes](../assets/merge-notes.md).
- A row fingerprint covers the row's real inputs only:
  - the canonical hash of the fixture;
  - the party blocks at that level (the control party for panel, control and lift rows);
  - the spell closure: the effects entries of every spell the fixture, the party at that level or the tested spell can cast, followed through summons;
  - the policy id, version and constants;
  - the rules epoch, per ADR 0033;
  - seed, fights, max rounds, lighting and copies;
  - for a lift row: its six panel members and its control key.
- Files to read: `baseline.rs:33-42` (`Fingerprints`), `:130-164` (`fixture_set_hash`, `fingerprints_for`), `:375-378` (`fixture_seed`), `spell_panel.rs:115-119, 188, 195`, `effect.rs:1255-1273` (`casts_in`, reuse it as is), `lib.rs:38` (`ENGINE_VERSION`).
- Today the curve's stamp ignores the effects file although 23 fixtures and the party's caster cast spells. The closure fixes that gap.
- Keep whole-file `Fingerprints` working. Tickets 013 and 014 replace it.
- Baseline: moves no numbers. No regen.

## Scope change from ADR 0033 (ticket 001)

The closure follows summons and granted spells, and covers every fixture. Lift and control fingerprints cover their level's panel members. Constants are hashed from the whole struct. Add the knob-enumeration test: every generation knob is in the fingerprint or on an explicit "not an input" list.

## Resolution


## Handoff

Branch `t3/row-keys-spell-closure-fingerprints`. Audit round 0 (no council yet). Code has NOT been compiled yet.

Done:
- `bench-core/src/row_fingerprint.rs` written: `RULES_EPOCH`, `RowKey` (Curve/Panel/Control/Lift, Display), `Knobs`, `Recipe`, `Parts`, `Rows::{new, parts, fingerprint, keys}`, spell closure via `casts_in` (follows summons and delayed effects), `Use` enum and `KNOBS` table of every generation-spec field (Input / Key / NotAnInput).
- `pub mod row_fingerprint;` in lib.rs; `Shape` in spell_panel.rs gained `PartialOrd, Ord, Hash`.
- `bench-core/src/row_fingerprint/tests.rs` is an empty placeholder.

Left, in order:
1. `nice -n 19 cargo check -p bench-core` (flock target/.heavy-job.lock), fix compile errors.
2. Write tests in `row_fingerprint/tests.rs` (tdd): world from `baseline::embedded_fixtures()`, `batch::standard_party()`, SRD spells (`SpellBook::srd().srd_entries()` cloned), `spell_panel::embedded()` levels. Tests: (a) edit a non-panel-member fixture -> exactly its 20 curve + 18 panel cells change (ADR 0033: a panel member's edit also stales control runs and lift rows at its levels; test that too); (b) spell edit: synthetic extra spells with a summon template that casts an inner spell (use serde_json::from_value, not parse), extra fixture casting the outer one; edit inner/outer/unrelated and assert exact changed sets (lift rows of the spell plus cells whose closure holds it); real-data check with guiding-bolt via text oracle; (c) source of row_fingerprint.rs contains no `ENGINE_VERSION`/`CARGO_PKG_VERSION`; (d) key order: re-serialize fixtures, spells and party with reversed key order, parse, same fingerprints; (e) knob test: parse struct fields of the five specs from source with include_str! and compare to `KNOBS`; each `Use::Input` where-string has a probe that changes a sample fingerprint; all `keys()` fingerprints are unique; rules_epoch and constants change everything; (f) guard that every `"spell_id"` object in embedded data is found by `casts_in`.
3. Do not touch `run_parallel` (baseline.rs) or `write_reference` (bench/src/main.rs) (ticket 009).
4. deslop vs `wayfinder/engine-overhaul-master`, council audit, report in `assets/012-row-keys-spell-closure-and-row-fingerprints-report.md`, timing close, commit, push.

Read first: `bench-core/src/row_fingerprint.rs`, ADR 0033.
