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

Branch `t3/row-keys-spell-closure-fingerprints-1` (cut from `t3/row-keys-spell-closure-fingerprints` at 992a601). Work commit ec6ca15 plus this handoff commit. Audit round 0 (no council yet). Context hit 134k at the first checkpoint, so the thread handed off before deslop.

Done:
- `bench-core/src/row_fingerprint.rs` compiles. Closure hash is now memoized by root set (`closures` mutex map), which halved the time per fingerprint set.
- `row_fingerprint/tests.rs`: 14 tests, all pass. They cover: one fixture edit moves exactly 20 curve and 18 panel cells; a panel member edit also moves its control runs and the lift rows at its levels; panel numbers that keep membership move nothing; synthetic summon chain (outer summons a creature that casts inner) gives the exact changed sets for inner, outer and unrelated edits; adding a spell a fixture already casts; real spells (guiding-bolt, mind-spike, fireball, magic-missile) checked against a text oracle over serialized inputs; no version in the source; reversed JSON key order; the knob enumeration (struct fields parsed from source vs `KNOBS`, one probe per input part); rules epoch and constants move every row; fingerprints unique; unknown keys error; every `spell_id` in embedded data is found by `casts_in`.
- Mutation checks: ignoring summons and ignoring party casts in the curve each fail a test.
- `cargo test -p bench-core --lib`: 1018 pass, 0 fail. The full set takes about 17 s for the module in debug.

Left, in order:
1. Run `cargo test -p bench-core` integration tests and `cargo test -p bench --lib` once (two known red allowed). Run `cargo clippy -p bench-core` if the repo uses it.
2. `deslop` on the diff against `wayfinder/engine-overhaul-master`.
3. Council audit (rounds 1 to 5). Brief the seats on the Done-when checklist, ADR 0033, and this note: closure follows summons through `casts_in` (SRD has no summon spells that cast, so the synthetic test covers it).
4. Decision report at `.plan/maps/engine-overhaul/assets/012-row-keys-spell-closure-and-row-fingerprints-report.md` (skip unslop), the `wf-time.py close`, delete this Handoff section and write the Resolution, commit, push without force, open a PR against `wayfinder/engine-overhaul-master` if the repo uses PRs, return DONE.
5. Do not touch `run_parallel` (baseline.rs) or `write_reference` (bench/src/main.rs).

Read first: `bench-core/src/row_fingerprint.rs`, then `row_fingerprint/tests.rs` only by grep -n.
