# 213: why batch never casts Storm of Vengeance, and what happened to Earthquake

Checked on 2026-12-25 at `a425460f` (engine 0.1.113, policy v21), and at `08ab99ed` for the old Earthquake row. Every number comes from the real `bench` binary with temporary prints or a temporary horizon override, all reverted.

## Answer

Both spells are never cast because `pick_best` takes the highest score among the plans it allows, and neither spell ever has it. On turns where a spell has a plan, some other plan always scores higher. On the other turns the caster is holding concentration, and the planner makes no plan for the spell. `pick_best` also has a bar (a limited plan must beat the best at-will plan), but passing it is not enough to be picked.

The ticket's premise is out of date for Earthquake. Ticket 101 and `08ab99ed` had one cast with 0 lift. Since the Death Ward regen (`b2b9f4c2`) the row is `never_cast`.

## Method

- Print in `tactics::choose` (Action section): for each decision by a creature that holds the tested spell, the spell's plan and score, the best at-will score, and the plan picked. Then `bench batch --test-spell <id>` for the whole row.

| Spell | Decisions with a plan | Not planned: holds concentration | Times picked | Score min / median / max | Highest ratio of spell score to the picked plan's score, over all decisions |
|---|---|---|---|---|---|
| storm-of-vengeance | 1434 | 278 | 0 | 0.9 / 17.2 / 77.0 | 0.61 |
| earthquake | 2010 | 345 | 0 | -80.5 / 11.6 / 45.9 | 0.83 |

- The winners are Haste first, then level 6 to 9 damage spells, Sleep, Finger of Death and Hold Monster.
- `pick_best` (`bench-core/src/tactics.rs`) takes the highest score, after barring a score of 0 or less and a limited plan that does not beat the best at-will plan. Storm clears the at-will bar in 768 decisions and Earthquake in 1740, and loses on the highest-score rule in all of them. In the rest of the decisions the bar applies, and in none of them would the spell have had the highest score either (the ratio column is under 1).
- Save DCs reach the planner resolved (Dex 18, Con 19). The entry's `dc: 0` is not the cause.

## Storm of Vengeance: why the score is low

`zone_plan` counts caster turns up to `BUFF_HORIZON = 2` (`tactics/constants.rs`, ADR 0028). That is turn 1 (2d6 thunder, mean 7, times the target's chance to fail the Con save, plus Deafened valued at 0) and turn 2 (4d6 acid, mean 14, plain damage with no save in the entry, so no fail chance applies to it). The six 10d6 lightning bolts on turn 3, the hail and the cold never count.

- One target (single shape), a reading with fail chance 0.5: 17.5 = 14 acid + 3.5 thunder.
- Four targets (group shape, the large-area count), a reading against other monsters with fail chance 0.75: 77.0 = 4 x (14 + 5.25).
- At concentration keep 0 only turn 1 counts, so 3.5.
- Haste scores about 115 to 120 in round 1.

## Earthquake: why the score is low, and the one old cast

The zone deals no damage. Its value is Prone lasting `instant` (about 10 to 21 control over the group readings). `break_concentration` is valued at 0 (entry note, `tactics/value.rs`). Placed on a lone monster it reads one target. Ally harm is subtracted: Prone on a party member counts against the score, which is where the negative scores (down to -80.5) come from, since the zone has no damage.

The one old cast, replayed at `08ab99ed`:

- `--row 15 --member dragon-turtle:single --fight 1414`, fight seed 15010092837236739040.
- Round 12, score 17.03, after the caster had spent Disintegrate and Finger of Death and was recasting lower spells. The plan read 0.25 rounds left.
- The turtle failed the save and fell Prone, and the party won with no deaths. The paired control fight had the same result: the row's win lift and casualty change have mean, low and high all 0 over 600 paired fights, and the interval is the mean plus and minus 1.96 standard errors of the per-fight differences, so every pair matched. The cast could not add a win to a fight the control also won. Damage per cast is 0, from 1 cast (the row in `git show 08ab99ed:data/baseline/spell-lift.json`: `casts` 1, `win_lift.fights` 600).

It is gone because the panel re-picked after the Death Ward regen and `dragon-turtle` is no longer a level 15 single member (`bench batch` at HEAD answers `the panel at party level 15 has no single member dragon-turtle`).

## Counterfactual: a longer zone horizon

Temporary override of the `BUFF_HORIZON` value inside `zone_plan` only; `.min(rounds_left)` still applies. It changes every zone plan any creature makes, monsters included, in both the spell and control fights, not only the tested spell's.

| Horizon | Earthquake | Storm of Vengeance |
|---|---|---|
| 2 (shipped) | never_cast | never_cast |
| 3 | never_cast | 137 casts, win lift -5.6% (-8.5 to -2.7), single 0, group -9.3% |
| 10 | 9 casts, win lift +0.3% (-0.1 to +0.8) | 137 casts, win lift -5.6% (-8.5 to -2.7), single 0, group -9.3% |

So the horizon is what hides Storm of Vengeance, and lifting it alone makes the party worse. A longer horizon is not a fix on its own.

## Not proven

- Why Storm of Vengeance loses fights when cast. A likely reason is that the planner overrates the turn 3 bolts against what the caster gives up (Haste, concentration often lost), but no fight was traced.
- The dragon-turtle drop is shown by the panel; which Death Ward change moved its win rate out was not traced.
