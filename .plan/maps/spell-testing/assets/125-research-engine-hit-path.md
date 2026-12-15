# 125 research: engine hit path and on-hit rider vocabulary

Read-only. Paths relative to repo root. Line numbers as of this worktree.

## 1. Attack resolution (hit, crit, damage)
- Single shared hit path: `resolve_effect` (bench-core/src/engine.rs:699) handles `Effect::Attack`. Stat-block attacks and spell attacks both reach it: spells go `cast_spell` (engine.rs:1148) -> `bind_effect` (engine.rs:1924, adds caster attack bonus, scales cantrip dice) -> `resolve_effect`.
- Roll and hit: d20 with advantage/disadvantage (~engine.rs:722-735), total = natural + `attack.modifier` + `attack_modifier` + `bonus_dice`. Hit = natural 20 or (natural != 1 and total >= AC) (~engine.rs:742).
- Crit: `critical = natural_20 || automatic_critical` (engine.rs:737-738; automatic_critical at engine.rs:3538 for paralyzed/unconscious etc. within 5 ft).
- Damage loop (engine.rs:789-795): per `Damage` entry, `roll_dice + die.modifier`; if critical, one extra `roll_dice` of the same dice (only dice doubled, flat modifier not). Each entry goes through `adjust_damage` separately, then `apply_damage(..., critical)` (engine.rs:3203).
- on_hit effects resolve after damage (engine.rs:796-798).

## 2. Effect vocabulary
- `Effect` enum (bench-core/src/effect.rs:855-888): Attack, SavingThrow, Damage, Condition, TimedModifier, RollModifier, ForcedMove, Heal, TempHp, Teleport, MoveThenAttack, Multiattack, UseAction, Cast, Area, Zone, BreakConcentration, NoProvoke, SeeInvisible, Disengage, CounterSpell, Summon.
- `ModifierTarget` (effect.rs:481-501): Speed, ArmorClass, AttackRolls, SavingThrows{ability}, AbilityChecks{ability}, DamageRolls, Reactions, ExtraAction{only}, SeeInvisible, AttacksAgainst.
- `DamageRolls` is defined at effect.rs:487 and read nowhere in bench-core/src (grep hits only the definition and tests). Confirmed gap.
- `ModifierChange` (effect.rs:525-539): Add, Set, Halve, Double, Advantage, Disadvantage, None, AddDice(NdM), SubtractDice(NdM). Dice variants validated by `check_die_target` (effect.rs:592) to `AttackRolls` and `SavingThrows` only.
- Existing dice modifiers add to attack rolls and saves only: `bonus_dice` (engine.rs:3741), called from attack path and `save_dice` (engine.rs:3758). No modifier adds dice to damage. A damage-dice rider needs a new path (or a new Damage entry / on_hit Damage effect rather than a modifier).

## 3. Upcast dice and timed instance storage
- Upcast: `Scaling::ExtraDice { dice, damage_type }` (bench-core/src/spell.rs:29-33), per-slot in the spell's scaling; check that the matching damage entry or first entry has the same die size (spell.rs:628-640). Gap: I did not locate the apply site that adds the dice at cast time (likely in cast_card.rs / bind path). Open.
- Timed instances: `ActiveModifier` (bench-core/src/encounter.rs:80): target, change, remaining: Duration, source (caster combatant id), bearer, source_ability, ends_on_damage, on_end. `ActiveEffect` (encounter.rs:377): id, source_ability, source_combatant, remaining. `ConditionInstance` (encounter.rs:52): condition, duration, source, ends_on_damage, applied round. `ZoneInstance` (encounter.rs:386) for areas. `Duration` enum at effect.rs:368.

## 4. A creature "marked" by a source
- No marked concept or Marked condition found. Closest existing pattern: `Damage.if_target: Option<Condition>` + `if_target_from_actor` (effect.rs:306-323); `damage_applies` (engine.rs:3395-3401) checks `c.source == actor_id`. So a Hex-style mark can ride a Condition with `source` set to the caster, and damage reads it the same way.
- `attacks_against` (effect.rs:497-500): `disposition_with` (engine.rs:3444-3478) reads `modifier_dispositions(state, target, AttacksAgainst)` on the attacked creature. It does not check the attacker's identity; it applies to every attacker. Only the defender's modifiers are read.
- Concentration ties via `ActiveModifier.source` (encounter.rs:80-95).

## 5. Bonus action, reaction windows, slots
- Casting time `BonusAction` maps to `bonus_actions` (bench-core/src/spell.rs:87-97). Action section lookup: engine.rs:358; economy `bonus_action_used` (encounter.rs:219), checked/spent at engine.rs:381 and 426. Not verified that a bonus-action cast entry takes the cast_spell path end to end. Open.
- Reaction windows: `WindowTrigger` (bench-core/src/reaction.rs:17): Opportunity, Hit{attacker_id,total,ac,critical}, SpellCast{...}. Hit window opened at engine.rs:755 with `hit_window` (engine.rs:2288). `hit_window` returns None when the attacker is the reactor (engine.rs:2290-2292), so there is no "after your own hit" window. SpellCast window at `spell_cast_windows` (engine.rs:1412).
- Slots: `spend_slot` (engine.rs:1614-1625) checks `block.spell_slots` max vs `actor.resources["{id}:slot:{level}"]`. Only if block.spell_slots is Some (no check for monsters that lack it). Spend site not re-read here.

## 6. Resistance
- `adjust_damage` (bench-core/src/engine.rs:3404-3410): immunity -> 0, vulnerability -> x2, resistance -> /2, applied per Damage entry before summing (engine.rs:795). A rider with a different damage_type is a separate Damage entry and goes through `adjust_damage` on its own. Test `resistance_applies_to_each_damage_entry_separately` (engine.rs:4886).
