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

Build the rule 197 decided. A condition whose `horizon(duration)` is 2 counts `min(2, rounds_left)` rounds, never less than its first; round 2 is weighed by the hold chance squared, the concentration keep, the repeat save failing and the part of the second round the fight has left. The Advantage damage counts over the same rounds, its second round also cut to `rounds_to_drop(actor, target) - 1`. Restrained, Blinded, Poisoned and Frightened take their factor from the attack-roll share of the target's threat, carried conditions included. Blinded is priced like Restrained (0.5 plus the Advantage damage). A landing already multiplied by rounds (zone firings, a repeat, a turn-start modifier) counts one turn each, `save_count_value` weighs the same rounds instead of discounting twice, and nested `threat` reads and escapes stay at one round. Three commits, each with a quick probe (attack share, Blinded, horizon), with tests for each point, including a zone, a repeat, a `save_count` and a one-turn duration.

## Notes

- Skills: `tdd`, `verify-homebrew-bench`.
- Regen ticket: bump `POLICY_VERSION`, which every fingerprint reads, so every row goes stale. The full regen (about 17 min) needs the user's say-so. Regenerate the curve, then the panel, then the spells. No rules vintage step. Amend ADR 0012.
- Report the CR curve's moved cells, changed panel members and the spells 197 did not measure: Sleep first (largest probe lift, +0.141), Sunburst, Hold Monster, Banishment, Irresistible Dance, Divine Word, Stinking Cloud, Contagion, Flesh to Stone and Hideous Laughter. Stop and ask if a spell's win rate with it falls wholly below its old interval.
- Source: [197 Value conditions over the buff horizon](197-value-conditions-over-the-buff-horizon.md) (report: ../assets/197-value-conditions-over-the-buff-horizon-report.md).

## Resolution

<Filled in at close: the decision and the reason for it.>
