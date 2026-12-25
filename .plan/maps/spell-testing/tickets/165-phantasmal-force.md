---
id: 165
title: Phantasmal Force
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

How should the vocabulary express damage each turn from an illusion that an Intelligence (Investigation) check against the spell save DC ends? It needs recurring damage tied to an escapable effect.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [119 Maze Study-action Intelligence escape](119-maze-study-action-intelligence-escape.md) (scope under "Tickets to add").

## Resolution

Model it in full. The damage rides on a new timed-modifier target, `source_turn_start`, that acts on the bearer at the start of each of its source's turns. The modifier may carry the same `escape: {check, dc}` a condition does, with 119's `intelligence_investigation` check. A successful check ends the ability's whole hold on that creature, and the spell with it.

Resolved in auto mode: 19 questions over two rounds, decided by a sonnet grilling subagent. Report: [165 report](../assets/165-phantasmal-force-report.md).

**Why it is worth it.** The repeating damage is the whole spell, so an agent clause would leave nothing to test, and homebrew uses the shape often. Over the 341 monster fixtures the Intelligence save fails 65% of the time at DC 13, and the check succeeds 34% of the time (24% at DC 15, 15% at DC 17), both as plain means over all fixtures; among creatures that fail the save the check rate is lower. Only one fixture has an Investigation entry; the rest use the raw Intelligence modifier.

**The recurring part.** `source_turn_start` (change `none`) is a unit target beside `turn_start` and shares its `on_turn_start` list, allowed effects and loader rules: refused without the list, in a condition's `while`, in a `roll_modifier`, and inside another `on_turn_start`. `bearer: self` is refused with it. What was rejected:

- `turn_start`: it fires on the bearer's turn, so the damage lands before the target's first chance to Study.
- A zone: its roster comes from an area and not from a failed save, and it has no escape.
- `repeat_damage`: it needs a free repeat save at the bearer's turn end.
- A key on the saving throw or a new effect variant: both repeat what the turn-start modifier has.

**Firing.** At the source's turn start, after `rounds: N` durations tick, in the hook that fires turn-start modifiers. Order: the source's own `turn_start` modifiers, then the `source_turn_start` modifiers it made in the bearers' initiative order, then zones. They are collected first and each is rechecked before it fires. Nothing fires unless source and bearer are both Active, as with a zone's caster-turn moments. The firing keeps `by_spell` and `source_spell`, so the damage tallies to the spell. The scan is by source over every bearer; today's `fire` (`bench-core/src/engine/turn_start.rs`) scans one bearer.

**Cast turn.** The text says "on each of your turns", and this ticket reads the cast turn as one of them, a reading the first agent clause records. The save deals 2d8 itself, with `no_damage_on_success`, and the modifier deals the later turns. The target can Study before the second firing.

**Escape on a modifier.** `TimedModifier` gains `escape`, legal only on `turn_start` and `source_turn_start`, and it needs `source_ability`. `dc: spell` follows the condition rule: a direct element of a save's `on_failure`, bound to that save's DC (`bind_escape_dc` needs a modifier arm), refused elsewhere. The loader refuses a second `escape` of any kind in one `on_failure`. The attempt spends the action, as today.

**Success.** Every timed modifier and condition on the bearer with the same source and `source_ability` ends, so a homebrew "damage each turn and Disadvantage until the check" needs one escape. If something that ended was held by concentration and the source then holds nothing else by it, its concentration ends, which is 119's rule. The build writes that helper over `holds_by_concentration` (`bench-core/src/engine/concentration.rs:38`), which must also count summons. A condition's own `escape` keeps ending that one condition only. Conditions already record `source_ability` from the `RepeatSaves` vintage on (`bench-core/src/engine/resolve.rs:139`), so recording does not change. Known limits: nothing marks one cast from another, so two standing uses of one non-concentration ability from the same source end together; and an ability with an escape but no recurring effect stays out.

**Target in batch.** `choose_escape` also covers a modifier's escape. Its value is the check chance times the turn-start valuation of the list on the bearer, for the firings due in the next two rounds (cut by the existing `rounds_left` clamp), after resistances, firing `i` weighted by `keep^i` with `keep` the source's concentration chance (1 without concentration), the sum capped at its current Hit Points, and weighed by `buff_score` as survival, so it is in the same units as a plan score. The creature tries only when that beats its best plan, because the try forfeits the plan. Known biases, for the ADR: a target with a useful attack almost never tries, and sibling effects are not counted.

**Caster in batch.** The landing damage is priced as today. The modifier goes through `turn_start_value`, but on ADR 0028's count: the cast turn is turn 1, firings start on turn 2, and turn `t` weighs `keep^(t-1)` within the two-round horizon. So one firing counts, and long fights undervalue the spell. There is no escape discount, for 121's reason: a target with a usable plan rarely tries, and one that tries loses its action. The later damage never counts toward this turn's kill bonus (204).

**Live.** `bench escape <actor>` with no name tries conditions first, as today, then the first escapable modifier. `--ability <id>` names a modifier's escape by `source_ability`, and an id with no escapable modifier on the actor is an error. It logs the check, its DC and what ended.

**Entry.** `phantasmal-force`, level 2, `casting_time: action`, `concentration: true`, `target_count: 1`, no upcast row. One Intelligence save, 2d8 psychic (magical), `no_damage_on_success`, and in `on_failure` one modifier:

```json
{"timed_modifier": {
  "target": "source_turn_start", "change": "none", "duration": "concentration",
  "source_ability": "phantasmal-force",
  "on_turn_start": [{"damage": {"dice": "2d8", "type": "psychic", "magical": true}}],
  "escape": {"check": "intelligence_investigation", "dc": "spell"}
}}
```

Two agent clauses. First, the engine assumes a dangerous phantasm that has the target in its area or within 5 feet on every caster turn, the cast turn included, which leans in the spell's favour. Second, the target treats the phantasm as real, and what else it does about it is the agent's call.

**Records.** No new ADR. The first build adds bullets to ADR 0005 (target, escape, success rule) and ADR 0012 (both valuations and biases), and widens **Turn-start modifier** and **Escape** in `CONTEXT.md`. Nothing is built yet, so neither changes now.

**Note for 163 and 167.** Both share `EscapeCheck`, `choose_escape` and the concentration helper with the first build. Whichever lands first adds the shared pieces and the others reuse them. Never run two of the three side by side.

**Note for 136.** Ensnaring Strike has a real Restrained condition, and a creature immune to it should take no damage. This ticket does not settle that shape.

**Tickets to add** (the master numbers them).

1. **Build source-turn-start modifiers and modifier escapes**: task, AFK, not blocked, no regen. Everything above except the entry, with schema, the refusals, the `row_fingerprint` feature read if turn-start modifiers have one, and the intake text of the homebrew-bench skill. No shipped entry uses the keys, so `RULES_EPOCH`, `POLICY_VERSION` and the rules vintage stay (169's precedent); check with `bench baseline status` and `bench baseline verify --sample N`, and stop if a row moved. Tests:
   - the target can Study before the second firing;
   - nothing fires with the source or bearer not Active, or after concentration breaks;
   - a success ends the siblings, and ends concentration only when nothing else is held;
   - a target with a good attack in reach does not try, and one with nothing useful does;
   - each firing credits the spell, and its value never passes the bearer's Hit Points;
   - an unknown `--ability` is an error;
   - an effect with another `source_ability` survives the escape;
   - a source felled by its own turn-start damage fires nothing;
   - each load refusal above, and `dc: spell` bound on a modifier;
   - no existing row or saved encounter changes.
2. **Build the Phantasmal Force entry**: task, AFK, regen of its own rows only, blocked by 1. The entry above and its lift rows.

Timing: wall 8m, active 7m, user 0s, wait 1m, blocked 0s | grill 3m, audit 4m (2 rounds) | tools 60 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 196k | cost $2.64 opus-5-6 + $0.01 haiku-5-5 + $0.20 sonnet-5-5
