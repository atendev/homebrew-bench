---
id: 108
title: Find where per-fight CPU went
type: research
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Tickets 007 and 008 claimed per-fight CPU savings of 32% and 40%, but ticket 027 measured HEAD within 12% of a same-day 0.1.86 control (curve +3%, spells 0%, bane batch +7%), and the bane regen costs 56 ms per fight against the audit's 32 ms. Two more findings: the cli test binary is slower at HEAD (3.19 s to 6.26 s), and HEAD passes on disk show wall time well above user time. Find where the per-fight time goes and why the claimed savings do not show.

## Done when

- [x] A findings file in `assets/` names the cause or causes of each of the four observations with the measurement behind each.
- [x] It says what is a regression and what is a measurement artefact.
- [x] It lists fix tickets (one line each) for any regression.

## Notes

- Skills: `verify-homebrew-bench`.
- Sources: [027 report](../assets/027-measure-phase-1-report.md) and `assets/timings.md` section "027 Measure phase 1".
- Research ticket, no code change. One heavy job at a time under the lock. No full regen.

## Resolution

The claimed savings are real and 027 did not see them because of how it measured. Findings: [108-findings.md](../assets/108-findings.md). Decision report: [108-find-where-per-fight-cpu-went-report.md](../assets/108-find-where-per-fight-cpu-went-report.md).

- 007 and 008 hold: 007 is -31% at 1 and 5 fights, 008 -48% on spells at 1 fight; 036 later cut 5-fight cost by 45%. 027's `--fights 1` runs are dominated by a fixed cost of about 7 to 8 s per curve pass (021's worker thread per `run_fights` call, proven, about 4 s; the rest arrives with 031, probably its per-cell template, OPEN). That fixed cost is a small regression at the default 100 fights and a large one at 1 fight. At `--fights 1`, 021 also cancelled 008's spells saving (+22.3 s; 13.4 s recovered inline, 8.9 s unexplained; fixed or per-fight OPEN).
- Bane batch +6% before 036 is a regression between 021 and d748dd42, not bisected, cured by 036. Bane 56 against 32 ms per fight: OPEN (no regression between the two commands on one binary; the gap to the 304.7 s run is unexplained).
- cli test binary: added coverage, not a slowdown; the 25 shared tests got 32% faster, and three new regen-selector tests (6.5, 4.9, 3.0 s) set the wall.
- Wall above user on disk: an artefact of the overlay disk for `panel` (also in the 0.1.86 control). The spells pass waited about 26 s on disk at 027's HEAD 2b229946, pre-036, likely `sync_data` per journal row (untimed).

Fix tickets: cut the per-cell fixed cost at one fight per cell; batch the journal's `sync_data`; slim the three slowest regen-selector cli tests; add a verify-homebrew-bench rule to time per-fight claims at 5 or more fights. Audit: council APPROVE in attempt 2 round 5 (claude 8, gemini 9), 2 minor problems declined.

Timing: wall 1h49m, active 1h40m, user 0s, wait 8m, blocked 0s | setup 36s, research 57m, implement 4m, audit 38m (5 rounds), fix 7m | tools 260 (33 subagent) | limits 0, compactions 0, handoffs 3 | ctx peak 142k | cost $5.56 sonnet-5-5 + $0.11 haiku-5-5 + $3.66 opus-5-5
