---
id: 081
title: Summon and conjure spells
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Should the engine model summoned creatures, and how? The ranking puts Conjure Animals, Animate Objects, Conjure Elemental, Summon Dragon, Conjure Celestial, Arcane Sword and Shapechange high on importance and very high on engine cost (48 to 98).

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- Decide: summoned combatants in the initiative order or a damage rider, who controls them, how the batch policy picks their actions, how they count in casualties and win rate, and whether any of these are out of scope for the engine.
- Shapechange is a full stat block replacement and may be a separate yes or no.

## Resolution

Draft, not yet audited. Settled in two auto-mode grilling rounds (main thread asked, sonnet grilling subagent decided).

**Four families, by SRD 5.2.1 text.** Each entry's family is what its effects hold. There is no family field.
- Creature summons, which make real combatants: Summon Dragon, Giant Insect, Animate Objects.
- Repeating spell attacks with no creature: Arcane Sword, Conjure Fey, and the repeats of Spiritual Weapon and Arcane Hand that are agent clauses today.
- Conjure zones: Conjure Animals, Conjure Elemental, Conjure Celestial, Conjure Woodland Beings, Conjure Minor Elementals. These are intangible zones in the 2024 text and go to 080's zone vocabulary.
- Form replacement: Shapechange, True Polymorph, Polymorph. Out of scope. Polymorph keeps its agent clause. Intake refuses these with the reason "form replacement is not modeled".

**Creature summons are combatants, not a damage rider.**
- The rider was rejected because the summon's HP soak and its Dodge-when-uncommanded rule are its real value and cost.
- A `summon` effect holds an inline stat block template. Its numbers can name the cast level and the caster's spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus. The loader refuses any other reference or a non-integer result.
- One variant per entry: one dragon resistance, one insect form, Medium objects with count = spellcasting modifier. The other choices stay as agent clauses.
- The fingerprint covers the template.
- At most 10 combatants per cast, checked at load against the count formula's maximum (cast level 9, modifier 10, PB 6). There is no HP cap, because the round cap bounds runtime.
- Initiative: a summon takes the slot directly after its summoner and makes no initiative roll. Several summons act in creation order. It acts in the round it appears.
- Position: near band to everyone, engaged with nobody.
- A summon is an ordinary combatant for every rule: attacks, areas, reactions, opportunity attacks and conditions. Soak shows in lift through the fight itself.
- Command: the effect says `command: free` or `command: bonus_action`. With `bonus_action`, the caster gets a granted Bonus Action. A summon not commanded since its last turn only Dodges. Live refuses any other action and says to command first or Dodge.
- Control: batch runs summons under the policy as members of the summoner's side. In live mode the user drives party summons and the agent drives monster summons. Both sides can summon.
- Vanishing: a summon vanishes into a new terminal state, never Dead or Unconscious, at 0 HP, when its spell ends (including on any concentration loss) or when its summoner dies. Every end-state match must handle the new state.
- Win check: a side stands only through combatants that were not summoned. On either side, a side with only summons left loses.
- Casualties: summons are never casualties. `pc_deaths` and the role-keyed warnings filter summons out.
- RNG: summons draw from the encounter stream in turn order. A fight with no summon draws exactly as today, and a test checks this.
- Planner: the value of a summon cast is its expected damage per round over the buff horizon. Soak is left unvalued, and ADR 0012 records that as a known bias. A new concentration spell counts the summons it would dismiss as lost value.
- Per-cast diagnostic: a summon's damage and healing are credited to the cast that made it. Side totals include summons, with no per-monster split.

**Repeating spell attacks.**
- A repeat grant gives the caster, while the spell lasts, a Bonus Action that repeats the entry's listed effects at the cast level. It keeps the same scaling and target cap and can hit any enemy.
- There is no engagement check, because each entity moves or teleports to its target. Conjure Fey's Frightened rider repeats too.
- The repeat is unavailable once the caster is down.

**Out of this slice.** Find Steed (mounted combat), Simulacrum, Gate, Planar Binding and Find Familiar are out. Faithful Hound is out for now. Animate Dead and Create Undead are noted as pre-cast summon candidates once the core exists.

**Build order.** New ADR 0025, "Summoned combatants". Tickets for the master to create:
1. Build summoned combatants. Engine and live. Baselines move only in version fields.
2. Batch policy for summons. Policy bump, version-field moves only. Blocked by 1.
3. SRD summon entries: Summon Dragon, Giant Insect, Animate Objects. Regen ticket. Blocked by 1 and 2.
4. Build repeat spell attacks. Migrates Spiritual Weapon and Arcane Hand and adds Arcane Sword and Conjure Fey. Regen ticket with a diff of the moved rows. Independent of 1 to 3.
5. Skill: summon spells. Docs only. Blocked by 1 to 4.
6. Conjure spells that are moving zones. Grilling ticket, blocked by 080.

## Handoff

- Branch `t3/summon-conjure-spells-auto-mode`. SHA: the `wip:` commit that adds this section.
- Done: claimed; grilling rounds 1 and 2 finished, with no questions left. The draft resolution is above. Questions and options are in the scratchpad (lost), but every decision is recorded here.
- Left, in order:
  1. Council audit, round 1. Audit the Resolution above against the ticket's Decide list. No council round has run yet.
  2. Fix any problems and run further audit rounds, up to 5.
  3. Write the report to `.plan/maps/spell-testing/assets/081-summon-and-conjure-spells-report.md`. For each decision, give the question, options, choice, and who chose it: main thread or grilling subagent. Two calls were made by the main thread rather than the subagent: no HP cap, and the planner value is damage only.
  4. Run the Timing close, set `status: closed` and `claimed: false`, push, and return DONE with the Surfaced list (tickets 1 to 6 above).
- Files to read first: this ticket; `bench-core/src/batch.rs:905-932` (`pc_deaths`, `decided`); `bench-core/src/live.rs:1128` (`add_combatant`); `docs/adr/0012`.
- Last audit round: 0.
