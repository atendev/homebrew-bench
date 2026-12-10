---
id: 071
title: Engagement on a reaction melee attack
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

A spell-cast reaction that makes a melee attack resolves even when the reactor is not engaged with the caster, because `resolve_effect` has no reach or engagement check. [Build spell-cast reaction effect pricing](067-build-spell-cast-reaction-effect-pricing.md) values such an option as resolved and records the limit in ADR 0019. Should the engine refuse a reaction melee attack on a caster the reactor is not engaged with, as ADR 0017 reads position-worded rules, and if so what does the policy do with the refused option?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Read the Resolution of 067 ("Melee reaction on an unengaged caster") and the ADR 0019 as-built bullet, then ADR 0017.
- A refusal would change batch results, so a build ticket that follows is a regen ticket: do not batch it with other regen tickets.

## Resolution

Yes. A spell-cast reaction whose melee attack can't reach the caster isn't listed in the window. The check sits beside the `within_feet` filter in `spell_cast_windows`, so the policy never sees the option and doesn't change. Resolved in auto mode, with a grilling subagent answering in two rounds. Decision report: [../assets/071-engagement-on-a-reaction-melee-attack-report.md](../assets/071-engagement-on-a-reaction-melee-attack-report.md).

- **Refuse.** Under ADR 0017, a melee attack on the caster needs the reactor and the caster engaged, meaning either one holds the other in its engagement list. A reaction can't move the reactor, except through `move_then_attack`, so the reactor can't close the distance itself. Opportunity Attacks already follow this rule (ADR 0015). No ADR names reaction melee attacks yet. The reading comes from ADR 0017's thrown-weapon line, which makes a melee attack one made against an engaged target, and ADR 0015's line that reach is the engagement edge.
- **Where and when.** `spell_cast_windows` drops the option while it lists windows. It reads engagement once, when the cast is held, the same way it reads `within_feet`, and before it checks whether the reactor has a ready option. A reactor with no option left gets no window. In live mode, an answer that names an unlisted option is already refused as Invalid (`spell_cast_countered`, `bench-core/src/engine.rs:1138`), so the engine never offers an option it would refuse. `reaction_refusal` gets no new check.
- **What counts.** An `attack` effect with no range (`range.is_none()`, the melee reading `is_melee_attack` and `AttackFilter::Melee` already use), either among the reaction's top-level effects or among the top-level effects of the spell bound by a `cast` effect (a melee spell attack, read through `bound_cast_effects`). Thrown attacks (reach and range) are never dropped, because unengaged they read as ranged (`Attack::is_ranged`). `move_then_attack` is never dropped, because it engages first and `reaction_refusal` already checks its movement. Riders nested under `on_hit` or `on_failure` are not read.
- **Reach.** Reach is abstract. Every melee attack needs engagement, whatever its reach (ADR 0015: "reach 10 adds no extra edge"). ADR 0017's rule that a distance past 5 feet means anywhere applies to trigger distances, not to reach. A reach-10 reaction attack on an unengaged caster is dropped.
- **Mixed options.** A reaction that pairs a melee attack with other effects, such as `counter_spell` or a save, is dropped whole when the reactor is unengaged. This keeps one rule and needs no partial-resolution path.
- **Policy.** The option never reaches a window, so policy v10 never scores it and the policy version stays. When the build lands, ADR 0019's known limit "a melee `attack` effect on a reaction resolves against the caster with no engagement or reach check" is lifted.
- **Versions.** The engine version moves. The policy version and the fixture-set and party fingerprints stay. No shipped fixture has a spell-cast reaction with a melee attack (the only spell-cast reactions in `data/` are the `protective-magic-counterspell` entries in the Mage, Archmage and Lich fixtures, each a single `cast` of Counterspell), so a regeneration should change only `engine_version` in the baselines.
- **Known limits**, recorded in ADR 0019 at build:
  - The batch planner doesn't value standing engaged with an enemy caster so that a melee reaction can fire, as with 068.
  - A mixed option is dropped whole.
  - Riders nested under `on_hit` or `on_failure` are not read.
  - Engagement is read once, when the windows are listed. A change made while the cast is held, such as an earlier reactor's forced move on the caster, doesn't drop a later reactor's melee option (as with `within_feet`, ADR 0019).
  - Turn melee attacks stay unchecked. On its own turn an actor can move, and live mode trusts the DM's move commands.
  - Reach past 5 feet reads as engaged only.
- **Delivery.** One AFK build ticket, Build engagement on a reaction melee attack, blocked by nothing. It is a **baseline regen ticket**, so don't batch it with other regen tickets.
  - Scope: the filter in `spell_cast_windows` and an engine version bump.
  - Records: an ADR 0019 as-built bullet that replaces the known limit and lists the limits above, the ADR 0017 Consequences line on what reads engagement, the CONTEXT.md Reaction trigger entry, and a live-mode docs line on why a melee reaction prompt didn't appear.
  - Tests: engaged lists the option; unengaged drops it; a reach-10 attack unengaged is dropped; a thrown attack is kept; `move_then_attack` is kept; a bound melee spell attack is dropped; a mixed counter-plus-melee option is dropped; no window opens when nothing is left; a reaction with no melee attack is unchanged.
  - The baseline regeneration should change only `engine_version`.

Council APPROVE in round 2 (claude 8, gemini 8, gpt 10). Branch `t3/reaction-melee-attack-engagement`.

Timing: wall 7m, active 6m, user 0s, wait 1m, blocked 0s | grill 2m, audit 4m (2 rounds) | tools 77 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 146k | cost $2.77 opus-5-5 + $0.12 sonnet-5-5 + $0.01 haiku-5-5
