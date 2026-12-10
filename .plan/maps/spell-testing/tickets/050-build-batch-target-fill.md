---
id: 050
title: Build batch target fill
type: task
mode: AFK
status: open
blocked_by: [034]
claimed: true
---

## Question

Build the batch target fill decided in [Batch targets up to a spell's cap](032-batch-targets-up-to-a-spells-cap.md): every batch plan fills a capped spell's targets up to its cap at the cast level.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- The Resolution of ticket 032 is the spec: the three planner fills (`plan_for`, `modifier_plan`, `heal_plan`), the cap read through the engine helper, the reason wording, the mean-ids diagnostic, the tests, the ADR 0023 "Batch fill" section, the `spell-batch.md` note and the per-spell fill report.
- **Policy version.** Ticket 032 says 6, but [Build counter pricing](034-build-counter-pricing.md) took 6. This build takes the next free number (7, or 8 if delayed spell effects lands first).
- Regenerate the curve, spell panel and spell baseline with `--threads 4` or lower.
- Decision report: [../assets/032-batch-targets-up-to-a-spells-cap-report.md](../assets/032-batch-targets-up-to-a-spells-cap-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/build-batch-target-fill-auto-mode-1`, SHA see `git log -1` (commit `build: regenerate curve...`, pushed). Audit round: 0 (no council run yet). Handoff 2 starts from here. Engine 0.1.75, policy v11.

**Done:**
- Code, tests, ADR 0023, notes, CHANGELOG (with real regen counts) all committed. `nice -n 19 cargo test` passes: 39+10+5+795+10+10 = 869 tests, 0 failed.
- Curve, spell panel and spell-lift regenerated (`bench baseline status` and `--spells` both current). Moves: curve 184 of 620 cells (party wins up 149, down 33, 21 band changes all easier); panel 11 of 18 slots change members; spell baseline 182 of 214 rows move (lift up 71, down 67, same 44), 16 never_cast to measured.
- Decision report written: `.plan/maps/spell-testing/assets/050-build-batch-target-fill-report.md` (committed). Its "Audit" section says only "in the final report".
- Old baselines for diffing are in git history (`HEAD~1`).

**Left, in order:**
1. Council audit, Claude seat only (Gemini and GPT out of quota; say so in the audit line). Up to 5 rounds. Judge against the ticket's Question, ticket 032's Resolution, the diff `git diff wayfinder/spell-testing-master...HEAD`, and the report.
2. Push (no force). Open a PR against `wayfinder/spell-testing-master` if the repo uses PRs, and link it. Skip CI.
3. Run the Timing close (`wf-time.py close --slug spell-testing --ticket 050 --name 'Build batch target fill' --ticket-file <this file>`), write the Resolution, add the Decisions line to the report back, delete this section, commit, push, return DONE.

**Surfaced candidate:** Hold Person's humanoid-only limit is not read by the planner, so it pads an undead target (found in the immunity test; the test uses a Paralyzed condition immunity instead).

**Files to read first:** the decision report, `tactics.rs` (grep `fill_cap`), ticket 032's Resolution.
