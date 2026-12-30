---
id: 252
title: Why Faerie Fire is cast often and lifts nothing
type: grilling
mode: HITL
blocked_by: [198]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T20:06:39Z
---

## Question

Faerie Fire is now cast 1510 times, with a win lift of -0.015 [-0.047, +0.017] and a change in losing a party member of +0.018 [-0.012, +0.049]. Is that the spell's true worth, a planner that casts it when it should not, or a measure that misses its value? What, if anything, should change?

## Notes

- Skills: `grilling`, `diagnosing-bugs`, `domain-modeling`.
- Source: [198](198-faerie-fires-advantage-as-a-modifier.md) (report: ../assets/198-faerie-fires-advantage-as-a-modifier-report.md).

## Answer

Two causes: Faerie Fire is weak at party level 1, which matters most, and the planner casts it when it should not. The Action it costs takes about 0.045 off its win lift, and the overcasting about 0.012. The measure does not miss its value. Change the planner's price for its Advantage in a new build ticket. Nothing is built here.

Every decision below was made by the grilling subagent (decided in auto mode). The user, when asked, sent the questions to auto mode. [Report](../assets/252-why-faerie-fire-is-cast-often-and-lifts-nothing-report.md), [probe rows](../assets/252-why-faerie-fire-lifts-nothing-probe.md), [probe patch](../assets/252-faerie-fire-price-probe.patch).

**The stored -0.015 is consistent with noise.** The stored row has 1200 fights. Over 60,000 fights the same planner gives a win lift of +0.0007 [-0.0038, +0.0052] and a change in losing a party member of +0.0003.

**The spell is weak here.** A homebrew copy cast as a Bonus Action lifts +0.0575 [+0.0500, +0.0650], so the Advantage works and the lift sees it. Paying the caster's Action uses up nearly all of that. The best price tried reaches +0.0126. This holds for party level 1 and the current panel. The Invisible benefit stays an agent clause, and higher party levels are not measured.

**The planner overcasts it.** It prices the Advantage at 0.5 of our side's expected attack damage on the target, each round. That is too much in two ways:

1. Advantage adds less for an attacker that already hits often. The gain is about 1 minus the hit chance, plus critical hits.
2. The first round counts the caster's own attack, but the caster spent its Action on the spell.

| Price (60,000 fights) | Casts | Win lift |
|---|---|---|
| as built | 75151 | +0.0007 [-0.0038, +0.0052] |
| real gain from hit chances | 49731 | +0.0110 [+0.0073, +0.0147] |
| caster's first-round attack left out | 50217 | +0.0085 [+0.0047, +0.0123] |
| both | 26468 | +0.0126 [+0.0097, +0.0154] |

**The rule to build**, for an `attacks_against` modifier with `advantage` on an opponent only:

1. Its worth per round is the difference between our side's expected attack damage on the target with and without the Advantage, read through the planner's own `hit_chance`. No constant is fitted.
2. A cast that takes the Action leaves out the caster's own part in the first round. A Bonus Action cast keeps it. `BuffOutlook.action_cast` already makes this split for marks that land through a saving throw. An attack roll's `on_hit` effects set it to false today, so the build must cover a spell attack cast with the Action too. A weapon attack's rider keeps the attacker's part, since later attacks of the same Action can use it.
3. The top-target rule, the buff horizon, the concentration keep, the cut at the dropping hit and the zero inside a `threat` read all stay.
4. The Advantage is added as one more source before the roll is resolved, not by upgrading the resolved roll as the probe did. So it adds nothing on a target that already grants Advantage, or where Advantage and Disadvantage already cancel. This removes the double count that ADR 0012 lists. A Restrained that ends early then reads slightly low, which is accepted.

Restrained and Blinded keep their 0.5. The real gain on their shared term took Web from +0.147 to +0.131, outside its interval, while Entangle, Color Spray and Black Tentacles barely moved. The cause is not known. ADR 0012 records that the two prices differ on purpose.

**Rejected.** Leaving the planner alone: homebrew spells that give this Advantage take the same price and are overcast too. A fitted flat price: 0.2 to 0.4 all measured near +0.009, no better. More fights per stored row: reports already show the interval and treat overlapping spells as level, and four times the fights needs a full regen.

**Known trade-off.** Both corrections are chosen on principle. Their intervals overlap with the real gain alone, and the group half reads +0.0033 with both against +0.0109 with the real gain alone.

**Ticket to add.**

- *Price Faerie Fire's Advantage from hit chances* (task, AFK, regen, no blockers; never beside another regen).
  - The rule above, with tests for: the caster left out on an Action cast (through a save, and through a spell attack hit) and kept on a Bonus Action cast, a target that already grants Advantage, a roll where both already cancel, and a roll with only Disadvantage.
  - Add a feature to `RULES` (ADR 0036) at epoch 1, detected from an `attacks_against` modifier with `advantage` borne by the target. Leave `POLICY_VERSION` and `RULES_EPOCH` alone. No rules vintage step, since only the planner changes. Update the pricing paragraphs in ADR 0012 and the feature list in ADR 0036.
  - Expect one stale row, Faerie Fire's. If `bench baseline status` names more, find out why before regenerating. Then run `bench baseline verify --sample 40 --threads 4`. If it fails, stop: the wider bump means a full regen, which needs the user's say-so.
  - Accept on a run at 5000 fights per member next to the present planner: fewer casts, and a win lift whose interval lies wholly above 0. The probe upgraded the resolved roll, so +0.0126 is an estimate for this rule and not a measurement of it. If the run misses the check, stop and report. The stored row is too coarse to show a change of 0.01.
