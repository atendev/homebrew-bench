---
id: 155
title: Effects that need a condition on the target
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

How should the closed vocabulary express an effect that needs a condition on its target (the Sea Hag's Death Glare: one Frightened creature) and `drop_to_zero`?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).

## Resolution

**A condition the target must already have is a key on the save that needs it, `target_has`. Dropping to 0 Hit Points is a new effect, `drop_to_zero`.** Twelve SRD monsters besides the hag and the vampires gate a save this way: five Swallows, three Tramples, Chuul's Paralyzing Tentacles, Aboleth's Consume Memories, Glabrezu's Pummel and Otyugh's Tentacle Slam. Only Ettercap's Reel gates something that is not a save, and it keeps its clause.

**Shape.** The SRD 5.2.1 text (`data/fixtures/sea-hag.json`): "Wisdom Saving Throw: DC 11, one Frightened creature the hag can see within 30 feet. Failure: If the target has 20 Hit Points or fewer, it drops to 0 Hit Points. Otherwise, the target takes 13 (3d8) Psychic damage." Death Glare, in full:

```json
{"saving_throw": {
  "ability": "wis", "dc": 11, "half_on_success": false, "no_damage_on_success": true,
  "target_has": {"any_of": ["frightened"]},
  "damage": [],
  "on_failure": [{"hit_point_bands": {
    "bands": [{"max": 20, "effects": ["drop_to_zero"]}],
    "otherwise": [{"damage": {"dice": "3d8", "modifier": 0, "type": "psychic", "magical": false}}]
  }}]
}}
```

`any_of` lists conditions, not empty and with no repeats; one is enough. `from_actor` (default false) asks that the condition was applied by the creature using the ability ("Grappled by the behir"). A creature-type limit can sit on the same save, and both must pass.

**Reading rule.** The engine reads the condition once per target when the save resolves, after the type limit and before any roll. A target without it is skipped: no roll, nothing lands, and the log has `no_effect`, "<target> is not Frightened, which this effect needs". So a Multiattack step can use a condition an earlier step landed, and under an area only the creatures that have it are affected. Every save goes through `resolve_save` (`bench-core/src/engine/resolve.rs:413`), so the key works in a zone, a `delayed` effect, a reaction and a spell too. A `delayed` save reads the condition when it resolves, not when it was set up. In a zone, `from_actor` means the zone's caster.

**Implied conditions count.** Paralyzed, Petrified, Stunned and Unconscious count as Incapacitated, and Unconscious counts as Prone. A creature down at 0 Hit Points counts as Unconscious. With `from_actor`, the source of the condition that implies it is read; being down at 0 has no source, so it does not pass by itself. `Damage.if_target` stays as it is: one condition, matched by name only. The ADR bullet records that difference as deliberate.

**Live mode.** `bench action`, and a direct legendary action, with a stat block's own ability is refused before anything is spent when every effect of the ability is a save that needs a condition, and no named target has it. `check_action_targets` (`bench-core/src/engine/targets.rs:94`) runs for `bench action` only and does not look at legendary actions, so the build adds the same check to the end-turn command that declares one. The error names the condition and says `bench override` can record it. An ability with any other effect is not refused. A spell cast is not refused: the SRD lets a caster spend a slot on a target the spell can't affect. Multiattack steps, areas, zones and reactions only skip. Sight and range are treated as they are for every other action today; the key does not check them.

**`drop_to_zero`.** Hit Points are set to 0, then `fall_at_zero` (`bench-core/src/engine/damage.rs:105`) runs, the step damage already uses. A party member falls Unconscious with fresh death saves, a monster dies, and a summon vanishes. The summon case lives in the damage and `dies` hooks, not in `fall_at_zero`, so the effect needs its own call to it, before `fall_at_zero`. Concentration ends with no save. It is not damage: no resistance, no massive damage, no `ends_on_damage`, no repeat save from damage. Temporary Hit Points stay. A creature already at 0, Dead or Vanished is unchanged and takes no failed death save. It is allowed where `dies` is: in a band, in `otherwise`, or directly in a save's `on_failure`. It is not a flag on `dies`, because the two differ for a party member. [Death Ward](157-death-ward.md) should hook the shared step, so that one rule covers damage and this effect.

**Batch planner.** A target without the condition now is barred, through the filter the type limit uses (`type_barred`, `bench-core/src/tactics.rs:669`) and in `effect_value`. The planner and the engine read one predicate in `bench-core/src/rules.rs`. `drop_to_zero` is worth the target's Hit Points plus temporary Hit Points, as `dies` is, and 0 on a creature already down. Known limits: the planner does not foresee a condition that an earlier step of the same Multiattack would land, and does not plan one creature's setup for another.

**Cast card.** It prints "Reaches only creatures that are Frightened" (several joined with "or", plus "because of the caster" with `from_actor`) next to the type line. With `--caster` it warns about the active combatants that lack the condition now.

**Which entries get the key.** An SRD entry gets it only when something the engine models can land the condition. In batch today nothing makes the hag's targets Frightened, since Vile Appearance is an unmodelled trait and a stat block may not carry an aura (ADR 0025). Grapples from attacks and Prone from charges are clauses too. A gate there would just stop the monster using the ability. So the hag, the vampires and the twelve above stay as they are. Known cost: in batch the hag uses Death Glare on anyone, which overstates how often it is available, while its drop to 0 is missing. Glabrezu's Pummel and Otyugh's Tentacle Slam are overstated the same way. A pasted homebrew block does get the key whenever its text states the requirement, and intake warns when nothing in the block lands the condition.

**Left out.** "Isn't already Charmed", Bloodied, "doesn't have all its Hit Points", "has 0 Hit Points" and "willing" stay agent clauses until something needs them.

**Versions.** No `RULES_EPOCH`, feature epoch or policy bump, and no rules vintage step. Both keys are new (no entry under `data/` and no type in the code has either today; the one text match is a test name), and `target_has` is left out of the serialized form when absent, so only entries and stat blocks that write them can change, and their fingerprints change with them. Saved fights hold stat blocks without the keys. `bench baseline verify --sample 40 --threads 4` checks the claim.

**Records.** `CONTEXT.md` gains **Target requirement** now. The build writes the ADR 0005 bullet. No new ADR.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build target requirements and drop to zero**: task, AFK, no regen, not blocked. `target_has`, `drop_to_zero`, the shared predicate, the live refusal, the planner filter, the cast card lines, the ADR bullet and the intake text. No fixture changes. Tests: the Death Glare entry above against a Frightened and an unafraid target at 20 and 21 Hit Points, a Multiattack whose first step lands the condition, `from_actor` with two sources, an implied condition, a party member already at 0, a summon, and a refused legendary action.
2. **Stat block auras that act at the start of a turn**: grilling, not blocked. Vile Appearance, Ghast's Stench and Pit Fiend's Fear Aura; ADR 0025 refuses a zone on a stat block today.
3. **Switch the Sea Hag's Death Glare**: task, AFK, regen, blocked by 1 and 2. The entry above plus Vile Appearance, with both clauses removed. If 2 decides against auras, close this one.
4. **Grapples landed by attacks**: grilling, not blocked. A size limit and an escape rule on the Grappled condition, which then lets Swallow, Paralyzing Tentacles, Consume Memories, Pummel, Tentacle Slam and Vampire Bite take `target_has`.

Report: [155 report](../assets/155-effects-that-need-a-condition-on-the-target-report.md).

Timing: wall 4m, active 4m, user 0s, wait 0s, blocked 0s | grill 3m, audit 1m (2 rounds) | tools 40 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 148k | cost $1.86 opus-5-6 + $0.15 sonnet-5-5 + $0.01 haiku-5-5
