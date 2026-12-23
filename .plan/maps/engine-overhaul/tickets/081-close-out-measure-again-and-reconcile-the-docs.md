---
id: 081
title: "Close out: measure again and reconcile the docs"
type: task
mode: AFK
status: open
blocked_by: [027, 031, 033, 034, 036, 058, 061, 071, 073, 074, 075, 076, 077, 078, 079, 080, 124, 125]
claimed: false
---

## Question

Check that the map reached its destination: every audit fix landed, outcomes did not move, and the times are measured.

## Done when

- [ ] A function-body edit is timed beside 027's probe.
- [ ] `assets/timings.md` has a final column, taken with the same commands as [Measure phase 1](027-measure-phase-1.md): builds, test run, the three 1-fight passes, and the incremental cases.
- [ ] `bench baseline verify --sample 100` passes on each table. Nothing under `data/baseline/` is stale.
- [ ] Every Q and A id in [merge notes](../assets/merge-notes.md) points at a closed ticket, or at a line in the map's Out of scope section.
- [ ] `CONTEXT.md`, the ADRs, `AGENTS.md` and both project skills match the code. Fix what does not, with `domain-modeling`.
- [ ] The report lists every source file over about 1,500 lines, and says whether each is fine or needs a follow-up.

## Notes

- Skills: `verify-homebrew-bench`, `homebrew-bench`, `domain-modeling`.
- Sources: the map's Destination.
- The 100-row sample on the spell table is the heaviest step here: about 100 x 600 fights. Start it with `nohup` under the lock, and budget about 10 minutes at 4 threads.
- Run every journey in the verification skill once more.
- If a target from ticket 027 is still missed, say so plainly and surface a ticket. Do not round a miss into a pass.
- Tickets closed as out of scope (058, 034, 070, 071 and others gated by a grilling answer) count as closed for the blocking list.
- Baseline: reads only.

## Resolution

