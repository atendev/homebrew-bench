# Why the caster drops Hypnotic Pattern against giant apes

Engine 0.1.129, policy v25, commit 47c2d2d5. Level 11, four giant apes, fights 1000 to 1039.

## Answer

The level 6 damage spell makes the apes attack the caster first. The caster has then lost too many Hit Points to hold Hypnotic Pattern, so the planner picks Cone of Cold. The planner's scoring of its own spells is the same with and without the level 6 spell.

1. A ranged foe picks targets by "threat": the expected damage (or damage plus healing) of the creature's best ready action, averaged over one target at a time (`threat_unnested` in `bench-core/src/tactics/threat.rs`, `ranked_opponents` in `tactics.rs`). Area spells get no credit for extra targets.
2. The striker's threat is 30.2. The caster's is 30.0 without a strong level 6 spell (Vitriolic Sphere) and 32.7 with Fireball cast at level 6.
3. A boulder catches two creatures: the two with the highest threat. With the healer on top (70.0 at full strength, healing counted; it can drop lower later in a fight), the second is the striker, or, with Fireball, the caster.
4. The caster takes boulders before its first turn in 29 of 40 fights, against 3 of 40.
5. The planner's chance of keeping concentration (`concentration_keep`, ADR 0012) is 0 when the damage the foes have ready reaches the caster's Hit Points. Hypnotic Pattern is then worth one round only: control 96.1 (score 76.3 to 96.1 in the replayed fights), under Cone of Cold (89.1 to 115.2). With concentration likely to hold, it is worth a second round, for example control 158.5 and score 125.9 in fight 1001 with Wall of Thorns. The figures vary by fight.

## Proof

A temporary change capped the caster's threat at 30.0 and left the rest alone.

| Level 6 spell | Opens Hypnotic Pattern | Opens Cone of Cold | Opens with the level 6 spell | Never got a turn | Hit before first turn | Party wins |
|---|---|---|---|---|---|---|
| Fireball | 5 | 31 | 0 | 4 | 29 | 8 |
| Fireball, threat capped | 29 | 11 | 0 | 0 | 3 | 30 |
| Wall of Thorns | 29 | 11 | 0 | 0 | 3 | 27 |
| Disintegrate | 5 | 31 | 0 | 4 | 29 | 11 |
| Chain Lightning | 2 | 0 | 34 | 4 | 29 | 13 |

All out of 40. This explains the move from 29 Hypnotic Pattern openings to 5, not all 31 Cone of Cold openings: 11 of those are by a caster nobody has hit, the same count as with Wall of Thorns (see below). So the effect is not special to Fireball: each strong level 6 damage spell tried here draws the boulders. It accounts for Fireball's -0.43 lift on this group.

## A second thing seen

`concentration_keep` counts every foe's ready area attack against the caster, whether or not that foe would aim it there. In fight 1005 with Wall of Thorns the caster acts first with 68 Hit Points, ranks third on threat, and still gets keep 0 from four ready boulders, so it opens with Cone of Cold. All 11 fights that open with Cone of Cold in the capped and Wall of Thorns runs have an unhit caster. Whether they all come from this was checked in fights 1000 and 1005 only.

## Reproduce

```
target/fast/bench batch --test-spell fireball --row 11 --member giant-ape:group --fight 1001
```

Swap the spell id and fight number. Openings are the caster's first `DECISION standard-caster-11 action:` line. The threat, score and keep numbers came from temporary prints in `tactics.rs` (`chosen`) and the cap from `threat_parts` in `tactics/threat.rs`; neither was committed.
