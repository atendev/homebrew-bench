---
id: 012
title: Row keys, spell closure and row fingerprints
type: task
mode: AFK
status: closed
blocked_by: [001]
claimed: false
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

Built `bench-core/src/row_fingerprint.rs`: `RowKey` (curve, panel, control, lift), `Recipe`, `Rows` (keys, parts, fingerprint), `RULES_EPOCH` (1) and the `KNOBS` list. A row fingerprint hashes the fixture, the party blocks at the level (control party for panel, control and lift rows), the spell closure followed through summons, delayed effects and grants, the policy id, version and whole constants struct, the rules epoch, the knobs, and for lift and control rows the level's panel members. The crate version is not an input and no field carries it. Whole-file `Fingerprints` still works; nothing writes or reads a file, and no number moved.

Tests: 14 in `row_fingerprint/tests.rs`, all pass (bench-core lib 1018 pass; only the two known-red tests fail). Audit: council APPROVE in round 2 (claude 8, gemini 8, gpt skipped). Decision report: [012 report](../assets/012-row-keys-spell-closure-and-row-fingerprints-report.md).

Timing: wall 48m, active 46m, user 0s, wait 1m, blocked 0s | setup 3m, implement 37m, audit 5m (1 round), handoff 1m | tools 121 (5 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 155k | cost $4.53 sonnet-5-5 + $0.02 haiku-5-5
