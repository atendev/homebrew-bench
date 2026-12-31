---
id: 278
title: What is a long charm that damage can't end worth?
type: grilling
mode: HITL
blocked_by: [277]
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-31T11:36:12Z
---

## Question

[274](274-what-is-charmed-worth-to-the-batch-planner.md) keeps 0.5 of the target's threat for a charm that damage can't end. Is that right when it lasts the whole fight?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [274](274-what-is-charmed-worth-to-the-batch-planner.md) (report: ../assets/274-what-is-charmed-worth-to-the-batch-planner-report.md). Low priority: only homebrew spells have this shape.

## Answer

**The price is right, but the planner counts too few rounds.** A long charm keeps 0.5 of the target's threat per round while someone else stands, and 1.0 when only its charmers are left. What changes is the count: a condition that nothing in the fight is set to end counts up to 4 rounds, not 2, cut to the rounds the fight has left. This holds for every such condition, not only Charmed. Nothing is built here. Resolved in auto mode: an opus grilling subagent decided 9 questions in one round. [Report](../assets/278-what-is-a-long-charm-damage-cannot-end-worth-report.md), [probe tables](../assets/278-probe-results.md), [script](../assets/278-probe.py), [patch](../assets/278-probe.patch).

**Why.** Counting more rounds at the old price closes the gap as well as doubling the price does. Win lift in points of a one-hour charm that damage can't end, 200 fights per panel member, 95% intervals of 3 points or less either way:

| Party level | 1 | 3 | 5 | 7 | 9 | 11 | 13 | 15 | 17 |
|---|---|---|---|---|---|---|---|---|---|
| Today: 0.5, 2 rounds | +13.7 | +11.0 | +7.4 | +0.8 | +2.2 | +2.7 | +2.4 | +0.3 | -0.1 |
| 1.0, 2 rounds | +12.3 | +12.4 | +4.8 | +5.7 | +13.5 | +8.8 | +9.4 | +10.4 | +7.3 |
| **0.5, 4 rounds** | +13.1 | +12.3 | +4.6 | +5.7 | +13.5 | +8.5 | +8.0 | +9.9 | +5.7 |
| 0.5, all rounds left | +12.9 | +10.7 | +4.2 | +7.3 | +13.4 | +11.4 | +7.9 | +9.6 | +5.6 |

Other one-hour conditions had the same fault. Today, then with 4 rounds:

| Party level | 1 | 3 | 5 | 7 | 9 | 11 | 13 | 15 | 17 |
|---|---|---|---|---|---|---|---|---|---|
| Frightened today | +3.9 | +3.5 | +0.9 | +0.3 | 0.0 | never cast | 0.0 | 0.0 | never cast |
| Frightened, 4 rounds | +4.1 | +7.8 | +8.2 | +0.3 | +1.2 | +0.5 | +1.8 | +0.2 | -0.1 |
| Restrained today | +15.5 | +19.8 | +17.0 | +4.3 | +6.7 | +2.2 | +4.0 | +9.1 | -1.6 |
| Restrained, 4 rounds | +15.0 | +25.8 | +17.7 | +7.9 | +12.9 | +8.2 | +9.8 | +17.1 | +1.6 |
| Stunned today | +22.7 | +23.4 | +25.0 | +13.7 | +17.8 | +16.4 | +16.6 | +19.5 | +17.8 |
| Stunned, 4 rounds | +22.4 | +28.7 | +25.3 | +16.1 | +18.7 | +21.6 | +19.1 | +21.6 | +23.2 |

Poisoned, Blinded and Paralyzed gain the same way. No row of the six falls below its old interval. Divine Word, the only shipped spell with this shape, gives the same row before and after at party level 13, the one level probed.

### The rule (decided in auto mode)

1. **Rounds.** A lasting condition counts `min(4, rounds_left)` rounds, never less than its first. `rounds: n` counts `min(n, 4, rounds_left)`. The 4 is a fitted cap with its own constant. `BUFF_HORIZON` stays 2.
2. **Lasting** means a duration of 3 rounds or more, minutes, hours, days or permanent, that the fight has no set way to end. Left out, and still 2 rounds:
   - held by concentration, through its duration or the spell's `concentration` flag
   - `until_save`
   - `ends_on_damage`
   - a condition with an `escape`, and every condition a grapple lands, its `also` list included
3. **Weights.** Rounds 3 and 4 weigh the same as round 2 does for such a condition, which is 1. The share a carried condition takes still comes off each round.
4. **Alone.** A long charm on a creature with only its charmers left is worth 1.0 over the same 4 rounds. A charm that damage ends keeps 274's rule.
5. **Advantage damage** of Restrained and Blinded keeps its 2 rounds, as probed.
6. **One-round reads** stay at one round: a nested `threat` read, a read of a foe's damage, an escape, a zone firing, a repeat and the wake cost.
7. **A `save_count`** keeps its two-round walk, for the conditions it holds and those it turns into. No probe covered more.

### Records (decided in auto mode)

- A new feature, `lasting conditions`, at epoch 1 (ADR 0036). No `POLICY_VERSION` or `RULES_EPOCH` bump and no vintage step, since only batch calls the planner. The constant stays out of `PolicyConstants`, whose hash is in every fingerprint.
- ADR 0012: amend the condition horizon paragraph and replace the long charm's sentence under "Known biases of the charm price". No `CONTEXT.md` term.

### Known biases, for ADR 0012

- At party level 5 the long charm reads 2.8 points lower than today (+4.6 against +7.4; the intervals overlap), and casualties rise from +3.0 to +8.9, which do not. Price 1.0 costs more there (+10.2). The build must report this level. The control share is not cut to the rounds the target itself will live, which may be why. Not tested.
- A short condition already on the target comes off all 4 rounds of a long one.
- Charm and Blinded, Frightened, Paralyzed, Poisoned, Restrained and Stunned were probed. Other conditions follow the rule unprobed.

### Excluded

- 1.0 while others stand: it gives the same lift as 4 rounds, but says one round of the ban takes the whole threat, which 274 rejected.
- 3 rounds: about half the gain at level 7 and under a third at level 17. All rounds left: no steady gain over 4, and more casualties at levels 11 and 13 (+4.7 and +4.0 against +2.7 and +1.0).
- More rounds for a charm held by concentration: no clear gain at any level, and level 5 falls from +6.3 to +0.6.
- Charmed only: the other conditions had the same fault, and one rule is simpler.
- Leaving it as a known bias: rating homebrew is what the tool is for.
- Ticket 220's question, whether buffs, zones and summons should look further ahead, stays open.

### Ticket to add

The master numbers it; this session leaves `map.md` alone.

1. **Count up to 4 rounds for a lasting condition**: task, AFK, regen, blocked by nothing, low priority. It runs alone like any regen ticket. Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`. Everything above. One predicate decides what is lasting. The feature detector may cover more than the planner, never less. Tests:
   - `rounds` of 2, 3 and 100, hours and permanent; a fight with fewer than 4 rounds left
   - each exclusion in point 2, with a grapple's `also` and a concentration spell whose condition is written in hours
   - alone and not alone; a charm that damage ends scores as before
   - the Advantage damage, a `save_count` and each one-round read unchanged
   - a carried condition comes off every round
   - a row with no lasting condition keeps its fingerprint

   Expect rows whose inputs include Divine Word to go stale. No structured monster data showed the shape, but what the importer builds from SRD text was not checked, so `bench baseline status` settles that. Regenerate only the rows it names with `scripts/regen.sh`, then run `bench baseline verify --sample 40 --threads 4`. If a row without the feature moves, stop: a full regen needs the user's say-so. Report the one-hour charm's lift before and after, and every Divine Word row that moves.
