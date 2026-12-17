# Decision report: Generator CLI: selectors, dry run and one job pool (017)

Build ticket, child of wayfinder-master. Two threads (one handoff). Two-seat council (claude haiku, gemini-4-neon; gpt skipped by auto mode: Copilot credits 18). Repo rules: AGENTS.md CPU limits applied; no regen, no CI, no PR.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| D1 | Where the baseline arms live | main.rs; new file | `bench/src/generate.rs`, one fn per table, one `progress_line`, one `refuse_debug_build` | implementer, per ticket |
| D2 | Selector flags | one `--only`; one flag per table | `--fixture`, `--spell`, `--level`; a flag for another table is `invalid_argument` | implementer |
| D3 | `--full` with a selector | wipe the table; rerun selected over prior | `Regen::full_over(prior)`: only selected units rerun, the rest is kept. Plain `--full` still ignores `--out` | implementer |
| D4 | Unknown selector id | ignore; error | `not_found`, checked in each `plan`/`generate_journaled` | implementer |
| D5 | One pool | pool per spell; one `run_parallel` over all spells' panel-member jobs | `LiftRun` split of `run_shared`; a spell is journaled when its last job lands. `run_shared` kept for other callers (015) | implementer |
| D6 | Dry run in a debug build | refuse like a run; allow | Allow: it fights nothing | implementer (found by a failing test) |
| D7 | Panel `ran` in a 1-fight run | assert > 0 | Dropped the assert: `ran` counts selected panel members, which can be 0 at 1 fight | implementer |
| D8 | Plain panel test | skip; add | Added `a_panel_run_with_no_prior_table_builds_every_level` (98 s debug), since done-when asks for it | council (claude, blocking, fixed) |
| D9 | `--fixture` real merge test | dry run only; add | Added `a_fixture_selector_merges_one_curve_row_into_the_committed_table` (2 s) | council (gemini, minor, fixed) |
| D10 | Names 015 needs | keep in main.rs; `pub(crate)` in generate.rs | `pub(crate)`; 015's import line changes (see ticket resolution) | implementer |

## Audit

Round 1: claude 6 DISAPPROVE (blocking: no plain panel test), gemini 8 APPROVE. Round 2 (changed hunks): claude 8 APPROVE, gemini 9 APPROVE. Gate opened at round 2.

Minor problems declined:
- claude: curve plan `* 20` is the curve's fixed 1..=20 level width.
- claude: possible unused fields in `spell_baseline`; `cargo check` shows none.
- gemini and claude: spell `would_run` lists jobs while `reused` counts spells. The doc comment on `plan` says each unit is one panel-member job.
- claude: calibration test fails; expected until ticket 018 (map notes it).

## Evidence

- Bane at `--fights 5`, `fast` build: 7.0 s at `--threads 4`, 25.9 s at `--threads 1`; `cmp` identical.
- CLI tests: 6 new tests pass. bench-core lib: 1043 pass.
- Trial merge with `t3/canary-bench-baseline-verify-2`: one `mod` conflict, and `verify.rs` needs a new import line; `cargo check --all-targets` then passes.
