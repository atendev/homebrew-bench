# 217 spend rule vs always-spend

Scratch copy of the repo at the feature commit. Variant: `LR_ALWAYS=1` makes the spend predicate true (decider and planner). Holders are SRD fixtures with a `legendary_resistance` trait added: adult-red-dragon 3/day, solar 4/day, lich 6/day (tarrasque 6/day won 0 fights either way, so it says nothing). 1000 fights per cell, seed 1, default party, unmodeled abilities ignored.

Command per cell: `bench batch mon/<id>.json --levels <L> --fights 1000 --seed 1 --threads 4 --assume abilities.<unmodeled>=ignored`

Party win rate, rule / always (party deaths rule / always):

| Holder | L | win | deaths |
|---|---|---|---|
| red-dragon(3) | 9 | .21/.18 | 803/836 |
| red-dragon(3) | 11 | .57/.54 | 488/502 |
| red-dragon(3) | 13 | .89/.86 | 130/158 |
| solar(4) | 15 | .06/.03 | 969/980 |
| solar(4) | 17 | .61/.56 | 774/782 |
| solar(4) | 20 | .95/.93 | 382/365 |
| lich(6) | 15 | .02/.02 | 985/982 |
| lich(6) | 17 | .46/.47 | 587/584 |
| lich(6) | 20 | .83/.83 | 248/249 |
| tarrasque(6) | 17,19,20 | 0/0 | 1000/1000 |

Reading: the party wins a little more against the rule than against always spending on the 3 and 4 use holders, and about the same on the 6 use one. Not tuned.
