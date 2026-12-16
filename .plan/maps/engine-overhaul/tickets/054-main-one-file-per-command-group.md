---
id: 054
title: "main.rs: one file per command group"
type: task
mode: AFK
status: open
blocked_by: [021, 022, 025]
claimed: false
---

## Question

`bench/src/main.rs` (1,404 lines at the audit) holds the CLI definitions and every command. Split it by command group and remove its copied code.

| Cluster | Lines at 1177f6e | Goes to |
|---|---|---|
| CLI definitions, `BatchArgs` | 37-508, 897-917 | `cli.rs` |
| Encounter commands | 627-703, 811-895 | `encounter_cmd.rs` |
| Batch commands | 933-1131 | `batch_cmd.rs` |
| Reference commands | 1133-1322 | `reference_cmd.rs` (the baseline arms already moved in ticket 017) |
| Schema commands | 1324-1404 | `schema_cmd.rs` |

## Done when

- [ ] `main.rs` has about 150 lines or fewer.
- [ ] `bench help --json` prints identical output before and after.
- [ ] The copies are gone: `write` (1116-1118) against `write_text` (978-980); the log-write loops (1037-1045, 1113-1126); the `Invocation` literals (1011-1018, 1092-1099); the string "monsters" at 623, which should be `MONSTER_SIDE`.
- [ ] `cargo test -p bench` passes, including the skill-docs test.

## Notes

- Skills: `deslop`, `verify-homebrew-bench`, `homebrew-bench`.
- Sources: Q11 (main.rs table and its duplicates list).
- Do the moves as their own commits, then the duplicate removal.
- Run the verification skill's monster-batch and live journeys afterwards. The CLI is the surface every user touches.
- Baseline: none.

## Resolution

