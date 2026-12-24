---
id: 160
title: Value of conditions that end on damage or overlap
type: grilling
mode: HITL
status: closed
blocked_by: [158]
claimed: false
---

## Question

Should an `ends_on_damage` condition be discounted everywhere (Sleep, Hideous Laughter), and should Poisoned plus Frightened count once? Should a condition whose `until_save` has `on_damage` (ticket 122), which rolls extra repeat saves as the target takes damage, be discounted by the same rule? It replaces 158's helper, moves existing rows, and needs a policy bump and a wide regen.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [117 Eyebite retarget each turn](117-eyebite-retarget-each-turn.md) (scope under "Tickets to add").

## Resolution

Yes to all three. One rule, the **hold chance**, discounts both `ends_on_damage` and `until_save.on_damage` in every plan, and conditions landed by one roll are worth the highest one, not their sum. Policy v19; nothing is built yet.

Resolved in auto mode: 12 questions in one round, decided by a sonnet grilling subagent. Report: [160 report](../assets/160-value-of-conditions-that-end-on-damage-or-overlap-report.md).

**What is wrong today.** The planner values a condition as a factor (1.0, 0.5 or 0.25) times the target's threat: the share of its next turn the condition takes. It then adds up every condition in a list. So Sleep (Incapacitated and Unconscious) scores 2.0 turns, Hypnotic Pattern (Charmed and Incapacitated) 1.5 and Hideous Laughter (Prone and Incapacitated) 1.25, though a creature has one next turn to lose. That is a larger fault than Poisoned plus Frightened (0.5), which no shipped entry lands together. And outside a choice variant, no plan counts that the party's next hit wakes a lone sleeper.

**Hold chance.** The chance a condition still stands when the target's next turn starts:

`hold = exp(-N * (1 - q))`

- `q` is the chance the condition survives one damage event: 0 for `ends_on_damage`; for `on_damage`, the chance the repeat save fails against its DC (squared with `advantage`).
- `N` is the expected number of damage events on the target, from the actor's side, before that turn.
- Every other condition has a hold chance of 1. A turn-end repeat save gets no discount: it rolls after the one turn the factor counts.
- `q^N`, the form `concentration_keep` uses, was rejected. With `q` = 0 it gives 0 for any N above 0, even a single swing that hits 65% of the time.

**Counting N.** Walk the initiative order from the actor to the target's next turn. Each able creature of the actor's side on the way, the actor excluded, adds the events of its likely action: the ready action with the most expected damage, the one `threat` already picks. If nobody stands between them, N is 0 and the condition keeps its full value.

- *Focused target*: attack hits (expected damage over damage per hit, as `concentration_keep` counts them), plus 1 if the action has a damaging save.
- *Any other target*: 1 if the likely action is an area save, otherwise 0.
- A target is focused in two cases. The condition stops it acting and the actor has no other able opponent. Or the condition leaves it able to act (Charmed) and it is the actor's top-ranked opponent now. This follows the ranking: a creature that cannot act has threat 0, so attacks go to anyone else first.

Do not copy `concentration_keep`'s choice of action. It takes the action with the most damage *on that creature*, which would count area spells an ally would not cast.

**Overlap.** Conditions landed by one roll (one `on_failure`, `on_hit`, Hit Point band or option list) are worth the highest `factor * hold` among them, times threat. So Poisoned plus Frightened counts once, at 0.25.

**What the target already carries.** A condition is worth its `factor * hold` less the highest factor of any condition already on the target, from any source, floored at 0. This replaces the check for the same condition only: Frightened on a Poisoned creature is worth 0. A carried condition counts at its full factor, with no hold chance.

The hold chance applies only at threat nesting 0. `threat` counts no control, and the walk reads `threat`. The rules replace `wakes_at_once` and the `choice_variant` flag that feeds it.

**Known biases** (for ADR 0012).

- The hold chance runs high for few, likely hits: one ally with a single 65% attack gives 0.52 for `ends_on_damage`, where the exact chance is 0.35.
- An area that catches every able opponent still sees "another able opponent" for each target. If all of them fail, the party wakes one, so the cast is overrated by at most one target's value times the chance they all fail.
- Conditions from separate rolls (two hits of a Multiattack, two saves) are still summed.
- Distinct drawbacks count once, so Restrained plus Poisoned is slightly underrated.
- N leaves out the actor's own later Bonus Action, reactions, legendary actions, zones and `repeat_damage`. It reads hit chances against the target as it is now, without the Advantage a sleeper gives.
- Not valued: Advantage and critical hits against a sleeper, and an ally's area waking a held creature.
- A timed modifier with either trigger gets no discount. The only shipped one is Hypnotic Pattern's Speed 0, which the planner does not value.

**Settings.** `POLICY_VERSION` goes to 19. No `RULES_EPOCH` bump and no rules vintage step, because no engine rule moves and live mode does not call the planner. Nearly every row's fights can move (the standard casters carry Sleep from level 1), so a feature epoch would not do.

**Records.** The build writes an ADR 0012 paragraph with the biases above and adds **Hold chance** to `CONTEXT.md`. No new ADR.

**Tickets to add** (the master numbers them).

1. **Build the hold chance and condition overlap**: task, AFK, blocked by [172](172-build-damage-triggered-repeat-saves.md) for the `on_damage` key. The three rules above, policy v19, and the records.
   - `save_count_value` subtracts and adds the group's conditions on their own. With a highest-one rule that no longer balances, so it must value the whole list in each state (held, ended, converted).
   - Tests: Sleep on a lone target with allies next is worth little, and its full single turn with no ally between; with another able opponent only an ally's area action discounts it; Sleep, Hypnotic Pattern and Hideous Laughter each count one turn; Poisoned plus Frightened counts 0.25, and Frightened on a Poisoned creature 0; `on_damage` with `advantage` holds less than `normal`, and both more than `ends_on_damage`; a Charmed top-ranked target is focused; a choice variant and a plain plan give one condition the same value; the `save_count` balance.
   - Regen: v19 stales every row, so it **needs the user's say-so** and should run once, shared with [173](173-switch-the-dominate-spells-to-damage-triggered-saves.md) and any build [174](174-one-damage-event-per-source.md) adds.
   - [159](159-build-eyebite-entry.md) is not blocked by this. Its marginal value, limited to one casting, is a narrower form of the carried rule, so whichever lands second keeps the general one.
2. **Cost of waking a held opponent**: grilling, not blocked. Should a plan that would damage a creature an ally holds asleep, such as an area that catches it, pay for the turn it gives back?

Timing: wall 4m, active 4m, user 0s, wait 0s, blocked 0s | grill 3m, audit 56s (2 rounds) | tools 40 (5 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 164k | cost $1.99 opus-5-6 + $0.01 haiku-5-5 + $0.13 sonnet-5-5
