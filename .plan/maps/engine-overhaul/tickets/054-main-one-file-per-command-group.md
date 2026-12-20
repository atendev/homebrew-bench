---
id: 054
title: "main.rs: one file per command group"
type: task
mode: AFK
status: closed
blocked_by: [021, 022, 025]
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

`main.rs` went from 1,592 to 68 lines. Moves: `cli.rs`, `encounter_cmd.rs` (with the `run` dispatcher), `batch_cmd.rs`, `reference_cmd.rs`, `schema_cmd.rs`. Duplicates removed: the `write` closure, the log-write loops (`write_logs`), the `Invocation` literals (`invocation`), and `"monsters"` -> `batch::MONSTER_SIDE`. `bench help --json` byte-identical; `cargo test -p bench` 70 pass; monster-batch, spell-lift and live journeys PASS. Council (Claude seat): APPROVE round 1, 9/10. Report: assets/054-main-one-file-per-command-group-report.md. Left: `"monsters"` in bench-core `pre_cast.rs:427`.

Timing: wall 6m, active 6m, user 0s, wait 0s, blocked 0s | implement 4m, audit 1m (1 round) | tools 50 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 114k | cost $1.54 sonnet-5-5
