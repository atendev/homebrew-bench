---
id: 108
title: Find where per-fight CPU went
type: research
mode: AFK
status: open
blocked_by: []
claimed: true
---

## Question

Tickets 007 and 008 claimed per-fight CPU savings of 32% and 40%, but ticket 027 measured HEAD within 12% of a same-day 0.1.86 control (curve +3%, spells 0%, bane batch +7%), and the bane regen costs 56 ms per fight against the audit's 32 ms. Two more findings: the cli test binary is slower at HEAD (3.19 s to 6.26 s), and HEAD passes on disk show wall time well above user time. Find where the per-fight time goes and why the claimed savings do not show.

## Done when

- [ ] A findings file in `assets/` names the cause or causes of each of the four observations with the measurement behind each.
- [ ] It says what is a regression and what is a measurement artefact.
- [ ] It lists fix tickets (one line each) for any regression.

## Notes

- Skills: `verify-homebrew-bench`.
- Sources: [027 report](../assets/027-measure-phase-1-report.md) and `assets/timings.md` section "027 Measure phase 1".
- Research ticket, no code change. One heavy job at a time under the lock. No full regen.

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch t3/locate-per-fight-cpu-cost-3 (this commit). Tag wfm-engine-overhaul-108-1797930422. Attempt 2, audit rounds 1 to 3 used; rounds 4 and 5 left. No more measuring.

Done: Observation 2 rewritten from the `--live-control` check (all 54 stored controls stale, so spell/control split OPEN); every OPEN hedged; decision report `assets/108-find-where-per-fight-cpu-went-report.md` written; timings.md has the check. Round 3: claude 7 DISAPPROVE (blocking: spells disk wait labelled HEAD though measured pre-036, fixed), gemini 7 DISAPPROVE (blocking: report said bane "not a regression", fixed; minors: 027's HEAD is 2b229946 not d748dd42, report sync, cli "longest binary", all fixed). None re-checked.

Left: 1. Council round 4 (both seats; brief at /tmp/claude-1000/brief.txt, update its round and ledger). 2. Fix, round 5 if needed. 3. Fill report's Declined and Audit sections. 4. Timing close (`wf-time.py close --slug engine-overhaul --ticket 108 ...`), fill `## Resolution`, delete this section, commit (no Co-Authored-By), push, return DONE with the four Surfaced tickets.

Read first: assets/108-findings.md, then the report.
