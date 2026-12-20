---
id: 023
title: Fixtures, party and effects behind a reference-data interface
type: task
mode: AFK
status: closed
blocked_by: [022]
---

## Question

Fixtures, the party tables and the spell effects file are still compiled into bench-core. So every effects or fixture edit recompiles 40k lines, and about 35 spell-testing tickets each make such edits. Put all reference data behind one interface with two adapters: embedded (in the binary) and disk (tests and generators).

## Done when

- [x] After an edit to `data/spells/effects.json`, neither `cargo build --release` nor `cargo test --no-run` recompiles the bench-core library. Times recorded.
- [x] In a checkout, the baseline maintenance commands (`generate`, `panel`, `verify`, `status`) see an edited entry with no rebuild. User commands (`batch`, live mode) keep reading the embedded data.
- [x] Tests reach reference data through one helper over the disk adapter. The eight separate helpers are gone.
- [x] Equality pass on all three tables. All tests pass.

## Notes

- Skills: `tdd`, `codebase-design`, `deslop`, `verify-homebrew-bench`.
- Sources: A7 (second step), the "disk reads" item of the quality audit. Conflicts C7 and C8 in [merge notes](../assets/merge-notes.md).
- Files: `bench-core/build.rs`, `embedded.rs`, `spell.rs:445-449` (the catalog reads embedded effects), `party.rs`, the fixture accessors.
- The test helpers to replace: `live.rs:1397`, `spell.rs:562`, `tactics.rs:3424, 3711, 4436, 4663, 5634`, `engine.rs:6626`, `cast_card.rs:468`, `party.rs`, `stat_block.rs:901`, and `data()` in `bench/tests/cli.rs`. About 230 tests use them. The change is wide but mechanical; do it file by file.
- Two adapters are what justify the seam: embedded in production, disk in tests.
- Baseline: moves no numbers. No regen.

## Resolution

`bench/build.rs` now embeds fixtures, spell effects and party with the baseline tables; `bench-core/build.rs` is gone. `embedded::ReferenceData` gained `fixtures`, `spells` and `party`. The disk adapter is `embedded::load_disk`: tests use it through `install_from_disk()`, and any `baseline` command run inside a checkout installs it, so an edited entry shows with no rebuild (fireball edit: 5456 stale rows at once). `batch` and live mode keep the embedded copy. One accessor family (`data_json`, `fixture_json`, `party_member_json`, `spell_effects_json`) replaced the test file readers. After `touch data/spells/effects.json` a release build compiles only `bench` (10.75 s, was 39.7 s) and `test --no-run` 1.28 s. Curve, panel and spells are byte-identical at `--fights 1`; status and `--spells` report 0 stale; workspace tests pass. Report: `assets/023-reference-data-interface-for-fixtures-party-and-effects-report.md`.

Timing: wall 24m, active 24m, user 0s, wait 0s, blocked 0s | setup 9m, audit 14m (1 round) | tools 50 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 136k | cost $1.83 sonnet-5-5 + $0.01 haiku-5-5
