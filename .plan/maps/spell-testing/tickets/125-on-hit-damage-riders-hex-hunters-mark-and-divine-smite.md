---
id: 125
title: On-hit damage riders: Hex, Hunter's Mark and Divine Smite
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

The engine has no on-hit damage rider, so Hex, Hunter's Mark and Divine Smite stay out. What vocabulary should a rider use (the trigger, the extra damage, the marked target or the spent slot, the duration), and how should the batch policy cost it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [079 Build self and ally buffs and damage riders](079-build-self-and-ally-buffs-and-damage-riders.md) (report: ../assets/079-build-self-and-ally-buffs-and-damage-riders-report.md, Surfaced). Hex, Hunter's Mark and Divine Smite were left out of the nine spells because the vocabulary cannot express extra damage on a hit; a test pins each absence. Decide the vocabulary and the cost; a build ticket follows.

## Resolution

Auto mode, two grilling rounds (main thread asked, a `sonnet` grilling subagent answered). Engine notes: [hit path](../assets/125-research-engine-hit-path.md), [batch policy](../assets/125-research-batch-policy.md). SRD 5.2 text read from `data/srd/2024/5e-SRD-Spells.json`.

**Vocabulary: a damage rider is a timed modifier.**

- New `ModifierTarget::ExtraDamage { dice, type, from, attack }` with change `none`. It holds its damage the way `extra_action` holds `only`.
  - `from: source`: the modifier sits on the marked creature, and it fires when the modifier's `source` hits that creature. This is a **mark** (Hex, Hunter's Mark).
  - `from: bearer`: the modifier sits on the attacker, and it fires on each of the attacker's hits (Divine Favor, Conjure Minor Elementals). Ticket 114 adds its own `within: <Area>` gate. The rider build leaves `within` out.
  - Endings come from what already exists. Instances end when the source's concentration ends, when the bearer leaves the encounter, or when the encounter ends. A mark follows its creature, because the engine has no positions.
- It fires only on a hit with an attack roll. Saves and areas never trigger it. It fires on every hit; a once-per-turn key waits until some spell needs one. Its dice roll with the hit and double on a crit. Each type gets its own `adjust_damage` call. `Scaling::ExtraDice` with its `damage_type` reaches the rider's dice. A hit on a creature at 0 HP still carries the rider, because a dying creature takes the damage as death-save failures.
- When several riders apply to one hit, they roll in a fixed order: the attack's own damage, then marks, then `from: bearer` riders, then an own-hit spell. This keeps rolls and log lines stable on replay (ADR 0007).
- `AttackFilter` gains `weapon` and `melee_weapon`. A weapon attack is an attack roll that no spell makes, so an attack that resolves through `cast_spell` never counts. Unarmed strikes and monster natural attacks count. Hex and Hunter's Mark use `any`, so Fire Bolt and other spell attacks trigger them.
- Hex: a Bonus Action cast with concentration that puts a mark of 1d6 Necrotic on the target. It also gives the target Disadvantage on `ability_checks {strength}`. Strength is fixed because escape checks read it. The ability choice goes in an agent clause, and the entry notes record the bias. Hunter's Mark: the same shape with 1d6 Force; its Perception and Survival advantage is an agent clause. The longer durations from higher slots go in `upcast_clause` only.

**Divine Smite: an own-hit window.**

- A spell entry gains an optional `trigger: hit_with_attack_roll { attack: <AttackFilter> }`. It is allowed only with `casting_time: bonus_action`. An ability built from such an entry is usable only in that window, never as a free-standing Bonus Action.
- The **own-hit window** opens to the attacker after its hit stands, which means after the target's own `Hit` window (Shield) has resolved. It opens before damage is rolled, so the attacker knows whether the hit is a crit. It lists the attacker's triggered Bonus Action abilities that it can still pay for. The window does not open when the Bonus Action is spent, when no slot or use is left, or when the attack missed. It opens once per attack. Live mode holds the command with a pending prompt (ADRs 0004 and 0018). Batch decides inline.
- The cast's `Damage` effects count as part of the triggering hit's damage: they double on a crit. They roll last in that hit's fixed order, after the attack's own damage, the marks and the `from: bearer` riders. Its other effects resolve after that damage, against the hit target, and are skipped if the target is dead or gone.
- `Damage` gains `creature_type_gate`, a whole-word list as on `SavingThrow` (ticket 073). Divine Smite is 2d8 Radiant plus 1d8 Radiant gated to `["fiend", "undead"]`, and `extra_dice` 1d8 goes on the first entry.

**Batch cost (policy version bumps).**

- Mark cast (Hex, Hunter's Mark): the value is the rider average, weighted for crits and taken after the target's resistance, times the caster's expected hits per round on that target from its best Action plan. That is multiplied by min(horizon, the rounds the target is expected to survive) and by the concentration keep. The target is the creature the caster's Action plan attacks. A Bonus plan that casts a mark is taken before the Action, so that turn's hits count. This exception is only for riders; every other turn keeps the order Action, Bonus, Extra. The slot cost is the existing `resource_cost` weight.
- Concentration recast: the planner may break its own concentration when every instance that concentration holds sits on a creature at 0 HP or gone from the encounter. The check reads the creature's HP and presence, not whether the modifier still exists. This is a general rule for every concentration spell. A live mark on a living target still refuses the recast.
- Divine Smite in the window: the planner smites at the ability's declared slot level whenever the value beats the resource cost. The value is the smite average, doubled on a crit, with the gated dice counted only against a Fiend or Undead, and taken after resistance. It is capped at the HP the target has left after the expected weapon damage. Slots cost nothing by default, so the planner smites on most hits while the Bonus Action is unspent, the same way ADR 0012 spends every other spell.
- Moving a mark after its bearer drops is a later build that reuses 094's repeat grant. Until it lands, Hex and Hunter's Mark run on the recast rule above and read low. This is recorded as a known bias.
- Spell lift: Divine Smite stays on the caster role (ADR 0020) and smites off its dagger, so its lift reads low. This is a known bias and stays unfixed.

**Builds.** B1 "Build on-hit damage riders": `extra_damage`, the two new filters, the crit, resistance and upcast rules, the Hex and Hunter's Mark entries, mark-before-Action, the recast rule, ADR 0029 "On-hit damage riders", the CONTEXT terms "damage rider" and "mark", a policy bump, and a regen. Hex and Hunter's Mark are its proof, with no smite needed. Tests: Fire Bolt and a melee spell attack never match `weapon`; a dagger, an unarmed strike and a natural attack match `melee_weapon`; a thrown weapon at range matches `weapon` only. B2 "Build the own-hit window and Divine Smite": the `trigger`, the window, the live prompt, the smite policy, Damage `creature_type_gate`, the entry, an ADR 0029 amendment, and a regen. It is blocked by B1. B3 "Move a Hex or Hunter's Mark mark" is blocked by B1 and 094. Ticket 114 moves its block from 079 to B1. A grilling ticket covers the other SRD on-hit spells (Divine Favor, Searing Smite, Shining Smite, Ensnaring Strike) and is blocked by B2. Searing Smite is not a pure rider, because it adds a repeat save.

Rejected: a separate Mark effect variant (two readers); reusing `damage_rolls` (it carries no damage type, and nothing reads it); a smite declared on the attack command, or a 2014-style "your next hit" buff (both lose sight of the crit and stray from the 2024 text); free mark moves at a kill (they skip the Bonus Action); smiting only on crits, or pricing each slot (no other spell gets that).

Timing: wall 9m, active 8m, user 0s, wait 45s, blocked 0s | grill 6m, audit 2m (1 round) | tools 117 (58 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 145k | cost $2.91 opus-5-5 + $0.06 haiku-5-5 + $0.13 sonnet-5-5
