---
id: 066
title: Counters on revives the party would redo
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Should a counter value a held revive heal as the party's own planner does, given that the party can redo a revive the counter stops?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md), which names the revive-value approximation as a known limit and rejected reworking cast value for revive heals inside the v9 build. See its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md).
- [Build shared-pool counter pricing](064-build-shared-pool-counter-pricing.md) stopped at its acceptance yardstick: the Mage passes the gated v9 rule (counters-on minus counters-off of -3, +9, +7 at levels 2 to 4, bound 30), but the Archmage misses at party levels 5 to 8 (+48, +104, +97, +67) under both the gated rule and the ungated fallback, and the use charge never changes its counters there. The likeliest cause is revive value: the Archmage's counters take Cure Wounds revives valued at 2 x the revived threat (expected value 18 to 41 against reserve plus use of 2 to 31). Evidence: [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md), decision report [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md). The v9 build is on branch `t3/shared-pool-counter-pricing-auto` @f3af316.
- Widened scope: this ticket also decides what happens to 064. Options the 064 child named: (a) ship v9 for the Mage and record the Archmage gap as a known limit, (b) fix revive valuation first, then rerun the 051 yardstick, (c) change what the yardstick asks of the Archmage. Name the option, and say what 064 must build and how it is accepted. 064 is blocked by this ticket.

## Resolution

<Filled in at close: the decision and the reason for it.>
