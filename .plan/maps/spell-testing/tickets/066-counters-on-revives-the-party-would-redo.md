---
id: 066
title: Counters on revives the party would redo
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Should a counter value a held revive heal as the party's own planner does, given that the party can redo a revive the counter stops?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Surfaced by [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md), which names the revive-value approximation as a known limit and rejected reworking cast value for revive heals inside the v9 build. See its decision report: [../assets/051-mage-still-reads-easier-than-before-counters-report.md](../assets/051-mage-still-reads-easier-than-before-counters-report.md).
- [Build shared-pool counter pricing](064-build-shared-pool-counter-pricing.md) stopped at its acceptance yardstick: the Mage passes the gated v9 rule (counters-on minus counters-off of -3, +9, +7 at levels 2 to 4, bound 30), but the Archmage misses at party levels 5 to 8 (+48, +104, +97, +67) under both the gated rule and the ungated fallback, and the use charge never changes its counters there. The likeliest cause is revive value: the Archmage's counters take Cure Wounds revives valued at 2 x the revived threat (expected value 18 to 41 against reserve plus use of 2 to 31). Evidence: [../assets/064-counter-ab-evidence.md](../assets/064-counter-ab-evidence.md), decision report [../assets/064-build-shared-pool-counter-pricing-report.md](../assets/064-build-shared-pool-counter-pricing-report.md). The v9 build is on branch `t3/shared-pool-counter-pricing-auto` @f3af316.
- Widened scope: this ticket also decides what happens to 064. Options the 064 child named: (a) ship v9 for the Mage and record the Archmage gap as a known limit, (b) fix revive valuation first, then rerun the 051 yardstick, (c) change what the yardstick asks of the Archmage. Name the option, and say what 064 must build and how it is accepted. 064 is blocked by this ticket.

## Resolution

No. A counter values a held revive the party can redo at one round of the revived ally, not at the planner's whole revive. 064 ships that change together with v9's use charge, and is accepted by the 051 yardstick unchanged (option b of the three 064 named, folded into 064).

**Why.** A countered cast keeps its spell slot (2024 Counterspell; the engine logs "slot not expended" and skips `commit_cast`). The reviver casts the same revive on its next turn, so the counter only delays the revive by one turn and denies the revived ally's first round, about one `revived_threat`. Today `cast_value` scores a revive at `2 × revived_threat`, the whole revive.

**Evidence** ([../assets/066-revive-value-ab.md](../assets/066-revive-value-ab.md)), on the v9 build (f3af316, engine 0.1.67, seed 20261102, 1000 fights, diff = counters-on minus counters-off wins). Variant A applied 1× to every revive with no redo gate; the build must show the gated rule matches it (see Build):

| Fixture, levels | v9 alone | v9 + one-round revive (A) | v9 + no revive value (B) | v8 pricing + one-round revive (C) |
| --- | --- | --- | --- | --- |
| Mage 2, 3, 4 | -3, +9, +7 | -3, +3, -7 | -3, +1, -6 | +27, +4, +15 |
| Archmage 5, 6, 7, 8 | +48, +104, +97, +67 | +3, +17, -6, +21 | +14, +15, +6, +24 | +61, +108, +107, +73 |

The use charge without the revive change (v9 alone) and the revive change without the use charge (C) both fail the Archmage; together (A) they pass every measured cell. With revives at 1×, `p × V` on Cure Wounds falls to about 9 to 20, under reserve + use (up to about 31); C shows the reserve alone does not stop those counters. B passes too, but it throws away a real round of denial.

**The rule.**
- In `cast_value`, a heal on a downed target is worth `1 × revived_threat` when the caster can redo the cast, and `2 × revived_threat` (the planner's value) otherwise.
- "Can redo" is one check: `engine::ability_ready` holds for the caster's ability that made the cast, read at window time. The counter has no cast origin today (`spell_cast_countered`, the window, `decide_counter` and `cast_value` carry only spell and level), so the build passes the id of the ability whose `cast` effect is resolving through `cast_spell` into the `ReactionWindow` and on to `cast_value`. A slot is spent only in `commit_cast`, which a counter skips (`engine.rs` ~1005), so a slot cast reads ready. A limited use is read as the engine has spent it by then, with no extra subtraction. The build first confirms where `spend_usage` runs relative to the window; if the use is spent after it, the check asks for a use left after this one instead. A test pins the order either way. A cast with no origin (none today) keeps 2×.
- The party planner's `heal_plan` keeps 2×: it weighs a whole revive against the reviver's other actions, and only the counter faces a redo. ADR 0019 records the departure from "as the planner does".
- The reason line adds a `revive 1 round` tag after the spell name, only when the redo rule applied.
- Known limits, recorded in ADR 0019: another ally's redo is not counted; the caster may drop before its redo turn; the revived ally's death saves in between are not priced.

**Build.** [Build shared-pool counter pricing](064-build-shared-pool-counter-pricing.md) builds next, on its branch `t3/shared-pool-counter-pricing-auto` (f3af316), with its Question widened to both terms. Both ship as policy v9 and engine 0.1.67, since v9 never merged. It adds the cast origin on the window, the one-round revive value and the redo gate to `cast_value`, the reason-line tag, and unit tests: a slot-cast revive on a downed target scores 1×; an unlimited non-slot heal scores 1×; a 2/day non-slot heal scores 1× on its first cast and 2× on its second; a heal on a standing target is unchanged; the tag appears only when the rule applied. Acceptance is the 051 yardstick as written, run in full: fixture copies without the counter reaction, seed 20261102, 1000 fights, counters-on at most 30 party wins of 1000 above counters-off for the Mage at levels 2, 3, 4 and the Archmage at every level where counters-off reads 50 to 950 wins (5, 6, 7, 8, 9, 11, 12). For the Archmage the yardstick keeps its bound and levels; the build measures all of them with the gated rule, including L9, 11 and 12, which no variant here ran. Before the yardstick, the build checks the gated rule against variant A: at Mage L2 to L4 and Archmage L5 to L8, same seed and fights, counters-on wins are expected to equal A's (53, 548, 816; 317, 447, 530, 823) whenever every revive in those fights reads ready, as slot casts do. Any cell that differs is traced to a cast whose origin reads not ready and reported before acceptance. A miss of 20 or fewer reruns on a second seed. A larger or repeated miss falls back to the ungated use charge plus the revive value, a form no run here measured; if that also misses, the build stops and surfaces a grilling ticket and tunes no constant. The Lich control changes: the revive value reaches unlimited counters, so its baseline may move. The build reports the Lich's baseline diff; if any Lich cell moves, it runs the same A/B for the Lich at those levels against the same 30-win bound. Then it regenerates the baselines with `nice -n 19` and `--threads 4` or lower, diffs every cell, and writes the CHANGELOG, the ADR 0019 as-built bullet covering both terms and its known limits, and the skill docs. [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) follows 064 and still takes policy v10. No other build ticket follows from this one, and no glossary term is added.

Timing: wall 38m, active 38m, user 0s, wait 0s, blocked 0s | grill 19m, audit 18m (3 rounds) | tools 129 (72 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 147k | cost $2.80 opus-5-5 + $0.04 haiku-5-5 + $1.12 sonnet-5-5
