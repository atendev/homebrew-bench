# 264: why upcast summon rows lower the win rate against groups

## Cause

A planner bug. The planner drops a held control spell to cast a summon.

- `plan_written` (`bench-core/src/tactics/plan.rs`) returns `summon_plan` before it reaches `breaks_own_concentration` (`tactics/threat.rs`). That guard refuses a new concentration cast while the caster holds a condition on a standing opponent, or a concentration modifier on a standing creature. Every other concentration cast passes through it.
- `summon_plan` subtracts `dismissal_cost`, which prices only held summons and a held repeat. A Hypnotic Pattern on four enemies costs 0.
- So at party level 15, stone golem group, fight 1402: round 1 casts Hypnotic Pattern on all four golems. Round 2 casts Giant Insect at slot 8 (score 76.8 = 38.4 damage per round over 2 rounds) and frees all four. The control caster casts Disintegrate and keeps them held.

Not the spell: nothing in the two entries causes it. Not noise: see the pairs below.

## Evidence

Engine 0.1.138, `fast` build, committed panel, 100 fights per member.

One member replayed fight by fight (Giant Insect slot 8, stone golem group, fights 1400 to 1499):

| | Party wins of 100 |
|---|---|
| Control (no level-8 spells) | 50 |
| With Giant Insect | 27 |

The same numbers as the report's member columns. In 78 of the 100 fights the caster cast Giant Insect while holding Hypnotic Pattern and lost it. In those 78, the party won 25 with the spell and 49 without.

The control replay used a homebrew summon with no actions at level 8, which the planner never casts (0 casts in 100).

The losses sit on the same group fixtures for both spells: stone golem (-23 and -21 points at slot 8), giant ape, drider, frost giant.

To rerun (indexes 1400 to 1499 are the level-15 fights):

```sh
bench batch --test-spell giant-insect --row 15 --member stone-golem:group --fight 1402
bench batch --test-spell null-eight --spell .plan/maps/spell-testing/assets/264-null-summon.json --row 15 --member stone-golem:group --fight 1402
```

The first log has the spell and the second is the control. For the table below, run `bench batch --test-spell <id> --threads 4` with and without `git apply` of the probe patch.

## The guard fixes it

Probe: [264-summon-guard-probe.patch](264-summon-guard-probe.patch) runs the guard before the summon branch. Not committed as code. Group lift, points (committed rows, then with the probe):

| Slot | Giant Insect | Summon Dragon |
|---|---|---|
| 6 | -5.3 to +0.3 | -2.5 to +0.3 |
| 7 | -6.0 to 0.0 | -5.2 to 0.0 |
| 8 | -7.2 to +2.2 | -5.8 to +2.7 |
| 9 | -1.7 to +0.8 | -0.5 to +1.3 |

No group lift is below zero with the probe. Win lift rises or holds at slots 7 to 9 (Summon Dragon slot 8: +1.8 to +5.6). Casts fall by about a quarter to two thirds at slots 6 to 8. The 329 `tactics` lib tests pass with the probe; no other test was run.

## Why only upcast rows

The headline rows (slot 4 and 5) also dropped holds less often: casts fall from 188 to 158 and 131 to 92 with the probe, and their group lift is near 0 both ways. A higher slot adds hit points and damage to the summon, so its score is higher and it is cast far more (Giant Insect: 56 casts at slot 5, 428 at slot 6). That is the likely reason the drop shows only from slot 6; the casts at each slot were not traced.

## Scope

- Any cast whose effects are all `summon`: Giant Insect, Summon Dragon, Animate Objects and homebrew. It applies to a monster caster too. No SRD stat block in `data/` summons this way.
- Animate Objects slot 5 also casts less with the probe (56 to 16), lift unchanged.
- The fix stales the rows with the `summons` feature, so it can bump that epoch in `RULES` (ADR 0036) and leave `RULES_EPOCH` alone.
- It changes what a caster chooses, so it can change a live encounter's outcomes. The build ticket must decide on a rules vintage step in the same commit (ADR 0035).

## Not checked

- Whether summons still displace better spells once the guard is in. Slot 6 win lift stays near 0.
- Whether the guard should be a price instead of a ban, so a strong summon can replace a weak hold. Every other concentration cast is banned today.
