---
id: 232
title: Swallowed creatures
type: grilling
mode: HITL
blocked_by: [230]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T18:51:38Z
---

## Question

Decide how being swallowed works: the Swallow of the Behir, Kraken, Purple Worm, Remorhaz, Tarrasque, Giant Frog and Giant Toad (conditions inside, damage each turn, getting out), and the Shambling Mound's Engulf.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [182 Grapples landed by attacks](182-grapples-landed-by-attacks.md) (Answer; report: ../assets/182-grapples-landed-by-attacks-report.md).

## Answer

**Being swallowed is a new effect, `swallow`, that puts a creature inside its swallower. The Shambling Mound's Engulf is a grapple that deals damage each turn, not a swallow, because the creature it holds has no Total Cover.** Decided in auto mode: the main thread asked 26 questions over two rounds and an opus grilling subagent answered in the user's place. Every point below is (decided in auto mode); the report lists each one.

**Shape.** The behir's Swallow, and the toad's, which has no save:

```json
"effects": [{"saving_throw": {"ability": "dex", "dc": 18, "target_has": {"any_of": ["grappled"], "from_actor": true},
  "on_failure": [{"swallow": {"needs_grapple": true, "max_size": "large", "holds": 1, "conditions": ["blinded", "restrained"],
    "each_turn": {"at": "source_turn_start", "damage": [{"dice": "6d6", "modifier": 0, "type": "acid", "magical": false}]},
    "regurgitate": {"damage": 30, "dc": 14}}}]}}]
"effects": [{"swallow": {"needs_grapple": true, "max_size": "medium", "holds": 1, "conditions": ["blinded", "restrained"],
    "each_turn": {"at": "source_turn_end", "damage": [{"dice": "3d6", "modifier": 0, "type": "acid", "magical": false}]}, "blocks": ["bite"]}}]
```

| Key | Meaning |
| --- | --- |
| `needs_grapple` | Required, true or false. The target must be Grappled by the swallower. All seven SRD swallows need it. Homebrew that swallows straight from a hit writes false. |
| `max_size` | Optional. A larger creature is not swallowed. |
| `holds` | Optional, 1 or more. How many creatures the swallower can have inside at once. |
| `conditions` | Optional list, no repeats, that last while the creature is inside. The kraken's is `["restrained"]` alone. |
| `each_turn` | Optional `{at, damage}`. `at` is `source_turn_start`, `source_turn_end` or `own_turn_start` (the kraken: "at the start of each of its turns", read as the swallowed creature's). |
| `regurgitate` | Optional `{damage, dc}`: the damage in one turn that forces the swallower's Constitution save, and its DC. |
| `blocks` | Optional list of the swallower's ability ids it can't use while a creature is inside. The loader checks that they exist. The ban covers Multiattack steps and Opportunity Attacks. |
| `no_teleport` | Optional, default false. The tarrasque's "can't teleport". |

It is allowed at the top level of a stat block ability, in an attack's `on_hit` and in a save's `on_failure`. It is refused everywhere else, spells included, and unknown keys are refused. With `needs_grapple: true` under a save, the loader also requires that save's `target_has` to name `grappled` with `from_actor`, so no save is rolled for nothing. For an attack's `on_hit` it is checked when the hit lands.

**Landing.** Read in this order: the target is not Dead or Vanished, is not already inside a creature, is Grappled by the swallower (when needed), is within `max_size`, and `holds` is not full. Failing any logs one `no_effect` line with the reason. A creature at 0 Hit Points can be swallowed. Live mode refuses the ability up front, and the planner scores it 0, when none of its targets can be swallowed and the ability does nothing else, on a success or a failure. That covers a save too, before it is rolled. The kraken still rolls against a Huge creature, for the damage.

Landing ends every grapple on the creature and every grapple it holds, cuts its engagements, and drops it from the placed zones outside. It leaves a mark on the creature (swallower and ability id), and its conditions carry the same mark. Being inside is read from the mark, never from the conditions, so a creature immune to Blinded and Restrained is still inside. An immunity drops only that condition.

The kraken's 3d8 + 10 lands first, then the swallow, as its text says. `resolve_save` applies `on_failure` before the save's damage today, so a save that lands a swallow takes the existing `damage_first` path (`bench-core/src/engine/resolve.rs`). Other effects of the same resolution still reach the creature: the predicate is checked when targets are chosen and when a delayed effect, zone or aura fires, not on each effect. Each Multiattack step is a new use.

**Who can affect whom.**

- The creatures inside can affect their swallower and each other. Nothing passes between them and anyone outside, in either direction: attacks, spells, healing, areas, auras, zones and reactions. This uses the "is this across a seal?" predicate that [098](098-build-sealed-off-enclosures.md) builds, made directed: "can an effect of A reach B?". Contents reach their swallower; the swallower does not reach its contents. A seal answers the same both ways.
- Nothing the swallower uses reaches its contents: attacks, spells, saves, areas, auras, zones or reactions. Only the damage each turn does. This is a ruling: the text gives cover only against effects "outside" the creature.
- The predicate compares where an effect is, not who owns it. A Wall of Fire stays outside and still burns the swallower. An aura centred on a swallowed creature goes inside with it.
- What was already running stays: concentration, Bless on allies outside, poison on the creature itself. A new cast or a repeat can't cross.
- Contents and swallower count as Engaged. The contents can't move and nobody inside provokes or makes an Opportunity Attack. Restrained and Blinded give their usual Disadvantage.
- A swallower that is itself sealed or swallowed takes its contents with it. Contents released there stay in the same place: they join the seal, or are inside the outer swallower with its mark and conditions. The outer `holds` is not checked.

**Damage each turn.** `each_turn` is one shared struct, and `grapple` takes it too. One tick is one damage event, so it asks for one concentration save, and on a creature at 0 Hit Points it costs one death save failure. A Stable creature takes it as well. The swallower need not be able to act. The toad's tick includes the turn it swallows. Two traps for the build: the existing turn-start modifiers fire only on an Active bearer (`bench-core/src/engine/turn_start.rs`), and a creature that is down is skipped before the `StartFire` hooks (`bench-core/src/engine/turn.rs`), so `own_turn_start` needs its own calls: after the death save of a dying creature, and in the loop that skips the slot of a Stable one, which never reaches the death save.

**Getting out.**

- **Regurgitated.** For each creature inside, the engine totals the damage the swallower took from it this turn, on anyone's turn, after resistance and with temporary Hit Points counted. Only damage dealt while inside counts. A summon inside counts as its own creature. At the end of that turn, if any one total reached `damage` and a creature is still inside, the swallower makes one Constitution save. A failure releases all of them. Legendary Resistance may be spent on it, as a new `SaveStakes` kind.
- **The swallower dies, vanishes or leaves.** Everyone inside is released, those at 0 Hit Points too. The 5 to 20 feet of movement out of the corpse stays an agent clause. An Incapacitated swallower keeps its contents.
- **A teleport** by the swallowed creature, unless `no_teleport`. It is not Prone afterwards. `teleport` gains an optional `needs_sight` key; a teleport with it is refused while swallowed and the planner scores it 0. Misty Step gets the key, since it needs "an unoccupied space you can see". A swallower that teleports takes its contents along.
- **Dying or vanishing** ends the swallow on that creature: the mark goes and its place in `holds` is free. That covers a summon inside that drops to 0 or loses its spell. There is no escape check.

A released creature is Prone (unless immune or already Prone, at 0 Hit Points too), engaged with nobody, and Near to the swallower. To everyone else it takes the swallower's band, with Engaged read as Near. "Within 5 feet" and "within 10 feet" are not told apart.

**Fight end.** A side whose standing members are all swallowed has not lost, since they still fight. A swallow never counts as a win by seal.

**Live mode.** A refusal across the swallow names the swallower. `bench escape` on a swallowed creature says there is no check and names the damage that forces the save, or, without `regurgitate`, that the swallower must die. `bench override` sets or clears the mark, and clearing it uses the same release rule. It may ignore the grapple, size and `holds`, but not put a creature inside two others. Swallowed, each tick, regurgitated and released are their own log events.

**Batch.** A swallow is worth its damage each turn over the rounds left, capped by the Hit Points left after the ability's own damage, plus the largest factor among its conditions that the target does not already carry, less what `blocks` costs over the same rounds: each round, how much the swallower's best plan drops without those abilities. Contents pick only the swallower or each other, and nobody outside picks them. A regurgitate save is worth the damage and control still to come. From inside, every teleport scores 0, since no shipped one works there. Until ticket 3 below lands, the planner scores a swallow 0 and batch reports it as not planned. Known limits: ignoring regurgitation overvalues a swallow against a high-damage party, the healing and buffs it cuts off are not priced, and the planner does not foresee a swallow that needs a grapple from an earlier Multiattack step (kept from [182](182-grapples-landed-by-attacks.md)).

**Shambling Mound.** Engulf is a Strength save, DC 15, with this in `on_failure`:

```json
{"grapple": {"max_size": "medium", "escape_dc": 14, "holds": 1, "also": ["blinded", "restrained"], "carries": true,
  "each_turn": {"at": "own_turn_start", "damage": [{"dice": "3d6", "modifier": 0, "type": "lightning", "magical": false}]}}}
```

`carries` is new: when the grappler moves, the held creature moves with it, so the move never breaks the hold. The held creature takes the grappler's new bands, with Engaged read as Near, its other engagements are cut, its zone membership updates as for a forced move, it provokes nothing, and it makes no Opportunity Attack on the grappler for that move. The policy ignores the key. The Water Elemental's Whelm and the Invisible Stalker's Vortex take `each_turn` at `source_turn_start`; their other limits stay clauses. In the policy a grapple's tick in round `i` counts times `(1-p)^(i-1)`, with `p` the target's escape chance, or `(1-p)^i` at `source_turn_start`, where the creature gets a turn before the first tick. `choose_escape` adds the damage an escape would stop over the next two rounds, once per grapple, as it does for turn-start modifiers.

**Left out.** The Giant Frog's Swallow keeps its clause: it takes only Small creatures, so it never fires in batch, and its one tick and automatic release would need a key of their own (`releases_after`, if homebrew ever needs it). The Gelatinous Cube's Engulf keeps its clause and gets a ticket. A creature that changes size while inside is not re-checked.

**Versions.** No epoch, vintage step or regen for the three builds: no shipped entry has the new keys. `bench baseline verify --sample 40 --threads 4` checks that. The build adds a `Swallows` feature to `RULES`. The SRD switch changes stat blocks and Misty Step, so the rows that read them go stale and are regenerated.

**Records.** `CONTEXT.md` gains **Swallowed** now. The builds write the ADR 0005 bullets. No new ADR: the choice sits with the rest of the effect vocabulary, and 098's ADR covers the predicate.

**Tickets to add** (the master numbers them; this session leaves `map.md` alone).

1. **Build each-turn damage and carrying on a grapple**: task, AFK, no regen, not blocked. `each_turn` and `carries` on `grapple`, the loader checks, the ticks for a creature that is Active, dying or Stable, the planner value and the escape value, the ADR bullet and the skill's intake text. Tests: each of the three moments, a tick on a creature at 0 Hit Points, one concentration save for two damage types, an escape that stops the damage, a carried creature at Near and Far from others, and no Opportunity Attack on it.
2. **Build the swallow effect**: task, AFK, no regen, blocked by 098 and 1. The engine and live play: landing, who can affect whom, ticks, `blocks`, regurgitation, release, `needs_sight`, the override and the `Swallows` feature. No shipped entry changes. Tests: each landing refusal, a save that is not rolled, the kraken's damage before its swallow, attacks and healing refused both ways between contents and outsiders, the swallower's own attack, spell, area, aura and reaction not reaching its contents while theirs reach it, a summon that vanishes inside and frees its place, contents released while the swallower is sealed or swallowed, two creatures inside one swallower, a placed zone and a carried aura, a sealed swallower, the damage total per creature and its reset each turn, a save spent with Legendary Resistance, release on a failed save and on death, the bands after release, `blocks`, both kinds of teleport, a side wholly swallowed, and a creature that drops to 0 inside.
3. **Plan swallows in batch**: task, AFK, no regen, blocked by 2. The value, targets from inside and outside, what the regurgitate save is worth for Legendary Resistance, and a count of swallows in the report. A policy bump only if a shipped row can move.
4. **Switch the SRD swallowers and engulfers**: task, AFK, regen, blocked by 3 and 231. Behir, Kraken, Purple Worm, Remorhaz, Tarrasque, Giant Toad, Shambling Mound, Water Elemental and Invisible Stalker through the importer, with the matching clauses removed, and `needs_sight` on Misty Step. Regenerate only the rows `bench baseline status` names.
5. **The Gelatinous Cube's Engulf**: grilling, blocked by 2. It lands during a move, needs no grapple, catches several creatures, suffocates them, and has an escape check and a rescue by a neighbor.
6. **Should a Blinded creature be able to cast spells that need sight?**: grilling, not blocked. It covers sight teleports and spells on "a creature you can see". The engine never checks it, and the answer changes existing fights.

Note for 098: the predicate must be directed ("can an effect of A reach B?") and must not assume that a creature cut off from outsiders is cut off from everyone.

Report: [232 report](../assets/232-swallowed-creatures-report.md).
