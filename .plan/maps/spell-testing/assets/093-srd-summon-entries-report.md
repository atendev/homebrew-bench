# 093 SRD summon entries: decision report

Council: APPROVE at round 1, single mode (claude haiku 8; Gemini weekly quota used up, Copilot at 17 credits).

## Result

Three entries in `data/spells/effects.json`. All are cast in batch at their own level, so no soak-term ticket is needed.

| Spell | Party level | Casts (of 600 fights) | Win lift |
| --- | --- | --- | --- |
| Summon Dragon (5) | 9 | 116 | +0.007 |
| Giant Insect (4) | 7 | 143 | +0.025 |
| Animate Objects (5) | 9 | 79 | -0.005 |

`cargo test`: 1415 passed, 0 failed. The spell regen added these three rows and reused 127. Engine 0.1.105.

## Decisions

All by the implementer unless noted. Family, command kind, one variant per entry and Medium objects come from ticket 081.

1. **Dragon damage type.** Options: any of its five resistances. Chose Fire. The caster's Shared Resistances is an agent clause, because a second effect on the entry would stop the planner from valuing the cast.
2. **Insect form.** Spider, Centipede or Wasp. Chose Wasp: all of its mechanics are modeled. Web Bolt's speed 0 and Venomous Spew's 10-foot range would be approximations.
3. **Animate Objects upcast.** Options: a new scaling rule that adds dice to a summon's attacks, or an `upcast_clause`. Chose the clause. A slot above 5th does not add the Slam die, and the report says so.
4. **Hit point dice.** The field must parse as NdS. Wrote fixed values (`50d1`, `30d1`, `10d1`). Summons use the average, so an upcast dragon or insect shows the base dice string beside its higher average.
5. **Lowest cast level of a template.** Giant Insect has 0 HP at level 1. Options: bend the formula, or check the template from the spell's own level. Chose the latter, and amended ADR 0026.
6. **Loader hang.** A summon template with actions recursed into the SRD book while the book was still parsing, and hung. A stat block entry with no cast no longer opens the book. A future SRD template that casts a spell would still hang.
7. **Shell guard.** It held one edit-and-test command. The user chose Run it.

## Declined minor problems

- The seat could not check the regen and test numbers from the diff. They come from `data/baseline/spell-lift.json` and the test run.

## Skipped gates

The commit gate, by the runner's auto mode. CI, by the master's brief.
