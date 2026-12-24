---
id: 156
title: Creatures that leave the fight
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

How should the engine model creatures that leave the fight (Banishment, Divine Word's trip to the home plane)?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [118 Divine Word hit point bands](118-divine-word-hit-point-bands.md) (decision in its Resolution).

## Resolution

Two ways, split by one question: can the creature come back during the fight? A creature that can is **sealed off** (the `seal` effect of 082 and 119, not built yet). A creature that can't **vanishes**, through a new terminal effect, `vanishes`. Banishment stays as 119 decided it. Divine Word's trip to the home plane becomes an effect, not the agent clause 118 planned.

Resolved in auto mode: 21 questions over two rounds, decided by a sonnet grilling subagent. Report: [156 report](../assets/156-creatures-that-leave-the-fight-report.md).

**`vanishes`.** Shape: `{"vanishes": {"creature_types": ["celestial", "elemental", "fey", "fiend"]}}`. `creature_types` is optional, and absent means everyone. An empty list is refused. It matches any whole word of the target's type, case ignored, as `creature_type_exclude` does (`SavingThrow::reaches`, `bench-core/src/effect.rs:347`). The list sits on the effect because Divine Word has one save for both its bands and the trip, and `creature_type_gate` gates the whole save. One predicate on the effect answers "does it reach this target?", and the engine and the planner both call it.

**State.** `EndState::Vanished` widens from "a summon that has gone" to "a creature that left the fight without dying". No new state. Initiative (`engine/turn.rs:225`), `is_gone()`, the batch win check and the casualty count already treat it correctly. Hit Points go to 0, as `vanish()` does today, because `tactics/threat.rs:155` reads `hp > 0` as standing. The effect skips a Dead or Vanished target.

**What it ends.** The same as `dies`: the creature's concentration and all it holds by it (seals too, once built), its summons, its own conditions and engagement. If it was in a seal, it drops out. Its non-concentration effects on others stay, as after a death. Its self-origin zones end: `prune` (`engine/zone.rs:347`) tests only for `Dead` today and must read `is_gone()`. By the rules concentration survives a change of plane. Ending it is a judgement, because nobody left in the fight could break it, and `bench remove` already does the same.

**Placement.** The same places as `dies`: in a Hit Point band, in `otherwise`, or directly in a save's `on_failure`. Refused elsewhere until something needs it.

**No way back.** Heals and revives leave a vanished creature vanished. In live the DM uses `bench undo`, or an override of its end state and Hit Points.

**Result.** A side whose non-summon creatures are all dead, down or vanished has lost. That is an ordinary win with no new flag. A vanished party member is not a casualty. The log line is "<id> is sent away", with the `vanish` event, and neither log nor digest calls it dead or down.

**Home plane.** "If it isn't there already": the engine assumes the fight is not on the target's home plane. This is a standing assumption, stated in the entry's agent clause. In live, when the fight is on that plane, the agent puts the creature back by override (end state, Hit Points and the conditions its band gave). No setting for it: nothing else would read one.

**Divine Word.** `on_failure: [hit_point_bands, vanishes]`. A Fiend at 20 Hit Points or fewer dies, and the trip skips it. Above 20, at any Hit Points, it vanishes. Tests: a Fiend at 20, 21, 25 and 200, and a non-Fiend at 200 (nothing happens).

**Batch planner.** `vanishes` is worth the target's Hit Points plus temporary Hit Points, as `dies` is, with the same kill credit. When a landed list holds a `dies` that applies or a `vanishes` that reaches the target, the list is worth that alone, not the sum. Otherwise Divine Word on a 20 Hit Point Fiend would count its Hit Points twice, and one at 25 would add Stunned to a creature that is gone. `landed_value` (`tactics/hold.rs:14`) owns the rule.

**Versions.** The effect itself needs no `RULES_EPOCH` bump, vintage step or policy bump, for 118's reason: only an entry whose own fingerprint changes reaches the new arm, and in shipped data `dies` is always alone in its band. The `prune` fix is different. It changes a live fight in which a summon with a self-origin zone vanishes, so it gets a rules vintage step in the same commit (ADR 0035), and older saves keep the old reading for such a summon. It needs no epoch bump, because no file in `data/spells`, `data/fixtures` or `data/party` has a `summon` effect today, so no baseline row can hold a vanished creature. The builder repeats that search first: if SRD summon entries (093) landed before and any template has a self-origin zone, bump `RULES_EPOCH`. `bench baseline verify --sample 40 --threads 4` is the check afterwards.

**Banishment.** Unchanged from 119: a seal plus Incapacitated, held by concentration. "Doesn't return if the spell lasts for 1 minute" stays an agent clause. In live, after 10 rounds of held concentration, the agent runs `bench remove` on an Aberration, Celestial, Elemental, Fey or Fiend. In batch a side that is wholly sealed has already lost, so the clause would matter only in a fight that runs past round 10 with other foes standing.

**Short seals (amends 082 and 119).** A seal on its own clock (`rounds`, `minutes` and so on) that runs out before the round cap does not win at once. The fight goes on, and at the cap 119's rule applies. The immediate draw follows the same rule. Without it, a gold dragon's Banish on the last party member would win the fight for a one-round trip, which 098's ADR draft lists as a known limit. A seal held by concentration alone still counts at once. A live fight has no cap, so there a clocked seal never ends it.

**Gold dragon Banish.** Worth modelling once seals exist: the Charisma save, 3d6 Force, then a seal and Incapacitated, both `rounds: 1`, which end when the dragon's next turn starts.

**Legendary Resistance.** The engine models neither Legendary Resistance nor Magic Resistance, and the fixtures skip both. Any one-save removal is therefore overrated against the bosses that have them (Solar and Pit Fiend are in the spell panel). Divine Word's entry notes and the ADR bullet say so. It does not block the builds.

**Left as agent clauses.** Leaving by choice (Plane Shift, Teleport, running away) is `bench remove` in live, and batch ignores it. Blink and Etherealness keep clauses. So does the Dismissal of Dispel Evil and Good, an action on a later turn. Swallow is not leaving the fight, since the two creatures still fight each other, and it is outside this map.

**Intake rule.** "Can the creature come back within 20 rounds?" Yes: `seal` (refused until 098 is built, then with the spell's duration). No: `vanishes`.

**Records.** No new ADR. The first build adds a bullet to ADR 0005, an amendment line to ADR 0026 (Vanished is no longer only for summons), and widens **Vanished** in `CONTEXT.md`. The short-seal rule goes in the seal ADR when seal escapes are built. Nothing changes now, because the glossary describes what the engine does today.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build vanishing creatures**: task, AFK, not blocked. It must block Build Divine Word. The effect, its loader and schema rules, the widened state, the `prune` fix with its vintage step, the planner rule, log and digest text, a heal test, the ADR and `CONTEXT.md` text, and the intake rule in the homebrew-bench skill. No shipped entry, so no regen is expected. It comes first so that no live save exists where Divine Word is modelled and the agent removed the creature by hand.
2. **Build the gold dragons' Banish**: task, AFK, regen, blocked by Build seal escapes. A correction for both gold dragons, then the rows `bench baseline status` names. Check that a seal loads in a stat block's `on_failure`.
3. **Legendary Resistance and Magic Resistance**: grilling. How a creature spends its automatic successes, and Advantage on saves against spells.

**Notes for other tickets** (the master copies them).

- Build Divine Word (153): add `vanishes` after the bands, and the home plane clause. Blocked by ticket 1.
- Build seal escapes (163): owns the short-seal rule, with a test for a one-round seal on the last standing party member, and drops the known limit from the seal ADR.
- Build Maze and switch Banishment to a seal (164): keep Banishment's one-minute clause, with the `bench remove` instruction.

Timing: wall 6m, active 6m, user 0s, wait 0s, blocked 0s | grill 4m, audit 52s (2 rounds) | tools 50 (4 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 178k | cost $2.45 opus-5-6 + $0.01 haiku-5-5 + $0.09 sonnet-5-5
