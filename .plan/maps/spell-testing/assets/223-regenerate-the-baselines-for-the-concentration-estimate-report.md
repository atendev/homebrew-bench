# 223 regeneration report

Curve, panel and spell baselines regenerated with bench 0.1.127 (rules epoch 5, policy 25). All moved numbers are in [the tables](223-regenerate-the-baselines-for-the-concentration-estimate-tables.md).

## Checks

- `bench baseline check --spells`: no stale rows.
- `bench baseline verify --sample 40 --threads 4`: 120 rows, all reproduce (seed 1798624662).
- `cargo test`: passes, including the five tests that failed while the rows were stale.

## Results

- CR curve: 235 of 620 cells moved in win or death rate (439 differ when rounds and damage count too), 157 lower and 52 higher win rate. 22 cells changed band. The largest drops are about 25 points (CR 23 at levels 17 and 18, CR 14 at level 8). Dragons lead the drops: ancient blue, young blue, ancient black, adult black, adult blue.
- Spell panel: members changed at party levels 3, 5, 9, 11, 13, 15 and 17 (not 1 or 7), so old and new spell rows at those levels were measured against different monsters.
- Spell lift: 83 rows have a win rate with the spell wholly below the old interval, 29 wholly above. The control win rate also moved (0.697 to 0.585 for cantrips at level 11). 19 rows have a lift wholly below the old interval: 12 of them are among the 83, and 7 (blight, cone-of-cold, heal, ice-storm, lightning-bolt, scorching-ray, sunbeam, all at party level 11) are not.
- Sleep, the largest probe lift, is nearly unchanged (+0.135 to +0.128).

## Why the rows fell

The user asked for this before closing. Every spell with a fallen row was run with the engine that made the old tables (0.1.121, built from `e956b19d` in a scratch folder) and with 0.1.127, and compared monster by monster. Both runs reproduce their committed rows.

All 83 rows:

- On the monsters that are on both the old and new panel, the win rate with the spell changed by +0.006 on average, against -0.064 for the whole rows. The control changed by +0.005 and the lift by +0.001.
- Only one row fell by at least half as much on the shared monsters as overall: Charm Person at party level 5, -0.043 shared against -0.057 overall.
- So the drops come from swapped panel members, at every level: 32 rows at level 9, 21 at 15, 15 at 17, 12 at 11, 2 at 13 and 1 at 5. The per-row figures are the last section of the tables.

The 19 lift-drop rows:

- At party level 11 the three shared monsters average +0.019 to +0.037 (adult red dragon), +0.039 to +0.049 (marilith) and +0.018 to +0.016 (treant) over 11 spells.
- The new giant ape group at level 11 averages -0.370 over 11 spells. For Chain Lightning the party wins 0.31 against it with the spell and 0.65 with the control spell (Mass Suggestion).

Each panel has three monsters per shape, so one monster can move a level's lift by 0.1 or more.

The monster averages behind the 19 lift-drop rows:

```
acid-arrow P11: all old +0.003 new -0.067 | shared 3: +0.000 -> +0.000 | old-only +0.007 new-only -0.133
blight P9: all old +0.095 new +0.015 | shared 2: +0.005 -> +0.005 | old-only +0.140 new-only +0.020
blight P11: all old +0.015 new -0.058 | shared 3: +0.013 -> +0.030 | old-only +0.017 new-only -0.147
chain-lightning P11: all old +0.100 new -0.058 | shared 3: +0.010 -> +0.027 | old-only +0.190 new-only -0.143
charm-person P5: all old -0.028 new -0.090 | shared 3: -0.030 -> -0.080 | old-only -0.027 new-only -0.100
charm-person P9: all old +0.000 new -0.047 | shared 2: +0.000 -> -0.015 | old-only +0.000 new-only -0.062
circle-of-death P17: all old +0.102 new +0.023 | shared 3: +0.013 -> +0.027 | old-only +0.235 new-only +0.020
cone-of-cold P11: all old +0.010 new -0.078 | shared 3: +0.007 -> +0.013 | old-only +0.013 new-only -0.170
cone-of-cold P17: all old +0.054 new +0.003 | shared 3: +0.020 -> +0.017 | old-only +0.105 new-only -0.010
cure-wounds P15: all old +0.110 new -0.014 | shared 1: +0.150 -> +0.150 | old-only +0.102 new-only -0.055
fireball P11: all old +0.033 new -0.070 | shared 3: +0.030 -> +0.033 | old-only +0.037 new-only -0.173
flame-strike P11: all old +0.015 new -0.072 | shared 3: +0.003 -> +0.003 | old-only +0.027 new-only -0.147
heal P11: all old +0.188 new +0.072 | shared 3: +0.207 -> +0.190 | old-only +0.170 new-only -0.047
heal P15: all old +0.103 new -0.038 | shared 1: +0.100 -> +0.100 | old-only +0.104 new-only -0.072
ice-storm P11: all old -0.003 new -0.065 | shared 3: -0.007 -> +0.007 | old-only +0.000 new-only -0.137
incendiary-cloud P15: all old +0.037 new -0.056 | shared 1: +0.000 -> +0.000 | old-only +0.044 new-only -0.070
lightning-bolt P11: all old +0.028 new -0.055 | shared 3: -0.013 -> -0.003 | old-only +0.070 new-only -0.107
scorching-ray P11: all old +0.022 new -0.052 | shared 3: +0.027 -> +0.027 | old-only +0.017 new-only -0.130
sunbeam P11: all old +0.058 new -0.042 | shared 3: +0.003 -> +0.050 | old-only +0.113 new-only -0.133
SHARED members, mean lift old->new
(5, ('archmage', 'single')) 1 ctl 0.40->0.40 lift +0.000->+0.000
(5, ('cloud-giant', 'single')) 1 ctl 0.62->0.58 lift -0.030->-0.130
(5, ('giant-scorpion', 'group')) 1 ctl 0.56->0.62 lift -0.060->-0.110
(9, ('balor', 'single')) 2 ctl 0.60->0.60 lift +0.005->+0.005
(9, ('salamander', 'group')) 2 ctl 0.61->0.61 lift +0.000->-0.015
(11, ('adult-red-dragon', 'single')) 11 ctl 0.49->0.55 lift +0.019->+0.037
(11, ('marilith', 'single')) 11 ctl 0.49->0.49 lift +0.039->+0.049
(11, ('treant', 'group')) 11 ctl 0.57->0.57 lift +0.018->+0.016
(15, ('pit-fiend', 'single')) 3 ctl 0.64->0.64 lift +0.083->+0.083
(17, ('ancient-white-dragon', 'single')) 2 ctl 0.79->0.76 lift -0.010->+0.010
(17, ('solar', 'single')) 2 ctl 0.46->0.49 lift +0.000->+0.000
(17, ('stone-golem', 'group')) 2 ctl 0.64->0.66 lift +0.060->+0.055
NEW members, mean lift
(5, ('killer-whale', 'group')) 1 -0.050
(5, ('vampire-vampire', 'single')) 1 -0.080
(5, ('white-dragon-wyrmling', 'group')) 1 -0.170
(9, ('adult-blue-dragon', 'single')) 2 -0.045
(9, ('adult-brass-dragon', 'single')) 2 +0.055
(9, ('shambling-mound', 'group')) 2 -0.095
(9, ('werebear-bear', 'group')) 2 +0.000
(11, ('adult-black-dragon', 'single')) 11 +0.009
(11, ('drider', 'group')) 11 -0.039
(11, ('giant-ape', 'group')) 11 -0.370
(15, ('ancient-white-dragon', 'single')) 3 +0.003
(15, ('assassin', 'group')) 3 -0.137
(15, ('bone-devil', 'group')) 3 -0.053
(15, ('hydra', 'group')) 3 -0.077
(17, ('ancient-copper-dragon', 'single')) 2 -0.005
(17, ('cloud-giant', 'group')) 2 +0.015
(17, ('glabrezu', 'group')) 2 +0.005
```

## Decisions

| Question | Options | Choice | Who | Audit |
|---|---|---|---|---|
| The ticket says to stop if a win rate falls wholly below its old interval. It did. | accept, investigate | investigate first | user | |
| Close with the new tables? The drops come from new panel members. | close with follow-up, close without, keep open | close, add a follow-up ticket on panel size | user | round 1: claude disapproved (6), gemini approved (8); five problems fixed. Round 2: both approved (9). No declined problems |
| Council seats | claude, gemini, gpt | claude and gemini; gpt skipped (Copilot credits 17, needs more than 20) | usage check | |
