---
id: 027
title: Measure phase 1
type: task
mode: AFK
status: open
blocked_by: [023, 024, 025, 026]
claimed: true
---

## Question

Phase 1 promised a far faster build, test run and regen. Measure it with the same commands the audits used, and write the before and after numbers side by side.

## Done when

- [ ] `assets/timings.md` has a before column (from the audits) and an after column, each row with its command and conditions, for: clean release build, release build after an engine edit, test build after an engine edit, full `cargo test` run, and the three `--fights 1 --threads 1` passes (curve, panel, spells) with their x100 estimates.
- [ ] Measured incremental cases are in the file: a version bump (expect zero rows), a change to one spell no curve fight casts, a change to one fixture, and `bench baseline verify --sample 40`.
- [ ] Each target is marked met or missed: `cargo test` at 30 s or less, a one-spell regen at 2 minutes or less, an edit-to-green loop at 40 s or less. Each miss is surfaced as a ticket.
- [ ] `git status --short data/baseline` is clean afterwards.

## Notes

- Skills: `verify-homebrew-bench`.
- Sources: section 2 and section 7 of both audits. They hold the exact commands (M3, M7, M8, M14 and the quality audit's measurement log).
- Measure the way the audit did: a `git archive` copy with its own target dir, one heavy job at a time under the lock and `nice -n 19`, and an edit that appends a dead function to `engine.rs`.
- Do the incremental cases in a scratch copy of `data/`, never in the repo's own.
- No full regen. The x100 estimate from the 1-fight passes is the same method the audit used, so the comparison is fair.
- This ticket's numbers feed [Split bench-core into crates?](069-split-bench-core-into-crates.md).
- Baseline: none.

## Resolution


## Handoff

Branch `t3/measure-phase-1-auto-mode`; wip commit follows this edit (read `git log -1`). Context hit the 150k limit; council round 1 done, round 2 not yet dispatched (rounds used: 1).

Done: all measurements. Section `### 027 Measure phase 1` at the end of `assets/timings.md`, raw logs in `assets/027-raw-timings.log` (scratch copies in the scratchpad `m`/`m0` can be deleted). Targets: cargo test 20-21 s met; one-spell regen 4.3/17.4/87.2 s (holy-aura/banishment/bane) met; edit-to-green 32.3 s (restore loop 38.9 s) met. `git status --short data/baseline` clean. No code changed (deslop not needed).

Council round 1 (claude haiku 6 DISAPPROVE, gemini 6 DISAPPROVE). Fixed after: panel tmpfs control added (same-medium -12%/-10%), clean test build rerun (101.0 s quiet; AGENTS.md 65-80 s stale), before columns relabelled (178.4 s is tests only, 199 s is a sum), raw log gained captured status/verify output and label legend, bane control user times fixed, bane per-fight text softened. Not fixed: claude #3 (bane 56 vs 32 ms/fight unexplained) is now stated as unexplained and goes into the surfaced ticket.

Left, in order: (1) run council round 2 (claude haiku + gemini-4-neon via delegate_task, two seats; brief and limits as in round 1, point them at timings.md line 322 on and the raw log); fix up to rounds 3-5. (2) Write `assets/027-measure-phase-1-report.md` (decisions: control build added, tmpfs vs disk, targets met, declined minors). (3) Fill ticket Resolution, set `status: closed`, delete this section. (4) Run the Timing close: `python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug engine-overhaul --ticket 027 --name 'Measure phase 1' --ticket-file .plan/maps/engine-overhaul/tickets/027-measure-phase-1.md`. (5) Commit (no Co-Authored-By), push without force, return DONE.

Surfaced ticket to report: "Find where per-fight CPU went: 007/008 claimed -32%/-40%, HEAD matches the 0.1.86 control (curve +3%, spells 0%, bane batch +7%); also bane regen 56 ms/fight vs audit 32" | research | 027. Optional note: AGENTS.md clean test build 65-80 s is stale (101 s).
Decisions line draft: "Measure phase 1: all three targets met (cargo test 21 s, one-spell regen 87 s worst case, edit-to-green 32 s); per-fight CPU unchanged from the audit, x100 estimates flat within 12%."

Read first: tickets/027 (this file), assets/timings.md from line 322, assets/027-raw-timings.log.
