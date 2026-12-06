---
id: 022
title: Counter pricing
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

A limited counter costs nothing at the default `resource_cost` of 0, so the Mage reads easier at levels 2 to 4. How is a counter priced against Shield and against the spell it stops?

Decide:

- Whether a counter's cost is a slot, a reaction, a spell-lift offset or something else, and who sets `resource_cost`
- How the price reads in the monster CR curve and in spell lift
- Whether the change moves the committed curve or panel, and so needs a regeneration

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: the map's old fog item, carried from the [archived map](../../../archive/homebrew-bench-map.md) (Counter pricing).
- [ADR 0019](../../../../docs/adr/0019-counterspell-through-a-spell-cast-window.md) (Counterspell through the cast window) and [ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md).
- The map names this and SRD agent clauses on cast as the likeliest next tickets.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

A limited counter pays a derived price: a pool cost for the later Shields its shared pool loses, on top of today's reaction reserve. The value it denies is weighted by the chance the counter lands. Nobody authors a price, and `weights.resource_cost` keeps its meaning. Resolved in auto mode: the main thread asked, and a grilling subagent decided. Decision report: [022-counter-pricing-report](../assets/022-counter-pricing-report.md).

- **The test.** Batch counters a held cast when `p × V > reserve + pool cost + weight cost`. Here p is `1 − save_success(caster, Constitution, reactor's spell save DC)`, the chance the caster fails the save. V is today's `cast_value`. The reserve is today's reserve for this round's reaction. The weight cost is `weights.resource_cost` when the counter is limited. The reaction and the use are spent whether or not the counter lands, so the value is weighted and the costs are not.
- **Pool cost.** S × min(1, R / u). S is the value of the ready hit-trigger reactions that share the counter's pool, computed this round as `reaction_reserve` computes Shield. u is the pool's uses left before this counter, and R is `rounds_left(reactor)`. The pool is a `per_day` group, the entry's own usage count, or one slot level. For a slot cast, only reactions on the same slot level share it. The pool cost is 0 on an unlimited entry (the Lich), on a pool no other reaction shares, and when R is 0 or unknown. A pool with no uses offers no counter. The cost stays small while the pool is deep and reaches a full Shield as it runs short, with no threshold for batch numbers to flip on.
- **Who sets `resource_cost`.** No one new. It stays a policy constant at 0, meaning scarcity across encounters, and a user can change it per run with `--assume policy.weights.resource_cost=<n>`. The pool cost is derived and has no setting. No stat block or fixture carries a price. Raising the default was rejected because it moves every limited ability on the curve, and an authored price per entry was rejected as an arbitrary number.
- **The reason line** shows every term, for example `mage: Counterspell on wizard's shatter (expected 6.2 = 9.5 × 0.65 > reserve 2.0 + pool 1.3 + cost 0.0)`, and the hold line uses `<=`.
- **How it reads.** On the curve, the price shows only in the Mage, Archmage and Lich cells, since the standard party has no counter. Spell lift gets no new term. A panel spellcasting fixture now spends its counters on casts worth stopping, so a tested spell's lift moves through the counters it draws. A tested counter spell on the party caster uses the same rule. No other ability shares its slot level in a lift row, so its pool cost is 0 and only the reserve and the landing chance price it.
- **Regeneration.** Yes. `POLICY_VERSION` goes from 5 to 6, which makes the curve, the spell panel and the spell baseline stale. The build regenerates all three with `--threads 4` or lower. It reports how far the Mage, Archmage and Lich move at party levels 2 to 4 against both v5 (78 of 100 at level 3) and pre-counter (66) numbers, and whether any panel member changes. There is no numeric gate. If the Mage still reads easier than it did before counters, the build opens a follow-up ticket and does not tune constants.
- **Records.** The build adds a "Counter pricing, as built" bullet to ADR 0019, extends CONTEXT.md's Reaction reserve entry to counters and defines "Pool cost". This ticket edits neither.
- **Known limits** (for the ADR bullet): leveled actions that share a slot level with a counter are not priced. Shield pays nothing for later counters it denies, since a hit is certain and a later cast may never come. A later Shield is valued at this round's worth. Buffs still score zero until "Counters value buffs" lands.

Surfaced: "Build counter pricing" (unblocked), then "Countered casts in the lift diagnostic" (a `countered` count in the per-cast diagnostic and `spell-lift.json`, no policy bump), then "Counters value buffs" (a buff cast valued as the caster's planner values it, a policy bump). Each one waits on the one before it, so `spell-lift.json` is regenerated one ticket at a time.

## Handoff

Branch `t3/counter-pricing-auto-mode`, wip commit below. Auto mode; grilling subagent (sonnet) is gone, so start a new one carrying Q1-Q14 from the report.

Done: grilling rounds 1-2 (Q1-Q14, all in `assets/022-counter-pricing-report.md`), resolution drafted above, council round 1. Last audit round: 1.

Council round 1: claude APPROVE 8 (minor: `--assume` unverified, rebutted by bench/src/main.rs:352 and batch.rs:338-342); gpt APPROVE 9, none; gemini DISAPPROVE 6:
1. blocking: pool cost on top of the reserve counts Shield twice. With or without the counter, this round spends one pool use, so a Shield-only shared pool costs exactly one Shield = the reserve.
2. blocking: `rounds_left` (tactics.rs:612) includes the current round and falls back to BUFF_HORIZON 2.0, never 0 or unknown, so the R guards are wrong.
3. minor: "no other ability shares its slot level in a lift row" reads as contradicting the actions-sharing known limit (the limit is monster-only; the lift swap removes every level-L ability).

Left, in order:
1. Round-3 grilling on Q8. Options: (a) drop the pool term; the reserve prices the Shield and Q2's landing chance is the fix; record the later-counter opportunity (a use spent on a weak cast denies a later strong one) and the (1-q) case (this round's Shield might not fire, so holding spends less than one use) as known limits; Q13's follow-up catches a Mage still reading easy. (b) Corrected term: (1-q) × S × clamp(L·q − (u−1), 0, 1), with L = later rounds and q ≈ reserve / largest hit. This term is about 0 for the Mage. (c) Price later counters from the enemy's best ready leveled cast. Recommend (a).
2. Rewrite the Test, Pool cost, Known limits and Surfaced lines; fix gemini 3's wording.
3. Council round 2: gemini first, then a confirming round with claude and gpt.
4. Finish the report's Audit section (AUDIT_PLACEHOLDER), timing close, record, commit, push.
