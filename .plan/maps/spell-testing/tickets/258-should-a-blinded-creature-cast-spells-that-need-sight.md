---
id: 258
title: Should a Blinded creature be able to cast spells that need sight?
type: grilling
mode: HITL
blocked_by: []
assets: [../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md]
claimed_by: wayfinder-master
claimed_at: 2026-12-31T02:32:31Z
---

## Question

Should the engine stop a Blinded creature from sight teleports and spells on "a creature you can see"? It never checks today, and the answer changes existing fights.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [232](232-swallowed-creatures.md), "Tickets to add" item 6 (report: ../assets/232-swallowed-creatures-report.md).

## Answer

**Yes. A spell, stat block ability or reaction whose text asks its user to see the target or a point is refused when the user can't see it, in live mode and in batch.** It uses the one sight rule the engine already has (ADR 0017), so Blinded, an Invisible target and Darkness all count, and Blindsight still beats Blinded. Decided in auto mode: the main thread asked 23 questions over two rounds and an opus grilling subagent answered in the user's place. Every point below is (decided in auto mode); the report lists each one. Nothing is built yet.

**The key.** `must_see` on a spell entry and on a stat block ability:

| Value | Meaning |
| --- | --- |
| `"target"` | The user must see every creature it targets ("a creature you can see"). |
| `"point"` | The user must be able to see at all: not Blinded without Blindsight, and not in Darkness without Darkvision, Blindsight or Truesight ("a point / an unoccupied space you can see"). Creatures in the area need not be seen, and Invisible doesn't matter. |
| `"nothing"` | Said out loud: the text mentions sight, but the cast doesn't need it. |
| absent | No sight need. |

```json
{"id": "hold-person", "must_see": "target", "target_count": 1, ...}
{"id": "meteor-swarm", "must_see": "point", ...}
```

- The name is not `needs_sight`, because an aura's `needs_sight` already means the opposite direction: the member must see the bearer.
- "Can see at all" is split out of `unseen_reason` (`bench-core/src/engine/rolls.rs`), not written twice.
- A stat block ability that casts a spell obeys the spell's key as well as its own.
- Targeting yourself is judged as `"point"`. A Blinded cleric can't cast Healing Word on itself, and an Invisible one can. This is a ruling, since the SRD doesn't spell it out.

**Teleports.** `teleport.needs_sight` stays on the effect, as [232](232-swallowed-creatures.md) decided, and reads the "point" rule for the actor, whoever is moved. An ability that only teleports is refused. A teleport that rides on something else is skipped with a logged reason. The loader refuses `needs_sight` beside `must_see: "point"`, which says the same thing twice, and allows it beside `"target"`. The first build ticket below lands this key; [254](254-build-the-swallow-effect.md) reuses it and adds its refusal while swallowed.

**When it is checked.** Once, before a slot, use or action is spent, and again each time a spell's `repeat` is used. A repeat inherits the entry's key. Never for effects already running, delayed effects, placed zones, auras or concentration, and not again after a reaction window.

- **Live mode** refuses the whole action, naming every unseen target with the reason. `bench override` stays the way out, for a familiar's eyes and the like. The cast card and the live action list show the need.
- **Multiattack** is judged step by step, so a Blinded monster keeps its ordinary attacks.
  - A step the user picked (`choice` or `alternatives`), or its default pick, is refused up front when it can't see its target and another option is usable. The message names the step.
  - A fixed step that can't see its target, or a choice with no usable option, is skipped with one `no_effect` line, and the rest resolves. A skipped step spends no slot, use or recharge.
  - With no usable step at all, the action is refused and nothing is spent.
  - If sight is lost between steps, the step is skipped, or drops only its unseen targets with a log line. This is the one place targets are dropped, because the action is partly spent.
  - The planner uses the same rule: a skipped step scores 0 and the rest keeps its value.
- **Reactions** with `"target"` must see the creature that triggered them, and Counterspell gets it. `spell_cast_windows` and `hit_window` drop the option beside their range filters, and a reactor with no option left gets no window. What counts is whom the sight clause describes, not whom the effect lands on: "when a creature you can see hits an ally" takes `"target"` and checks the attacker. A clause about neither the triggering creature nor a named target, such as an ally, stays an agent clause. `"point"` reads the point rule and ignores the trigger. A reaction that is only a sight teleport is not offered.
- **Batch.** The engine and the planner share one check. The planner leaves out unseen targets and scores an unusable ability 0, and reads of a foe's likely action follow it from the foe's current state. A Blinded caster falls through to an attack, a spell with no sight need or Dodge, and never submits a refused action. Pre-casts and summons get no special path.

**What gets no key.** "See or hear" (Vicious Mockery), because the engine has no hearing. A sight clause about a side part (Arcane Sword's later move, Teleport's passengers) stays an agent clause.

**Known limits, each pinned in the exceptions list.** Chain Lightning asks sight only of its first target, but `"target"` asks it of all. A repeat whose text needs no sight (Arcane Hand's later moves) is still refused to a Blinded caster. Both refuse too much, which shows and can be overridden in live mode, where the reverse would be silent. Batch has no override, so there such a spell reads slightly weak for a Blinded caster. A second key for repeats is worth another look past about three real exceptions. Call Lightning is not one: its later bolts strike "in that way again", at a point the caster can see.

**Homebrew.** `bench schema validate` and every `--spell` load refuse a homebrew spell whose `pasted_source` says "you can see" or "you see" (Counterspell's "when you see a creature") unless the entry states `must_see` or its teleport has `needs_sight`. `"nothing"` answers a side clause, and intake adds a flag saying why. It also flags a cast that needs sight whose repeat doesn't. The check never runs when a save is loaded or replayed. Homebrew stat blocks get guidance only, because their wording varies too much to match.

**Shipped data.** 53 of the 141 spell entries mention the caster's sight in their SRD text, casting time included; most need a key and a few are exceptions. About 73 stat block abilities do, about 39 of them modelled, and 17 of those 39 belong to creatures with Blindsight, which being Blinded never stops. A test compares each entry with its SRD text and holds a list of exceptions by id with a reason; it also fails on an exception that no longer applies. Stat block keys come from the importer, so a re-import keeps them.

**What it changes in fights.** Little at first. No SRD monster lands Blinded in the engine today, so in batch only monsters get Blinded, by five spells: Blindness/Deafness, Color Spray, Sunbeam, Sunburst and Divine Word. The planner has never cast Invisibility, and reference rows are never in Darkness. The swallows of 254 to 256 will be the first to blind the party: a swallowed caster without Blindsight can't use Hold Person on its swallower or Healing Word on itself. That is accepted, because it is what the text says.

**Versions.** Three rules vintage steps, one per ticket that can change a live fight:

- `SightTargeting`: the check on actions, casts and teleports.
- `SightSteps`: the check on Multiattack steps and reactions.
- `ShippedSight`: the sight keys on SRD spell entries. A save doesn't store those entries: `EncounterState::spell_book()` reads them from the running binary. So a save started after the engine tickets, but before the data, would meet the new keys and refuse a cast it had allowed. Below this step the engine reads no `must_see` and no `teleport.needs_sight` from an SRD entry, summon templates included. `SpellBook` already carries the vintage (`as_of`), so the rule sits there. All the shipped spell keys land together in one ticket, Misty Step's `needs_sight` included, because one step can't cover keys added at two times.

Homebrew entries and stat blocks are copied into the save when the fight starts or a creature joins, so their keys need no step of their own. The engine tickets raise no epoch, because no shipped entry has the key, and prove it with `bench baseline verify --sample 40 --threads 4`. There is no `sight` feature in ADR 0036: the standard party's spells carry the key, so nearly every row would have it. The data tickets stale nearly every row through the input hashes.

**Regen.** It is close to a full one, so the user is asked first. It is shared with the next wide regen ([218](218-import-legendary-resistance-and-magic-resistance.md) or [210](210-switch-the-srd-save-immunity-entries.md)), and the data tickets wait to merge until it is ready, so `main` doesn't sit on stale tables. If neither is ready by then, it runs alone.

**Records.** `CONTEXT.md` has the new term "Must see" now. The first engine ticket amends ADR 0017 (the rule and the self-target ruling, in place of the Darkness bullet's last sentence, "Spell and ability targeting that says 'a creature you can see' doesn't read sight yet, for darkness or Invisible"), 0005 (the key) and 0021 (the homebrew check), and adds targeting to "Sees". The second amends 0019 ("Sight stays unread"). No new ADR: it extends rules already recorded.

**Excluded.** Leaving it to an agent clause, or live mode only: the two modes would disagree. Blinded alone: that would be a second sight rule. Parsing the text at run time. A boolean key: it can't tell a target from a point. A second key for repeats.

Report: [258 report](../assets/258-should-a-blinded-creature-cast-spells-that-need-sight-report.md).

### Tickets to add

1. **Build the must-see rule**: task, AFK, no regen, not blocked. `must_see` and `teleport.needs_sight`, the loader and homebrew checks, live refusals for actions, casts and repeats, the shared planner check, the `SightTargeting` step, ADRs 0017, 0005 and 0021, the cast card and the intake docs. No shipped entry changes. Tests: each value against Blinded, Invisible and Darkness, with and without Blindsight; self-targets; several targets with one unseen; nothing spent on a refusal; a repeat; a Blinded caster in batch whose spells all need sight; an old save replaying a Blinded cast.
2. **Read must-see in Multiattack steps and reactions**: task, AFK, no regen, blocked by 1. The step rules in the engine and the planner, the filter in both reaction windows, the `SightSteps` step and ADR 0019. No shipped entry changes. Tests: each Multiattack case, sight lost midway included; Counterspell with an unseen caster; a reaction to an unseen attacker; no window when no option is left; a sight-teleport reaction; an old save.
3. **Set must-see on the shipped spells**: task, AFK, blocked by 1 and 2, merged with 5. The keys, the SRD text test with its exceptions, and the `ShippedSight` step. Test that a save made after 2 and before this one still replays a Blinded caster's Hold Person, a Blinded reactor's Counterspell and a Blinded Misty Step. Misty Step's `needs_sight` goes in here, not in [256](256-switch-the-srd-swallowers-and-engulfers.md).
4. **Set must-see on the stat blocks**: task, AFK, blocked by 1 and 2, merged with 5. The importer, the fixtures and the same test.
5. **Regen after the must-see keys**: task, regen, blocked by 3 and 4. Shared with 218 or 210 when one is ready. Ask the user first. Report the lift of the five blinding spells before and after.
6. **Should the planner price what a Blinded foe can no longer do?**: grilling, blocked by 5 and 256, so it can measure swallows too. Close it if the effect is small.
7. **Effects only on a creature that can see them**: grilling, low priority, not blocked. Hypnotic Pattern, the ghost and the chain devil ask the target to see. Count the entries first, then decide what an unseeing target gets.
