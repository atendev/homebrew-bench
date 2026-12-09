---
id: 034
title: Build counter pricing
type: task
mode: AFK
status: closed
blocked_by: []
claimed: false
---

## Question

Build the counter pricing decided in [Counter pricing](022-counter-pricing.md): batch counters a held cast when the chance it lands, times the value it denies, beats the reaction reserve plus the weight cost.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- **The test.** Counter when `p × V > reserve + weight cost`. Here p is `1 − save_success(caster, Constitution, reactor's spell save DC)`, V is today's `cast_value`, the reserve is today's `reaction_reserve` (this round's Shield) and the weight cost is `weights.resource_cost` when the counter is limited. The value is weighted by p and the costs are not, because the reaction and the use are spent whether or not the counter lands.
- **No new terms.** No pool term, and `resource_cost` stays a policy constant at 0 that a user can change per run with `--assume policy.weights.resource_cost=<n>`. No stat block or fixture carries a price. A pool with no uses offers no counter, as the engine already does.
- **Reason line.** It shows every term, for example `mage: Counterspell on wizard's shatter (expected 6.2 = 9.5 × 0.65 > reserve 2.0 + cost 0.0)`, and the hold line uses `<=`.
- **Scope of effect.** On the curve the price shows only in the Mage, Archmage and Lich cells. Spell lift gets no new term, but a panel spellcasting fixture now spends counters on casts worth stopping, so a tested spell's lift moves through the counters it draws. A tested counter spell on the party caster is priced the same way as a monster's.
- **Regeneration.** The landing chance changes counter decisions. `POLICY_VERSION` goes from 5 to 6, which makes the curve, the spell panel and the spell baseline stale. Regenerate all three with `--threads 4` or lower. Report how far the Mage, Archmage and Lich move at party levels 2 to 4 against both v5 numbers (78 of 100 at level 3) and pre-counter numbers (66), and whether any panel member changes. There is no numeric gate. If the Mage still reads easier than it did before counters, open a follow-up ticket and do not tune constants. That ticket's text names the unpriced later-counter opportunity as the likeliest cause.
- **Policy version.** Both this ticket and [Build delayed spell effects](030-build-delayed-spell-effects.md) bump `POLICY_VERSION` from 5 to 6 and regenerate the curve, the spell panel and the spell baseline. Whichever is built second takes version 7, or the two are built together. Decide at build time.
- **Records.** Add a "Counter pricing, as built" bullet to ADR 0019 and extend CONTEXT.md's Reaction reserve entry to cover the landing chance. Known limits for the ADR bullet: neither reaction prices the other's later uses; a counter spent on a weak cast can deny a later strong one; Shield pays nothing for later counters it denies; a short shared pool can run dry later when this round's Shield would not have fired; buffs still score zero until [Counters value buffs](036-counters-value-buffs.md) lands.
- Decision report: [../assets/022-counter-pricing-report.md](../assets/022-counter-pricing-report.md).

## Resolution

Built as decided (policy v6, engine 0.1.50): batch counters a held cast when `p × V > reserve + weight cost`, where p is the chance the caster fails the Constitution save at the DC the engine rolls. The reason line shows every term. A spell-cast reaction with no `counter_spell` effect has p = 0 and is no longer taken. Delayed spell effects was not merged, so this build took version 6.

The curve, spell panel and spell lift table are regenerated. Mage wins of 100 at party levels 2 to 4 read 7, 71, 90 (v5: 8, 73, 93; before counters: 8, 66, 84), Archmage and Lich stay at 0, and the only other win change is Lich level 19 (53 to 52). The panel swaps group members at party levels 13 and 15. The Mage still reads easier than before counters at levels 3 and 4, so a follow-up ticket is surfaced and no constant was tuned.

Decision report: [../assets/034-build-counter-pricing-report.md](../assets/034-build-counter-pricing-report.md).

Timing: wall 48m, active 47m, user 0s, wait 45s, blocked 0s | setup 38s, implement 41m, audit 5m (1 round) | tools 104 (2 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 153k | cost $2.75 sonnet-5-5 + $0.01 haiku-5-5
