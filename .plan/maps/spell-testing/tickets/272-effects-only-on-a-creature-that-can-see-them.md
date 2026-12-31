---
id: 272
title: Effects only on a creature that can see them
type: grilling
mode: HITL
blocked_by: []
assets: [../assets/272-effects-only-on-a-creature-that-can-see-them-report.md]
claimed_by: wayfinder-master
claimed_at: 2026-12-31T03:52:31Z
---

## Question

Hypnotic Pattern, the ghost and the chain devil ask the target to see. What should an unseeing target get? Count the entries first.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md), "Tickets to add" item 7 (report: ../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md).
- Low priority.

## Answer

**It gets nothing: the save skips it, with no roll.** A new key on a saving throw, `target_sees`, says what the target must see. It uses the skip that `target_has` ([155](155-effects-that-need-a-condition-on-the-target.md)) already uses and the one sight rule (ADR 0017). Decided in auto mode: the main thread asked 13 questions in one round and an opus grilling subagent answered in the user's place. Every point below is (decided in auto mode). Nothing is built yet.

**The count.** Of all 2024 SRD spells and monsters, seven entries make the target's own sight decide whether it is affected. Magic items weren't counted, because homebrew items are off this map; the Robe of Scintillating Colors has the same wording and would take `"user"`.

| Entry | Text | Today | What happens |
| --- | --- | --- | --- |
| Hypnotic Pattern | "Each creature in the area who can see the pattern" | modelled, sight is an agent clause | `"effect"` |
| Ghost, Horrific Visage | "each creature in a 60-foot Cone that can see the ghost" | damage modelled, sight not read | `"user"` |
| Doppelganger, Unsettling Visage | "each creature in a 15-foot Emanation ... that can see the doppelganger" | unmodelled | `"user"`, and the whole action is modelled |
| Sea Hag, Vile Appearance | "can see the hag's true form" | unmodelled | settled: the aura's `needs_sight` ([180](180-stat-block-auras-that-act-at-the-start-of-a-turn.md), [181](181-switch-the-sea-hags-death-glare.md)) |
| Chain Devil, Unnerving Gaze | "starts its turn within 30 feet of the devil and can see the devil" | unmodelled | stays, because the engine has no such reaction trigger |
| Frost Giant, War Cry | "that can see or hear it" | unmodelled | stays, because the engine has no hearing |
| Prismatic Wall | "another creature that can see the wall" | no entry | stays |

Blur and Mirror Image turn on the attacker's senses, and Fear and Horror Nimbus end out of line of sight. They are different rules and stay agent clauses. The 2024 gazes of the Basilisk and Medusa don't ask the target to see.

**The key.**

| Value | The target must |
| --- | --- |
| `"user"` | see the creature the save comes from, by `sees`: the caster, or the bearer or caster behind a zone or delayed effect |
| `"effect"` | be able to see at all, the "point" rule that [258](258-should-a-blinded-creature-cast-spells-that-need-sight.md) splits out of `unseen_reason`. An Invisible caster doesn't matter |
| absent | nothing |

```json
{"saving_throw": {"ability": "wis", "target_sees": "effect", "dc": 0, ...}}
{"saving_throw": {"ability": "wis", "target_sees": "user", "dc": 13, "creature_type_exclude": ["undead"], ...}}
```

- A user caught in its own `"user"` save is judged as `"effect"`, as 258 judges a user targeting itself.
- `"effect"` means a creature in Darkness with no sense for it is not caught by Hypnotic Pattern: the text doesn't say the pattern sheds light. This is a ruling, and `bench override` can record the condition.
- It is not a value of `must_see`, which is about the user's sight, nor of `target_has`, which lists conditions.

**What a skip means.** No roll, no damage, nothing from `on_failure`, no save immunity recorded, and one `no_effect` line with the reason. It is not a success, which could deal half damage or grant immunity. Other effects beside the save still land.

**An Unconscious creature doesn't see.** That covers the condition and being down at 0 Hit Points (`counts_as_unconscious`), for both values, because the 2024 condition says "You're unaware of your surroundings". Without it, a ghost's Horrific Visage would cost a downed party member a death save. An aura's `needs_sight` reads the same ruling, so the hag and the ghost agree. One helper answers "does this target see it" for both. `sees` and `unseen_reason` stay as they are, since attacks and Opportunity Attacks have their own rules for Unconscious.

**When.** Once per target, as the save resolves. An effect that landed earlier in the same ability counts. Repeat saves and a second stage don't ask again, and going blind later ends nothing. In a zone, each moment asks.

**Trait auras.** They keep `needs_sight`, which stops the whole moment and not one save. The loader refuses `target_sees: "user"` on every trait aura's own save, with or without `needs_sight`, so sight of the bearer has one spelling there. `"effect"` is allowed there.

**Live mode.** An action or direct legendary action with a stat block's own ability is refused before anything is spent when every effect is a save, every named target would be skipped, and at least one is skipped for sight. The message names each target's reason. This extends `check_save_immunity` (`bench-core/src/engine/targets.rs`), which already works this way for immunity, so mixed reasons are covered. A spell isn't refused. Steps, areas, zones and reactions only skip. The cast card prints "Reaches only creatures that can see the caster" or "... that can see the effect", and with `--caster` warns about the active combatants that can't.

**Batch.** The planner and the engine share `save_skips` (`bench-core/src/rules.rs`), so a creature that can't see is worth 0 and is left out of area picks. `SaveSource` carries the encounter state for this, so no caller works sight out for itself. `all_saves_skip` with no source still reads only the creature type. The planner doesn't foresee a target losing its sight.

**What stays an agent clause.** "See or hear"; a sight need on an effect with no save ("each creature that can see you takes 5 damage"); looking away on purpose, which the 2024 text doesn't offer.

**Homebrew.** Guidance in the intake docs, with no loader check, because the wording varies too much ("that can see you", "who can see the pattern", "that can see it").

**Shipped data.**

- [268](268-set-must-see-on-the-shipped-spells.md) sets Hypnotic Pattern's key and drops its clause. It goes under the same `ShippedSight` step, because a save reads SRD spells from the binary: below the step the engine reads no `target_sees` from an SRD spell entry, at any depth (areas, zones, delayed effects). The standard caster knows the spell from level 5, so sharing regen [270](270-regen-after-the-must-see-keys.md) avoids a second near-full one.
- [210](210-switch-the-srd-save-immunity-entries.md) sets the ghost's key if the engine ticket is built by then. If not, 210 keeps "can see the ghost" as an agent clause and [269](269-set-must-see-on-the-stat-blocks.md) sets the key.
- 269 models Unsettling Visage in full, if that needs no engine work. If it does, the action stays unmodelled and gets its own ticket.
- The SRD text tests of 268 and 269 also read the target-side wording, list the entries left alone as exceptions, and don't take "that can see the ghost" for a `must_see` need.

**Versions.**

- `target_sees` needs no vintage step, epoch or policy bump. It is new, homebrew entries and stat blocks are copied into the save, and it is left out of the serialized form when absent. A written `null` would change every fingerprint.
- The Unconscious ruling on `needs_sight` can change a saved live fight with a homebrew aura (a sleeping member), so it gets a rules vintage step, `UnawareTargets`. It needs no epoch while no shipped entry has `needs_sight`. If 181 lands first, check this again.
- `bench baseline verify --sample 40 --threads 4` proves both claims.

**What it changes in fights.** Very little today. In batch only monsters get Blinded, by five spells, and reference rows are never in Darkness. It starts to matter when the swallows of [254](254-build-the-swallow-effect.md) to 256 blind party members, and for homebrew, where the wording is common.

**Records.** `CONTEXT.md` has the new term "Target sight" now. The build writes an ADR 0005 bullet (the key), an ADR 0017 sentence (the target's sight and the Unconscious ruling) and an ADR 0025 sentence (`needs_sight` shares the ruling). No new ADR.

**Excluded.** Leaving it to an agent clause: batch would keep affecting everyone, and the two modes would disagree. Counting it as a successful save. A boolean key: it can't tell the ghost from the pattern. Moving `needs_sight` into the new key.

Report: [272 report](../assets/272-effects-only-on-a-creature-that-can-see-them-report.md).

### Tickets to add

1. **Build target sight on saving throws**: task, AFK, no regen, blocked by [266](266-build-the-must-see-rule.md), and blocks 268 and 269. The key, the shared helper, the skip, the live refusal, the planner, the cast card, the aura refusal, the `UnawareTargets` step, the intake docs and the ADR text. No shipped entry changes. Tests: each value against Blinded, Invisible and Darkness, with and without Blindsight; an Invisible caster with `"effect"`; a user in its own area; a downed and a sleeping target; no immunity recorded on a skip; an area with one unseeing creature; a Blinded creature that fails no new check on its repeat save; mixed refusal reasons, on an action and a legendary action; the planner leaving an unseeing target out; the cast card lines; the refused aura save; an old save with a `needs_sight` aura and a sleeping member.
