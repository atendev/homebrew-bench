---
id: 023
title: Fixtures, party and effects behind a reference-data interface
type: task
mode: AFK
status: open
blocked_by: [022]
claimed: false
---

## Question

Fixtures, the party tables and the spell effects file are still compiled into bench-core. So every effects or fixture edit recompiles 40k lines, and about 35 spell-testing tickets each make such edits. Put all reference data behind one interface with two adapters: embedded (in the binary) and disk (tests and generators).

## Done when

- [ ] After an edit to `data/spells/effects.json`, neither `cargo build --release` nor `cargo test --no-run` recompiles the bench-core library. Times recorded.
- [ ] In a checkout, the baseline maintenance commands (`generate`, `panel`, `verify`, `status`) see an edited entry with no rebuild. User commands (`batch`, live mode) keep reading the embedded data.
- [ ] Tests reach reference data through one helper over the disk adapter. The eight separate helpers are gone.
- [ ] Equality pass on all three tables. All tests pass.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A7 (second step), the "disk reads" item of the quality audit. Conflicts C7 and C8 in [merge notes](../assets/merge-notes.md).
- Files: `bench-core/build.rs`, `embedded.rs`, `spell.rs:445-449` (the catalog reads embedded effects), `party.rs`, the fixture accessors.
- The test helpers to replace: `live.rs:1397`, `spell.rs:562`, `tactics.rs:3424, 3711, 4436, 4663, 5634`, `engine.rs:6626`, `cast_card.rs:468`, `party.rs`, `stat_block.rs:901`, and `data()` in `bench/tests/cli.rs`. About 230 tests use them. The change is wide but mechanical; do it file by file.
- Two adapters are what justify the seam: embedded in production, disk in tests.
- Baseline: moves no numbers. No regen.

## Resolution

