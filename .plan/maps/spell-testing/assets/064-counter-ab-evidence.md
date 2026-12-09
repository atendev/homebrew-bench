# 064 A/B evidence

Engine 0.1.67, seed 20261102, 1000 fights per level, standard party. Counters-off is a fixture copy without the `protective-magic-counterspell` reaction. Cells are party wins of 1000 (the batch JSON `wins`).

## Gated rule (policy v9, first build)

| Fixture | Level | Counters on | Counters off | Diff |
| --- | --- | --- | --- | --- |
| Mage | 2 | 53 | 56 | -3 |
| Mage | 3 | 554 | 545 | +9 |
| Mage | 4 | 830 | 823 | +7 |

Mage passes. Archmage counters-off sweep, levels 1-20: 0 0 1 1 314 430 536 802 923 951 826 939 976 995 1000 x5. Levels inside 50..950: 5, 6, 7, 8, 9, 11, 12.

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
