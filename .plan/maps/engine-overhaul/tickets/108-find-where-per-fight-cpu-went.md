---
id: 108
title: Find where per-fight CPU went
type: research
mode: AFK
status: open
blocked_by: []
claimed: false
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
