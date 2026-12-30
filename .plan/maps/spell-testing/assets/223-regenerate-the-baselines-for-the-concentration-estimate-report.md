# 223 regeneration report

Curve, panel and spell baselines regenerated with bench 0.1.127 (rules epoch 5, policy 25). All moved numbers are in [the tables](223-regenerate-the-baselines-for-the-concentration-estimate-tables.md).

## Checks

- `bench baseline check --spells`: no stale rows.
- `bench baseline verify --sample 40 --threads 4`: 120 rows, all reproduce (seed 1798624662).
- `cargo test`: passes, including the five tests that failed while the rows were stale.

## Results

- CR curve: 235 of 620 cells moved, 157 lower and 52 higher win rate. 22 cells changed band. The largest drops are about 25 points (CR 23 at levels 17 and 18, CR 14 at level 8). Dragons lead the drops: ancient blue, young blue, ancient black, adult black, adult blue.
- Spell panel: members changed at party levels 3 to 17, so old and new spell rows at those levels were measured against different monsters.
- Spell lift: 83 rows have a win rate with the spell wholly below the old interval, 29 wholly above. The control win rate also moved (0.697 to 0.585 for cantrips at level 11). In 19 of the 83 the lift itself is wholly below its old interval.
- Sleep, the largest probe lift, is nearly unchanged (+0.135 to +0.128).

## Decisions

| Question | Options | Choice | Who | Audit |
|---|---|---|---|---|
| The ticket says to stop if a win rate falls wholly below its old interval. It did. | accept, investigate | pending | user | not run yet |
