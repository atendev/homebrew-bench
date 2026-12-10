---
id: 050
title: Build batch target fill
type: task
mode: AFK
status: closed
blocked_by: [034]
claimed: false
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

Built as ticket 032 decided: `plan_for`, `modifier_plan` and `heal_plan` fill a capped spell's targets up to its cap at the cast level, reading the cap through `fill_cap` over the engine's `TargetCount`. A target worth 0 is never padded in, and an ability that mixes an Attack with a Cast keeps one id. The plan reason names every target and the count against the cap, and the spell lift reports mean ids per cast.

- **Versions.** Engine 0.1.75, `POLICY_VERSION` 11 (the next free number, as the ticket Notes say).
- **Baselines.** Curve, spell panel and spell lift regenerated. Curve: 184 of 620 cells move (wins up in 149, down in 33, 2 deaths only, 21 change band, all easier). Panel: 11 of 18 slots change members. Spell baseline: 182 of 214 rows move.
- **Audit.** Council auto mode, Claude seat only (Gemini and GPT out of quota): APPROVE at round 3, score 8. Round 1 and 2 problems (a loose refusal test, the Attack guard, a CHANGELOG count) are fixed; two minor round 3 problems are declined.
- **Surfaced.** Hold Person's humanoid-only limit is not read by the planner, so it can pad an undead target.
- Decision report: [../assets/050-build-batch-target-fill-report.md](../assets/050-build-batch-target-fill-report.md). PR: https://github.com/atendev/homebrew-bench/pull/35.

Timing: wall 1h03m, active 1h02m, user 0s, wait 0s, blocked 0s | implement 54m, audit 4m (3 rounds), fix 1m, handoff 37s | tools 175 (6 subagent) | limits 0, compactions 0, handoffs 2 | ctx peak 156k | cost $5.24 sonnet-5-5 + $0.02 haiku-5-5
