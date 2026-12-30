# 241 decision report

Grilling ticket, run in auto mode. An opus stand-in answered in the user's place, in one round. No engine code, data or regen.

| Question | Options | Choice | Who |
|---|---|---|---|
| Should a small gap decide the target? | leave, 10% margin with ties to immediate damage, shared out, or to the most wounded | leave | stand-in, as recommended |
| What to do about spell label noise? | record it, new ticket | record it, and tell report readers the percentile is rough | stand-in, widened the recommendation |
| What to do about monster verdict noise? | hand it to the user, ticket on this map, ignore | hand it to the user, since monster testing is outside this map | stand-in, as recommended |
| When to reopen? | a trigger, none | a three-part trigger, plus mixed monster groups | stand-in, tightened the recommendation |
| Where is it recorded? | ADR 0012 and 0020, new ADR | ADR 0012 and 0020 | stand-in, as recommended |

## Measurement

Engine 0.1.131, commit 645e438f, `fast` build, with a temporary [probe patch](241-threat-margin-probe.patch) that is not merged. The spells are the 32 of ticket 238, picked by hand and mostly damage, in 141 rows. With the probe off, all 141 rows matched the committed table.

A rerun is the same rules on new dice, control fights included. The three trial rules apply to both sides and treat everyone within 10% of the top threat as tied:

- **Immediate**: the one the attack hurts most.
- **Spread**: the attackers share the tied targets out.
- **Hurt**: the one with the lowest share of Hit Points.

A trial rule ran on the baseline's dice, so fights the rule does not touch come out the same. A rerun changes every fight. A trial figure below the rerun figure therefore shows that the rule matters less than new dice do, not that it has no effect.

### Spells, against the baseline run

| | Rerun 1 | Rerun 2 | Immediate | Spread | Hurt |
|---|---|---|---|---|---|
| Labels changed, of 983 | 98 | 123 | 99 | 119 | 66 |
| Labels from above to below | 0 | 0 | 0 | 0 | 0 |
| Percentiles moved by 10 points or more, of 139 | 59 | 63 | 43 | 56 | 35 |
| Percentiles moved by 25 points or more | 36 | 42 | 21 | 29 | 16 |
| Mean change in win lift | -0.0007 | +0.0018 | +0.0009 | -0.0035 | -0.0017 |
| Mean size of the change | 0.0104 | 0.0119 | 0.0080 | 0.0120 | 0.0056 |
| Rows moved by more than 0.02 | 23 | 27 | 14 | 29 | 4 |
| Rows moved by more than 0.05 | 1 | 0 | 0 | 0 | 0 |

Labels and percentiles compare each measured row with the committed rows of its level, as ticket 238 did. Only the measured row gets new dice or a new rule. Between the two reruns, 95 labels changed.

Giant ape group at party level 11, over 22 spells:

| | Baseline | Rerun 1 | Rerun 2 | Immediate | Spread | Hurt |
|---|---|---|---|---|---|---|
| Mean win lift | -0.228 | -0.219 | -0.229 | -0.142 | -0.202 | -0.229 |
| Control win rate | 0.65 | 0.58 | 0.62 | 0.50 | 0.60 | 0.65 |

### Monsters

All 341 SRD monsters, 100 fights at each of party levels 1 to 20. Runs a, b and c use master seeds 101, 202 and 303. The trial rules use seed 101.

| | a to b | a to c | b to c | Immediate | Spread | Hurt |
|---|---|---|---|---|---|---|
| Headline verdict changed, of 341 | 78 | 64 | 63 | 15 | 18 | 7 |
| Difficulty band changed, of 6820 | 163 | 153 | 142 | 29 | 34 | 20 |
| Mean size of win rate change | 0.0041 | 0.0040 | 0.0039 | 0.0011 | 0.0012 | 0.0006 |

No verdict went from harder to easier in the two rerun pairs that were broken down (a to b, b to c) or under any trial rule. The changes were between easier and matches (25 and 21), easier and no threat (22 and 17), harder and matches (16 and 13), and matches and no threat (15 and 12).

### How often the gap is small

Share of main actions with two or more active opponents, by the gap between the top two threats:

| | Exact tie | Up to 5% | Over 5% to 10% | Over 10% to 20% | Over 20% |
|---|---|---|---|---|---|
| Foes, spell tests | 0.9% | 10.2% | 10.1% | 17.5% | 61.3% |
| Foes, monster tests | 0.2% | 6.5% | 7.4% | 30.7% | 55.1% |
| Party, spell tests | 82.5% | 0.1% | 0.0% | 1.0% | 16.4% |

In monster tests the party never had two opponents.

### To repeat

```
git apply .plan/maps/spell-testing/assets/241-threat-margin-probe.patch
nice -n 19 cargo build --profile fast -p bench
BENCH_GAPS=1 target/fast/bench batch --test-spell heal --live-control --threads 4
BENCH_RESEED=1 target/fast/bench batch --test-spell heal --live-control --threads 4
BENCH_TARGET=immediate:0.10 target/fast/bench batch --test-spell heal --live-control --threads 4
target/fast/bench batch ogre --seed 101 --threads 4
```

`BENCH_TARGET` also takes `spread:0.10` and `hp:0.10`. `BENCH_RESEED` was 1 and 2.

## Limits

The spell noise figures come from two reruns of hand-picked spells, so they are estimates for that sample. Only a 10% margin was tried. In the immediate trial, the planner's forecasts of whom a foe attacks broke ties by Hit Points, because they rank without an attack in hand.

## Audit

Council of one: Claude (opus 5.6), round 1, approved (8). Gemini was skipped (1% of its 5-hour quota left) and GPT was skipped (17 Copilot credits left, more than 20 needed). Three minor problems, all fixed: the comparison with ticket 238 now says its effect is no larger than rerun noise instead of noise, the reopening rule now says new dice alone can make a row lean on one monster (one row in rerun 1, two in rerun 2), and this section was filled in. None declined.

## Surfaced

Outside this map, for the user to place: about a fifth of the monster test's headline verdicts change on new dice alone. Should the verdict say when it sits close to a band edge?
