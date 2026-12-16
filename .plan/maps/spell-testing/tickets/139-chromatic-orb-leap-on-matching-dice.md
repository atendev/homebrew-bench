---
id: 139
title: Chromatic Orb leap on matching dice
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Is Chromatic Orb's leap to a second target when two damage dice match worth adding to the vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [105 Sorcerous Burst exploding dice](105-sorcerous-burst-exploding-dice.md) (report: ../assets/105-sorcerous-burst-exploding-dice-report.md) (Surfaced; left out of 105).

## Resolution

Yes. Add an optional `leap: {"max": "cast_level" | N≥1}` field to an `attack` effect, and model Chromatic Orb with it.

- **Trigger and chain.** The leap fires when two or more of the effect's own damage dice show the same face, crit-doubled dice included. Only a hit can leap. Each leap is a full new attack against a new target: a new attack roll and a new damage roll of the same bound dice and chosen type. That roll may trigger the next leap. The chain stops at `max`, on a miss, on a roll with no match, or when no eligible target remains. A creature counts as targeted once its attack roll is made, and it is never targeted twice in one cast.
- **Range.** There is no range field. Every living opponent this cast has not targeted is eligible. Intake refuses a homebrew leap range under 30 ft. ADR 0005 and the cast card disclose the overstatement.
- **Targets.** In batch, the planner picks by split-spread scoring. In live, a party caster names 1 to 1+L ids in order. A leap with no id left is lost and logged as `skipped: no_target`, and a duplicate id is refused. A monster caster in live uses the planner pick.
- **Refusals.** Load refuses `leap` on a non-attack effect, on an effect with no damage or more than one damage entry, with `explode`, in a `split` or `repeat` entry, with `max` < 1, on a second `leap` effect in the same entry, and with `max: cast_level` on a cantrip.
- **Planner.** The planner uses the exact chain value, with q_j = P(hit)·p_match(n) + P(crit)·p_match(2n), plus a brute-force cross-check test.
- **Logs and credit.** No extra draws happen without a match, and a golden-log test checks that. Each leap emits a `leap` event, and `tally_casts` credits leaps to the cast.
- **Docs and release.** schema_version stays 1, with an engine minor bump. Bullets go in ADR 0005 and 0014, plus a CONTEXT.md term **Leap**. No new ADR.

Reason: leaving the leap out understates a level-1 baseline spell by about 18% at a 0.65 hit chance, and the gap grows with cast level. One fixed-trigger field covers the only SRD user without speculative generality.

Report: [139 report](../assets/139-chromatic-orb-leap-on-matching-dice-report.md).

Timing: wall 7m, active 6m, user 0s, wait 52s, blocked 0s | grill 2m, implement 38s, audit 3m (2 rounds) | tools 50 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 117k | cost $2.05 opus-5-5 + $0.01 haiku-5-5 + $0.11 sonnet-5-5
