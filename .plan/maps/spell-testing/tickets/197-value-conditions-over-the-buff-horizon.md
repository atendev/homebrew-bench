---
id: 197
title: Value conditions over the buff horizon
type: grilling
mode: HITL
status: closed
blocked_by: [196]
claimed: false
---

## Question

Should a condition be valued over the buff horizon? A condition counts one turn and a modifier counts up to two.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [189 Why batch almost never casts Entangle](189-why-batch-almost-never-casts-entangle.md), "Tickets to add" and Resolution (report: ../assets/189-why-batch-almost-never-casts-entangle-report.md).
- Include Blinded's Advantage term and why Color Spray gets worse when cast.

## Resolution

**Yes. A condition counts up to two rounds, like a modifier.** Two other prices change in the same build, because two rounds would double their error: attack Disadvantage no longer takes a share of saving-throw damage, and Blinded is priced like Restrained. Nothing is built here. Resolved in auto mode, 12 questions, by a sonnet grilling subagent. [Report](../assets/197-value-conditions-over-the-buff-horizon-report.md), [probe rows](../assets/197-condition-horizon-probe.md).

**Why Color Spray gets worse when cast.** Its Blinded lasts one turn, so the horizon does not touch it. The planner prices Blinded as a share of all the target's threat, but Blinded only hinders attack rolls. Pushed to cast, the caster blinds the green dragon wyrmling (score 5.99) instead of using Fire Bolt (4.37), and the dragon breathes for 6d6, a saving throw Blinded does not touch. That member's win lift is -0.096 and its casualty change +0.113, the largest loss of the six. With the rule below the spell's lift is -0.005 ±0.018: still cast often, no longer clearly harmful, and still a weak spell. That is an honest verdict.

**The rule to build.**

1. **Rounds.** A condition whose `horizon(duration)` is 2 counts `min(2, rounds_left)` rounds, never less than its first. Any shorter duration counts one turn, as today, never 0.
2. **Weights.** Round 1 is unchanged: the damage hold chance alone. Round 2 is the hold chance squared, times the concentration keep if concentration holds the condition, times the chance the repeat save fails for `until_save` with an end-of-turn save, times the part of the second round the fight has left. No probe isolated these weights; they are the ones the planner already uses. The share a carried condition already takes comes off each round.
3. **Advantage damage** (the Restrained term) counts over the same rounds, with its second round also cut to `rounds_to_drop(actor, target) - 1`. It counts only on the focused target, which dies sooner than the fight ends. The threat share is not cut this way: an area's other targets stand longer.
4. **Attack share.** Restrained, Blinded, Poisoned and Frightened take their factor from the attack-roll part of the target's threat: its likely action's expected attack damage over its attack plus save damage. The same share applies to a carried condition of the four. A target whose likely action deals neither keeps the whole threat.
5. **Blinded** joins Restrained: 0.5, plus the Advantage damage. The engine gives both conditions the same two attack effects. Frightened, Poisoned, Prone and Grappled stay at 0.25.
6. **No double counting.** A landing already multiplied by rounds (a zone's firings, a spell's repeat, a turn-start modifier) counts one turn each time. `save_count_value` averages its walk over the rounds against a flat value, so it must weigh the same rounds instead of discounting twice.
7. A nested `threat` read keeps one turn, and an escape keeps its one-round value.

**Measured** (500 fights per panel member, today and then the whole rule, the `R+atk+bl` rows). "With" is the win rate with the spell, since the control party plays under the new rule too:

| Spell (party level) | Casts | Win lift | With |
|---|---|---|---|
| Entangle (1) | 3006 to 2718 | +0.070 to +0.065 | 0.661 to 0.655 |
| Color Spray (1) | 64 to 4201 | -0.001 to -0.005 | 0.589 to 0.585 |
| Web (3) | 3359 to 2611 | +0.078 to +0.127 | 0.628 to 0.728 |
| Blindness/Deafness (3) | 431 to 3389 | +0.016 to +0.036 | 0.566 to 0.636 |
| Hold Person (3) | 505 to 690 | +0.013 to +0.016 | 0.563 to 0.616 |
| Hypnotic Pattern (5) | 2566 to 2713 | +0.065 to +0.047 | 0.623 to 0.621 |
| Fear (5) | 128 to 270 | -0.004 to -0.003 | 0.554 to 0.571 |
| Black Tentacles (7) | 1644 to 1626 | +0.021 to +0.020 | 0.632 to 0.633 |

The control party goes from 0.590 to 0.590 at level 1, 0.550 to 0.600 at 3, 0.558 to 0.574 at 5 and 0.611 to 0.613 at 7. Most of the level 3 rise is one member, four gelatinous cubes (0.586 to 0.884, read from the horizon-only `add` run; its level 3 control rate is the same 0.600). So the horizon is a consistency fix that does no measured harm to the control party, not a proven gain at every level. Hypnotic Pattern's lift falls because its control rises.

**Rejected.** Cutting every condition to the target's `rounds_to_drop`: it loses most of the gain (control 0.557 at level 3). Weighting round 1 by concentration, as modifiers do: no better overall, and in the horizon-only probe Banishment fell to 323 casts from 798. Conditions and modifiers therefore differ in round 1, a known difference for ADR 0012.

**Ticket to add.**

- *Build the condition horizon* (AFK, regen, blocked by *Keep the Restrained Advantage damage out of the kill bonus*, since Blinded and a second round enlarge that term).
  - Three commits, each with its own quick probe so a bad row can be traced: attack share, Blinded, horizon. Tests pin each numbered point, with one each for a zone, a repeat, a `save_count` and a one-turn duration.
  - Bump `POLICY_VERSION`, which every fingerprint reads. The standard party casts conditions, so the curve, the panel and the lift table can all move. No rules vintage step: only batch calls the planner. **The full regen (about 17 min) needs the user's say-so.** Regenerate the curve, then the panel, then the spells, and amend ADR 0012.
  - Report the CR curve's moved cells, panel members that change, and the spells not measured here: Sunburst, Hold Monster, Banishment, Irresistible Dance, Divine Word, Stinking Cloud, Contagion, Flesh to Stone, Hideous Laughter and Sleep. Look at Sleep first: it has the largest lift in the probe (+0.141). Stop and ask if a spell's win rate with it falls wholly below its old interval.

Timing: wall 1h04m, active 1h03m, user 0s, wait 44s, blocked 0s | grill 16m, research 46m, audit 51s (2 rounds), gate 44s | tools 63 (2 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 193k | cost $3.07 opus-5-6 + $0.11 sonnet-5-5 + $0.01 haiku-5-5
