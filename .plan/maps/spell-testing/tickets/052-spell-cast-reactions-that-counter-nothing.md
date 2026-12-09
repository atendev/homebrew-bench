---
id: 052
title: Spell-cast reactions that counter nothing
type: grilling
mode: HITL
status: closed
blocked_by: [034]
claimed: false
---

## Question

How should batch price a reaction triggered by a spell cast that has no `counter_spell` effect?

## Notes

- Skills: `domain-modeling`, `grilling`.
- Since [Build counter pricing](034-build-counter-pricing.md), such a reaction has a landing chance of 0 and batch never takes it, so any other effect it carries goes unmeasured.
- Decision report: [../assets/034-build-counter-pricing-report.md](../assets/034-build-counter-pricing-report.md).

## Resolution

Batch values a spell-cast reaction's other effects as well as its counter, and picks the offered reaction worth the most, not the cheapest one.

**The rule (policy v10).** Each offered spell-cast reaction scores `S = p × V + E`.

- `p × V` is unchanged from [Build counter pricing](034-build-counter-pricing.md): p is the chance its `counter_spell` effects stop the cast (0 when it has none), V is the held cast's value.
- `p × V` is 0 when the cast is worth nothing. Today's early return on `value <= 0` ("never counter a spell of value zero") becomes that: it zeroes the counter term and no longer holds the whole window, so a reaction with E > 0 is still priced against a worthless cast.
- `E` is the expected value of the reaction's other effects, scored per resolved target by `effect_value`, the planner's own function, with no new constant. The targets are the ones the engine resolves: `spell_cast_countered` passes only the caster (`resolve_action(..., [caster_id])`). The build confirms how a self-targeted effect resolves from that call and scores it on the target the engine gives it, with a test. A reaction whose effect is a `cast` scores the bound spell's effects through `bound_cast_effects`, as `counter_chance` already binds them. A Counterspell with a rider adds both terms, since the engine resolves both.
- The reactor takes the option with the highest net `S − (reserve + use + cost)` when that net is above 0. `reserve` is the reaction reserve, `use` is [Mage still reads easier than before counters](051-mage-still-reads-easier-than-before-counters.md)'s shared-pool term, and `cost` is `weights.resource_cost` for a limited option. Each option pays its own `use` and `cost`. Ties keep today's cheapest key (unlimited first, lower slot, stat-block order). A creature has one reaction, so the pick is the single best option, never a sum.
- E follows what the engine resolves. A reaction the engine would refuse is dropped from the pick before scoring, never taken. Taking one would not merely waste the reaction: `resolve_action` returns an error that `blame_reaction` tags and `spell_cast_countered` propagates, so the command fails. The build answers this with one legality predicate that the engine's resolution and the policy both call (adding it if the engine has none), so the policy has no rule of its own and the two cannot disagree.
- The reason line shows E as a term: `(expected 21.0 = 38.2 × 0.55 + effects 0.0 > reserve 9.5 + use 0.0 + cost 0.0)`.

**Why.** Since v6 such a reaction has p = 0, so batch never takes it and every batch number for a homebrew monster that has one is silently low. The cheapest-first pick also chose a cheaper non-counter reaction ahead of a Counterspell, scored it 0 and held, hiding the counter. One score fixes both: a pure counter has E = 0 and prices as before, a pure rider has p = 0, and the net pick lets a Counterspell win over a weaker rider. For the Mage, Archmage and Lich every offered spell-cast option is a Counterspell, and options with equal net fall to today's cheapest key, so the pick is today's. Equal S alone is not enough for a tie: two counters that differ in `use + cost` differ in net, and net decides. The cheapest key, which does not read `use`, only breaks exact ties, so with two limited counters from different pools the pick can differ from today's. No shipped fixture offers two spell-cast options, so no baseline cell depends on it.

**Known limits.** The engine resolves the reaction before the held cast commits, and the cast commits even if the reaction downed or incapacitated the caster. Under the rules a reaction comes after its trigger unless it says otherwise, so the cast landing is right; E counts nothing for stopping it, and only the order differs (a condition from the reaction applies before the cast resolves). The spell-cast trigger has no distance filter (ADR 0019 reads "within 60 feet" as any combatant), so a homebrew "within 5 feet" reaction now opens a window, and is valued, against any enemy caster. That is about the trigger, not the effect: whether the reaction's own effect (say a melee attack) is legal against a far caster is the engine's legality predicate above, and a reaction it refuses is never taken. Batch overstates such reactions until [Distance on spell-cast triggers] is decided.

**Rejected.** Keeping p = 0 with a report warning (every such reaction stays unmeasured, and the warning is dropped). Refusing such reactions at load (they are legal homebrew, such as a Mage-Slayer-style attack). A separate Opportunity-Attack-style rule for riders (two rules where one covers counters, riders and both). Valuing damage only (conditions and buffs would score 0). Keeping cheapest-first and skipping S = 0 options (a cheap rider worth less than the Counterspell would still win). Crediting E with V times the chance the caster drops, plus an engine change to cancel the cast (against the rules' after-trigger timing). A policy-side engagement check (the policy and the engine could disagree). Folding this into the v9 build (051's A/B yardstick would be muddied).

**Build.** One build ticket, Build spell-cast reaction effect pricing, blocked by Build shared-pool counter pricing, since both edit `decide_counter` and the policy version. Batch only: live mode never calls the policy (`ReactionDecider::Policy` is batch-only). Policy v10 and an engine bump. The build first confirms what the engine does with a melee reaction attack on a caster the reactor is not engaged with. If the engine refuses it, the shared legality predicate covers it and the option is dropped. If the engine resolves it without refusal, the build values it as resolved, adds no policy check, records the limit in ADR 0019 and surfaces an engine grilling ticket.

**Acceptance.** Baselines regenerated with no win change in any cell, since no fixture has such a reaction; only version fields move, and the Lich, Mage and Archmage cells are the control. Unit tests: a damage-only spell-cast reaction is taken when E beats the reserve and held when not; a cheaper non-counter reaction no longer hides a Counterspell; a Counterspell with a damage rider adds E; a reaction with E > 0 is still priced, and can be taken, against a cast worth 0, while a pure counter still holds there; equal-net counters keep today's pick by the cheapest key; a limited non-counter option pays `cost` and `use`; a `cast` reaction's bound effects score against the caster as the engine targets it; a self-targeted effect scores on the target the engine resolves it on; an option the legality predicate refuses is never taken and no batch fight errors on it.

**Records.** ADR 0019 gets an "as built" bullet that replaces "A reaction with no `counter_spell` effect has p = 0 and is not taken" and lists the two known limits. No new ADR and no new CONTEXT.md term.

**Surfaced.** Build spell-cast reaction effect pricing. Distance on spell-cast triggers.

Decision report: [../assets/052-spell-cast-reactions-that-counter-nothing-report.md](../assets/052-spell-cast-reactions-that-counter-nothing-report.md).
Council APPROVE in round 3 (claude 8, gemini 9, gpt 9).

Timing: wall 9m, active 7m, user 0s, wait 2m, blocked 0s | grill 2m, audit 4m (3 rounds), fix 1m | tools 67 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 156k | cost $2.84 opus-5-5 + $0.01 haiku-5-5 + $0.13 sonnet-5-5
