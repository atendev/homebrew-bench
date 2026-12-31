---
id: 262
title: Should Charmed stop its bearer from attacking the charmer?
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-31T02:32:31Z
---

## Question

The rule says a Charmed creature cannot attack its charmer; neither live nor batch follows it. Should they?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [206](206-caster-directed-control-spells.md), "Tickets to add" item 4 (report: ../assets/206-caster-directed-control-spells-report.md).

## Answer

**Yes, in both live and batch.** While a creature is Charmed, the engine refuses any attack or harmful effect it aims at its charmer, and the batch planner never plans one. The same build must fix the two Charm entries, because the ban alone would make them look far too strong. Resolved in auto mode: an opus grilling subagent decided 21 questions in two rounds. Report: [262 report](../assets/262-should-charmed-stop-its-bearer-attacking-the-charmer-report.md). Probe: [script](../assets/262-probe.py), [patch](../assets/262-probe.patch).

**Why.** It is what the condition says, and the engine already does the same for Frightened (ADR 0017): one check shared by the engine and the planner, with `bench override` as the way round. Win lift in points of a Charm Person copy (no Humanoid limit, 200 fights per panel member, 95% interval), where "ban" means the bearer never targets its charmer:

| Party level | Today | Ban only | Ends on damage only | Ban and ends on damage |
|---|---|---|---|---|
| 1 | -3.9 [-5.4, -2.4] | +12.9 [+11.3, +14.5] | -2.8 [-4.0, -1.6] | -2.4 [-3.6, -1.2] |
| 3 | -3.1 [-4.8, -1.5] | +11.1 [+9.4, +12.8] | -4.6 [-5.9, -3.3] | -4.0 [-5.3, -2.7] |
| 5 | -9.8 [-11.8, -7.9] | +4.4 [+2.4, +6.3] | -6.2 [-7.7, -4.8] | -6.0 [-7.4, -4.5] |
| 11 | -2.2 [-3.1, -1.4] | +2.2 [+1.2, +3.1] | -1.0 [-1.7, -0.4] | -0.4 [-1.0, +0.2] |

The spell stays slightly bad. The likely cause is that the planner pays more for Charmed than it is worth, which no probe arm tested. That is its own ticket. The probe also understates the ban a little: with only the charmer left, its creature could still hit a downed target.

### What is barred (decided in auto mode)

1. **The uses.** An attack roll at the charmer, and any use that could apply one of these to the charmer: a saving throw, damage, a Hit Point band, `dies`, `drop_to_zero`, `vanishes`, a grapple, `counter_spell`, `break_concentration`, a forced move or forced Dodge, any condition except Invisible, or a source-only `extra_damage` mark. It need not deal damage: "magical effects" is read as harmful ones, so Hold Person on the charmer is barred. Heals and buffs stay legal. Any other modifier that lands without a save is for the agent to judge.
2. **How it is found.** One check, with no wildcard arm in its match over effects, so a new effect has to choose. It follows casts, Multiattack steps, `move_then_attack` and `use_action`, which `Effect::children()` does not. For a `choose_one` it judges only the option picked. It also reads a cast spell's delayed effects, or a spell whose only harm comes later would slip through. It stops at a summon.
3. **Whole use refused.** The check runs on every target before anything is rolled or spent. A use whose harmful part can reach only someone else is legal. The message names the charmer and points to dropping it from the targets or to `bench override`. The digest says whom the bearer can't target.
4. **Areas and zones.** The charmer can't be named among the targets, because the 2024 rules call a creature forced to save a target. In live the message adds: "leave the charmer out only if the area can be placed clear of it; otherwise choose another action". Batch leaves the charmer out and still hits the others.
5. **Already running.** A zone, repeat damage or delayed effect the bearer made earlier runs on, against the charmer too. Using a zone or a repeat attack again at the charmer is a new use, and barred.
6. **Any time, not only its turn.** No Opportunity Attack window opens against the charmer. A reaction or legendary action aimed at it is barred, Counterspell included. Shield and other self-protection stay legal, so options are filtered one by one and the window is not closed.
7. **Who is protected.** Every charmer, when several stand. The ban holds while the condition does, even if the charmer is unseen or down. Its allies and summons are not protected. A summon the bearer commands may attack the charmer, because the summon is not Charmed.
8. **No recorded source.** It bars nothing, and a harmful use logs an `ASSUMPTION` line, as with fear.
9. **Movement.** Walking up to the charmer stays legal in live.
10. **A controlled creature** (ticket 261) can't be ordered to attack its charmer. A Social Advantage check stays the agent's call.

### The engine and the planner (decided in auto mode)

1. **Target choice.** `ranked_opponents_keeping` leaves charmers out. The zone planner must keep a charmer that is already in `zone.members` and never add one, or the filter would drop it from a running zone. The strike planner and the fallback move ignore charmers when they choose whom to approach.
2. **Only charmers left.** The creature uses its heals, buffs or summons as usual, or does nothing and stays put. It does not Dodge.
3. **Multiattack.** When the target drops and only charmers remain, `retarget_if_down` must return no target. Today it returns the downed creature, which would keep taking hits. The ban is checked again before each attack, since a reaction can charm the attacker partway through. In both modes a later attack at the charmer is skipped with a log event before any die is rolled. Dice the user entered for it must cause no error and must not carry over.
4. **Confusion.** The `attack_random` draw leaves charmers out. With nobody else in reach there is no attack. `owes_attack` is false when the drawn creature has become a charmer, or the bearer could never end its turn.
5. **A bearer that can't act.** The shared check is false for it, so a creature under Hypnotic Pattern plans and is planned for exactly as today.

### The entries (decided in auto mode)

- `charm-person` and `charm-monster` get `ends_on_damage: true` in place of the clause "ends if the caster or its allies damage the target". A new clause says that damage from the target's own side ends it here too.
- `charm-monster` lasts `hours: 1`. It says `concentration` today, but the spell has none.
- `charm-person` gets `creature_type_gate: ["humanoid"]`, as Hold Person has. Its row will cover fewer fights, and its notes say so.
- Known bias, for the notes: an area is assumed to fit around the charmer. This is most generous for a blast centered on the bearer with the charmer beside it.

### Records (decided in auto mode)

- A rules vintage step in the same commit. It gates every part: the refusal, reaction windows, retargeting and the random draw.
- A new `charmed` feature in `RULES`, raised to 1. It covers a Charmed condition unless an Incapacitated sits in the same effect list with the same duration and the same `ends_on_damage`. Charmed in a grapple's `also` list counts too. A plain `charmed` feature would stale every curve row from party level 5, because the standard caster knows Hypnotic Pattern. `RULES_EPOCH` stays, unless the canary fails.
- ADR 0017 gets the rule and the reading of "damaging abilities or magical effects", with the rejected ones. ADR 0035 and ADR 0036 list the new step and feature. CONTEXT.md has the term **Charmer** (added with this answer). No new ADR.

### Excluded

- Batch only, or live only: the two modes would disagree on a condition's plain text.
- Barring only attacks and damage, or every use, heals included.
- Letting areas hit the charmer, or dropping a whole area because the charmer stands near.
- A new "damaged by the source's side" ending: `ends_on_damage` is close enough.

### Tickets to add

The master numbers them; this session leaves `map.md` alone.

1. **Build the ban on attacking the charmer**: task, AFK, regen, blocked by 260 (it edits the same two entries). It should land before 261, because the ban settles whom a dominated creature may never hit. Both stale the curve rows from party level 13, so those run twice unless the master lands both before one shared regen. 259 is better after it as well, or Compulsion's row goes stale twice; that is a preference, not a block. Everything above. Tests:
   - each barred kind of use, and a heal and a buff that stay legal
   - a nested cast, a Multiattack step, a `choose_one`, and a spell whose only harm is a delayed effect
   - an area and a new zone that leave the charmer out, and a running zone that still hits it
   - no Opportunity Attack and no Counterspell at the charmer, and Shield still offered
   - two charmers at once; no recorded source
   - a downed creature takes no more attacks when only the charmer remains; a creature charmed partway through a Multiattack, with entered dice
   - Confusion's draw and its end of turn
   - a lone charmed monster against its charmer, and two creatures that charmed each other: both fights end before the round cap
   - an old save replays unchanged; Hypnotic Pattern lacks the feature and Irresistible Dance has it

   Check in the build how spell attacks the bearer itself makes, such as Spiritual Weapon's, are modeled: they are barred. Regenerate only the rows `bench baseline status` names, then run `bench baseline verify --sample 40 --threads 4`. If a row without the feature moves, stop: a full regen needs the user's say-so.
2. **What is Charmed worth to the batch planner?**: grilling, blocked by ticket 1. The planner counts it as half the target's threat, but the ban only moves that threat to someone else unless the charmer is the last one standing. It covers Irresistible Dance and Compulsion, the wake cost that uses the same 0.5, and `threat_unnested`, which still averages in the charmer.
3. **Model the monsters' Charmed effects**: task, AFK, regen, blocked by ticket 1. The Sprite's Enchanting Bow, the Pirate's Enthralling Panache, the Harpy's Luring Song and the Vampire's Charm are skipped or left as clauses today, and now have an effect the engine can run. Model what the engine's parts allow, and list the rest.
