---
id: 188
title: Legendary Resistance and Magic Resistance
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

How does a creature spend its Legendary Resistance successes, and how is Advantage on saves against spells (Magic Resistance) modelled?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [156 Creatures that leave the fight](156-creatures-that-leave-the-fight.md) (report: ../assets/156-creatures-that-leave-the-fight-report.md); see its Resolution.
- Both are `unmodeled` and skipped today, so any one-save removal is overrated against the bosses that have them (Solar and Pit Fiend are in the spell panel).

## Resolution

Two new trait effects. `legendary_resistance` turns a failed save into a success: live asks each time, batch spends by a rule. `magic_resistance` gives Advantage on saves whose source is magical, or automatic success for the Rakshasa.

Resolved in auto mode: 27 questions over two rounds, decided by a sonnet grilling subagent, not by the user. Report: [188 report](../assets/188-legendary-resistance-and-magic-resistance-report.md).

### Legendary Resistance

**Shape.** A trait `{"effects": [{"legendary_resistance": {}}], "usage": {"per_day": {"uses": 3}}}`. The existing usage counter tracks it. It is not a reaction: it costs no Reaction and works while the creature can't act. The loader allows it only in `traits`, once per block, and refuses it without a `per_day` or `per_rest` usage of at least 1. The importer keeps the number outside the lair; in live the agent overrides the count for a lair.

**Which saves.** Every failed save: spells, monster abilities, Counterspell, repeat saves, concentration, and automatic failures (a Stunned creature's Dexterity save). Reading "fails a saving throw" to include automatic failures is a ruling. Death saves are left out, since a monster dies at 0 Hit Points.

**What a use does.** The save becomes a success everywhere: half or no damage, no failure list, save immunity recorded, no failed-save trigger, and a repeat save counts as passed: it ends its group, or adds one success where the group has a save count. The log keeps the failed roll, then adds "<id> uses Legendary Resistance (n left) and succeeds". Deciding draws no random numbers.

**Live.** A failed save by a creature with a use left opens a **resistance window**, a new kind of pending prompt that uses ADR 0018's held request: the trial is dropped and the request runs again with the answer from `bench respond --take` or `--decline`. The agent answers for a monster, the user for a PC. Several creatures in one area get a window each, in target order. The prompt gives the creature's Hit Points and temporary Hit Points, uses left, the source, the save ability, DC and total (or "automatic failure"), the failure list and damage dice, what a success gives, and which later targets of the same effect also hold uses. The engine resolves one target at a time (`resolve_saving_throw`, `bench-core/src/engine/resolve.rs:107`), its save and then its damage, so this target's damage is not rolled yet and nobody knows which later targets will fail. The window opens only for a holder, inside the save itself (`save_succeeds`), before `resolve_save` reads the result: before the failed-save trigger, the save-immunity record, the failure list and the damage. Later targets wait while it is open, then resolve in the same order with the same dice when the request runs again. The public view shows only a window that was taken.

**Batch, when to spend.** One predicate, shared by the decider and the planner. `L` is the planner's value of the failed outcome minus that of the successful one, for this save on this creature. It spends when any of these holds:

- the failure list removes the creature (`dies`, `vanishes`, `drop_to_zero`, `seal` once built) or lands a condition that stops it acting. Only what would land counts: not a condition it is immune to, a Hit Point band that does not apply, or a `vanishes` that does not reach its type;
- average damage after resistance would bring it to 0 (temporary Hit Points included) on a failure and not on a success;
- `L >= current Hit Points / (uses left + 1)`.

For scale, a full Solar (297 Hit Points, 4 uses) has a threshold of about 59, so it keeps its uses against a cantrip or a Fireball and spends one on Hold Monster.

**Batch, other saves.** A failed repeat save spends when its group holds a landed condition that stops the creature acting, or when this failure would complete the group's save count and the result stops it acting or removes it. Damage-triggered repeat saves follow the same rule. A concentration save never spends (known bias). For Counterspell, `L` is the planner's `cast_value` of the held cast, against the same threshold.

**The attacker's planner.** When the predicate says the target would spend, the save is worth `success value + p_fail x L / (uses left + 1)`. The second part credits stripping a use, and is 0 when `L` is negative. Otherwise the value is unchanged. A counter's chance reads the same rule. Without this, casters would throw Hold Monster at a dragon as if it could land. Pricing it as a plain success would mean the party never strips a use.

### Magic Resistance

**Shape.** A trait `{"magic_resistance": {"saves": "advantage"}}`. The Rakshasa's Greater Magic Resistance is `{"saves": "succeed", "spell_attacks_miss": true}`; the rest of its text (observing it by magic) stays an agent clause. `spell_attacks_miss` applies only to a spell's attack rolls, not to an ability marked `magical_effect`, so the carried origin has three values: none, spell, or other magical effect. It is read where an attack roll resolves: a spell's attack roll on this creature misses, a natural 20 included. That is our ruling: the trait says those rolls "automatically miss", and we let it beat the general rule that a natural 20 hits. The planner gives those rolls a hit chance and a crit chance of 0, through one shared check. Only in `traits`, once per block, no `usage`.

**What counts as magical.** SRD 5.2.1 (page 185): "An effect is magical if it is created by a spell, a magic item, or a phenomenon that a rule labels as magical." So these count: a save made by a spell, whoever casts it, with its zones, delayed effects and repeat saves; Counterspell's save; and a stat block ability or aura with the new optional key `magical_effect: true`, set only where the text says so. A dragon's breath does not count. A concentration save does not count, since it is against damage. The key is not `magical`, which damage entries already use.

**Carrying the origin.** The builder passes the magical origin explicitly. `state.by_spell` cannot serve: `resolve_aura_save` (`bench-core/src/engine/resolve.rs:7`) sets it for stat block auras too. A condition or modifier that waits on a repeat save stores whether the origin was magical as an optional boolean, absent meaning not (a repeat save has no need to tell a spell from another magical effect). A group is magical if any member is. The planner's `save_success` (`tactics/value.rs:291`) takes the same origin.

**Order in one save.** Skip rules, then Greater success (no roll, logged), then automatic failure, then the roll, then Legendary Resistance on a failure. Plain Magic Resistance is a named source in `save_sources`, so Advantage never stacks and any Disadvantage cancels it. It does not help against an automatic failure.

### Versions, records and scope

**Versions.** No vintage step and no epoch bump. Both builds edit shared save code, but every new branch asks first whether the saver's stat block has the trait. Without it, the same dice are drawn in the same order and the result is the same. A live save holds its own copy of the block, where both traits are unmodeled, so no older encounter can take a new branch. That is why ADR 0035's condition (a live outcome can change) is not met. A test replays an older save to prove it. The engine version goes up for the new prompt. A builder who finds they must change a shared path for other creatures has left this design, and that change needs its own epoch or vintage step. `bench baseline verify --sample 40 --threads 4` checks each engine ticket.

**Baselines.** Importing the traits changes 63 fixtures (34 with Legendary Resistance, 35 with Magic Resistance, 6 with both), and their rows go stale by fingerprint. Of the spell panel's slots, 13 of the 15 single monsters from party level 9 up have Legendary Resistance. Lift for save-based removal falls there on purpose, and panel members may change as win rates move.

**Records.** The Legendary Resistance build writes a new ADR (window, spend rule, planner credit, what the baselines now mean) and a note in ADR 0018. The Magic Resistance build adds a bullet to ADR 0005. Both add their `CONTEXT.md` terms: **Legendary Resistance**, **Resistance window**, **Magic Resistance**, **Magical effect**. Nothing changes there now, because the glossary describes what the engine does today.

**Left out.** Homebrew costs for using Legendary Resistance ("takes 20 damage when it does") stay agent clauses. Advantage on saves against one condition (Fey Ancestry) is a separate idea.

### Tickets to add

The master numbers them; this session leaves `map.md` alone.

1. **Build Magic Resistance**: task, AFK, not blocked. The effect, `magical_effect`, the carried origin, the planner, loader checks, ADR and glossary text, the intake rule in the homebrew-bench skill. Synthetic tests: a spell, its repeat save and its zone get Advantage; a breath, a stat block aura and a concentration save do not; Disadvantage cancels; Greater beats an automatic failure and makes spell attacks miss; an older save with a zone and a repeat save in progress, which has no stored origin, rolls as before. No fixture changes.
2. **Build Legendary Resistance**: task, AFK, blocked by Build Magic Resistance (both change the save path). The effect, the window, the batch rule, the planner credit, the ADR and the intake rule. Tests: each kind of save above, a Counterspell against a holder, two holders in one area, a 3-use creature that keeps its uses against three cantrips, a condition the holder is immune to, a repeat-save group where one of two conditions stops it acting, an automatic failure, the same dice before the window whichever way it is answered, replay and undo across a window, the public view. It measures the rule against always spending on three holders with different use counts (3, 4 and 6), built in a scratch folder, and reports the result without tuning.
3. **Import Legendary Resistance and Magic Resistance**: task, AFK, regen, blocked by both. The importer rule for all 63 fixtures, the Rakshasa, then the curve, the panel and the spell baseline rows that `bench baseline status` names. It asks the user first if that needs `--full`. It reports lift before and after for Hold Monster, Banishment, Fireball and one spell with no save, and how the curve moves in the CR bands that hold these monsters. It drops the "neither is modelled" notes from spell entries.

## Handoff

Branch `t3/legendary-magic-resistance-auto-mode`, SHA: the commit that adds this section. Stopped at the 200k context limit, not on a problem.

**Done.** Grilling (27 questions, two rounds). The Resolution above and the report are written. Three audit rounds used; seats are claude (haiku) and gemini (`gemini-4-neon`). GPT is skipped by auto mode (17 Copilot credits left, needs more than 20).

**Last verdicts (round 3).** claude DISAPPROVE 7, gemini APPROVE 8. All four problems are fixed in the text but not re-checked:

1. claude, blocking: the window opened too late. Now inside `save_succeeds`, before `resolve_save` reads the result (`bench-core/src/engine/resolve.rs:438` and `:472`).
2. claude, minor: what later targets do while the window is open. Now stated.
3. claude, minor: "natural 20 included" had no source. Now marked as our ruling.
4. gemini, minor: `spell_attacks_miss` mixed spells with other magical effects. The origin now has three values.

**Left, in order.**

1. Council round 4 with both seats on those four hunks. Round 5 is the last.
2. Fill the report's `## Audit` section. Earlier rounds: round 1 claude 7 (glossary definition came from mirror sites, versions paragraph hedged, Solar uncited; all fixed). The round 1 gemini seat was cancelled too early by the main thread and gave no verdict. Round 2 claude 8, gemini 8. Declined: claude's note that the "13 of 15" panel count has no line reference.
3. Run the Timing close, set `status: closed` and `claimed: false`, delete this section, commit, push, report DONE. The Surfaced list is "Tickets to add" above.

**Read first.** This ticket, then the report.
