---
id: 205
title: Build the condition horizon
type: task
mode: AFK
status: open
blocked_by: [204]
claimed: false
---

## Question

Build the rule 197 decided. A condition whose `horizon(duration)` is 2 counts `min(2, rounds_left)` rounds, never less than its first; round 2 is weighed by the hold chance squared, the concentration keep, the repeat save failing and the part of the second round the fight has left. The Advantage damage counts over the same rounds, its second round also cut to `rounds_to_drop(actor, target) - 1`. Restrained, Blinded, Poisoned and Frightened take their factor from the attack-roll share of the target's threat, carried conditions included. Blinded is priced like Restrained (0.5 plus the Advantage damage). A landing already multiplied by rounds (zone firings, a repeat, a turn-start modifier) counts one turn each, `save_count_value` weighs the same rounds instead of discounting twice, and nested `threat` reads and escapes stay at one round. Four commits, each with a quick probe (kill test, attack share, Blinded, horizon). The first is 204's rule: `Value` gains `later` (the Advantage term, `rider_value`, a non-`instant` delayed effect's damage and `repeat_damage`), kept apart from `damage` and added wherever the whole damage is read today; one helper tests `damage >= Hit Points` before the Hit Point cap, for the first target, each extra target and `opportunity_value`; the reason text drops "likely drops it" when the bonus goes. Its tests: a restraining strike whose total passes the target's Hit Points but whose own damage does not (no bonus) and one whose own damage does, then one case each for a rider, a delayed effect, an `instant` delayed effect, `repeat_damage`, `drop_to_zero`, an extra target and an Opportunity Attack with a rider. Its probe runs all four parts together on Blindness/Deafness, Acid Arrow, Ice Knife, Bane and one homebrew single-target Restrained. The other three commits follow, with tests for each point, including a zone, a repeat, a `save_count` and a one-turn duration.

## Notes

- Skills: `tdd`, `verify-homebrew-bench`.
- Regen ticket: bump `POLICY_VERSION`, which every fingerprint reads, so every row goes stale. The full regen (about 17 min) needs the user's say-so. Regenerate the curve, then the panel, then the spells. No rules vintage step. Amend ADR 0012, its Restrained paragraph included.
- Report the CR curve's moved cells, changed panel members and the spells 197 did not measure: Sleep first (largest probe lift, +0.141), Sunburst, Hold Monster, Banishment, Irresistible Dance, Divine Word, Stinking Cloud, Contagion, Flesh to Stone and Hideous Laughter. Stop and ask if a spell's win rate with it falls wholly below its old interval.
- Source: [197 Value conditions over the buff horizon](197-value-conditions-over-the-buff-horizon.md) (report: ../assets/197-value-conditions-over-the-buff-horizon-report.md).
- Source: [204 Keep the Restrained Advantage damage out of the kill bonus](204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus.md) (report: ../assets/204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus-report.md); see its Resolution.

## Resolution

<Filled in at close: the decision and the reason for it.>
