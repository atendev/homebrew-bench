---
id: 027
title: Measure phase 1
type: task
mode: AFK
status: closed
blocked_by: [023, 024, 025, 026]
claimed: true
---

## Question

Phase 1 promised a far faster build, test run and regen. Measure it with the same commands the audits used, and write the before and after numbers side by side.

## Done when

- [x] `assets/timings.md` has a before column (from the audits) and an after column, each row with its command and conditions, for: clean release build, release build after an engine edit, test build after an engine edit, full `cargo test` run, and the three `--fights 1 --threads 1` passes (curve, panel, spells) with their x100 estimates.
- [x] Measured incremental cases are in the file: a version bump (expect zero rows), a change to one spell no curve fight casts, a change to one fixture, and `bench baseline verify --sample 40`.
- [x] Each target is marked met or missed: `cargo test` at 30 s or less, a one-spell regen at 2 minutes or less, an edit-to-green loop at 40 s or less. Each miss is surfaced as a ticket.
- [x] `git status --short data/baseline` is clean afterwards.

## Notes

- Skills: `verify-homebrew-bench`.
- Sources: section 2 and section 7 of both audits. They hold the exact commands (M3, M7, M8, M14 and the quality audit's measurement log).
- Measure the way the audit did: a `git archive` copy with its own target dir, one heavy job at a time under the lock and `nice -n 19`, and an edit that appends a dead function to `engine.rs`.
- Do the incremental cases in a scratch copy of `data/`, never in the repo's own.
- No full regen. The x100 estimate from the 1-fight passes is the same method the audit used, so the comparison is fair.
- This ticket's numbers feed [Split bench-core into crates?](069-split-bench-core-into-crates.md).
- Baseline: none.

## Resolution

All three targets met: `cargo test` 19.6 to 21.1 s (target 30 s), one-spell regen 4.3 s, 17.4 s and 87.2 s for holy-aura, banishment and bane (target 2 minutes), edit-to-green loop 32.3 s (target 40 s). Version bump stales 0 rows; the fixture and spell cases and `verify --sample 40` are in `assets/timings.md`; `data/baseline` stayed clean. Per-fight CPU did not move against a same-day 0.1.86 control (within 12%); the gains are in how much work a regen does. The test run went 178 s (audit) to about 20 s on this machine: ticket 006 to about 65 s, then ticket 025 (a 33 s calibration test moved to the canary) and ticket 095 (bench-core at opt-level 2) to about 20 s. The cli test binary got slower, unexplained. AGENTS.md's clean test build figure fixed (101 s).

Numbers: [timings.md](../assets/timings.md). Report: [027-measure-phase-1-report.md](../assets/027-measure-phase-1-report.md). Raw logs: `assets/027-raw-timings.log`.

Declined minors: audit 95 + 48 + 36.5 s not summing to 178.4 s (separate runs, explained in the log); load not recorded for the full-run reruns (machine idle, stated).

Timing: wall 53m, active 53m, user 0s, wait 1s, blocked 0s | implement 34m, audit 12m (2 rounds), fix 4m, record 1m | tools 136 (13 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 142k | cost $4.13 sonnet-5-5 + $0.05 haiku-5-5
