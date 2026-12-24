---
id: 176
title: Cost of waking a held opponent
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Should a plan that would damage a creature an ally holds asleep, such as an area that catches it, pay for the turn it gives back?

## Notes

- Source: [160 Value of conditions that end on damage or overlap](160-value-of-conditions-that-end-on-damage-or-overlap.md) (report: ../assets/160-value-of-conditions-that-end-on-damage-or-overlap-report.md). Its Resolution lists this as not valued.

## Resolution

Yes. A plan that damages an opponent pays a **wake cost**: the part of its next turn the plan gives back. It is a price, not a ban. Next `POLICY_VERSION`; nothing is built yet.

Resolved in auto mode: 13 questions in one round, decided by a sonnet grilling subagent. Report: [176 report](../assets/176-cost-of-waking-a-held-opponent-report.md).

**What is wrong today.** The planner credits Sleep with one turn when it lands, then lets an ally's Fireball count its full damage on the sleeper and pay nothing. A sleeper's threat reads 0, so it ranks last, and an area takes it whenever fewer able opponents stand than its target count. A strike takes it when no better-ranked opponent is in reach.

**Wake cost.** For one target of one plan:

`cost = max(0, F(before) - F(after)) * woken threat`

- `F` is the expected highest factor among the conditions the target carries. A group is the damage-ended conditions (`ends_on_damage`, or `until_save.on_damage` from the `DamageRepeatSaves` vintage) that share a source and `source_ability`; it takes its highest factor. Every condition damage cannot end is an entry of its own that stands with `p` = 1. Entries stand or fall independently: sort groups and those conditions together by factor, highest first, and sum `factor * p * (chance every higher one has ended)`. An entry with `p` = 1 leaves nothing for those below it. So a sleeper that is also Paralyzed (factor 1.0, the highest there is) costs nothing to wake, and one that is also Poisoned (0.25) costs at most 0.75 of its threat.
- Before the plan a group stands with its hold chance `h = exp(-N * (1 - q))`, by the walk `damage_events` already does. After it, with `h * keep`.
- `keep` is the chance the group survives the plan's own damage: the product over the plan's damage rolls on that target of `1 - p_land * (1 - q)`. `p_land` is the hit chance for an attack; 1 for a save that hurts on a success too, else the chance it fails; 1 for a bare `damage` effect, or the chance of the roll it sits under. A roll whose damage on the target averages 0 does not count. The exponential form is not used here: it would leave a Fireball's certain wake a 37% chance to fail.
- `q` for a stored condition is 0 for `ends_on_damage`, else the chance its repeat save fails at its stored DC (squared with `advantage`).
- The woken threat is the threat of a copy of the target without its damage-ended conditions, read as `revived_threat` reads a copy. The target's own threat reads 0.
- The hold's source does not matter: an ally's, the actor's own or anyone else's.

The cost is 0 for a target that is not Active, for one the plan's expected damage would drop (the kill test `strike_plan` uses), and inside a `threat` read.

**Only held opponents left.** If no opponent on the field can act, reachable or not, the plan's first target costs nothing and any other target pays. Otherwise a lone caster facing a lone sleeper with more threat than the caster has damage would never attack.

**Where it is charged.** Once per target per plan, off the plan's control, in `strike_plan` (the target and each fill target), `area_plan`, `zone_plan` and `zone_repick`. Not in `effect_value`, which `threat` and the roll counts read and which would charge a target once per effect.

- *Order.* For that plan, targets with a cost rank after targets with none; the present ranking decides inside each part. The first target is chosen before its exemption applies.
- *Strikes.* A target with a cost is skipped if its net worth is 0 or less, and so is a fill target. If none is left there is no plan, and the actor takes the fallback move.
- *Areas.* The one-target alternative (`spares_allies`) may also win when an opponent in the pick pays, comparing net values. An area may not leave a held creature out freely: the count model has no geometry to say it could.
- *Zones.* `zone_plan` charges each target once, for its first firing, not times the firings. `area_plan`'s pick must therefore hand it the cost apart from the control.

**Change to the hold chance.** A condition that leaves its target able to act (Charmed, from the Dominates) is focused when the actor has no other able opponent, not when the target is top-ranked. Allies now strike a dominated creature last. Both cases of the focused test become the same one.

**Known biases** (for ADR 0012).

- Not priced: Opportunity Attacks, the cast value a counterspell reads, delayed damage and later `repeat_damage`.
- A sleeping ally caught in an area gets no credit for waking.
- One turn is priced, however long the hold had left. A hold that ends before the target's next turn is still priced.
- The kill test compares averages, so a target just under the expected damage is treated as dropped.
- `N` still counts an ally's likely area save, though that ally may now spare the target, so the cost runs low.
- A condition the plan lands on the creature it wakes is still valued against the factor carried before the damage, so it is underrated.
- Rolls, and groups on one target, are treated as independent.

**Settings.** The next `POLICY_VERSION` after what is on the branch. No `RULES_EPOCH` bump and no rules vintage step: no engine rule moves, and only batch plays the planner's plans (`choose`, `choose_escape`, `fallback` and `zone_repick` are called from `batch/fight.rs` alone; a live monster's turns come from the DM, and its reactions from `live/prompt.rs`). The version stales every baseline row, so the regen **needs the user's say-so** and should share one run with any other policy or epoch bump in its batch.

**Records.** The build writes one ADR 0012 paragraph with the biases above, drops "an ally's area waking a held creature" from that ADR's hold-chance biases, updates its focused rule, and adds **Wake cost** to `CONTEXT.md`. No new ADR.

**Ticket to add** (the master numbers it).

1. **Build the wake cost**: task, AFK, blocked by nothing. The rules above, the version bump and the records. Tests:
   - An area over able opponents and a sleeper scores less than the same area with the sleeper's hold not ended by damage, by the woken threat; it goes to one target when that nets more.
   - A sleeper that is also Paralyzed, one the plan would drop, and a downed one cost nothing; one that is also Poisoned costs 0.75 of the turn when the wake is certain and no ally acts between.
   - A certain wake (half damage on a success) costs more than a save that does nothing on a success; `on_damage` with `advantage` costs less to hit than `normal`, and both less than `ends_on_damage`, at one factor and threat with no ally between.
   - A strike goes to a free able opponent before a higher-threat Dominated one, and skips a sleeper that nets 0 or less.
   - Magic Missile drops a sleeper from its fill targets when it nets 0 or less.
   - With only sleepers left, the first target is free and a second one pays; with an able opponent out of reach, the sleeper in reach pays.
   - A zone charges the wake once whatever its firings, and `zone_repick` uses the same net.
   - A Dominated target with another able opponent on the field is not focused.

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | grill 3m, audit 1m (3 rounds) | tools 37 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 155k | cost $1.97 opus-5-6 + $0.02 haiku-5-5 + $0.08 sonnet-5-5
