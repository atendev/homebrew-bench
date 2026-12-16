# Decision report: Row keys, spell closure and row fingerprints

Ticket: [012](../tickets/012-row-keys-spell-closure-and-row-fingerprints.md). Type: task (AFK), built in auto mode over three threads (build, handoff, finish). ADR 0033 governs.

## Decisions

| # | Question | Options | Choice | By |
|---|---|---|---|---|
| D1 | Where the recipe lives | edit `baseline.rs`; new module | New pure module `bench-core/src/row_fingerprint.rs` (`RowKey`, `Recipe`, `Rows`, `Parts`, `RULES_EPOCH`, `KNOBS`). It reuses `hash_json`, `fixture_seed`, `casts_in`, `plan_rows`, `swap_party`. `run_parallel` and `write_reference` untouched. | implementer |
| D2 | How a version is kept out | a field the test zeroes; no version field | `Recipe` has no version field and the source never names `ENGINE_VERSION` or `CARGO_PKG_VERSION`; a test pins both. `RULES_EPOCH` (1) is the only engine-level number. | implementer |
| D3 | Spell closure | direct casts only; follow summons, delayed effects and grants | Follow everything `casts_in` finds, through a reachability walk over all effects entries. A spell the file lacks counts as absent, so adding it changes the hash. | implementer, ADR 0033 |
| D4 | Closure roots per row | fixture only; fixture plus party | Curve and panel: fixture casts plus the party's casts at that level (the control party for panel). Control: same, with the control party at its spell level. Lift: all panel members' casts, control and swapped party casts, and the tested spell. | implementer |
| D5 | What a lift or control row reads from the panel | whole panel file; level's members | The level's members in fixed order (shape, id, fixture hash, copies, seed). A panel edit that keeps membership moves nothing. | ADR 0033 |
| D6 | Constants | named fields; whole struct | `tactics::fingerprint(constants)`, the whole struct. | ADR 0033 |
| D7 | Knob coverage | comment; test | `KNOBS` lists every field of the five generation specs as `Input`, `Key` or `NotAnInput(reason)`. A test parses the struct fields from source and fails on a missing or stale entry, and a second test proves each `Input` part moves a fingerprint. | implementer |
| D8 | Speed | recompute closures per row; memoize | Closure hash memoized by root set, control parties memoized by (level, spell level). Halved the time of the full key set. | implementer |
| D9 | `Shape` ordering | new key type; derive on `Shape` | Added `PartialOrd, Ord, Hash` to `Shape` (`spell_panel.rs`), the only edit outside the new module besides `lib.rs`. | implementer |
| D10 | Deslop | none; fix slop | Removed an unused import and a needless `mut`; replaced `unwrap_or_default()` on `swap_party(..).remove(level)` with `expect`, since a missing level would be a broken invariant. | main thread |

## Evidence

- 14 module tests. They show: one fixture edit moves exactly its 20 curve and 18 panel cells; a panel member edit also moves its control runs and the lift rows at its levels; a synthetic summon chain (outer summons a creature that casts inner) gives the exact changed sets for inner, outer and an unrelated edit; real spells checked against a text oracle over serialized inputs; reversed JSON key order changes nothing; the rules epoch and constants move every row; fingerprints are unique; every `spell_id` in the embedded data is found by `casts_in`.
- Mutation checks: ignoring summons, and ignoring party casts in the curve, each fail a test.
- `cargo test -p bench-core --lib`: 1018 pass. Across `bench-core --tests` and `bench`, only the two known-red tests fail (`committed_spell_baseline_is_current_and_covers_every_srd_spell_row`, `baseline_check_with_spells_compares_the_embedded_spell_table`). `cargo clippy -p bench-core --tests` is clean for the new files.
- No table, file or CLI output changed. A trial merge with `wayfinder/engine-overhaul-master` (which has since merged 009 and 024) is textually clean, and master added no generation-spec fields.

## Audit

Council audit, auto mode, two seats (claude, gemini; gpt skipped, Copilot credits 18, at or under 20). Verdict: APPROVE in round 2 of 5. Scores: claude 8, gemini 8.

Round 1, claude seat: DISAPPROVE 6. Blocking problem "journal.rs deleted" was an error in the brief: the diff was taken against the moved-on master branch. Rebutted; the brief was rebuilt against the fork point (4 files) and the gemini seat was restarted on it (cancelled run, not a round). Two minors: test name overclaims (declined, Done-when accepts a test or the type signature); counts unverified (rebutted, tests assert 20 and 18).

Round 2, claude seat: APPROVE 8. One minor, declined: the key-order test re-reads reversed text into typed structs, so it is weak evidence. `hash_json` already sorts keys through `serde_json::Value`; the test pins that reading reversed text changes nothing.

Round 1, gemini seat: APPROVE 8. One minor, declined: `Rows::keys` inserts a lift key at a party level that has no panel, whose `fingerprint()` then returns `NotFound`. A partial panel is not a committed state, and the loud error is what tickets 013 and 014 should see.
