# 064 A/B evidence

Engine 0.1.67, seed 20261102, 1000 fights per level, standard party. Counters-off is a fixture copy without the `protective-magic-counterspell` reaction. Cells are party wins of 1000 (the batch JSON `wins`).

## Gated rule (policy v9, first build)

| Fixture | Level | Counters on | Counters off | Diff |
| --- | --- | --- | --- | --- |
| Mage | 2 | 53 | 56 | -3 |
| Mage | 3 | 554 | 545 | +9 |
| Mage | 4 | 830 | 823 | +7 |

Mage passes. Archmage counters-off sweep, levels 1-20: 0 0 1 1 314 430 536 802 923 951 826 939 976 995 1000 x6. Levels inside 50..950: 5, 6, 7, 8, 9, 11, 12.

| Fixture | Level | Counters on | Counters off | Diff |
| --- | --- | --- | --- | --- |
| Archmage | 5 | 362 | 314 | +48 |
| Archmage | 6 | 534 | 430 | +104 |
| Archmage | 7 | 633 | 536 | +97 |
| Archmage | 8 | 869 | 802 | +67 |
| Archmage | 9 | 950 | 923 | +27 |
| Archmage | 11 | 845 | 826 | +19 |
| Archmage | 12 | 953 | 939 | +14 |

Levels 6, 7 and 8 miss by more than 20 wins over the 30-win bound, so the ungated fallback applies.

## Ungated fallback (reserve charged on every shared-pool counter)

Built as a temporary edit that dropped the rounds-left gate, then reverted. Same seed and engine.

| Fixture | Level | Counters on | Counters off | Diff |
| --- | --- | --- | --- | --- |
| Mage | 2 | 53 | 56 | -3 |
| Mage | 3 | 551 | 545 | +6 |
| Mage | 4 | 834 | 823 | +11 |
| Archmage | 5 | 362 | 314 | +48 |
| Archmage | 6 | 534 | 430 | +104 |
| Archmage | 7 | 633 | 536 | +97 |
| Archmage | 8 | 869 | 802 | +67 |
| Archmage | 9 | 950 | 923 | +27 |
| Archmage | 11 | 826 | 826 | 0 |
| Archmage | 12 | 940 | 939 | +1 |

The Mage passes in both forms. The Archmage at levels 5 to 9 reads the same under both forms (362, 534, 633, 869, 950), so the use charge never changes its counters there. Levels 6, 7 and 8 miss by 74, 67 and 37 wins over the bound (levels 5 and 9 are inside it or within 20: level 5 misses by 18, level 9 passes at +27).

## Why the charge cannot reach it

Replays of Archmage level-6 fights (indexes 5000 to 5005, fallback build) show the counters it takes are Cure Wounds and Sleep with expected values of 18 to 41 (revive heals valued at 2 × the revived PC's threat) against reserve + use of 2 to 31. The charge flips weak counters, not these. The residual lift is the revive-value approximation 051 already names (its surfaced ticket, Counters on revives the party would redo), not an unpriced pool use.

## Final build: gated use charge + one-round revive value (policy v9, engine 0.1.67)

Same seed 20261102, 1000 fights, counters-off = fixture copy without `protective-magic-counterspell`. Counters-on wins at Mage L2-4 (53, 548, 816) and Archmage L5-8 (317, 447, 530, 823) equal variant A of the revive A/B (ticket 066, [066-revive-value-ab.md](066-revive-value-ab.md)) exactly, so every revive in those fights read ready.

| Fixture | Level | Counters on | Counters off | Diff |
| --- | --- | --- | --- | --- |
| Mage | 2 | 53 | 56 | -3 |
| Mage | 3 | 548 | 545 | +3 |
| Mage | 4 | 816 | 823 | -7 |
| Archmage | 5 | 317 | 314 | +3 |
| Archmage | 6 | 447 | 430 | +17 |
| Archmage | 7 | 530 | 536 | -6 |
| Archmage | 8 | 823 | 802 | +21 |
| Archmage | 9 | 930 | 923 | +7 |
| Archmage | 11 | 844 | 826 | +18 |
| Archmage | 12 | 953 | 939 | +14 |

Every cell is inside the 30-win bound, so the gated rule passes the yardstick and the ungated fallback is not needed.

## Lich control and the regenerated curve

The regenerated curve (100 fights per cell, base seed 20261102, `--threads 4`) moves only three of 341 fixtures: Mage (7 cells), Archmage (15) and Lich (1: level 16, wins 3 to 4 of 100). 17 of the 620 CR cells move. The Lich's cell moved, so the Lich A/B ran at levels 15 to 17 (fixture copy without `protective-magic-counterspell`, `--assume abilities.paralyzing-touch=ignored`, seed 20261102, 1000 fights):

| Level | Counters on | Counters off | Diff |
| --- | --- | --- | --- |
| 15 | 3 | 5 | -2 |
| 16 | 23 | 18 | +5 |
| 17 | 289 | 346 | -57 |

All inside the 30-win bound.

### Lich cell attribution (policy v9, debug build, seed 20261102, `--assume abilities.paralyzing-touch=ignored`, 100 fights, levels 15, 16, 17)

| Variant | Wins L15 | L16 | L17 |
| --- | --- | --- | --- |
| Final build | 1 | 7 | 31 |
| One-round revive rule off (2 × kept) | 1 | 8 | 31 |
| Use charge off | 1 | 7 | 31 |

The use charge moves no Lich cell (the Lich's counter is unlimited and pays none). The one-round revive rule moves one fight at level 16. That rule comes from the 066 decision, not from this ticket's use charge, so 051's "regenerated Lich diff must be empty" no longer applies. 066's Build paragraph replaced it with: if a Lich cell moves, run the same A/B against the same 30-win bound. A cell moved, the A/B is in bound, so the control is met per 066. The regenerated curve's Lich cell (level 16, 3 to 4 wins of 100) is most likely the same rule moving one fight under the curve's own per-cell seeds (not rerun on those seeds, so unconfirmed); this standalone run uses a different seed set, so it shows the mechanism (8 to 7 here), not the curve's exact direction.
