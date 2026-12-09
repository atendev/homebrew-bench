---
id: 051
title: Mage still reads easier than before counters
type: grilling
mode: HITL
status: open
blocked_by: [034]
claimed: true
---

## Question

Should counter pricing change, given that the Mage still reads easier at party levels 3 and 4 than it did before counters?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Mage wins of 100 at party levels 2 to 4 read 7, 71, 90 (policy v5: 8, 73, 93; before counters, engine 0.1.29: 8, 66, 84). Other rules changed since 0.1.29, so the comparison is not clean.
- The likeliest cause is the unpriced later-counter opportunity: a counter spent now on a weak cast can deny a later strong one.
- [Build counter pricing](034-build-counter-pricing.md) tuned no constant. Decision report: [../assets/034-build-counter-pricing-report.md](../assets/034-build-counter-pricing-report.md).

## Resolution

Yes, counter pricing changes. A counter that spends a scarce use from a pool shared with a reserve-priced reaction now also pays a use cost equal to the reaction reserve. Evidence is in [../assets/051-counter-ab-evidence.md](../assets/051-counter-ab-evidence.md).

**Why.** A same-engine A/B (engine 0.1.63, policy v8, seed 20261102, 1000 fights per level) settles the question that the 0.1.29 comparison could not. The Mage reads 83, 665, 908 party wins at levels 2 to 4 as-is, and 56, 548, 824 with its Counterspell reaction removed. Counters make it easier by about 12 points at level 3 and 8 at level 4, each about 5 standard errors of the difference (2.2 and 1.5 points), so this is a policy error and not noise. In 60 replayed level-3 fights each counter displaced about 0.58 Shields from the shared 3/day pool, and the pool ran dry in 36 of 60 fights even with no counters. Fights at levels 2 to 4 run a median of 5 to 6 rounds. That refutes the premise behind [Counter pricing](022-counter-pricing.md)'s "no pool term" (3- or 4-round fights, extra loss "about zero"). The ticket's first guess, the later-counter opportunity, is also refuted: no fixture has a counter-only limited pool, and the counters displace Shields.

**The rule (policy v9).** A reactor counters when `p × V > reserve + use + cost`.

- `use` is the reaction reserve, the same value computed once for the decision. It is charged only when the counter is limited, its use comes from a per-day pool shared with a reserve-priced reaction such as Shield, and the pool's uses left after the counter are fewer than the rounds left. Otherwise `use` is 0.
- Rounds left is the shorter of `rounds_left(reactor)` and `rounds_left` from an opposing combatant, the existing ADR 0012 function in both cases. The fight lasts only until one side falls. No new estimate. That function is a real number (opponents' hit points over the side's damage per round, `bench-core/src/tactics.rs:630`), so it counts the round in progress; the gate compares it unrounded. Counting the current round is deliberate: a Shield can still be needed later in the round the counter is spent.
- A limited counter-only pool keeps the plain `resource_cost` and pays no use cost. An unlimited counter (the Lich) pays none.
- The charge is the flat reserve, not a scaled amount. One use buys one later round of Shield, which the reserve already prices.
- The reason line always shows the term: `(expected 21.0 = 38.2 × 0.55 > reserve 9.5 + use 9.5 + cost 0.0)`, with `use 0.0` when it is not charged.
- Fallback. The gated rule has not been measured; only the ungated form has (the reserve charged on every shared-pool counter: 53, 555, 835, which passes the Mage half of the yardstick below; the Archmage half is unmeasured for both forms). If the gated rule misses the yardstick (as the yardstick below defines a miss), the build drops the rounds-left gate and charges `use` = the reaction reserve on every counter from a pool shared with a reserve-priced reaction, the exact measured form. The other conditions stay. The gated charge is never larger than the ungated one, so the fallback can only make the Mage counter less. If the fallback also misses at any level, the Archmage included, the build stops and surfaces a new grilling ticket on counter pricing instead of tuning a constant.

**Rejected.** Leaving pricing alone (the A/B shows real harm). Removing counters from batch (that would also drop the Lich and higher-level cases). A fixed authored price or a higher `weights.resource_cost` (both rejected in 022 as arbitrary or too wide). A scaled scarcity charge (no evidence for its shape). A mirror term on Shield for later counters (counters are worth less than Shields at every level measured, and no fixture needs it; kept as a known limit). Reworking cast value for revive heals here (a separate question; surfaced as its own ticket).

**Acceptance yardstick.** It replaces the 0.1.29 comparison. Use a same-engine A/B with fixture copies that have and lack the Counterspell reaction, not `--assume ...=ignored`, at 1000 fights and seed 20261102. Run the Mage at levels 2 to 4, and the Archmage at the levels where its counters-off party wins fall between 50 and 950 of 1000 (the build finds those levels; no Archmage A/B was run here). The Archmage takes the same bound, rerun and fallback as the Mage. The build is done when, at each level, counters-on party wins are at most 30 more of 1000 than counters-off (3 percentage points). If a level misses by 20 wins or fewer, rerun it on a second seed before changing the pricing. A level that misses by more than 20 wins, or still misses after the rerun, triggers the fallback above. The Lich is the control: its regenerated baseline diff must be empty. Unit tests cover a shared pool where the gate charges and where it does not, an unlimited counter, a counter-only limited pool, and a lone caster whose rounds left come from the opposing side.

**Records.** Policy v9 and an engine bump. Regenerated baselines. ADR 0019 gets an "as built" bullet that replaces the "no pool term" limit, records 022's refuted premise, and lists the known limits: no mirror term, the revive-value approximation, and the `ignored` defect. No new ADR and no new CONTEXT.md term.

**Surfaced.** Build shared-pool counter pricing. Ignored assumption on a modeled ability does nothing. Counters on revives the party would redo.

## Handoff

Branch `t3/mage-readability-counters-auto`, SHA in the wip commit below. Grilling is done (two rounds, 14 decisions, all accepted). The Resolution is drafted above. Evidence: `../assets/051-counter-ab-evidence.md`. Draft decision report: `../assets/051-mage-still-reads-easier-than-before-counters-report.md` (fill COUNCIL_LINE and DECLINED_LINES).

Council round 1 used (round 2 is next). gpt APPROVE 8, minor: sweep did not test the exact gated rule. claude DISAPPROVE 6: (1) blocking: reads 555 vs 548 as missing the +3 yardstick. Rebut: those are wins of 1000, so 0.7 and 1.1 points, but restate the yardstick as "at most 30 more party wins of 1000" to remove the ambiguity. (2) blocking: the gated rule has no measured result. Fix: add a fallback to the rule: if the gated charge misses the yardstick, the build charges the reserve unconditionally (measured 53, 555, 835, which passes). (3) minor: "5 to 8 standard errors" is loose. Fix: about 5 SE of the difference at levels 3 and 4, about 2.4 at level 2; also fix the evidence file's "one standard error is about 1.5 points". (4) minor: single seed, L2 not monotone. Decline: L2 moves are 0.4 points, and the L3/L4 harm is 5 SE. gemini: cancelled before replying, so rerun it.

Left: apply the fixes above, run council round 2 with all three seats, fill the report, run the Timing close, commit, push, open a PR against `wayfinder/spell-testing-master`, return DONE with the three surfaced tickets from the Resolution.
