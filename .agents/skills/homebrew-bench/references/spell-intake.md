# Spell intake

Spell intake turns a pasted homebrew spell into a spell entry: one JSON file that `bench` reads from `--spell <file>`. The user reviews the entry before any batch run or live fight casts it. Work the four steps in order. Each ends on a check; finish it before you move on.

## 1. Refuse or accept

Read the whole text first. When it gives no level, ask the user for one before you write anything. Write no entry when one of these holds, and give the user the message:

- **No effect in the vocabulary.** Nothing in the spell maps to an effect in `bench schema spell`: "<Name> has no effect the engine can run, so I wrote no spell entry."
- **No combat effect.** The spell does nothing in a fight, such as a ritual or a social spell: "<Name> has no combat effect, so I wrote no spell entry. In live mode I can still play it as agent judgment."
- **Form replacement.** The spell swaps a creature's statistics for another creature's, as Polymorph, True Polymorph and Shapechange do: "<Name> replaces a creature's statistics, and form replacement is not modeled, so I wrote no spell entry."
- **No level.** The text gives no level and the user doesn't confirm one when you ask: "The text gives no level for <Name> and you didn't confirm one, so I wrote no spell entry."
- **SRD id.** The id is an SRD spell id. Pick a kebab-case id from the spell's name and check it with `bench spell <id>`: `not_found` means it is free. When the name gives an SRD id, such as a homebrew Fireball, propose a distinct one, such as `fireball-variant`. If the user keeps the SRD id: "<id> is an SRD spell id, so I wrote no spell entry under it. Pick another id."

- **Growing spell outside the fold.** The spell's damage grows while it is held and it does not match the fold pattern below: "<Name> grows while it is held, which the engine cannot run, so I wrote no spell entry. In live mode I can still play it as agent judgment."

**Fold pattern** (ADR 0005, "Folded mechanics"). A growing spell is accepted only when all four hold: it grows by a fixed number of dice as the caster's turn ends; it explodes only when the spell ends, as an area where each creature saves and the spell does nothing else; the caster can end it at any time with no action; and one growth step adds no more than one-tenth of the base damage (1d6 on 12d6 passes, 1d6 on 8d6 does not). Fold exactly one step into the base dice and keep `concentration: true`. Write agent clauses saying that the explosion resolves at the cast, what that assumes about ending Concentration between turns, and that holding longer is given up. Flag the folded dice, and ask the user to approve the fold by name at review. `delayed-blast-fireball` is the model.

A partly modeled spell is accepted: the effects carry what the vocabulary expresses, and every other sentence becomes an agent clause.

Done when the spell is refused with its message, or accepted with an id that `bench spell <id>` reports as `not_found`.

## 2. Write the entry

Write the file to `./.bench/spells/<id>.json` unless the user names another path; `bench` reads only the path you pass it.

- Read the schema with `bench schema spell`. To copy the shape of an attack, save, area or scaling rule, print a similar SRD spell's cast card: `bench spell <srd-id>` shows its effects.
- A spell whose text puts each creature in a shaped area, such as "each creature in a 20-foot-radius Sphere", gets an `area` effect with that shape and origin. Copy the shape of `fireball` or `cone-of-cold` from its cast card, never a plain save. When the caster picks who in the area is affected ("each creature of your choice"), add `"spares": "chosen"` beside `origin`; an area takes no other `spares` value.
- A spell whose area stays and acts again at later moments, or an aura that follows its caster, is a `zone` (ADR 0025). Read [spell-zones.md](spell-zones.md) in full before you write it: it covers moments, `spares`, `escape`, moving and held zones, and the zone intake flags.
- A spell that calls or conjures something, or gives the caster an action on later turns (a new attack, or moving its area), takes a `summon`, a `repeat`, a `zone` or an agent clause. Read [spell-summons.md](spell-summons.md) in full before you write it.
- Fill every field from the text: `id`, `name`, `level` (0 for a cantrip), `casting_time`, `concentration`, `effects`, and `repeat`, `scaling`, `delayed`, `agent_clauses` and `upcast_clause` when the spell has them. Set `source` to `homebrew` and put the user's text verbatim in `pasted_source`.
- `casting_time` is `action`, `bonus_action`, `reaction`, or `long` for 1 minute or more.
- Leave the caster's numbers to the engine (a summoned creature's stat block takes formulas instead: see [spell-summons.md](spell-summons.md)): set every saving throw's `dc` and every attack's `modifier` to 0, and the engine adds the caster's save DC and attack bonus from its stat block's `spellcasting` block. A fixed number in the text, such as "DC 15" or "+7 to hit", stays out of the entry. Flag it. If the user keeps it at review, add it as an agent clause, never as an engine value.
- Write durations by what the text says. "1 round" and "until the start of your next turn" are `rounds: 1`, which ends when the caster starts its next turn. "Until the end of its next turn", said of the target, is `until_end_of_next_turn`. "Until the end of your next turn" or "until the end of the caster's next turn", said of an effect on another creature, is `until_end_of_source_next_turn`, with no flag. "Until the end of your turn" said of another creature is `until_end_of_source_turn`. Choose by who the text names: "your", "the caster's" or the using creature's name means a source unit, and "its" or "the target's" said of the bearer means the bearer unit (`until_end_of_next_turn`, `until_end_of_turn`). The source units run with no setting, and with no source in the initiative order they end once one round has passed.
- Damage or another effect that happens later goes in `delayed`, each with a `delay`, a `trigger` and the `effect` (`effect_index` names the effect its trigger reads, 0 by default). "At the end of its next turn", said of the target, is `until_end_of_next_turn`. Something that happens right after the hit or the miss, such as an explosion, is `instant`. A set number of the caster's turns later is `rounds: N`. No other `delay` is accepted, and only an `instant` effect may be an `area`. "On a hit" is `trigger: hit`, "on a failed save" is `trigger: failed_save`, and an effect that happens either way is `always`. When the text does not say which, pick one and flag it as inferred. Upcast dice on the later effect take their own scaling rule with `delayed_index` in place of `effect_index`.
- A condition or modifier that a repeat save ends takes `{"until_save": {"ability": "wis"}}`, with the spell's id as `source_ability` on every effect one save should end together. Put it directly in the saving throw's `on_failure` list and it takes the caster's save DC. Anywhere else the entry loads only with a written `dc`. The engine rolls it at the end of each of the target's turns. A text with another timing ("at the start of each of its turns", "each time it takes damage", "at the end of its next turn") keeps that repeat save as an agent clause, not `until_save`.
- A concentration spell whose text also ends the spell on a successful repeat save ("it can repeat the save at the end of each of its turns, ending the spell on a success") uses `until_save` with `"concentration": true`: `{"until_save": {"ability": "wis", "concentration": true}}`. The effect then ends on concentration loss or on that save. The repeat save rolls whenever `until_save` rolls (`settings.end_of_turn_repeat_saves` sets the turn hook), so write no timing of your own. The flag on a non-concentration spell is refused at load. Other repeat triggers (Dominate Person's damage) stay agent clauses. The one exception is a fleeing creature, below.
- "Must take the Dash action and move away on each of its turns" is `"while": [{"target": "actions", "change": "none"}]` on the condition. Its duration is the text's repeat save if it has one (`until_save`, with `concentration` when the spell has it), even a save the text allows only out of the source's line of sight, as `fear` does. With no save, when the text ends the effect on distance or line of sight, it is `until_end_of_next_turn`. A text with a fixed duration keeps that duration. Put the movement, and any line-of-sight limit on the save, in `agent_clauses`. Flag an inferred duration, naming which of these cases it used, and have the user confirm it.
- "Choose one of the following" takes `{"choose_one": {"options": [{"id": "blinded", "effects": [...]}, {"id": "deafened", "effects": [...]}]}}`. The caster picks one option per use, every target gets the same one, and listing order breaks ties in batch, so keep the text's order. Each option is checked as if its effects were written in the element's place. Under an `area` each option holds exactly one effect. Refused: fewer than two options, an empty or repeated id, an empty option, a choice inside another choice, a zone, `delayed`, `on_end` or a Hit Point band, two choices in one use, scaling on a choice element, and a `casting_time: reaction` spell. A choice the engine rolls or a creature makes (not the user) stays an agent clause.
- A spell that tells its target what to do is written by what its text does to the target's turn. Flag each reading below as inferred, so the user confirms it. Copy `command`, `compulsion` or `dominate-person` in `data/spells/effects.json`.
  - A fixed order that costs the turn ("halts", "grovels") is a `timed_modifier` with target `actions`, change `none` and `until_end_of_next_turn`, plus `speed` `{"set": 0}` when the target also can't move.
  - A menu the caster picks from once, at the cast, is a `choose_one`. A menu picked again on each turn is refused, or its orders become an agent clause.
  - The caster ordering the target's whole turn is `while: [{"target": "controlled", "change": "none"}]` on the Charmed condition. Copy `dominate-person`.
  - Forced movement in a direction is an agent clause.
  - A fixed order to attack ("attacks its nearest ally") is an agent clause, or the spell is refused. It is never the caster choosing the turn.
  - A free-form request such as Suggestion gets no new key.
- One hit of two damage types ("2d6 fire damage plus 1d8 cold damage") is one damage event. In an attack's or a save's `damage` list, write one entry for each type. As a `damage` effect of its own (in `on_failure`, a band or `otherwise`, or `delayed`), write the first type and put the others in its `plus`: `{"damage": {"dice": "2d6", "type": "fire", "plus": [{"dice": "1d8", "type": "cold"}]}}`. Sibling `damage` effects are separate events, as with darts. `plus` belongs only on a `damage` effect; inside a `damage` list or another `plus` it is refused, as is any other unknown key on a damage entry. An upcast `extra_dice` grows the entry of its `damage_type`, else the first.
- A Hit Point threshold takes `{"hit_point_bands": {"bands": [{"max": 100, "effects": ["dies"]}], "otherwise": [...]}}`, which applies the first band whose `max` is at or above the target's current Hit Points (temporary Hit Points do not count), else `otherwise`. "N or fewer" is `max: N`, "fewer than N" is `max: N-1`, and "N or more" goes in `otherwise`. `dies` is the instant kill, in a band, `otherwise` or `on_failure`. Behind a saving throw the bands go in `on_failure`, and the save's `damage` stays empty: damage moves into `on_failure` before the bands or into `otherwise`. A repeat save inside a band needs a written `dc`. Refused: a band inside a band, bands in a zone, `on_end` or `delayed`, and scaling on a bands element. `hp_gate` is refused. Bloodied, percentage and Hit Point maximum thresholds stay agent clauses (no fixed number to read), and so does a save that deals half damage on a success and also has bands.
- A creature sent out of the fight (banished, sent to another plane) turns on one question: can it come back within 20 rounds? Yes: it is sealed off, which the engine does not model yet, so refuse the spell. No: `{"vanishes": {"creature_types": ["celestial", "elemental", "fey", "fiend"]}}`, with the types the text names (leave the key out when it names none), in a Hit Point band, in `otherwise` or directly in a save's `on_failure`. It leaves the fight without dying. A `dies` band comes before it. "If it isn't there already" about a home plane is assumed true; say so in an agent clause, and in live, when the fight is on that plane, put the creature back by override (end state, Hit Points and conditions). Leaving by choice (Plane Shift, Teleport, fleeing) stays an agent clause resolved with `bench remove`.
- A spell that grapples on a hit or a failed save takes `{"grapple": {"escape_dc": 14}}` there, with the keys [batch-mode.md](batch-mode.md) lists. `escape_dc` is a number: a grapple that uses "your spell save DC" has no key, so refuse the spell.
- A condition the target must already have ("one Frightened creature", "a creature Grappled by it") takes `"target_has": {"any_of": ["frightened"]}` on the saving throw; add `"from_actor": true` when the text says the user caused it. A creature without it takes no save. Paralyzed, Petrified, Stunned and Unconscious count as Incapacitated, and Unconscious counts as Prone. "Drops to 0 Hit Points" is `drop_to_zero`, allowed where `dies` is: a party member falls Unconscious where `dies` would kill. If nothing the engine models can land the condition, warn the user that the save will never be rolled. "Isn't already Charmed", Bloodied, "doesn't have all its Hit Points", "has 0 Hit Points" and "willing" stay agent clauses.
- "The target has Advantage on the save if you or your allies are fighting it" takes `"advantage": "fighting"` on the saving throw, not a clause. The target then rolls with Advantage when it is on another side than the caster, on that save only and not on a repeat save.
- "The next time it would drop to 0 Hit Points, it drops to 1 instead" (Death Ward) is `{"timed_modifier": {"target": "death_ward", "change": "none", "duration": {"hours": 8}}}`, with the spell's own duration. One ward also negates the next `dies`, is spent by either, and never takes `ends_on_damage`. The engine applies it at the drop, before Undead Fortitude and Relentless Endurance. A ward without the instant-kill half, or one whose spell has other effects that end with it, says so in a clause.
- When the text names how many creatures the spell takes ("a creature", "up to three creatures"), write that number as the entry's `target_count`. The engine then refuses a cast with more ids, or none. Leave it out of an entry with an area effect, whose own `target_count` governs, and never set it below an attack's `target_count`.
- Write a bonus with a die and a number ("+1d4+1 to saves") as two modifiers on the same target, one `add_dice: "1d4"` and one `add: 1`; both apply. A permanent bonus to all saves that should reach death saves but is written into a stat block's `saving_throws` totals does not reach them, so flag it.
- Never write a `roll_modifier` in a spell: the engine refuses the entry and names the path. Advantage or Disadvantage from a spell is a `timed_modifier` with `change: advantage` or `disadvantage`; a lighting-gated sentence goes in `agent_clauses`. Disadvantage on the target's attacks against the caster only, and extra damage on the caster's spells as well as hits, have their own keys: `attack_rolls_against_source` and `spell_damage` (see `batch-mode.md`).
- A spell that acts on its target at the start of each of the target's turns is a `timed_modifier` with target `turn_start`, change `none` and an `on_turn_start` list; `"forced_dodge"` in that list is "must take the Dodge action". The keys are in `batch-mode.md`.
- A spell that acts on its target on each of the caster's turns takes `source_turn_start` instead, and a check that ends it is the modifier's `escape`. The keys are in `batch-mode.md`.
- A spell that makes a creature roll a die each turn to decide what it does is a `timed_modifier` with target `behavior_table: {die, rows: [{from, to, behavior}]}` and change `none`. `behavior` is `nothing`, `move_away`, `attack_random` or `normal`, and the rows cover the die once each. Refuse a table with any other behavior. Blocked Bonus Actions and Reactions are separate `bonus_actions` and `reactions` modifiers, change `none`, on the same duration. Copy `confusion` in `data/spells/effects.json`.
- Each sentence the effects cannot express goes in `agent_clauses`, verbatim. Never drop one.
- Set `must_see` when the text asks the caster to see: `"target"` for "a creature you can see", `"point"` for "a point" or "an unoccupied space you can see". A teleport to a space the caster must see takes `"needs_sight": true` on the `teleport` effect instead of `"point"`. A sight clause about a side part, such as a later move or a passenger, takes `"nothing"` and stays an agent clause. "See or hear" takes no key, since the engine has no hearing. A file whose text says "you can see" or "you see" is refused until it states one of these.
- Set `target_sees` on the saving throw when the text asks the target to see: `"user"` for "that can see you" or "that can see it" (the caster), `"effect"` for "who can see the pattern". No loader check catches a missing one. "See or hear" and a sight need on an effect with no save stay agent clauses.
- An upcast with a per-level amount goes in `scaling`, one rule per effect it changes (`extra_dice`, `extra_modifier`, `extra_targets`, `extra_effects`). "One additional creature per slot level" is `extra_targets`; on an effect with no `target_count` of its own it raises the spell's `target_count`, which the entry must then have. An entry with no effects and no delayed effects whose upcast adds targets ("one additional creature per slot level") writes the rule with no index: `target_count: N` plus `"scaling": [{"per_slot": {"extra_targets": {"count": 1}}}]`, and flags an inferred count in `intake_flags`. No other rule may omit its index. Put upcast text that `scaling` cannot express in `upcast_clause`, verbatim.
- Dice and modifier rules reach the named effect and everything nested below it. An `extra_dice` rule with a `damage_type` grows only dice of that type, and never healing or temporary Hit Points; name the type when the text does. Without one it grows every effect whose first damage entry, healing or temporary Hit Points has that die size, so it cannot reach a later damage entry. A nested heal with no dice never gains them. A rule that grows nothing is refused. Text no rule can express, such as two nested fire dice of one size where only one grows, goes in `upcast_clause`, with no rule for the same text.
- The engine grows a cantrip's damage dice on its own at caster levels 5, 11 and 17 (two, three and four times the dice). A cantrip that grows some other way keeps its growth sentence as an agent clause.
- A reaction spell's trigger belongs on the stat block that casts it (see `live-mode.md`). When the trigger is outside the engine's two, being hit by an attack roll and an enemy casting a leveled spell, put the trigger sentence in `agent_clauses`. On a spell-cast trigger, copy a "within N feet" of the reactor into `within_feet` (see `batch-mode.md`).

Done when every field the text supports is filled and every sentence of `pasted_source` is either in the effects or in `agent_clauses` or `upcast_clause`.

## 3. Flag

Write an intake flag, a `path` into the entry and a `note`, for each of these. None blocks.

- A value inferred rather than read: save ability, damage type, duration, target count, level, concentration, cast time.
- Wording with no standard rules reading.
- Damage outside the DMG Spell Damage table (Dungeon Master's Guide, Creating a Spell). Average damage near one of these is on the guideline; a spell with no damage on a successful save may run 25 percent higher. Name the table in the note.

  | Level | One target | Multiple targets |
  |---|---|---|
  | Cantrip | 1d10 | 1d6 |
  | 1 | 2d10 | 2d6 |
  | 2 | 3d10 | 3d6 |
  | 3 | 5d10 | 6d6 |
  | 4 | 6d10 | 7d6 |
  | 5 | 7d10 | 8d6 |
  | 6 | 10d10 | 11d6 |
  | 7 | 11d10 | 12d6 |
  | 8 | 12d10 | 13d6 |
  | 9 | 15d10 | 16d6 |

- A cantrip whose text gives no damage growth. Say the engine grows it at levels 5, 11 and 17 anyway.
- An upcast with no clear per-level amount.
- A `must_see` of `"nothing"`: say why the cast needs no sight.
- A cast that needs sight whose repeat doesn't. The engine holds each repeat to the entry's `must_see`, so a Blinded caster is refused it.
- A `bonus_action` or `reaction` cast time, since the batch tactics policy may not cast the spell as written.
- A fixed DC or attack bonus left out of the entry.
- Zone text the engine cannot run or reads differently: see the flag table in [spell-zones.md](spell-zones.md).
- A summon or repeat case in the flag table of [spell-summons.md](spell-summons.md).

Write the flags into the entry's `intake_flags`, a list with one object per flag. Leave flags out of `notes`.

```json
"intake_flags": [
  { "path": "effects.0.saving_throw.ability", "note": "inferred Dexterity; the text says \"dodge the flames\"" }
]
```

Neither `path` nor `note` may be blank. Leave the key out when there are no flags. `path` may name a field the entry leaves out, such as `scaling` on a cantrip with no damage growth.

An older entry may hold flags in `notes`, one `<path>: <note>` per line. Whenever you rewrite such a file at intake or review, move each of those lines into `intake_flags` and delete it from `notes`, so each flag lives in one place. Drop `notes` once it is empty. The move changes the entry's fingerprint.

Done when every inferred value and every item above has a flag in `intake_flags`, and `notes` holds none.

## 4. Validate and review

Run `bench spell <id> --spell <file>`. It parses the file and prints the cast card. Fix every error it reports, such as an unknown key or an SRD id, and run it again until it returns `ok`.

Then show the user a review table:

- Every field with its value and whether you read it or inferred it.
- Every agent clause and the upcast clause, verbatim.
- Every intake flag. The card prints each as a `Flag: <path>: <note>` line.
- The card's target line, which says how many target ids `bench action` takes.

Ask the user to confirm an inferred level by name. The user confirms, corrects in chat, or edits the file. After each change, run `bench spell` again and show the table again.

Done when the file validates, the user has confirmed the table and any inferred level, and every fixed number they chose to keep is an agent clause. Then go on to what the user asked for: a batch test continues in [spell-batch.md](spell-batch.md), and live mode passes the file to `bench start --spell`.
