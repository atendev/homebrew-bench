---
id: 081
title: "Close out: measure again and reconcile the docs"
type: task
mode: AFK
status: closed
blocked_by: [027, 031, 033, 034, 036, 058, 061, 071, 073, 074, 075, 076, 077, 078, 079, 080, 124, 125]
claimed: false
---

## Question

Check that the map reached its destination: every audit fix landed, outcomes did not move, and the times are measured.

## Done when

- [x] A function-body edit is timed beside 027's probe.
- [x] `assets/timings.md` has a final column, taken with the same commands as [Measure phase 1](027-measure-phase-1.md): builds, test run, the three 1-fight passes, and the incremental cases.
- [x] `bench baseline verify --sample 100` passes on each table. Nothing under `data/baseline/` is stale.
- [x] Every Q and A id in [merge notes](../assets/merge-notes.md) points at a closed ticket, or at a line in the map's Out of scope section.
- [x] `CONTEXT.md`, the ADRs, `AGENTS.md` and both project skills match the code. Fix what does not, with `domain-modeling`.
- [x] The report lists every source file over about 1,500 lines, and says whether each is fine or needs a follow-up.

## Notes

- Skills: `verify-homebrew-bench`, `homebrew-bench`, `domain-modeling`.
- Sources: the map's Destination.
- The 100-row sample on the spell table is the heaviest step here: about 100 x 600 fights. Start it with `nohup` under the lock, and budget about 10 minutes at 4 threads.
- Run every journey in the verification skill once more.
- If a target from ticket 027 is still missed, say so plainly and surface a ticket. Do not round a miss into a pass.
- Tickets closed as out of scope (058, 034, 070, 071 and others gated by a grilling answer) count as closed for the blocking list.
- Baseline: reads only.

## Resolution

Closed. Times are in `assets/timings.md` "081 Close out". `baseline verify --sample 100` passed (300 rows, seed 1798035963), nothing under `data/baseline/` is stale, every Q and A id points at closed tickets, and the docs were reconciled by static reading. `cargo test` (26.9 to 29.4 s, target 30) and one-spell regen (2.0 to 8.8 s, target 2 min) meet 027's targets. The edit-to-green loop **misses** its 40 s target: 41.1, 37.2, 40.8 and 39.4 s with the probe edit, and about 43 s for a function-body edit (a sum of two measured steps). The cause is two slow `row_fingerprint` tests from ticket 058; surfaced as a ticket. `effect.rs` (1,733 lines) and `baseline.rs` (1,481) are fine. Report: [081 report](../assets/081-close-out-measure-again-and-reconcile-the-docs-report.md). Council APPROVE in round 4.

Timing: wall 1h12m, active 1h12m, user 0s, wait 0s, blocked 0s | setup 48m, audit 9m (2 rounds), fix 14m | tools 740 (602 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 201k | cost $13.09 sonnet-5-6 + $0.03 haiku-5-5
