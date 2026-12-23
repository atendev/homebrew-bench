# Zone spells at intake

Read this from step 2 of [spell-intake.md](spell-intake.md) when the pasted spell leaves an area that stays and acts again, or an aura that follows its caster. It adds to the four intake steps and replaces none of them. Run `bench schema spell` first: the zone and escape keys below are what it lists, and a sentence it has no key for is an agent clause.

To run a zone in a fight, see Zone spells in [live-mode.md](live-mode.md). To read one in a spell batch report, see Zone spell under Reading a row in [spell-batch.md](spell-batch.md).

## Is it a zone?

- **Zone.** The text hurts or controls creatures at a moment after the cast: "when a creature enters", "ends its turn there", "at the start of each of your turns". The area stays, or moves with the caster.
- **Area.** Everything happens at the cast, such as "each creature in a 20-foot Cube makes a save", even when a condition lasts "until the spell ends". Write an `area` effect (step 2) and give the condition an `escape` key when the text lets a creature break free (see Escape below).
- **Neither.** The area's value is terrain or sight: Difficult Terrain, Heavily Obscured, a wall. Those sentences are agent clauses. When they are all the spell does, step 1 refuses it as having no effect the engine can run.

## Write the entry

A zone is a top-level entry in `effects`. Never nest it in an `on_hit`, an `on_failure`, an `on_end` or another zone.

```json
{ "zone": {
    "area": { "emanation": { "radius": 15 } },
    "origin": "self_",
    "on": ["enter", "end_turn"],
    "spares": "chosen",
    "effect": { "saving_throw": { "ability": "wis", "dc": 0, "damage": [{ "dice": "3d8", "type": "radiant", "magical": true }], "half_on_success": true, "no_damage_on_success": false } }
} }
```

- **`area`.** The same shapes an `area` effect takes: copy the size from the text.
- **`origin`.** `self_` is an **aura**: it is centered on the caster and moves with it ("Emanation", "centered on you", "around you"). `target_point` is a **placed zone**: the caster picks a point in range and the area stays there. The loader refuses any other origin. A text that lets the caster move a placed zone is movable (see below).
- **`on`.** One or more moments, from the next section. Never empty.
- **`effect`.** What the zone does to a member at each moment: one effect, such as a saving throw, an attack, a heal or `break_concentration`, never an area, another zone or a summon. Copy the shape of a similar SRD effect from its cast card. Set `dc` to 0 as step 2 says.
- **`duration`.** A concentration spell needs none, because concentration ends its zone, and a timer there only adds a second ending. A zone with no concentration must have the text's duration (`{"rounds": 10}`; only rounds, minutes, hours or days), or the loader refuses the entry. Minutes, hours and days run only when the run turns on `long_durations`, so a long zone reads as lasting the whole fight. A duration of 0 is refused.
- **Upcast.** `scaling` with `extra_dice` and the zone's `effect_index` raises the dice inside the zone, as it does inside an area.

## Moments

Pick a moment for each trigger the text states. Read the pasted text, not the SRD spell it resembles: 2014 and 2024 Spirit Guardians trigger differently.

| The text says | Moment |
|---|---|
| "when the spell is cast", "each creature in the area when it appears" | `appear` |
| "when a creature enters the area", "moves into" | `enter` |
| "starts its turn in the area" | `start_turn` |
| "ends its turn in the area" | `end_turn` |
| "at the start of each of your turns" (the caster's turn, whole roster) | `source_start_turn` |
| "at the end of each of your turns" | `source_end_turn` |

- Add `appear` only when the text hurts creatures already inside at the cast. A spell that triggers only on entering and ending a turn has no `appear`.
- `source_start_turn` and `source_end_turn` act on the whole roster in initiative order on the caster's turn. `"turns": [N]` limits them to the caster's Nth turn of the spell, the cast turn being 1. `"pick": N` affects at most N opponents, the first in initiative order, never allies. The loader refuses `turns` with no caster-turn moment, `turns` of 0 and `pick` of 0.
- `break_concentration` is an effect for a zone's `effect` or a saving throw's `on_failure`, for text that ends a creature's concentration.
- There is no `exit` moment, and no moment for "moves within N feet", "each time it takes damage" or "when it leaves". Such a trigger goes in `agent_clauses` and gets a flag, and the rest of the zone runs.

### Once per turn

The engine affects a creature by one spell's zones at most once per initiative turn of any creature, and two copies of the same spell share the record. A creature can take `enter` on the caster's turn and `end_turn` on its own, because those are two turns. A second firing in one turn is skipped.

Text that allows more than that, such as "each time a creature enters, and again at the end of its turn", on one turn, reads as once per turn. Write the moments the text names and flag it: `path` is `effects.<n>.zone.on`, and the note quotes the sentence and says the engine fires it once per turn. Text that already limits the effect to once per turn, such as "for the first time on a turn", matches the engine and needs no flag.

## Who is affected

- **`"spares": "chosen"`** for text where the caster picks who is affected: "creatures of your choice", "you can designate creatures to be unaffected". Without `spares`, allies in the area are affected, as the text reads when it names no exception.
- **`"spares": "opponents"`** for a zone that helps only the caster's side, such as a healing field. The loader refuses it on an effect with nothing for an ally (a heal, temporary Hit Points or a beneficial modifier). A zone has one `spares` value. The batch planner does not plan an ally-only zone, so it keeps the roster the cast picked: say so to the user at review.
- **Aura members** are read from engagement, not from geometry, so the radius sets how many creatures count. State the origin to the user in the review table, with its size.
- **Placed zone members** are fixed at the cast. In batch no foe walks in, and a member leaves when it moves, is force-moved, teleports, or stops being active (downed, dead or gone). The exception is a movable zone (`move: with_caster`), whose roster batch re-picks at the start of each caster turn. In live mode the DM names the roster.

## Conditions a zone applies: escape

When the condition a failed save applies lets the creature free itself, put `escape` on that condition. It sits inside the condition effect in the save's `on_failure`:

```json
{ "condition": { "condition": "restrained", "duration": "concentration",
    "escape": { "check": "strength_athletics", "dc": "spell" } } }
```

- **`check`**: `strength_athletics` for "Strength (Athletics) check", `dexterity_acrobatics` for "Dexterity (Acrobatics) check", `best` for "Strength or Dexterity". A text that names no skill ("a Strength check") is `strength_athletics`; flag it as inferred.
- **`dc`**: `"spell"` for "your spell save DC". It is refused outside a saving throw's `on_failure`. A DC printed as a number ("DC 15") stays out of the entry, as step 2 says: leave `escape` off, copy the sentence into `agent_clauses` and flag it.
- **What it models.** The creature spends its **action** on the check, and only its own condition ends. A text that frees it any other way (a bonus action, its movement, an ally's action, the end of its turn, a repeat save) is not `escape`. Use `until_save` for a repeat save as step 2 says, and an agent clause for the rest.
- **"Until the spell ends".** On a concentration spell the condition's `duration` is `"concentration"`, and it ends when the caster's concentration does, including on creatures that left the zone. On a spell without concentration, write the text's own duration and flag it as inferred.
- A creature already under the condition is not given it twice, and one that escapes can be caught again at the next moment. Both read as the text does, so write nothing for them.

## Movable, held and ally-only zones

- **`"move": "with_caster"`** on a placed zone whose text lets the caster move the area along with it, such as a conjured pack that moves "up to 30 feet" with the caster. The loader refuses it on an aura, which already moves with its bearer. Batch re-picks the roster at the start of each of the caster's turns after the cast turn, while the caster can move: a creature the new pick drops leaves but keeps any condition that lasts until the spell ends, and a new creature fires `enter`. It does not move the zone mid-turn. In live mode the DM moves the zone with `bench zone enter|leave`, so write no command for it.
- **`"hold": N`** on a zone whose text says it does nothing while N creatures are held by it, such as a grasping pack that holds one creature at a time. The zone's moments do nothing while at least N creatures carry a condition it applied, and a repeat save against that condition counts as the spell's once-per-turn effect. The loader refuses `hold` below 1, on an aura, or on a zone whose effect applies no condition.

## Flags for zone text

Each one is an `intake_flags` object (step 3) with a `path` and a `note`. None blocks, because the rest of the entry still runs. The sentence itself goes verbatim in `agent_clauses`, and the flag's `path` names that clause (`agent_clauses.<n>`) unless the table says otherwise.

| Text | Note it |
|---|---|
| Halved or reduced Speed, "can't move", Difficult Terrain | The engine reads no Speed or terrain in an area, so the agent applies it. |
| Heavily Obscured, Lightly Obscured, "blocks line of sight", darkness | The engine reads no obscurement. |
| A zone that drifts, such as "the cloud moves 10 feet away from you each round" | Drift is dropped: the zone stays where it was placed. |
| A shape-shift, a granted action or an effect the cast stat block cannot hold | Not modeled, so it is an agent clause. |
| A trigger with no moment: leaving, moving within N feet, taking damage, a damage total that ends the zone | No moment fits. The zone's other moments run. |
| A creature affected more than once per turn | `path` `effects.<n>.zone.on`: reads as once per turn (see above). |
| A condition freed any way but an action check, or by a fixed DC | Not `escape`: see above. |
| An inferred escape check, ability, moment or duration | Inferred, not read. |

A zone whose every effect lands in this table is refused at step 1 as having no effect the engine can run. A zone with one modeled effect is accepted with the rest as agent clauses.

## Review

Add to the review table in step 4: the origin (aura or placed zone) and its area size, each moment with the sentence that gave it, `spares` and `pick` if present, `escape` if present, and every row of the flag table that applies. Tell the user that in batch the roster of a placed zone is fixed at the cast (except a `move: with_caster` zone, re-picked each caster turn), so the batch estimate is wrong in both directions: it counts members that would have walked out, and misses foes that would have walked in, and that the engine runs no agent clause: in a live fight the DM applies it.
