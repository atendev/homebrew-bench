---
id: 050
title: Build batch target fill
type: task
mode: AFK
status: open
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

<Filled in at close: the decision and the reason for it.>
