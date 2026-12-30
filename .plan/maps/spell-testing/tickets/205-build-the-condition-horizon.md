---
id: 205
title: Build the condition horizon
type: task
mode: AFK
blocked_by: [204]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-29T14:38:44Z
---

## Question

Build the rule 197 decided. A condition whose `horizon(duration)` is 2 counts `min(2, rounds_left)` rounds, never less than its first; round 2 is weighed by the hold chance squared, the concentration keep, the repeat save failing and the part of the second round the fight has left. The Advantage damage counts over the same rounds, its second round also cut to `rounds_to_drop(actor, target) - 1`. Restrained, Blinded, Poisoned and Frightened take their factor from the attack-roll share of the target's threat, carried conditions included. Blinded is priced like Restrained (0.5 plus the Advantage damage). A landing already multiplied by rounds (zone firings, a repeat, a turn-start modifier) counts one turn each, `save_count_value` weighs the same rounds instead of discounting twice, and nested `threat` reads and escapes stay at one round. Four commits, each with a quick probe (kill test, attack share, Blinded, horizon). The first is 204's rule: `Value` gains `later` (the Advantage term, `rider_value`, a non-`instant` delayed effect's damage and `repeat_damage`), kept apart from `damage` and added wherever the whole damage is read today; one helper tests `damage >= Hit Points` before the Hit Point cap, for the first target, each extra target and `opportunity_value`; the reason text drops "likely drops it" when the bonus goes. Its tests: a restraining strike whose total passes the target's Hit Points but whose own damage does not (no bonus) and one whose own damage does, then one case each for a rider, a delayed effect, an `instant` delayed effect, `repeat_damage`, `drop_to_zero`, an extra target and an Opportunity Attack with a rider. Its probe runs all four parts together on Blindness/Deafness, Acid Arrow, Ice Knife, Bane and one homebrew single-target Restrained. The other three commits follow, with tests for each point, including a zone, a repeat, a `save_count` and a one-turn duration.

## Notes

- Skills: `tdd`, `verify-homebrew-bench`.
- Bump `POLICY_VERSION`, which every fingerprint reads, so every row goes stale. This ticket does not regenerate: the one shared full regen is [223](223-regenerate-the-baselines-for-the-concentration-estimate.md). Name any test that reads committed rows and fails until then. No rules vintage step. Amend ADR 0012, its Restrained paragraph included.
- Source: [197 Value conditions over the buff horizon](197-value-conditions-over-the-buff-horizon.md) (report: ../assets/197-value-conditions-over-the-buff-horizon-report.md).
- Source: [204 Keep the Restrained Advantage damage out of the kill bonus](204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus.md) (report: ../assets/204-keep-the-restrained-advantage-damage-out-of-the-kill-bonus-report.md); see its Resolution.

## After the engine overhaul

The curve, panel and spell report moved to [223](223-regenerate-the-baselines-for-the-concentration-estimate.md), which runs the one shared full regen. The probes in the four commits stay here.

## Answer

Built as decided by 197 and 204, with `POLICY_VERSION` 23 and ADR 0012 amended. A condition that can reach two turns counts up to two rounds cut to the fight's length; later damage stays out of the kill bonus; attack-only conditions use the attack-roll share; Blinded is priced like Restrained. Anything the caller already multiplies by rounds counts one turn. Every row is stale until 223 regenerates, and five tests that read committed rows fail until then.

Excluded: a baseline regeneration (223), a rules vintage step, and counting past two rounds, so a `save_count` of 3 failures never converts.

Report: [205 report](../assets/205-build-the-condition-horizon-report.md).
