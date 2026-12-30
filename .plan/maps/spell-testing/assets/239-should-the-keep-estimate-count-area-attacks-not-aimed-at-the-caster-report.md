# 239 decision report

Grilling ticket, run in auto mode. An opus stand-in answered in the user's place, in one round. No engine code, data or regen.

| Question | Options | Choice | Who |
|---|---|---|---|
| Should the estimate count an area the foe would not aim at the caster? | leave it; count it only within the foe's reach; count only each foe's likely action; count it at a part weight | only within the foe's reach | stand-in |
| How is reach decided? | the planner's rule through a shared helper, a separate approximation, the whole `area_pick` | shared helper, without the wake reordering, the tie-break and the spare-its-own-side step | stand-in |
| Exceptions for a member that loses | accept, add an exception | none. The stand-in accepted a 2.2 point loss on the adult blue dragon that turned out to be a probe fault (see Audit), so nothing is left to accept | stand-in |
| The hold chance counts areas the same way | same build, own ticket, leave | own ticket that measures first, after the build | stand-in |
| Regen | its own, shared | shared with 241 and planner tickets decided by the time 241 closes; each change measured alone first | stand-in |
| Where is it recorded? | ADR 0012, new ADR | ADR 0012 now as "decided, not yet built"; keep paragraph and glossary term in the build | stand-in |

## Why the count is wrong today

`concentration_keep` (`bench-core/src/tactics/threat.rs`) counts every ready area save of a foe that does not rank the caster first. The planner's `area_pick` (`tactics/area.rs`) catches opponents in threat order up to a size count: small 2, medium 3, large 4. A giant ape's boulder is small, so it cannot catch a caster ranked third. Four such boulders still put the estimate at 0.

## Measurement

Engine 0.1.131, commit 645e438f, `fast` profile. The control party fought all 100 spell panel members, 500 fights each, on the same seeds. The unpatched run at 100 fights gives the committed win count for all 100 members. [Patch](239-keep-estimate-probe.patch), reverted.

- **Reach**: the chosen rule.
- **Likely action**: the reach rule, and each foe is assumed to use only the action `threat` picks for it.

| Party level | Fights | Today | Reach | Change, points (95% paired interval) | Likely action, change |
|---|---|---|---|---|---|
| 1 | 6000 | 57.13% | 57.13% | 0.00 | 0.00 |
| 3 | 6000 | 59.07% | 59.07% | 0.00 | 0.00 |
| 5 | 6000 | 58.20% | 58.18% | -0.02 (-0.05 to +0.02) | -0.02 |
| 7 | 6000 | 63.97% | 63.97% | 0.00 | -0.05 |
| 9 | 6000 | 58.65% | 58.65% | 0.00 | -0.68 |
| 11 | 6000 | 61.03% | 61.63% | +0.60 (+0.40 to +0.80) | -1.35 |
| 13 | 4500 | 64.76% | 64.76% | 0.00 | -0.27 |
| 15 | 4000 | 57.62% | 57.62% | 0.00 | -1.45 |
| 17 | 5500 | 60.31% | 60.31% | 0.00 | -1.93 |
| All | 50000 | 60.04% | 60.11% | +0.07 (+0.05 to +0.09) | -0.60 (-0.74 to -0.47) |

Reach moved two members: the giant ape group at level 11 (+7.2 points) and the white dragon wyrmling group at level 5 (-0.2). It flipped 39 fights. Likely action moved 15, the worst by -12.8.

## Is the estimate closer to what happens?

At each caster turn the probe took the three estimates, then followed the damage the caster really took until its next turn or the end of the fight. "Observed" is the chance of making a Constitution save against each of those hits, or 0 if one dropped the caster. It does not need the caster to be concentrating. These turns come from the unpatched run.

| Caster turns | Count | Observed | Today, mean (squared error) | Reach | Likely action |
|---|---|---|---|---|---|
| All | 205,695 | 0.653 | 0.568 (0.1958) | 0.575 (0.1888) | 0.597 (0.2017) |
| Where today and reach differ | 1,790 | 0.983 | 0.125 (0.8123) | 1.000 (0.0113) | 1.000 (0.0113) |

The turns that differ, by member:

| Level | Member | Turns | Observed | Today | Reach | Caster dropped |
|---|---|---|---|---|---|---|
| 1 | green dragon wyrmling, alone | 956 | 1.000 | 0.000 | 1.000 | 0 |
| 11 | giant ape, group | 497 | 0.948 | 0.424 | 1.000 | 5 |
| 1 | white dragon wyrmling, alone | 307 | 1.000 | 0.000 | 1.000 | 0 |
| 5 | white dragon wyrmling, group | 16 | 0.728 | 0.325 | 1.000 | 4 |
| 7 | red dragon wyrmling, group | 8 | 1.000 | 0.650 | 1.000 | 0 |
| 7 | blue dragon wyrmling, group | 4 | 1.000 | 0.650 | 1.000 | 0 |
| 7 | young silver dragon, alone | 2 | 1.000 | 0.050 | 1.000 | 0 |

The two level 1 members change no fight. Without them, 527 turns give 0.943 observed, 0.425 today and 1.000 reach. Reach has the lower squared error on every member. Turns played under the reach rule give the same picture (1,810 turns, 0.131 against 1.000, observed 0.989).

Reach is slightly too sure against the apes and the level 5 wyrmlings. The likely cause is that ranks change after the cast, a bias ADR 0012 already records. It was not traced.

Not measured: spell lift rows, and the hold chance.

## Rerun

From the repo root, on commit 645e438f:

```
git apply .plan/maps/spell-testing/assets/239-keep-estimate-probe.patch
KEEP=1 FIGHTS=500 nice -n 19 cargo test --profile fast -p bench-core --test tmp_probe -- --nocapture
```

`KEEP` is 0 for today, 1 for reach, 2 for likely action. `WIN` lines hold one digit per fight. `REC` lines hold the three estimates, the observed chance, the hits taken and the round.

## Audit

Council of one: Claude (claude-opus-5-6). Gemini was skipped with 1% of its 5-hour quota left, GPT with 17 Copilot credits left and more than 20 needed.

Round 1, disapproved (7). Blocking: the reach rule looked far worse on the adult blue dragon alone at level 9 (117 turns: observed 0.119, today 0.383, reach 1.000). The cause was a fault in the probe. It looked for an area only at the top of an action, so it dropped the Shatter inside the dragon's Multiattack although the caster ranked second and Shatter reaches two. The probe now checks each area where the estimate reads it, and every figure here is from the rerun. The dragon no longer moves. Two minor problems were fixed: the split by member, and the rank change listed as a bias.

Round 2, approved (9), no problems. None declined.

## Surfaced

**Build the reach rule in the concentration estimate** (task)

- One helper gives the opponents an area can reach: ranked opponents, those `target_barred` bars dropped, the first `area_counts.of(area_class)` taken. `concentration_keep` and the area planner both use it.
- Check each area where `roll_value` reads it (the `Rolls::AreaSaves` branch), so an area inside a Multiattack uses its own size count. A top-level lookup such as `area_of` misses it. An area named only in the ability text is read with `prose_area`.
- Tests: a small area from a foe that ranks the caster third counts nothing; ranked second it counts, also inside a Multiattack (adult blue dragon, Shatter); a medium Line breath counts at rank three; an opponent the ability cannot affect does not use up a place; an override of `area_counts` moves the estimate; a foe that ranks the caster first is unchanged; `area_plan` and `zone_repick` picks are unchanged.
- `POLICY_VERSION` up by one, no `RULES_EPOCH` bump, no vintage step.
- Measure alone on the panel: expect the "Reach" column above.
- Fold the ADR 0012 line into its keep paragraph with the four known biases, and add **Concentration keep** to `CONTEXT.md` next to **Hold chance**: the policy's estimate, with no counts or formulas.
- No regen of its own. The shared regen covers it.

**Should the hold chance count area attacks an ally would not aim at the held target?** (grilling, after the build)

- `events_from` (`tactics/hold.rs`) counts an ally's likely area save on a held target whatever the target's rank. Allies also put held targets last in an area pick (wake cost), so rank alone would still count too much. Measure first.
