---
id: 080
title: Cover the untested branches
type: task
mode: AFK
status: open
blocked_by: [072]
claimed: false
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

