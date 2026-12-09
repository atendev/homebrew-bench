# Counter A/B evidence for the Mage

Engine 0.1.63, policy v8, seed 20261102, standard party, 1000 fights per level. Measured during [Mage still reads easier than before counters](../tickets/051-mage-still-reads-easier-than-before-counters.md).

## Same-engine A/B

Party wins of 1000 at party levels 2, 3, 4.

| Mage | L2 | L3 | L4 |
| --- | --- | --- | --- |
| As-is (counters on) | 83 | 665 | 908 |
| Counterspell reaction removed from a fixture copy | 56 | 548 | 824 |

Counters make the Mage easier by about 3, 12 and 8 points. The standard error of each difference is about 1.1, 2.2 and 1.5 points, so the gaps are about 2.4, 5.3 and 5.6 standard errors.

`--assume abilities.protective-magic-counterspell=ignored` did not remove the reaction. The run matched the unassumed run exactly, and its logs still show counters. The A/B above uses a fixture copy without the reaction.

## Replays, 60 level-3 fights (indexes 2000 to 2059)

| | Counters | Landed | Shields | Pool spent in full | Party wins |
| --- | --- | --- | --- | --- | --- |
| Counters on | 73 | 39 | 96 | 50 of 60 | 39 |
| Counters off | 0 | 0 | 138 | 36 of 60 | 27 |

- Each counter displaced about 0.58 Shields (42 fewer Shields for 73 counters).
- Counter targets: Cure Wounds 64, Sleep 8, Healing Word 1. Most Cure Wounds casts revive a downed PC, valued at 2 × the revived PC's threat.
- Healers cast Cure Wounds 139 times with counters and 133 without, since a countered caster keeps the slot.
- Median fight length at levels 2 to 4 is 5 to 6 rounds, against a 3-use shared pool.

## Cost sweep (temporary code hook, reverted)

Extra cost added to the counter's right-hand side. Party wins of 1000 at levels 2, 3, 4.

| Extra cost | L2 | L3 | L4 |
| --- | --- | --- | --- |
| +5 | 53 | 671 | 905 |
| +10 | 57 | 548 | 824 |
| +15 | 56 | 548 | 824 |
| reserve charged twice | 53 | 555 | 835 |

At +10 and above the Mage stops countering at these levels and matches the no-counter read. "Reserve charged twice" is the ungated use cost: the reserve plus a use term equal to the reserve on every shared-pool counter. Against counters-off it reads -3, +7 and +11 wins of 1000, inside the 30-win bound for the Mage. The Archmage was not run. The gated rule (charge only when the pool is scarce) was not measured; the ticket's fallback covers it.
