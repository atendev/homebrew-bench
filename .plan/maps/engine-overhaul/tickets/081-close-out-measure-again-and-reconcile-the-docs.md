---
id: 081
title: "Close out: measure again and reconcile the docs"
type: task
mode: AFK
status: open
blocked_by: [027, 031, 033, 034, 036, 058, 061, 071, 073, 074, 075, 076, 077, 078, 079, 080, 124, 125]
claimed: true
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


## Handoff

Branch `t3/close-out-measure-auto-mode-docs`, work at f8bd4815 (plus this commit). Master `wayfinder/engine-overhaul-master`.

Done: timings column, incremental cases, `verify --sample 100` (300 rows ok), Q/A check, journeys (all pass), large-file list, partial doc reconcile, decision report `assets/081-close-out-measure-again-and-reconcile-the-docs-report.md`.

Council round 1 used: claude (haiku) DISAPPROVE 6, gemini APPROVE 8. gpt out of credits (two-seat).

Left, in order:
1. Claude blocking: finish the doc check (Done-when 5): behaviour claims in ADRs 0001, 0003, 0004, 0006, 0008, 0009, 0014-0019, 0021-0032, 0034; CONTEXT.md spell lift, panel, placement, difficulty bands, history, replay, public view, modifier rules; homebrew-bench references other than live-mode. Read-only sonnet subagents, one area each. Update the report's coverage section.
2. Claude minors: surfaced ticket is returned to the master (say so in report); Q/A check script not in diff (quote it or commit it).
3. Gemini minors: verify SKILL.md:110 "9 to 12 s" body-edit build vs measured 14-15; SKILL.md:145 RULES_EPOCH text ignores per-feature epochs; "46 min" for `--full` in AGENTS.md:13 and SKILL.md:147 is stale (estimate it, don't run a full regen); timings.md probe range omits 8.9/9.0 s restore builds; log lib-only, report-time and verify/check outputs into `081-raw-timings.log`.
4. Council round 2, report, timing close, resolution, push, PR against master (`gh`/pull_request_create, link it).

Read first: the decision report, `timings.md` section "081 Close out". Scratch verify copy is disposable. Surfaced so far: "Cut the two per-feature epoch tests in row_fingerprint" | task | none. Edit-to-green target missed (37.2-41.1 s).
