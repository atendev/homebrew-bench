---
id: 174
title: One damage event per source
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Should damage of several types from one effect count as one event for concentration saves, death save failures and damage-triggered repeat saves?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [122 Hideous Laughter damage-triggered repeat save](122-hideous-laughter-damage-triggered-repeat-save.md) (report: ../assets/122-hideous-laughter-damage-triggered-repeat-save-report.md; shape under its Resolution).
- Existing fault: a save that deals two damage types (Flame Strike, Ice Storm, Meteor Swarm) calls `apply_damage` once per type, so it causes two concentration saves and two death save failures (`bench-core/src/engine/damage.rs`).
- Changing it would move existing rows.

## Resolution

Yes. The damage entries of one attack, save or repeat save on one target are one damage event: summed, then applied once.

Resolved in auto mode: 12 questions in one round, decided by a sonnet grilling subagent. Report: [174 report](../assets/174-one-damage-event-per-source-report.md).

**Why.** Attacks already sum every type and rider into one `apply_damage`. The batch planner's `concentration_keep` already sums the save damage of a foe's action, every type together, into one Constitution save. (It also merges two saves in one action, which the engine keeps apart; that approximation stays.) Only `deal_damage_list` (`bench-core/src/engine/damage.rs`) applies each entry alone. That gives a concentrating target two saves at lower DCs, gives a character dropped by the first type a death save failure from the second, and hides the total from the massive damage check. The Concentration entry of the free rules glossary sets the DC from "the damage taken" and does not mention types. We found no rule text on the several-type case, so the reading is ours, taken from the attack path.

**What one event is.** One `damage` list (or `repeat_damage` list), on one target, from one resolution. An area save makes one event per target. These stay separate events:

- An attack's damage and the damage of a save in its `on_hit`: a roll separates them.
- Sibling effects in one list, such as Magic Missile's three darts. Unchanged; whether simultaneous darts should share a save is a known ambiguity.
- Delayed, zone and repeated damage, each at its own moment.

**How it resolves.**

- `deal_damage_list` rolls, filters (`if_target`), adjusts for resistance and halves each entry as it does now, adds the results, then calls `apply_damage` once. Rounding stays per entry, on purpose: resistance is per type, and the save's halving follows it on the same figure. Halving the total instead would add at most 1 point when two entries are both odd, and it is a separate rule from how many events there are. All of the list's dice are drawn before the concentration save, so the random stream shifts.
- No entry applies: no call, as today. A total of 0 does nothing.
- The concentration DC still reads the damage left after temporary Hit Points, now from the total.
- The event that drops a character causes no death save failure of its own. Massive damage reads the total. A target already down takes one failure.
- The damage-triggered repeat save fires once per event with no extra code, because its hook sits in `apply_damage`.
- The log has one `damage` event with the total and today's message, as for attacks.

**DC cap.** The same glossary entry caps the concentration DC at 30, and the engine has no cap. Summing makes such DCs commoner (Meteor Swarm averages 140, so DC 70). The build clamps the DC to 10 to 30 in `concentration_check` and in the planner's `concentration_keep`, through one shared function.

**One damage effect with several types.** A `damage` effect holds one entry, so the Solar's Slaying Bow (piercing plus radiant, in a band's `otherwise`) is written as two siblings and makes two events. The effect gains an optional `plus: [Damage]`, left out of the serialized form when empty. Its entries join the effect's one event per target. Siblings are never merged by guesswork, because two shards of different types look the same as one mixed hit.

**Settings.** One new rules vintage step, `DamageEvents`, after `DamageRepeatSaves`. It covers the summing and the engine's cap. Older saves keep one event per entry and no cap. `plus` needs no step: no older save holds the key.

**Epochs.** The build raises `RULES_EPOCH`, and `POLICY_VERSION` for the planner's cap. The cap can reach any fight. A feature epoch for the summing alone would save little: every standard caster from level 7 to 20 holds Ice Storm.

**Records.** The first build adds a **Damage event** term to `CONTEXT.md` and a bullet to ADR 0005. The second adds `plus` to that bullet. No new ADR. Nothing is built yet, so neither changes now.

**Tickets to add** (the master numbers them).

1. **Build one damage event per source**: task, AFK, blocked by "Build damage-triggered repeat saves" (the vintage chain order), full regen. **The regen needs the user's say-so**, and should be shared with "Switch the Dominate spells to damage-triggered saves". Scope: `deal_damage_list`, the DC clamp in both places, the vintage step, both version bumps, records. Tests: a two-type save gives one concentration save at the summed DC; it drops a character with no death save failure; the total kills by massive damage where neither type does; a down target takes one failure; an `on_damage` group rolls once; one of two entries filtered by `if_target` still lands once; an area save gives one event per target; two-type `repeat_damage` gives one event; Magic Missile still gives three; the DC stops at 30 in engine and planner; an older vintage keeps the old behaviour, cap included. Data reached by the summing: the balor, salamander, vampire bat, vampire spawn and vampire fixtures, and Flame Strike, Ice Storm and Meteor Swarm. A search found no current test that names one of these and asserts two events; the full test run is the check.
2. **Build `plus` on damage effects and use it for the Slaying Bow**: task, AFK, blocked by 1, small regen (rows that read the Solar). Scope: schema, loader, `resolve_damage`, the planner's value, the cast card, upcast `extra_dice` (picks an entry as it does in a save's list), the homebrew skill's authoring text, and the Solar fixture. Tests: one event per target with both types adjusted apart; an entry without `plus` serializes unchanged; the Slaying Bow gives one concentration save. If it is ready in time, it shares the regen of 1.

Timing: wall 5m, active 5m, user 0s, wait 0s, blocked 0s | grill 3m, audit 1m (2 rounds) | tools 46 (10 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $1.84 opus-5-6 + $0.02 haiku-5-5 + $0.08 sonnet-5-5
