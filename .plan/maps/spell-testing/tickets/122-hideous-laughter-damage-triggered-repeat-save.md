---
id: 122
title: Hideous Laughter damage-triggered repeat save
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Is a repeat save with advantage that fires when the target takes damage, as Hideous Laughter has it, worth adding to the closed effect vocabulary, and how would the effect express it? (078 models only the turn-end repeat save.)

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). Hideous Laughter is modelled without this piece; the gap is disclosed in its CHANGELOG entry and an agent clause.

## Resolution

Yes. The trigger is two optional keys on `until_save`: `on_damage: "normal" | "advantage"` and `turn_end: false`. No new effect and no new ADR.

Resolved in auto mode: 13 questions in one round, decided by a sonnet grilling subagent. Report: [122 report](../assets/122-hideous-laughter-damage-triggered-repeat-save-report.md).

**Why it is worth it.** The target of a control spell is usually the one the party hits, often several times a round, and Hideous Laughter gives each hit a save with Advantage. The engine rolls only the turn-end save, so the measured lift (+0.095 at level 1) is probably too high. The same trigger appears on Dominate Beast, Person and Monster and on the aboleth's Dominate Mind. `ends_on_damage` is not a stand-in: it ends the spell on every hit, whatever the save bonus.

**Shape.**

- `until_save: {ability: wis, concentration: true, on_damage: advantage}`: turn end and damage (Hideous Laughter).
- `until_save: {ability: wis, concentration: true, turn_end: false, on_damage: normal}`: damage only (the Dominates).
- `on_damage` absent means no damage trigger. `turn_end` defaults to true. Both are left out of the serialized form at their defaults, so old saves keep their hash.

**When it rolls.** A new hook in `ON_DAMAGE` (`bench-core/src/engine/hooks.rs`), after the concentration save. It fires on each `apply_damage` with an amount above 0, from any source, the caster included. Damage soaked by temporary Hit Points counts, as it does for `ends_on_damage`; `DamageCtx` carries only what is left after the soak, so the build adds the full amount to it. A bearer that is down, or that this damage drops to 0, rolls nothing, as at turn end.

**What it decides.** Repeat-save groups keep their key (source, `source_ability`, ability, DC). Each group with `on_damage` rolls once per trigger, read from the live instances every time, so a success on the first hit of a Multiattack leaves nothing for the next. A success ends the group's conditions and modifiers, and the modifiers' `on_end` fires. The turn-end roll skips groups with `turn_end: false`.

**The roll.** `advantage` adds one Advantage source named "damage" to the usual combination, so it cancels with Disadvantage and does not stack. It is a normal `repeat_save` event whose message says damage triggered it. PC dice prompts work as for any save. It writes no zone once-per-turn record.

**A save's own damage.** `resolve_save` lands `on_failure` before it deals the save's `damage`, so that damage would trigger the new save at once. When a save lands an `on_damage` group, its damage is dealt first. Other saves keep today's order. If that damage downs the target, the effects still land, as an attack's `on_hit` effects do.

**Load refusals.**

- `turn_end: false` without `on_damage` (it would never roll).
- `on_damage` with `ends_on_damage` on the same condition or modifier.
- `until_save` elements of one `on_failure` that share a `source_ability` and ability but differ in `on_damage` or `turn_end`.
- `on_damage` on a save with `repeat_damage` or `save_count`. No SRD spell needs it, and the first could recurse. Damage from another ability's `repeat_damage` does trigger the save.

**Settings.** A new rules vintage step, `DamageRepeatSaves`. Older saves ignore `on_damage` and never roll a `turn_end: false` instance, which matches today's clause. No epoch bump: no current row's inputs use the keys, and the edited entry stales its rows by fingerprint.

**Batch planner.** No discount for the extra saves yet. Ticket 160 already asks whether conditions that end on damage should be discounted, and one rule should cover both. Until then the planner overrates casting the spell, while the fights play the saves out.

**Known gaps.** A save that deals two damage types (Flame Strike, Ice Storm, Meteor Swarm) calls `apply_damage` once per type, so it triggers two saves. Concentration saves and death save failures already have this fault; it gets its own ticket. The harpy's "from a source other than the harpy" stays in its unmodeled text.

**Records.** The first build adds a bullet to ADR 0005 and widens **Repeat save** in `CONTEXT.md`. Nothing is built yet, so neither changes now.

**Tickets to add** (the master numbers them).

1. **Build damage-triggered repeat saves**: task, AFK, not blocked, regen. The keys, hook, ordering branch, refusals, vintage step and schema, plus the Hideous Laughter entry on both conditions with its damage-save clause removed. Tests: a success on damage ends both conditions; Advantage is applied and cancels with Disadvantage; temporary Hit Points trigger it; a downed bearer rolls nothing; of two groups only the `on_damage` one rolls; a second hit after a success rolls nothing; another ability's `repeat_damage` triggers it; a save's own damage does not; an older vintage ignores it; each refusal. No party block holds the spell, so only its own lift rows should go stale. If `bench baseline status` names others, stop and ask.
2. **Switch the Dominate spells to damage-triggered saves**: task, AFK, blocked by 1, regen. `dominate-person` and `dominate-monster` take the damage-only form in place of `concentration`, and lose that clause. The save changes from clause text to an engine roll. The standard casters from level 13 up carry these spells, so the edit needs a party-block regeneration and stales many rows. It needs the user's say-so and should share another ticket's wide regen.
3. **One damage event per source**: grilling, not blocked. Should damage of several types from one effect count as one event for concentration saves, death save failures and damage-triggered saves? It would move existing rows.

Also widen 160's question to name `until_save` with `on_damage`.

Timing: wall 3m, active 3m, user 0s, wait 0s, blocked 0s | grill 2m, audit 57s (2 rounds) | tools 36 (6 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 146k | cost $1.70 opus-5-6 + $0.01 haiku-5-5 + $0.07 sonnet-5-5
