# 066 revive-value A/B

Build f3af316 (v9, engine 0.1.67), seed 20261102, 1000 fights per level, standard party, cells are party wins of 1000. Baseline reproduced first: Archmage L6 counters-on = 534.

Command per fixture (release build, `nice -n 19`):

    bench batch <mage|archmage> --levels <2-4|5-8> --fights 1000 --seed 20261102 --out <dir>

Only edit: `cast_value` in bench-core/src/tactics.rs, the arm `true if downed => 2.0 * self.revived_threat(target)`.
- Variant A: `1.0 * self.revived_threat(target)`
- Variant B: `0.0`

| Fixture | Level | Variant A on | Variant B on | v9 on | off | A diff | B diff |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Mage | 2 | 53 | 53 | 53 | 56 | -3 | -3 |
| Mage | 3 | 548 | 546 | 554 | 545 | +3 | +1 |
| Mage | 4 | 816 | 817 | 830 | 823 | -7 | -6 |
| Archmage | 5 | 317 | 328 | 362 | 314 | +3 | +14 |
| Archmage | 6 | 447 | 445 | 534 | 430 | +17 | +15 |
| Archmage | 7 | 530 | 542 | 633 | 536 | -6 | +6 |
| Archmage | 8 | 823 | 826 | 869 | 802 | +21 | +24 |

Notes
- Halving the revive value (A) already removes most of the Archmage lift (L6 +104 to +17); zeroing it (B) gives about the same, so the lift sits in the 2x revive valuation, not elsewhere.
- Per-spell counter counts (Cure Wounds vs others) not collected: the batch JSON has no `countered` field and only sampled fight logs exist.
- Off column and v9 on column are from 064-counter-ab-evidence.md.

## Variant C

Variant A (1.0x revive value) plus the v9 use charge off (`use_cost` forced to 0.0 at tactics.rs line 1817, so pricing is reserve + cost). Same seed and fights.

| Fixture | Level | Variant C on | off | C diff |
| --- | --- | --- | --- | --- |
| Mage | 2 | 83 | 56 | +27 |
| Mage | 3 | 549 | 545 | +4 |
| Mage | 4 | 838 | 823 | +15 |
| Archmage | 5 | 375 | 314 | +61 |
| Archmage | 6 | 538 | 430 | +108 |
| Archmage | 7 | 643 | 536 | +107 |
| Archmage | 8 | 875 | 802 | +73 |
