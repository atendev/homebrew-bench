---
id: 080
title: Cover the untested branches
type: task
mode: AFK
status: closed
blocked_by: [072]
---

## Question

Both audits list code that no test runs. The tickets that rewrote the regen path covered their own. Cover what is left.

## Done when

- [ ] Each item below has a test that fails when the behavior breaks, or the report says the code is gone and where it went.
- [ ] Each of these modules has at least one test of its main path: `override_path`, `config`, `paths`, `error`, and whatever replaced `reaction`.
- [ ] No new test runs more than a few fights. The full `cargo test` time is recorded and is not more than 2 s slower.

## Notes

- Skills: `tdd`, `deslop`, `verify-homebrew-bench`.
- Sources: the "missing" lists and the "not tested at all" line of both audits.
- Items (lines at 1177f6e):
  - Fixtures with no CR are left out of the curve and the panel (`baseline.rs:402`, `spell_panel.rs:306`).
  - Parse errors in embedded or disk reference data.
  - The order in which the parallel runner reports errors (`run_parallel`, `baseline.rs:442-485`).
  - The `embedded: false` branches.
  - A fixture's content hash changes when its content changes.
  - CLI arms in `main` that no CLI test reaches. List them first with the help catalog (`bench help --json`).
- Already covered elsewhere: generator passing paths (ticket 017), resume (009), the missing-panel error (010), fingerprint invariants (012 to 014), the walker's zone behavior (057).
- Baseline: none.

## Resolution

Every item has a test, or the code is gone. New tests: unrated fixtures out of the curve and panel, content and set hash changes, `run_parallel` order, first error and early stop, `embedded: false` for both tables, corrupt curve, panel and party files, `load_disk`, and unit tests for `override_path`, `config` and `error`, plus `bench-core/tests/paths.rs`. Six CLI arms (`schema monster`, `schema spell`, `disengage`, `zone enter`, `stamp-curve`, `stamp-spells`) are in the new `bench/tests/uncovered_arms.rs`. `reaction.rs` is gone; its role moved to `engine/reaction.rs` and `engine/decider.rs`, covered by `shield_parry_and_windows.rs` and `cast_windows.rs`. Lib tests went from 8.29 s to 8.50 s. Council: claude 8, gemini 9, round 2. Report: `assets/080-cover-the-untested-branches-report.md`.

Surfaced: a corrupt fixture file panics at `baseline.rs:225`; `scripts/slow-tests.sh` reads any test name containing `error:` as a failure.

Timing: wall 28m, active 28m, user 0s, wait 0s, blocked 0s | implement 16m, audit 12m (2 rounds) | tools 89 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $3.10 sonnet-5-5 + $0.01 haiku-5-5
