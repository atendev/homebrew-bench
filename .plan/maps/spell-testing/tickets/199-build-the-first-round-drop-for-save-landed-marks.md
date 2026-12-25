---
id: 199
title: Build the first-round drop for save-landed marks
type: task
mode: AFK
status: closed
blocked_by: [196]
claimed: false
---

## Question

Drop the first term of `weighted_rounds` for a `from: source` `extra_damage` rider in the failure list of a saving throw (Hit Point bands and `choose_one` options included) when a cast in the Action section lands it, as 192 decided. The plan passes "this cast takes the Action" down to the save's riders, and `save_count_value` uses the same value. Other casting costs, non-cast Actions, `on_hit` marks, other riders and turn-start marks stay as they are.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [192 Should a mark landed by a failed save also skip its first round](192-should-a-mark-landed-by-a-failed-save-also-skip-its-first-round.md), Resolution (report: ../assets/192-should-a-mark-landed-by-a-failed-save-also-skip-its-first-round-report.md).
- Add a `save_marks` feature to `RULES` (ADR 0036) at epoch 1, detected from a save whose failure list holds such a rider. No policy version or `RULES_EPOCH` bump and no vintage step (ADR 0035).
- Replace the test `a_mark_that_rides_a_failed_save_scores_the_same_under_either_cost` with one that pins the drop at Action cost and none at Bonus cost. Add one where the damage curse loses the top rank to another curse only because of the drop. Pin the unchanged cases, `on_hit` and non-cast Actions among them.
- Amend ADR 0012's Ticket 168 entry and list the feature in ADR 0036.
- Regen ticket: regenerate the stale rows, then run `bench baseline verify --sample 40 --threads 4`. Compare the regenerated Bestow Curse row with the prototype's (no change) and report any difference. Never run beside another regen ticket.

## Resolution

**Built.** An Action-section cast that lands a source-only `extra_damage` mark on a failed save now drops the first round, under `save_marks` epoch 1, so the planner values it like the plain mark 192 compared it with. The Bestow Curse row regenerated with no number changed, matching the prototype; `verify --sample 40` passed. Report: [../assets/199-build-the-first-round-drop-for-save-landed-marks-report.md](../assets/199-build-the-first-round-drop-for-save-landed-marks-report.md).

Timing: wall 34m, active 32m, user 0s, wait 2m, blocked 0s | implement 30m, audit 3m (2 rounds) | tools 58 (1 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 187k | cost $1.69 sonnet-5-6 + $0.01 haiku-5-5
