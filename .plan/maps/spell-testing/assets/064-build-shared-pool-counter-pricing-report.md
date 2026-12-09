# 064 decision report (STOPPED)

Status: STOPPED at the acceptance yardstick. No council audit ran, since the build cannot be approved against its own yardstick.

## What was built (branch t3/shared-pool-counter-pricing-auto)

- `decide_counter` gains `counter_spends_scarce_use` (gated rule) and the reason line `reserve R + use U + cost C`. `engine::per_day_group_left` reads a grouped per-day pool. Policy v9, engine 0.1.67. Five unit tests cover the charged shared pool, spent uses, an uncharged pool that outlasts the fight, an unlimited counter, a counter-only pool, a pool shared with a zero-reserve reaction, and a lone caster whose rounds left come from the opposing side. 117 tactics tests pass.
- Not done: ADR 0019 bullet, CHANGELOG, baseline regeneration, skill docs. They wait for the pricing decision.

## Decisions

1. Gate semantics. Question: what does "shared with a reserve-priced reaction" mean in code. Choice: another reaction in the block with the same per-day group, a hit trigger and a positive AC bonus. Made by: implementer. Why: it is the same filter `reaction_reserve` uses.
2. Rounds-left comparison. Choice: `(uses left - 1) < min(rounds_left(reactor), rounds_left(caster))`, unrounded, as 051 states.
3. Fallback. The gated rule missed (Archmage levels 6 to 8 by 74, 67, 37 wins), so the ungated rule was built temporarily and measured. It missed the same way. Numbers are in `064-counter-ab-evidence.md`. Per 051 the build stops and a grilling ticket on counter pricing is surfaced; no constant was tuned.

## Findings

- The Mage passes both forms (diffs -3, +9, +7 gated; -3, +6, +11 ungated, bound 30).
- The Archmage at levels 5 to 9 is identical under both forms, so the use charge never alters its counters there. Its counters take Cure Wounds revives valued at 2 × the revived threat (expected 18 to 41 against reserve + use 2 to 31). The 051 premise (pool displacement) holds for the Mage; the Archmage gap comes from revive valuation and possibly a fixture difference, not pool pricing.
- Lich control and baseline regeneration were not run, since nothing is being committed to the baselines.

## Open problem for the master

Choose: (a) ship v9 for the Mage with the Archmage gap recorded as a known limit; (b) first fix revive valuation (051's surfaced ticket Counters on revives the party would redo) and re-run this yardstick; (c) a grilling ticket on what the yardstick should ask of the Archmage.
