---
id: 182
title: Grapples landed by attacks
type: grilling
mode: HITL
blocked_by: []
claimed_by: wfm-spell-testing-1798449536
claimed_at: 2026-12-29T06:43:35Z
---

## Question

How should an attack land the Grappled condition, with a size limit and an escape rule?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [155 Effects that need a condition on the target](155-effects-that-need-a-condition-on-the-target.md) (report: ../assets/155-effects-that-need-a-condition-on-the-target-report.md); see its Resolution.
- It then lets Swallow, Paralyzing Tentacles, Consume Memories, Pummel, Tentacle Slam and Vampire Bite take `target_has`.

## Answer

**A grapple is a new effect, `grapple`, in an attack's `on_hit` or a save's `on_failure`. It lands the normal Grappled condition with a size limit, an escape DC, a limit on how many creatures are held, and conditions that end with it.** The user chose every point in the report's table. 28 SRD monsters land a grapple with an attack and 10 more with a failed save.

**Shape.** The chuul's Pincer ("If the target is a Large or smaller creature, it has the Grappled condition (escape DC 14) from one of two pincers"), and the crocodile's Bite:

```json
"on_hit": [{"grapple": {"max_size": "large", "escape_dc": 14, "holds": 2}}]
"on_hit": [{"grapple": {"max_size": "medium", "escape_dc": 12, "also": ["restrained"]}}]
```

| Key | Meaning |
| --- | --- |
| `escape_dc` | Required, 1 or more. The check is the better of Athletics and Acrobatics (`EscapeCheck::Best`), as the SRD's Grappled escape allows either. |
| `max_size` | Optional. A larger creature takes the damage and is not grappled. Absent means any size (kraken, tarrasque). |
| `holds` | Optional, 1 or more. How many creatures this ability of this creature can hold at once. Absent means no limit is stated. "Both claws" and "all eight tentacles" are `holds: 1`, "one of two pincers" is `holds: 2`. |
| `also` | Optional list of conditions, no repeats and not `grappled`, that last until the grapple ends (Restrained, Blinded, Poisoned). |
| `escape_disadvantage` | Optional, default false. The mimic's "Ability checks made to escape this grapple have Disadvantage". |

The loader refuses `grapple` anywhere else (top level, `on_end`, zones, `delayed`), and refuses unknown keys. Size is the stat block's `size`; every generated party member is Medium. A creature-size limit on who a save may target ("one Large or smaller creature") stays agent text, as today.

**Landing.** Read in this order, after the hit's damage: the target must be Active, not immune to Grappled, within `max_size`, not already held by this ability of this creature, and `holds` must not be full. Failing any of them logs one `no_effect` line naming the reason, and nothing lands. A second hit on a held creature therefore deals damage only and uses no second limb. Immunity to a condition in `also` drops only that condition.

**One grapple, one unit.** The Grappled instance and its `also` instances carry the same mark (source, ability id, the band it holds to). The mark is a new optional key on `ConditionInstance`, left out when absent. `escape_disadvantage` is stored on the Grappled instance's `escape`, as a new optional `disadvantage` key on `Escape` that is left out when false. Whatever ends the grapple removes every instance with that mark. Grappled instances without the mark, such as those a DM records with `bench override`, behave exactly as today.

**What ends it.**

- A successful Escape. The Escape step already picks the first instance with an `escape`; only the Grappled instance has one, and its success ends the unit. Escaping one grappler does not free the creature from another.
- The grappler gains a condition that incapacitates (`incapacitates`, `bench-core/src/engine.rs:344`), drops to 0 Hit Points, dies, vanishes or leaves the encounter.
- The two are farther apart than the hold. The engine has bands, not feet, and does not check reach (`bench-core/src/engine/attack.rs`), so the hold is the farther of two bands: the band between them when it landed, and the band the attack's reach covers (under 30 feet is Engaged, 30 feet or more is Near). A save has no reach, so its grapple holds to the band it landed at. Every band or engagement change checks it: a move by either side, forced movement, and the DM's engagement change. A teleport of either creature ends the grapple outright, because the engine's teleport never sets a band past Near (`near_after_teleport`), so the band check alone would never free a creature held at Near. Known limit: a short teleport inside the Roper's 60 feet also frees the target. A grappler that walks past the hold lets go, with a log line. Dragging stays a manual `bench override`. Known limit: a 10-foot or 15-foot reach lets go one step early when the target is pushed 5 feet from melee.
- The held creature dies, vanishes or leaves. One that falls Unconscious stays grappled.

**Live mode.** The grapple lands with the hit and the log names the DC. `bench escape` works as it does now. With `escape_disadvantage` the step rolls two d20s and takes the lower, through the same two-dice path other Disadvantage rolls use, player dice included.

**Batch.** The Escape rule stays: escape only when that beats the best plan (`choose_escape`, `bench-core/src/tactics.rs:267`). For a marked grapple, the trial removes the whole unit, and the factor is the largest one among the conditions that end, so Restrained counts. The success chance reads `escape_disadvantage`. A grapple is worth the largest `condition_factor` among what would land; the Advantage a landed Restrained gives the grappler's side is counted as it is for a Restrained condition effect. It is worth 0 when the landing rules above would stop it, and a Multiattack counts it at most once per target. The policy never drags. Known limit, kept from [155](155-effects-that-need-a-condition-on-the-target.md): the planner does not foresee a grapple that an earlier Multiattack step would land, though the engine does use it when the later step resolves.

**Which entries switch.** All that grapple, in a ticket of its own after the engine work:

- With an attack (27 of 28): Aboleth, Ankheg, Barbed Devil, Bugbear Warrior, Chain Devil, Chuul, Crocodile, Giant Crab, Giant Crocodile, Giant Frog, Giant Octopus, Giant Scorpion, Giant Toad, Glabrezu, Grick, Griffon, Kraken, Mimic, Otyugh, Purple Worm, Remorhaz, Roc, Roper, Tarrasque, Tyrannosaurus Rex, Vampire, Vampire Spawn. The Animated Rug of Smothering keeps its clause, because it may grapple "instead of dealing damage".
- With a failed save (9 of 10): Behir, Bugbear Stalker, Constrictor Snake, Couatl, Giant Constrictor Snake, Invisible Stalker, Marilith, Salamander, Water Elemental. The Shambling Mound's Engulf stays unmodeled, since its damage each turn is most of what it does.
- Follow-ups already modeled as a save, which take `target_has`: Pummel, Tentacle Slam and the Kraken's Swallow and Fling (`["grappled"]`, `from_actor`), Consume Memories (`["charmed", "grappled"]`, `from_actor`), and the Bite of the Vampire and the Vampire Spawn (`["grappled", "incapacitated", "restrained"]`, any source, "willing" stays a clause). The Vampire's bat form lands no grapple, so its Bite stays ungated, as [155](155-effects-that-need-a-condition-on-the-target.md) rules. Fling's target is the thrown creature; the save of others in the landing space, and the throw itself, become a clause. The Mimic's `if_target` bonus damage starts to work with no change.
- Paralyzing Tentacles is unmodeled today and becomes a Constitution save, DC 13, with `target_has` as Pummel and two `on_failure` conditions, Poisoned and Paralyzed. Both use `until_save` on Constitution and both write `source_ability: "paralyzing-tentacles"`, so they share one repeat save at the end of the target's turn and end together. Without that key each would roll its own (`bench-core/src/engine/repeat_save.rs`), so the switch ticket tests that one success ends both. Two known limits go in its clauses: the automatic success after 1 minute, and a creature immune to Poisoned, which should not be Paralyzed either.
- The Water Elemental's Whelm gets `holds: 2`, `also: ["restrained"]` and no more. "One Large creature or up to two Medium or smaller" has no key, so the one-Large case stays a clause, and so does the action by which a neighbor pulls a creature out.

Damage each turn while grappled (Water Elemental, Invisible Stalker), suffocation, "can't teleport", "can't be targeted by its Tail" and the Roper's breakable tentacles stay agent clauses. "With Advantage if the target is Grappled by" the attacker (the Bites of the Ankheg and the Mimic, the Bugbear Stalker's Morningstar, the Bugbear Warrior's Light Hammer) has no key either. Those entries say nothing about it today, so the switch adds a clause to each and marks them `partly_modeled`. The importer (`scripts/import-srd-monsters.py`) writes the entries, so a new import keeps them.

**Left out.** Being swallowed, grappling with an Unarmed Strike, dragging, and Disadvantage from Poisoned or an `ability_checks` modifier on an Escape check. The last is a gap today: the Escape step rolls a plain d20 (`bench-core/src/engine/action.rs:391`), so Poisoned and Hex's Strength check do nothing there. It gets its own ticket, because it also moves spell fights.

**Versions.** The engine build needs no epoch, policy bump or vintage step: the effect and the instance mark are new keys that no shipped entry or saved fight has, and every new rule reads only marked instances. It adds a `Grapples` feature to `RULES`, so a later grapple change stales only those rows, and a grapple whose `also` holds Restrained counts as the `Restrained` feature too. `bench baseline verify --sample 40 --threads 4` checks the claim. The switch changes stat blocks, so their fingerprints go stale and those rows are regenerated.

**Records.** `CONTEXT.md` gains **Grapple** now. The engine build writes the ADR 0005 bullet and corrects the older bullet that says a grapple needs a size limit on `ConditionEffect`. No new ADR: the choice is recorded with the rest of the effect vocabulary.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build the grapple effect**: task, AFK, no regen, not blocked. The effect, the loader checks, the instance mark, landing and ending, the Escape step's Disadvantage, the planner, the feature, the ADR bullets and the skill's intake text. No fixture changes. Tests: a target one size too large, a third target with `holds: 2`, a second hit on a held target, immunity to Grappled and to Restrained alone, an escape that also ends Restrained, two grapplers and one escape, a Stunned grappler, a grappler dropped to 0, a move, a push out of the hold, a teleport by either side at Engaged and at Near, a long reach that holds at Near, a save-landed grapple, a Multiattack whose first step lands the grapple a later `target_has` step needs, the mimic's Disadvantage, and an unmarked Grappled instance that behaves as before.
2. **Switch the SRD grapplers**: task, AFK, regen, blocked by 1. The lists above, through the importer, with the matching clauses removed.
3. **Swallowed creatures**: grilling, blocked by 1. The Swallow of the Behir, Kraken (its save is modeled and gated by ticket 2; being inside is not), Purple Worm, Remorhaz, Tarrasque, Giant Frog and Giant Toad: conditions inside, damage each turn, getting out, and the Shambling Mound's Engulf.
4. **Ability check Disadvantage on Escape**: task, AFK, regen of the rows it stales, blocked by 1. The Escape step and the planner's success chance read Poisoned and `ability_checks` modifiers. It changes existing fights, so it needs an epoch and a vintage step.

Report: [182 report](../assets/182-grapples-landed-by-attacks-report.md).
