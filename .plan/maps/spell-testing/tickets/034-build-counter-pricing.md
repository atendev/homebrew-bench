---
id: 034
title: Build counter pricing
type: task
mode: AFK
status: open
blocked_by: []
claimed: true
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

<Filled in at close: the decision and the reason for it.>

## Handoff

Branch `t3/counter-pricing-auto-mode-2`, work commit `db06260` (`wip:`), not pushed.

**Done.** `decide_counter` and new `counter_chance` in `bench-core/src/tactics.rs`, tests written first. `POLICY_VERSION` 6, engine 0.1.50. ADR 0019 bullet, CONTEXT.md Reaction reserve, `batch-mode.md`, CHANGELOG. Curve, spell panel and spell lift table regenerated and committed. `nice -n 19 cargo test`: 669 passed, 0 failed.

**Left, in order.**
1. Council audit (`council-audit`), round 1. No round dispatched yet. Diff against `wayfinder/spell-testing-master`, leave out `data/baseline/*.json`.
2. Decision report at `../assets/034-build-counter-pricing-report.md`.
3. Timing close, Resolution here, `status: closed`, push, PR against `wayfinder/spell-testing-master`, link it.

**Choices for the report and the audit.**
- p reads the DC on the bound `counter_spell` effect, so a counter with its own DC is priced at that DC.
- A spell-cast reaction with no `counter_spell` effect has p = 0 and is no longer taken.

**Numbers (wins of 100), pre-counter 0.1.29 / v5 now / v6.** Mage L2 8/8/7, L3 66/73/71, L4 84/93/90. Archmage L2 to L4: 0,5,2 / 0 / 0. Lich L2 to L4: all 0. Whole curve changes: those three Mage cells and Lich L19 53 to 52. The ticket's "78" was v5 at engine 0.1.30; round durations later made it 73. Panel: L13 group Vrock out, Mage in; L15 group Mage out, Young Copper Dragon in; L9 single Archmage count 57 to 59.

**Surface a follow-up ticket** (grilling): the Mage still reads easier than before counters at L3 and L4. Its text names the unpriced later-counter opportunity as the likeliest cause, notes other engine changes since 0.1.29 confound the comparison, and says no constants were tuned.

**Read first.** This ticket; `git show db06260 -- bench-core docs CONTEXT.md`.
