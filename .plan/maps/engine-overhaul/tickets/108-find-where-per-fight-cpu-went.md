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

Branch t3/locate-per-fight-cpu-cost. Thread tag wfm-engine-overhaul-108-1797930422 (reuse it).

Done: all measurements (no more needed) and the findings file `assets/108-findings.md` (complete: headline table, four observations, regression-or-artefact table, three fix tickets) plus the "108" section in `assets/timings.md`. Raw run logs in /tmp/claude-1000/-home-aten--t3-worktrees-homebrew-bench-t3-ad75cf16-b98c00c53c458e31/df31cec4-2081-46eb-8946-bc3067b7a0ea/scratchpad (curve*.log, misc.log, ct/*.times; scratch, not committed). The first batch of scratch binaries was stale copies of earlier builds and was discarded; the numbers in the files come only from rebuilt, distinct binaries.

Left, in order:
1. Run deslop (no code changed, so nothing to do) then council-audit, two seats (claude haiku + gemini), judging round 1 against the `## Done when` checklist. Rounds used so far: 0. Open problems: none yet.
2. Fix what the seats raise (evidence gaps are most likely: the 021 cause is stated as not proven; the bane 56 against 32 ms is arithmetic, not measured).
3. Write the decision report `assets/108-find-where-per-fight-cpu-went-report.md` (skip unslop), commit with the work (no Co-Authored-By), push without force, no PR.
4. Fill the ticket's `## Resolution`, delete this Handoff section, run the Timing close (`python3 -I ~/.claude/skills/wayfinder-runner/wf-time.py close --slug engine-overhaul --ticket 108 --name 'Find where per-fight CPU went' --ticket-file .plan/maps/engine-overhaul/tickets/108-find-where-per-fight-cpu-went.md`), commit, push, return DONE. Do not edit map.md. Return the Decisions line and the three Surfaced tickets from the findings.

Read first: assets/108-findings.md, then the ticket.
