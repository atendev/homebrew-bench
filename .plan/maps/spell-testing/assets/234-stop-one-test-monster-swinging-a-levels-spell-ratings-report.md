# 234 panel size report

## How it was measured

A scratch copy of engine 0.1.127 (not committed) fought 15 spells, 98 lift rows, against up to 12 qualifying monsters per shape, 100 fights each. The candidates came from the cells already in `spell-panel.json`. The panel sizes below were then picked from those monsters with the real selection rules (nearest 60%, a caster among the singles, group CR below every single's).

Spells: fireball, cure-wounds, hideous-laughter, magic-missile, spiritual-weapon, blight, cone-of-cold, chain-lightning, heal, sunbeam, banishment, moonbeam, scorching-ray, bless, hold-monster.

## Panel size

"Largest pull" is how far a row's win lift moves when one monster is left out, with the two shapes weighted equally. "Choice error" is the typical standard error from which monsters were picked. It also contains dice noise.

| Per shape | Largest pull | Rows over 0.05 | Choice error | Fights in a full spell table |
|---|---|---|---|---|
| 3 | 0.077 | 8 of 98 | 0.033 | 261,400 |
| 4 | 0.056 | 4 | 0.028 | 339,300 |
| 5 | 0.044 | 0 | 0.025 | 417,200 |
| 6 | 0.042 | 0 | 0.023 | 488,700 |
| 8 | 0.042 | 0 | 0.020 | 627,000 |

The largest pull at three is giant apes on Fireball at party level 11. At six and eight it is the adult gold dragon on Banishment at level 13, where only three singles qualify at any size. At levels 1 to 11, where both shapes fill, the largest pull is 0.077 at three, 0.037 at six and 0.027 at eight. No row reaches the 0.1 in the question; the shifts of about 0.1 in 223 came from several members changing at once. The time for the larger table is an estimate: about 12 minutes at 4 threads against about 6 now.

Members the rules give at six per shape: six groups at every level; six singles at levels 1 to 11, three at 13, two at 15, five at 17.

## Capping one monster

300 random draws per row from the wide sets. The limit is applied inside each shape and the two shapes are weighted equally. "Error" is the distance to the equal-weight plain mean of the whole set, which favours the plain mean. "Spread" is how much the draws differ from each other, which does not.

| Per shape | Measure | Mean | Median | Drop highest and lowest | Cap at 0.15 from the median |
|---|---|---|---|---|---|
| 3 | error | 0.023 | 0.027 | 0.027 | 0.023 |
| 3 | spread | 0.023 | 0.025 | 0.025 | 0.022 |
| 6 | error | 0.012 | 0.017 | 0.015 | 0.013 |
| 6 | spread | 0.012 | 0.013 | 0.012 | 0.012 |

## Swapped members in 223

Comparing the panels before and after 223, 22 members were replaced. In the new cells 12 were still between 40 and 80%, for example roper (62 to 63), hezrou (64 to 69) and oni (55 to 78). Ten had left the band.

## Margins

95% half widths over the same 98 rows. The committed three-member table prints a median of 0.031 (largest 0.054), which covers dice only. The half width from the spread between monsters, which also contains dice noise:

| Per shape | Median | Root mean square |
|---|---|---|
| 3 | 0.043 | 0.065 |
| 6 | 0.032 | 0.045 |
| 8 | 0.029 | 0.039 |

The first round of questions quoted 0.02 and 0.05, taken from the wide sets. The corrected figures point the same way, so the choice stands.

## Giant apes at level 11

| Level 6 spell | Opens with Hypnotic Pattern | Opens with Cone of Cold |
|---|---|---|
| Fireball | 5 of 40 | 31 of 40 |
| Wall of Thorns (cast 5 times in 40 fights, row lift 0) | 29 of 40 | 11 of 40 |

These are fights 1000 to 1039, replayed with `bench batch --test-spell fireball --row 11 --member giant-ape:group --fight 1000` and counted by the caster's first `DECISION` line. Fireball's lift on that group is -0.43. Why the caster changes its opening was not investigated.

## Decisions

The first round was put to the user. The answers that came back turned auto mode on, so an `opus` stand-in answered both rounds.

| Question | Options | Choice | Who |
|---|---|---|---|
| Members per shape | 3, 6, 8 | up to 6 | stand-in |
| Members on a regen | keep while in band, re-pick every time | keep, with `--repick` | stand-in |
| Limit one monster's pull | plain mean, cap | plain mean | stand-in |
| Report | name the monster, widen the margin, no change | name it above 0.05, margin said to cover dice only | stand-in |
| Weights | equal shapes, pooled fights | equal shapes, control rate too | stand-in |
| Levels short of singles | accept, wider band, two-copies shape | accept and print the count | stand-in |
| Caster and CR rules when keeping | order and tie-breaks | singles first, new members give way first, selection repeatable | stand-in |
| Lean line for neighbours | tested spell only, neighbours too | both | stand-in |
| Follow-up tickets | one, two | one build, one research | stand-in |

## Audit

Council of two: Claude and Gemini. GPT was skipped, because 17 Copilot credits were left and it needs more than 20.

- Round 1: Claude approved (8), Gemini disapproved (7). One blocking problem (margins taken from the wide sets) and five minor ones, all fixed.
- Round 2: both approved (9). No problem was declined.
