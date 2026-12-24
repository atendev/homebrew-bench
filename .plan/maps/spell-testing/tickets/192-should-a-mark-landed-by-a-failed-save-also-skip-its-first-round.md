---
id: 192
title: Should a mark landed by a failed save also skip its first round
type: grilling
mode: HITL
status: open
blocked_by: [170]
claimed: false
---

## Question

Should the batch planner drop the first round of a mark that lands on a failed save (Bestow Curse), as it does for a mark that is the whole effect of an Action cast?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [168 Build source-only attack Disadvantage and spell-damage marks](168-build-source-only-attack-disadvantage-and-spell-damage-marks.md) (report: ../assets/168-build-source-only-attack-disadvantage-and-spell-damage-marks-report.md), "Which marks drop the first round?".
- Today a save-landed mark goes through `rider_value` and scores as before, as 120 states. Changing it is a batch policy change.
