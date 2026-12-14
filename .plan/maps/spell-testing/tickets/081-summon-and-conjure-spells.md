---
id: 081
title: Summon and conjure spells
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Should the engine model summoned creatures, and how? The ranking puts Conjure Animals, Animate Objects, Conjure Elemental, Summon Dragon, Conjure Celestial, Arcane Sword and Shapechange high on importance and very high on engine cost (48 to 98).

## Notes

- Found by the spell priority ranking: [../assets/spell-priority.md](../assets/spell-priority.md), with the scores in [../assets/spell-priority-scored.json](../assets/spell-priority-scored.json). Two scoring passes (sonnet then opus) agree closely on importance and test value (rank correlation 0.95 and 0.94) and less on engine cost (0.75), so read cost as a guess.
- Skills: `grilling`, `domain-modeling`.
- Decide: summoned combatants in the initiative order or a damage rider, who controls them, how the batch policy picks their actions, how they count in casualties and win rate, and whether any of these are out of scope for the engine.
- Shapechange is a full stat block replacement and may be a separate yes or no.

## Resolution

Settled in two auto-mode grilling rounds (main thread asked, sonnet grilling subagent decided). Council APPROVE at round 2 (claude 8, gemini 8, gpt skipped). Decision report: [../assets/081-summon-and-conjure-spells-report.md](../assets/081-summon-and-conjure-spells-report.md).

**Four families, by SRD 5.2.1 text.** Each entry's family is what its effects hold. There is no family field.
- Creature summons, which make real combatants: Summon Dragon, Giant Insect, Animate Objects.
- Repeating spell attacks with no creature: Arcane Sword, Conjure Fey, and the repeats of Spiritual Weapon and Arcane Hand that are agent clauses today.
- Conjure zones: Conjure Animals, Conjure Elemental, Conjure Celestial, Conjure Woodland Beings, Conjure Minor Elementals. None of them makes a creature with a stat block, so none can be a combatant. `data/srd/2024/5e-SRD-Spells.json` says so: Conjure Animals is "a Large pack of spectral, intangible animals", Conjure Elemental "a Large, intangible spirit", Conjure Celestial "a pillar of light in a 10-foot-radius, 40-foot-high Cylinder", and Woodland Beings and Minor Elementals are spirits that "flit around you" in an Emanation. Each deals its damage or healing to creatures in or near its area, which is the zone shape 080 decides. So the answer for these three high-ranked spells is: not combatants; they are modeled as zones, through surfaced ticket 6 once 080 settles the zone vocabulary.
- Form replacement: Shapechange, True Polymorph, Polymorph. Out of scope. Polymorph keeps its agent clause. Intake refuses these with the reason "form replacement is not modeled".

**Creature summons are combatants, not a damage rider.**
- The rider was rejected because the summon's HP soak and its Dodge-when-uncommanded rule are its real value and cost.
- A `summon` effect holds an inline stat block template. Its numbers can name the cast level and the caster's spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus. Division rounds down, as the SRD's "half this spell's level (round down)" does; the loader refuses any other reference or any other non-integer result.
- One variant per entry: one dragon resistance, one insect form, Medium objects with count = spellcasting modifier. The other choices stay as agent clauses.
- The fingerprint covers the template.
- At most 10 combatants per cast. The loader evaluates the count formula at the largest value of every input it may name (cast level 9, spellcasting modifier 10, PB 9, the CR 30 value, since monsters summon too) and refuses the entry if the result is over 10. This is a general check on any count formula. Animate Objects' count is the modifier alone, so its maximum is 10. There is no HP cap, because the round cap bounds runtime.
- Initiative: a summon takes the slot directly after its summoner and makes no initiative roll. Several summons act in creation order. It acts in the round it appears.
- Position: near band to everyone, engaged with nobody.
- A summon is an ordinary combatant for every rule: attacks, areas, reactions, opportunity attacks and conditions. Soak shows in lift through the fight itself.
- Command: the effect says `command: free` or `command: bonus_action`, from the SRD text. Summon Dragon and Giant Insect are `free` ("no action required by you"); Animate Objects is `bonus_action` ("a Bonus Action to mentally command any creature you made with this spell").
  - `free`: every summon of the cast counts as commanded on every turn. Live has no command step; the driver just picks its action.
  - `bonus_action`: while the spell lasts, the caster gets a granted Bonus Action that commands every summon of that cast at once. It may be taken on the cast turn. A summon counts as commanded when the caster has used it since the summon's last turn, or since the summon appeared if it has not had a turn yet. An uncommanded summon only Dodges. Live refuses any other action for it and says to command first or Dodge.
- Control: batch runs summons under the policy as members of the summoner's side. In live mode the user drives party summons and the agent drives monster summons. Both sides can summon.
- Vanishing: a summon vanishes into a new terminal state, never Dead or Unconscious, at 0 HP, when its spell ends (including on any concentration loss) or when its summoner dies. Every end-state match must handle the new state.
- Win check: a side stands only through combatants that were not summoned. On either side, a side with only summons left loses.
- Casualties: summons are never casualties. `pc_deaths` and the role-keyed warnings filter summons out.
- RNG: summons draw from the encounter stream in turn order. A fight with no summon draws exactly as today, and a test checks this.
- Planner: the value of a summon cast is its expected damage per round over the buff horizon. Soak is left unvalued, and ADR 0012 records that as a known bias. This bias touches only when the policy chooses to cast, not what lift measures: once cast, the summon soaks in the fight and lift counts the result. It matches today's planner, which already values temporary HP at zero (`bench-core/src/tactics.rs:1483`). A soak term was rejected because enemy targeting (ADR 0012) decides whether the summon is hit at all, so a planner guess would add error, not remove it. Guard: ticket 3, which adds the SRD summon entries and regenerates the baseline, checks that each of them is cast in batch at its own level (no `never_cast` row). If one is not, ticket 3 surfaces a ticket to add a soak term to the planner. A new concentration spell counts the summons it would dismiss as lost value.
- Batch policy for summon turns: a commanded summon picks its plan with the same ADR 0012 scoring as any combatant on its side. The caster's granted command Bonus Action is scored as the expected damage its summons would deal this round if commanded, against the Dodge they take if not, and the policy takes it whenever that beats every other Bonus Action plan.
- Per-cast diagnostic: a summon's damage and healing are credited to the cast that made it. Side totals include summons, with no per-monster split.

**Repeating spell attacks.**
- A repeat grant gives the caster, on its later turns while the spell lasts, a Bonus Action that repeats the entry's listed effects at the cast level. Never on the cast turn: the SRD text says "on your later turns" for Spiritual Weapon, Arcane Sword, Conjure Fey and Arcane Hand. It keeps the same scaling and target cap and can hit any enemy.
- There is no engagement check, because each entity moves or teleports to its target. Conjure Fey's Frightened rider repeats too.
- The repeat is unavailable once the caster is down.
- Batch policy: the repeat Bonus Action is scored as the expected damage (and control, for Conjure Fey's Frightened) of its listed effects, like any attack plan, and taken when it beats every other Bonus Action plan. Casting a repeat spell is valued as its cast-turn effects plus the repeat's expected value per round over the buff horizon, the same way as a summon cast. A new concentration spell counts the repeats it would end as lost value.
- Per-cast diagnostic: repeat damage is credited to the cast that made the grant, as summon damage is.

**Out of this slice.** Find Steed (mounted combat), Simulacrum, Gate, Planar Binding and Find Familiar are out. Faithful Hound is out for now. Animate Dead and Create Undead are noted as pre-cast summon candidates once the core exists.

**Build order.** New ADR "Summoned combatants", at the next free number when ticket 1 lands (0025 at the time of writing; parallel tickets may take it first). Tickets for the master to create:
1. Build summoned combatants. Engine and live. Baselines move only in version fields.
2. Batch policy for summons. Policy bump, version-field moves only. Blocked by 1.
3. SRD summon entries: Summon Dragon, Giant Insect, Animate Objects. Regen ticket. Blocked by 1 and 2.
4. Build repeat spell attacks. Migrates Spiritual Weapon and Arcane Hand and adds Arcane Sword and Conjure Fey. Regen ticket with a diff of the moved rows. Independent of 1 to 3.
5. Skill: summon spells. Docs only. Blocked by 1 to 4.
6. Conjure spells as zones. Grilling ticket, blocked by 080. The shapes differ and the ticket must cover each: Conjure Animals a movable pack; Conjure Elemental a stationary spirit whose nearby creatures save or are Restrained; Conjure Celestial a movable cylinder that heals or damages; Woodland Beings an emanation around the caster with a save on entry; Minor Elementals an emanation around the caster that adds 2d8 to the caster's own hits on creatures inside it.

Timing: wall 14m, active 11m, user 0s, wait 2m, blocked 0s | setup 39s, grill 6m, audit 6m (2 rounds) | tools 93 (9 subagent) | limits 0, compactions 0, handoffs 1 | ctx peak 146k | cost $4.43 opus-5-5 + $0.14 sonnet-5-5 + $0.01 haiku-5-5
