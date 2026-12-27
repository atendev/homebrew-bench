# Mage still reads easier than before counters: decision report

## Outcome

Counter pricing changes. Under policy v9, a counter that spends a scarce use from a per-day pool shared with Shield also pays a use cost equal to the reaction reserve. The rule and its reasons are in the [ticket's Resolution](../tickets/051-mage-still-reads-easier-than-before-counters.md). The evidence is in [051-counter-ab-evidence.md](051-counter-ab-evidence.md). No engine code changed. A temporary cost hook was used for the sweep and reverted.

Gates: auto mode, so no user interview. The step 5 commit question was skipped on the master's instructions. Council (full, three seats): APPROVE in round 4, claude 8, gemini 9, gpt 9. Round 1 DISAPPROVE (claude 6, gpt 8, gemini cancelled): yardstick units read as a miss (rebutted, then restated in wins), gated rule unmeasured (fallback added), loose SE figures (fixed). Round 2 all APPROVE 8, but later fixes made those stale: fallback magnitude pinned to the reserve, a miss over 20 wins routed to the fallback, the reason-line example made arithmetically true, the Archmage range and unit tests stated, and rounds left stated as the unrounded ADR 0012 estimate. Round 3 claude DISAPPROVE 7: the fallback claimed a full pass though the Archmage is unmeasured (scoped to the Mage, and a stop-and-regrill rule added). Round 4 confirmed.

## Evidence gathered by the main thread

- Same-engine A/B (0.1.63, v8, seed 20261102, 1000 fights per level). Party wins with counters 83, 665, 908 at levels 2 to 4; without, 56, 548, 824.
- 60 replayed level-3 fights. 73 counters (39 landed) displaced 42 Shields. 64 of the counters hit Cure Wounds. The pool ran dry in 50 of 60 fights with counters and 36 of 60 without.
- Cost sweep: +5 did not help; +10 or +15 matched the no-counter read; charging the reserve twice (the ungated use cost) gave 53, 555, 835, within 30 wins of counters-off at every level. The gated rule itself was not measured.
- Standard errors of the A/B differences: about 1.1, 2.2 and 1.5 points, so the gaps are about 2.4, 5.3 and 5.6 standard errors.
- `--assume abilities.<id>=ignored` on a modeled reaction left it firing.

## Decisions

| # | Question | Options | Choice | By |
| --- | --- | --- | --- | --- |
| 1 | Should counter pricing change? | yes; no (noise or other rules); remove counters from batch | Yes. The A/B shows 8 to 12 points of harm at levels 3 and 4. | main thread recommended, grilling subagent accepted |
| 2 | What cause to price? | shared-pool use; later-counter opportunity; overstated denied value; both | The shared-pool use. The later-counter guess is refuted. Overstated revive value is recorded as not ruled out. | same |
| 3 | Form of the term | reserve always; reserve gated on scarcity; authored price; higher `resource_cost` | Reserve gated on scarcity, only for pools shared with a reserve-priced reaction | same, with the subagent's two conditions |
| 4 | Mirror term on Shield | no; yes | No, kept as a known limit | same |
| 5 | Acceptance yardstick | 0.1.29 numbers; same-engine A/B; none | A/B with fixture copies, counters-on at most 30 more party wins of 1000 than counters-off, second seed on a miss of 20 wins or fewer, fallback on a larger or repeated miss, the Archmage at levels where counters-off reads 50 to 950 wins, Lich as control | same, the subagent added the control and the rerun; the main thread restated the bound in wins after council round 1 |
| 6 | Versioning | policy v9 + ADR 0019 amendment; new ADR | v9, engine bump, ADR 0019 amendment | same |
| 7 | The `ignored` defect | own ticket; fold into build; drop | Own grilling ticket, not blocked | same |
| 8 | Rounds-left estimate for the gate | `rounds_left(reactor)`; shorter of both sides' `rounds_left`; new estimate | Shorter of both sides, with a lone-caster test | same |
| 9 | Amount charged | flat reserve; scaled; mean over rounds | Flat reserve, read once for the decision and the reason line | same |
| 10 | Overstated revive value | surface ticket blocked by build; ADR note only | Surface ticket, which re-measures after v9 | same |
| 11 | Lich control | unit tests + empty Lich baseline diff; also a Lich A/B | Unit tests for shared, unlimited and counter-only pools; empty Lich diff | same |
| 12 | Reason line | always show `use`; only when charged | Always, with `use 0.0` | same |
| 13 | Build ticket shape | one ticket; split docs | One ticket, with the ADR 0019 known-limit updates in its acceptance list | same |
| 14 | Glossary | no new term; add "Use cost" | No new CONTEXT.md term | same |
| 15 | What if the gated rule misses the yardstick? | retune the gate; ungated charge; reopen the ticket | Fall back to charging `use` on every shared-pool counter, the one form measured to pass at Mage levels 2 to 4 (53, 555, 835; the Archmage is unmeasured). If the fallback also misses, the build stops and surfaces a new grilling ticket | main thread, after the claude seat's round-1 objection that the gated rule had no measured result |

## Declined minor problems

- Single seed, and level 2 is not monotone (claude, round 1). Declined: level 2 moves by about 3 wins of 1000, the level 3 and 4 harm is about 5 standard errors, and the yardstick already reruns near misses on a second seed.
- The decision rests on Mage evidence alone; the Archmage is unmeasured (claude, round 4). Declined: the yardstick already makes the build run the Archmage A/B, and the fallback's stop rule covers a miss.

## Surfaced tickets

- **Build shared-pool counter pricing** (task). Blocked by Mage still reads easier than before counters.
- **Ignored assumption on a modeled ability does nothing** (grilling). Not blocked.
- **Counters on revives the party would redo** (grilling). Blocked by Build shared-pool counter pricing.
