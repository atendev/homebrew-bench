# 238 decision report

Grilling ticket, run in auto mode. An opus stand-in answered in the user's place, over two rounds. No code, data or regen.

| Question | Options | Choice | Who |
|---|---|---|---|
| Should lift include the attacks its caster draws? | include, exclude, report both | include | stand-in |
| Should the report show how much of a lift comes from them? | no, second run for the tested spell, for every spell | no | stand-in |
| Should foes know a spell before it is cast? | keep, learn it on the cast, study it | keep, as a modelling assumption | stand-in |
| Should small threat gaps stop flipping targets? | leave, new ticket | first left as a known sensitivity, then a new ticket after the placement check | stand-in |
| Where is it recorded? | ADR 0020 and `CONTEXT.md`, new ADR | ADR 0020 bullet and one glossary sentence | stand-in |

## Measurement

Engine 0.1.130, commit df303214, `fast` build. A temporary change made foes leave the tested spell out when they rank the caster ([patch](238-hide-tested-spell-from-targeting.patch), reverted). Everything else stayed the same, seeds and control fights included. The party's own forecast of whom a foe will attack reads the same ranking, so it changed too. 32 spells were picked by hand, mostly damage. Without the change, all 141 measured rows matched the committed spell baseline.

- Win lift moved by +0.004 on average with the spell hidden: 55 rows up, 44 down, 42 unchanged. The mean size was 0.012. 26 rows moved by more than 0.02 and 7 by more than 0.05. In 8 rows the two 95% intervals do not overlap.
- By shape: group lift rose by 0.014 on average (60 rows up, 18 down) and single-monster lift fell by 0.005 (26 up, 50 down), so the two partly cancel.
- Placement, over the 139 rows with three or more measured peers and with only the tested spell hidden: 38 percentiles moved by 10 points or more, 24 by 25 or more, and 94 of 983 labels (above, level with, below) changed. Dice noise is part of this and was not measured.
- The giant ape group at level 11 holds 14% of all movement: 23 spells gain 0.185 on average there. No other monster holds more than 5%.

Headline rows, win lift as played and with the spell hidden from foes:

| Spell | Party level | Cast level | As played | Hidden | Change | Single, as played | Single, hidden | Group, as played | Group, hidden |
|---|---|---|---|---|---|---|---|---|---|
| power-word-kill | 17 | 9 | +0.1045 | +0.0403 | -0.0642 | +0.184 | +0.064 | +0.025 | +0.017 |
| fire-storm | 13 | 7 | +0.0417 | +0.0058 | -0.0359 | +0.070 | +0.007 | +0.013 | +0.005 |
| call-lightning | 5 | 3 | +0.0192 | -0.0083 | -0.0275 | +0.067 | +0.015 | -0.028 | -0.032 |
| finger-of-death | 13 | 7 | +0.0550 | +0.0283 | -0.0267 | +0.103 | +0.050 | +0.007 | +0.007 |
| prismatic-spray | 13 | 7 | +0.0267 | +0.0092 | -0.0175 | +0.050 | +0.013 | +0.003 | +0.005 |
| cone-of-cold | 9 | 5 | +0.0392 | +0.0233 | -0.0159 | +0.010 | -0.022 | +0.068 | +0.068 |
| meteor-swarm | 17 | 9 | +0.2622 | +0.2465 | -0.0157 | +0.226 | +0.188 | +0.298 | +0.305 |
| mass-cure-wounds | 9 | 5 | +0.0600 | +0.0508 | -0.0092 | +0.088 | +0.070 | +0.032 | +0.032 |
| scorching-ray | 3 | 2 | +0.0650 | +0.0592 | -0.0058 | +0.120 | +0.077 | +0.010 | +0.042 |
| banishment | 7 | 4 | +0.0208 | +0.0208 | +0.0000 | +0.042 | +0.042 | +0.000 | +0.000 |
| black-tentacles | 7 | 4 | +0.0242 | +0.0242 | +0.0000 | +0.057 | +0.057 | -0.008 | -0.008 |
| circle-of-death | 11 | 6 | +0.0000 | +0.0000 | +0.0000 | +0.003 | +0.003 | -0.003 | -0.003 |
| hold-person | 3 | 2 | +0.0083 | +0.0083 | +0.0000 | +0.017 | +0.017 | +0.000 | +0.000 |
| hypnotic-pattern | 5 | 3 | +0.0350 | +0.0350 | +0.0000 | -0.013 | -0.013 | +0.083 | +0.083 |
| incendiary-cloud | 15 | 8 | -0.0350 | -0.0350 | +0.0000 | -0.020 | -0.020 | -0.050 | -0.050 |
| moonbeam | 3 | 2 | +0.0908 | +0.0908 | +0.0000 | +0.130 | +0.130 | +0.052 | +0.052 |
| spirit-guardians | 5 | 3 | +0.0300 | +0.0300 | +0.0000 | +0.070 | +0.070 | -0.010 | -0.010 |
| sunbeam | 11 | 6 | -0.0392 | -0.0392 | +0.0000 | +0.037 | +0.037 | -0.115 | -0.115 |
| sunburst | 15 | 8 | +0.0525 | +0.0525 | +0.0000 | +0.080 | +0.080 | +0.025 | +0.025 |
| vitriolic-sphere | 7 | 4 | +0.0275 | +0.0283 | +0.0008 | +0.042 | +0.043 | +0.013 | +0.013 |
| flame-strike | 9 | 5 | -0.0008 | +0.0000 | +0.0008 | -0.003 | -0.003 | +0.002 | +0.003 |
| chain-lightning | 11 | 6 | -0.0192 | -0.0158 | +0.0034 | -0.033 | -0.033 | -0.005 | +0.002 |
| blight | 7 | 4 | +0.0275 | +0.0333 | +0.0058 | +0.050 | +0.062 | +0.005 | +0.005 |
| shatter | 3 | 2 | +0.0425 | +0.0492 | +0.0067 | +0.042 | +0.055 | +0.043 | +0.043 |
| ice-storm | 7 | 4 | -0.0025 | +0.0075 | +0.0100 | -0.003 | +0.017 | -0.002 | -0.002 |
| fireball | 5 | 3 | +0.0792 | +0.0992 | +0.0200 | +0.070 | +0.052 | +0.088 | +0.147 |
| harm | 11 | 6 | -0.0233 | +0.0058 | +0.0291 | +0.010 | +0.003 | -0.057 | +0.008 |
| disintegrate | 11 | 6 | -0.0183 | +0.0133 | +0.0316 | +0.020 | +0.012 | -0.057 | +0.015 |
| guiding-bolt | 1 | 1 | +0.0725 | +0.1133 | +0.0408 | +0.060 | +0.100 | +0.085 | +0.127 |
| lightning-bolt | 5 | 3 | +0.1367 | +0.1775 | +0.0408 | +0.147 | +0.113 | +0.127 | +0.242 |
| magic-missile | 1 | 1 | +0.1375 | +0.2008 | +0.0633 | +0.128 | +0.198 | +0.147 | +0.203 |
| heal | 11 | 6 | +0.0775 | +0.1608 | +0.0833 | +0.147 | +0.200 | +0.008 | +0.122 |

Largest moves in other rows: Magic Missile at cast level 2 (+0.193 to +0.087), Heal at cast level 8 (+0.006 to +0.159), Scorching Ray at cast level 3 (-0.063 to +0.013), Heal at cast level 7 (+0.031 to +0.103).

To repeat: apply the patch with `git apply`, build `fast`, then compare these two.

```
target/fast/bench batch --test-spell heal --threads 4
BENCH_BLIND=heal target/fast/bench batch --test-spell heal --threads 4
```

## Audit

Council of one: Claude (opus 5.6), round 1, approved (8). Gemini was skipped (2% of its 5-hour quota left) and GPT was skipped (17 Copilot credits left, more than 20 needed). Two minor problems, both fixed: the split by fight shape is now stated, and the 30.0 threat is now described as the caster without a strong level 6 spell. None declined.

## Surfaced

- Should a small threat gap decide whom every foe attacks? (grilling). Scope: both sides and monster testing; leaving it alone is a real option; first measure how far percentiles and labels move from reruns alone.
