---
id: 161
title: Save immunity after a success on monster actions
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

How do stat block actions express "a target that succeeds is immune for 24 hours", which 117 refuses for now?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [117 Eyebite retarget each turn](117-eyebite-retarget-each-turn.md) (scope under "Tickets to add").

## Resolution

**With the key auras already use: `immunity_after_success: true` on the ability's saving throw.** A creature that succeeds is recorded against that monster and that ability for the rest of the encounter, and later uses skip it with no roll. No clock is needed, since no fight lasts 24 hours. Resolved in auto mode: a grilling subagent answered two rounds.

SRD entries outside auras that say it: Mummy's Dreadful Glare, Cloaker's Moan, Ghost's Horrific Visage and Possession, Nalfeshnee's Horror Nimbus, Harpy's Luring Song, Chain Devil's Unnerving Gaze, and the lycanthropes' bites and gores.

**Shape.** Dreadful Glare in full ("Failure: The target has the Frightened condition until the end of the mummy's next turn. Success: The target is immune to this mummy's Dreadful Glare for 24 hours."):

```json
{"saving_throw": {
  "ability": "wis", "dc": 11, "half_on_success": false, "no_damage_on_success": true,
  "immunity_after_success": true, "damage": [],
  "on_failure": [{"condition": {"condition": "frightened", "duration": "until_end_of_source_next_turn"}}]
}}
```

**Where it is allowed.** On one save per ability, in actions, bonus actions, reactions and legendary actions. The save may be a direct effect, the effect of an `area`, or in an attack's `on_hit` ("Hit: ... Constitution Saving Throw", the lycanthrope shape, common in homebrew). `check_immunity` (`bench-core/src/effect.rs:1812`) refuses it everywhere else:

- inside a save's `on_failure`, a Hit Point band, a `choose_one` option, a `delayed` effect, or a modifier's `on_end` or `on_turn_start`, none of which any known text needs;
- on a trait or a zone, except the direct save of a trait aura, as today;
- in a spell, until [159](159-build-eyebite-entry.md) gives it the saver bar there. A monster ability that casts a spell takes nothing from this ticket;
- on two saves of one ability, because the record names the ability and not the save.

**What is recorded.** The creature, the monster, and the id of the ability that holds the save. A Multiattack or `use_action` step records the step's own ability: a Mummy that glares through its Multiattack and one that uses Dreadful Glare alone share one record. Two mummies are separate. The same id in two lists of one stat block is one named ability, so it shares a record; no fixture has such a pair.

`resolve_save` knows only the actor today, so the engine needs a transient "ability being resolved" in its resolution state, not serialized: the ability's id with the creature using it, so a reaction by one creature inside another's ability can't be mixed up. Four places start a creature's own ability and set it: `engine/action.rs:190` (actions, bonus actions and every reaction, declared or triggered, except the next one), `engine/turn.rs:514` (legendary), `engine/movement.rs:182` (Opportunity Attack) and `resolve_nested_action` (`engine/resolve.rs:619`). A cast sets it to none while its own effects resolve. All five put the old value back on every exit, errors included, so a Shield or a cast in the middle of an attack leaves the attack's `on_hit` save with its own ability. A live prompt needs nothing more: the engine drops the trial copy and runs the held request again from the state before the command (ADR 0018), so the id is set afresh, as `choice` and `by_spell` are. An `on_hit` save resolves inside those four, so it needs nothing of its own.

**What counts.** Any success on the marked save records, one from Legendary Resistance included. A later success on an `until_save` repeat save, which ends a condition the marked save landed, does not: that creature failed the save the text names. A failure does not. A creature skipped with no roll (its type, or a missing `target_has` condition) does not. The save that succeeds still deals its own half damage if the text says so.

**What the immunity covers.** That save: its damage and everything in `on_failure`. An attack's own damage still lands when only its `on_hit` save is barred. Other effects beside the save still land too, so intake puts everything the text bars on the save.

**Storage.** One list for auras and abilities, the existing `aura_immunities`. The Rust type becomes `SaveImmunity`; the serialized names stay, so no save changes its form or hash. `forget_combatant` already drops both sides of a record. A record that names an unknown ability does nothing.

**Live mode.** `bench action`, and a direct legendary action, is refused before anything is spent when every effect of the ability is a save, every named target would be skipped, and at least one of them is skipped for its immunity. It extends `check_target_requirement` (`bench-core/src/engine/targets.rs:128`) and names the creature and the reason. A reaction declared with `bench action` is refused the same way. A reaction window is still offered against an immune creature, and the reaction then skips it; the batch planner declines it. Steps, areas and `on_hit` only skip, each with one `no_effect` line. There is no override for the record: the DM can record the resulting condition with `bench override`.

**Batch planner.** `save_skips` and `all_saves_skip` (`bench-core/src/rules.rs`) also read the record, so the target filter, the value of an effect, areas and the reaction planner treat an immune creature as they do one of the wrong type. Both take the acting creature and the target today, so they also need the encounter state and the ability id, and the lookup matches all three of target, acting creature and ability, and the value code must carry the id of the step it is scoring. The planner does not look ahead to a future immunity. Known limit: a Multiattack sends every step to the same targets, so a Glare at an immune target is wasted while another creature could be glared at.

**Versions.** One new rules vintage step, `SaveImmunity` (ADR 0035). Engines before [190](190-build-stat-block-auras.md) accepted `true` on an action and ignored it; since 190 such a save fails to load. Lifting the refusal lets it load, and it must then replay as it was played. The step gates only writing a record outside an aura. Nothing that reads the list needs a check, because before the step the list holds aura records only. No epoch or policy bump: no shipped entry has `true`, and a switched fixture moves its own fingerprint.

**Left as agent clauses.** Immunity for any other length ("for 1 minute", "until the end of its next turn"), and immunity gained without a success, such as Possession's when the possession ends.

**Which entries get it.** Dreadful Glare, Moan (`until_end_of_source_next_turn`), Horrific Visage (`rounds: 1`, `creature_type_exclude: ["undead"]`) and Horror Nimbus (1 minute, `ends_on_damage`). The clauses that stay: "can see the ghost", and Nimbus ending out of line of sight. Luring Song, Possession and the lycanthrope curses keep their text because the effect itself is not modeled, and Unnerving Gaze because its trigger is not.

**Records.** In `CONTEXT.md`, **Aura immunity** becomes **Save immunity** and covers both; **Saver bar** stays a separate term. The build writes an ADR 0005 bullet and corrects the last sentence of ADR 0025's aura immunity bullet. No new ADR.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build save immunity on stat block abilities**: task, AFK, no regen, not blocked. The loader rule, the ability id in the resolution state, the record, the live refusal, the planner reading, the vintage step, the ADR text and the intake text (`batch-mode.md` line 39 says the aura save is the only place). No fixture changes. Tests: a success then a second use; two monsters with one stat block; a step of a Multiattack and the same ability used alone; an area with one immune creature; an `on_hit` save whose attack damage still lands, on an action and on an Opportunity Attack; a bonus action, a reaction and a legendary action; Legendary Resistance; an ability that casts a spell; a Shield cast between an attack roll and its `on_hit` save, in batch and through a live prompt; a failure followed by a repeat-save success, which records nothing; each refused place; a save written at the step before; the planner picking another target. Check with `bench baseline status` and `bench baseline verify --sample 40 --threads 4`. It and 159 both change `check_immunity`, so the second to merge keeps both exceptions.
2. **Switch the SRD save immunity entries**: task, AFK, regen, blocked by 1. The four entries above, with the clauses they no longer need removed. Regenerate only the rows `bench baseline status` names.

Report: [161 report](../assets/161-save-immunity-after-a-success-on-monster-actions-report.md).

Timing: wall 12m, active 11m, user 0s, wait 49s, blocked 0s | grill 2m, audit 9m (3 rounds) | tools 72 (9 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 194k | cost $2.60 opus-5-6 + $0.02 haiku-5-5 + $0.14 sonnet-5-5
