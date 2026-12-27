# Build counter pricing: decision report

## Outcome

Batch now counters when `p × V > reserve + weight cost`. Policy v6, engine 0.1.50. The curve, spell panel and spell lift table are regenerated. `nice -n 19 cargo test`: 669 passed, 0 failed, 1 ignored. `bench baseline status` and `status --spells` are current.

Council round 1: APPROVE. claude 8, gemini 8, gpt 9.

The rule, its terms and the reason line were decided in [Counter pricing](../tickets/022-counter-pricing.md). Only the build choices are below.

## Decisions made while building

| Question | Options | Choice | By |
| --- | --- | --- | --- |
| Which DC does p use? | The reactor's spell save DC; the DC on the bound `counter_spell` effect | The bound effect's DC, which is the reactor's spell save DC unless the effect carries its own. It is the DC the engine rolls. | implementer |
| A spell-cast reaction with no `counter_spell` effect | Price it as a counter that always lands (v5); p = 0 | p = 0, so batch no longer takes it. It stops no cast, so no cast value is denied. | implementer |
| Policy version (shared with delayed spell effects) | 6; 7; build together | 6, because delayed spell effects is not merged. That build takes 7. | master |

## Numbers

Wins of 100 at party levels 2, 3, 4.

| Monster | Pre-counter (0.1.29, v4) | v5 | v6 |
| --- | --- | --- | --- |
| Mage | 8, 66, 84 | 8, 73, 93 | 7, 71, 90 |
| Archmage | 0, 5, 2 | 0, 0, 0 | 0, 0, 0 |
| Lich | 0, 0, 0 | 0, 0, 0 | 0, 0, 0 |

- Across the whole curve, wins change in four cells: the three Mage cells and Lich level 19 (53 to 52).
- The ticket quotes 78 for v5 at level 3. That was engine 0.1.30; the later round-duration rule made it 73.
- Spell panel: party level 13 group swaps Vrock for Mage; level 15 group swaps Mage for Young Copper Dragon; the level 9 single Archmage control goes from 57 to 59 wins.
- Spell lift table: 355 rows, 206 measured. 59 measured rows move and none changes status. The largest move is Sunburst at party level 15, +0.05 mean win lift.

The Mage still reads easier than before counters at levels 3 and 4, so a follow-up is surfaced. No constant was tuned. Other engine changes since 0.1.29 are mixed into that comparison.

## Declined minor problems

1. claude: the follow-up ticket is not in the diff. The master adds surfaced tickets.
2. claude: a cast that fails to bind gives p = 0 with no error and no test. Holding the reaction is the safe direction, and the reason line shows `× 0.00` in the log.
3. gemini: the cheapest offered spell-cast reaction is picked before p is computed, so a cheaper reaction that counters nothing would hide a Counterspell. The selection order predates this ticket. The only fixtures with a spell-cast reaction are the Mage, Archmage and Lich, and each carries a counter. A homebrew monster could hit it, so it is surfaced as a ticket with the p = 0 choice.

## Surfaced tickets

- **Mage still reads easier than before counters** (grilling). At party levels 3 and 4 the Mage reads 71 and 90 of 100 at v6, against 66 and 84 before counters. The likeliest cause is the unpriced later-counter opportunity: a counter spent now cannot stop a stronger cast later. Other engine changes since 0.1.29 confound the comparison. No constants were tuned.
- **Spell-cast reactions that counter nothing** (grilling). Batch never takes one (p = 0), and a cheaper one is picked ahead of a Counterspell and hides it. No shipped fixture has one, but a homebrew monster could.

## Gates

Repo rules add no ticket loop, so the runner's rules applied. The commit question and the CI steps were skipped under the master's brief.
