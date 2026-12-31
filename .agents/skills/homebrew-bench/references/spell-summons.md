# Summon and repeat spells at intake

A spell that calls or conjures something, or gives the caster an action on later turns, belongs to one family. The entry's effects decide the family; there is no family field. Spell intake's other steps still apply.

| The text | Family | Write |
|---|---|---|
| Makes a creature with its own stat block (Summon Dragon, Animate Objects) | Creature summon | A `summon` effect, below |
| Lets the caster attack or force a save again on later turns, with no creature (Spiritual Weapon, Call Lightning) | Repeat attack | `repeat`, below |
| Lets the caster move a placed area with an action or a Bonus Action (Moonbeam, Flaming Sphere) | Granted move | A `zone` with `move`: read [spell-zones.md](spell-zones.md) in full |
| Puts a pack, spirit or pillar with no stat block in an area that acts on creatures (most Conjure spells) | Conjure zone | A `zone`: read [spell-zones.md](spell-zones.md) in full |
| Replaces a creature's statistics with another creature's (Polymorph, True Polymorph, Shapechange) | Form replacement | Nothing: refuse (spell intake step 1) |

## Creature summon

The entry holds one `summon` effect with `count`, `command` and `stat_block`. Copy the shape from `bench spell summon-dragon`; for several creatures, or one the caster must command, from `bench spell animate-objects`.

- **One variant per entry.** When the text offers forms, sizes or damage types, write one and keep each other choice as an agent clause. Ask the user which one when the text names no default.
- **Command.** `free` when the creature acts with no action from the caster. `bonus_action` when the caster spends a Bonus Action to command; until then the creature can only Dodge.
- **Numbers.** `count` and any integer in `stat_block` may be `{"calc": "..."}` over `cast_level`, `spell_attack_bonus`, `spell_save_dc`, `spellcasting_modifier` and `proficiency_bonus`, with `+ - * /` and parentheses. Division rounds down. Here the formulas replace step 2's `0` placeholders: an attack `modifier` is `{"calc": "spell_attack_bonus"}` and a save `dc` is `{"calc": "spell_save_dc"}`. A fixed number the text gives the creature, such as its own AC or damage, is written as the number. A caster needs a `spellcasting` block to cast a summon that holds a formula.
- **Stat block.** It is a monster stat block (`bench schema monster`) and needs `id`, `name`, `source`, `schema_version`, `size`, `type`, `alignment`, `armor_class`, `hit_points`, `speeds`, `ability_scores`, `initiative`, `proficiency_bonus`, `senses` (with `passive_perception`) and its `actions`. Write its Hit Points in `hit_points.average`, at least 1, with `dice` as `<average at the spell's level>d1`.
- **Abilities.** Write every ability in the template as `kind: modeled` with no `agent_clauses`. The loader refuses an `unmodeled` ability or one with `agent_clauses` there, because nothing asks for assumptions about a template. A creature sentence the effects cannot express goes in the spell's `agent_clauses`, naming the creature's ability.
- **Count.** A cast makes at most 10. A `count` that can pass 10 at the largest inputs is refused.
- **Upcast.** Put a higher slot's numbers in formulas over `cast_level`; `scaling` rules do not reach inside a template. A formula naming `cast_level` in `count` or `stat_block` counts as an upcast rule, so spell batch adds the upcast rows. An `upcast_clause` beside them holds only growth that no formula applies, or the live agent applies it twice.
- **Placement.** The cast takes no target ids, so leave out `target_count`. A `summon` is refused inside `delayed`, a `zone` or another summon.
- **Long cast.** A `casting_time: long` summon is pre-cast, and its creature is on the field from round 1. List the `summon` directly in `effects`, or in the `on_end` of a modifier that carries into round 1. A pre-cast refuses one anywhere else.

A summon leaves the fight at 0 Hit Points, when concentration ends, or when its caster goes down. The engine tracks no other duration, so on a non-concentration spell the creature stays until one of the others; flag that. A creature the text lets outlive its caster, as Animate Dead's does, still leaves with the caster; flag that too.

## Repeat attack

Set `"repeat": "bonus_action"` or `"action"`, whichever the later turns cost. `effects` run on the cast turn, and each later turn repeats them at the cast level, scaling included. Copy the effects' shape from `bench spell spiritual-weapon`, or `bench spell call-lightning` for an area. The cast card prints its cost on the `Repeat:` line.

- The spell must be `concentration: true`, with `attack` or `saving_throw` effects only, each alone or in an `area`, and no `delayed`.
- A repeat the entry cannot hold stays an agent clause: a non-concentration spell, later damage that differs from the cast's, or a rider of any other kind.
- A text whose cast turn does nothing, with attacks only later, still attacks on the cast turn in the engine. Flag it.

## Granted actions

A spell grants its caster an action through `repeat`, a zone's `move` or a summon's `command`. It takes at most one of `repeat` and an action or Bonus Action move. The other grants are not modeled as one:

| The grant | Write |
|---|---|
| The cast fires nothing and only readies an attack, usable on the cast turn (Flame Blade, Produce Flame) | An agent clause. A spell that does nothing else is refused (spell intake step 1) |
| A choice made again on each use, or "can't target a creature again if it saved" (Eyebite) | An agent clause: a repeat holds no `choose_one` and remembers no saves |
| An action that depends on what a creature wears or carries (Heat Metal) | An agent clause |
| A contest or forced movement (Telekinesis) | An agent clause |
| Dash, Disengage or another standard action as a Bonus Action (Expeditious Retreat) | Not `repeat`. Disengage: an `extra_action` modifier with `only: ["disengage"]` (see [batch-mode.md](batch-mode.md)), plus a clause that the text spends the Bonus Action. Dash and the rest: an agent clause |
| Moving a mark to a new target (Hex, Hunter's Mark) | An agent clause beside the on-hit rider |
| Choosing what an enemy does (Compulsion) | An agent clause |
| Something on the caster's turn that costs no action | Not a grant: a zone's `source_start_turn` or `source_end_turn`, or a `source_turn_start` modifier |
| A grant with no combat use (Mage Hand, moving an illusion, Arcane Eye, Levitate, Control Water) | An agent clause |

A rule about where the action can be aimed, such as under Call Lightning's cloud, is an agent clause too.

## Flags

Add each of these to step 3's `intake_flags`:

| Case | `note` says |
|---|---|
| You picked one variant | Which one, and that the others are agent clauses |
| You inferred `command`, the repeat's action or a creature number | What you read it from |
| The creature has sentences in `agent_clauses` | That batch plays the creature without them |
| The text lets the caster use the repeat on the cast turn | That the engine allows it from the caster's next turn |
| A granted action is not modeled | Which one, and that batch plays the spell without it |
| A non-concentration spell has its own duration | That the engine does not track it |
| The text lets the creature outlive its caster | That the engine removes it when the caster goes down |

Done when the card from `bench spell <id> --spell <file>` shows the `summon` effect or the effects to repeat, the file holds `repeat` for a repeat attack, every creature sentence is in the template or an agent clause, and each case above that applies has its flag.
