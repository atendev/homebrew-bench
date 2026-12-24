---
id: 192
title: Should a mark landed by a failed save also skip its first round
type: grilling
mode: HITL
status: closed
blocked_by: [170]
claimed: false
---

## Question

Should the batch planner drop the first round of a mark that lands on a failed save (Bestow Curse), as it does for a mark that is the whole effect of an Action cast?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [168 Build source-only attack Disadvantage and spell-damage marks](168-build-source-only-attack-disadvantage-and-spell-damage-marks.md) (report: ../assets/168-build-source-only-attack-disadvantage-and-spell-damage-marks-report.md), "Which marks drop the first round?".
- Today a save-landed mark goes through `rider_value` and scores as before, as 120 states. Changing it is a batch policy change.

## Resolution

**Yes, when the save belongs to a cast that takes the caster's Action.** The caster's hits start next turn whether or not a save gates the mark, and the failure chance already scales the value separately. Resolved in auto mode. Decision report: [../assets/192-should-a-mark-landed-by-a-failed-save-also-skip-its-first-round-report.md](../assets/192-should-a-mark-landed-by-a-failed-save-also-skip-its-first-round-report.md).

- **Rule.** A `from: source` `extra_damage` rider in the failure list of a saving throw (Hit Point bands and `choose_one` options included) drops the first term of `weighted_rounds` when a cast in the Action section lands it. This is the plain mark's rule, so there is one rule for both.
- **Unchanged.** Bonus Action, legendary, reaction and extra-action casts; non-cast Actions; marks landed by an attack's `on_hit`, where a later attack roll of the same cast can carry the mark (a known bias, recorded in ADR 0012); every other rider on the same save, because the bearer's and allies' turns come before the caster's next one; and marks a turn-start modifier lands.
- **How it travels.** The plan passes "this cast takes the Action" down to the save's riders. `rider_value` does not read the planner's section, which would also reach the threat of other creatures. `save_count_value` uses the same value, so what it subtracts matches what was added.
- **Epoch.** A new `save_marks` feature at epoch 1 (ADR 0036), detected from a save whose failure list holds such a rider. It stales every row that uses a spell of that shape. Today that is Bestow Curse alone: a scan of `data/spells/effects.json` found three `from: source` riders, and Hex and Hunter's Mark land theirs without a save. No policy version or `RULES_EPOCH` bump. No vintage step (ADR 0035) either: `tactics::choose` is called only from `bench-core/src/batch/fight.rs`, so no live encounter changes.
- **Measured.** A throwaway prototype ran the level 5 Bestow Curse row (600 fights). The damage curse was the best of the nine curses in 229 of 2,891 valuations, down from 665. Casts (31), win lift and casualties did not move, so the change corrects which curse the planner ranks first and not the row.

One build ticket follows:

1. **Build the first-round drop for save-landed marks**: task, AFK, blocked by [Build the Restrained price](196-build-the-restrained-price.md), which also adds a `RULES` feature and runs a regen. Rule, travel and epoch as above. Replace the test `a_mark_that_rides_a_failed_save_scores_the_same_under_either_cost` with one that pins the drop at Action cost and none at Bonus cost, and add one where the damage curse loses the top rank to another curse only because of the drop. Pin the unchanged cases, `on_hit` and non-cast Actions among them. Amend ADR 0012's Ticket 168 entry and list the feature in ADR 0036. Regenerate the stale rows, then run `bench baseline verify --sample 40 --threads 4`. Compare the regenerated row with the prototype's (no change) and report any difference, because the prototype also reached cases this rule leaves out.

Timing: wall 7m, active 7m, user 0s, wait 0s, blocked 0s | grill 5m, audit 1m (3 rounds) | tools 42 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 143k | cost $1.76 opus-5-6 + $0.02 haiku-5-5 + $0.10 sonnet-5-5
