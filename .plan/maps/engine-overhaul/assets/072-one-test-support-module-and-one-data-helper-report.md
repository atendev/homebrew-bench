# 072 decision report

## Decisions

1. **Where the shared module lives.** Options: a `tests/common` dir, a `cfg(test)` module only, or `bench-core/src/testing.rs` behind a `testing` feature with a self dev-dependency so integration tests reach it. Chosen: the feature module (implementer). It serves lib tests and `tests/*.rs` with one definition.
2. **Panel membership.** Options: pick the first member again, name members, or build a synthetic panel. Chosen: `panel_with(singles, groups)` builds a synthetic panel from named fixtures, and `member(panel, level, shape, id)` looks one up (implementer). A regen cannot change what a spell-lift test fights. The headline party level for spell level 3 is 5, so the shared-control test and `one_member_panel` use `hezrou`, not the old handoff note's `salamander` (found by running; main thread).
3. **Temp files.** Options: delete by hand, a drop guard. Chosen: `TempDir` removes itself on drop, name is pid + counter + label. The `bench-spell-book-*` file is gone. The /tmp count of `bench-test-*`/`bench-spell-book-*` stayed 1371 across a full workspace run (those are stale files from before).
4. **Per-file `arena` wrappers in engine/tests.** Kept as thin wrappers over `testing::arena` (they add a caster and one state field). Claude seat called this blocking; rebutted with the call sites.
5. **Renames.** `duel` became `claw_duel` (tactics) and `caster_duel` (live); `held` became `is_restrained`/`holds`, so no two helpers share a name with different bodies.

## Audit

Round 1: claude 6 (blocking arena, rebutted), gemini 7 (blocking: journal scratch dir dropped at the semicolon, fixed; `one_member_panel` used `ogre`, where bane is never cast, fixed to `hezrou`). Minor fixed: TempDir pid+counter. Round 2: see the return line in the ticket's resolution.
Declined minors: `single[0]` in `spell_panel.rs` and `row_fingerprint/tests.rs` (panel-mutation tests, outside the spell-lift tests the Done-when names); after counts for all patterns are below.

## Grep counts (before -> after, bench-core and bench `*.rs`)

| pattern | before | after |
| --- | --- | --- |
| `fn fixture(` | 3 | 1 shared (plus 2 unrelated methods of other signature) |
| `BatchSpec` literal | 13 | 1 shared; every test site is `..batch_spec(..)`; the rest is production code |
| `LiftSpec` literal | 7 | 1 shared; test sites are `..lift_spec(..)` |
| panel embedded in tests | 16 | 2 (testing.rs and one panel test) |
| `fn homebrew` | 4 | the live one differs in signature; tactics one takes a state |
| `fn duel` | 3 | 2 (`duel`, `duel_disposition` in engine/tests) |
| `fn arena` | 4 | 1 shared plus 4 wrappers |
| `fn hp` | 6 | 1 |
| `fn held` | 4 | renamed |
| `single[0]/group[0]` in spell-lift | 14 | 0 |
| `bench-spell-book` | 1 | 0 |
| `install_from_disk` | 12 | 3 |

Tests: `#[test]` count 1229 before and after. `cargo test --workspace` green (lib 1142). `scripts/slow-tests.sh`: no test over 10 s.
