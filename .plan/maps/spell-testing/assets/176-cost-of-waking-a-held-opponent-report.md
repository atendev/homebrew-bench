# Report: Cost of waking a held opponent

Auto mode. The main thread wrote 13 questions with a recommendation each; a sonnet grilling subagent decided them in one round. It accepted every recommendation.

| # | Question | Options | Decision |
| --- | --- | --- | --- |
| 1 | Pay at all? | price it; leave it as a bias; forbid damaging a held creature | Price it. The hold was credited one turn when it landed, so ending it debits the same. A ban blocks good trades. |
| 2 | How much? | the next turn, weighed by the hold chance; every turn the hold had left | The next turn, as credited. Allies likely to wake it anyway lower the cost. |
| 3 | Chance the plan ends the hold | product over its rolls; `exp(-hits(1-q))` | Product. The exponential gives a certain wake a 37% chance to fail. |
| 4 | Whose hold? | any source; allies only | Any source. The turn returned is the same. |
| 5 | A likely kill | free; pays | Free, by the kill test strikes already use. |
| 6 | No opponent able to act | first target free; all free; no exemption | First target free. No exemption stalls a lone caster against a lone sleeper. |
| 7 | Target order | paying targets last, net worth above 0 required; ranking unchanged | Paying targets last. A strike takes the first in rank, so a Dominated creature would soak up every strike or leave no plan. |
| 8 | Focused test for Charmed | no other able opponent; top-ranked opponent | No other able opponent, since allies now go elsewhere. Amends ticket 160. |
| 9 | Area placement | the one-target alternative; leave held creatures out freely | The one-target alternative. The count model has no geometry. |
| 10 | Zones | once per target; times the firings | Once. A creature wakes once. |
| 11 | A sleeping ally in the area | no credit; credit the turn | No credit. |
| 12 | Reactions, delayed and repeat damage | known biases; price them | Known biases. |
| 13 | Settings | policy version only; also an epoch or vintage | Policy version only. The regen needs the user's say-so. |

## Points the subagent added

- Attack chances against a sleeper should use Advantage. No change needed: `hit_chance` reads the disposition from the target's present conditions.
- A target at 0 hit points has no turn to give back. Added: the cost is 0 unless the target is Active.
- Test a field with only held creatures. Added to the build ticket.
- "No opponent able" means none on the field, not none in reach. Added to the resolution.

## Settled by the main thread

- How several holds on one target combine: groups by source and `source_ability`, by expected highest factor. Hypnotic Pattern's Charmed and Incapacitated end together, so waking gives back a whole turn, not half.
- The charge sits at plan level, not in `effect_value`, which `threat` reads and which runs once per effect.
- The woken threat follows `revived_threat`: a changed copy of the creature, outside the cache.

No fight was run: the evidence is the planner's code at `be946542`. How often the cost changes a plan is not known until the build.

## Audit

Claude seat only (haiku; Gemini and GPT have no quota). APPROVE in round 3, score 8.

- Round 1, DISAPPROVE 7: "live mode does not call the planner" had no evidence. Fixed: the resolution names the only callers.
- Round 2, DISAPPROVE 7: "Paralyzed costs nothing" was called wrong. Rebutted: Paralyzed has factor 1.0, the highest. The seat also found that the sum did not say how conditions damage cannot end combine with the groups. Fixed.
- Round 3, two minor problems declined, both on the Poisoned example. The 0.75 needs a hold chance of 1: the text says "at most" and the test says no ally acts between. The factor of a sleeper is 1.0: `condition_factor` lists Unconscious and Incapacitated at 1.0.

## Gates skipped

The user interview (auto mode), the commit question, CI and the regen, as the master's brief says.
