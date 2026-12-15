# Summoned combatants

A spell that calls a creature (Summon Beast, Summon Dragon, Animate Objects) used to be an agent clause: the live agent added a combatant by hand and batch could not play it. A `summon` effect now makes real combatants from an inline stat block, so they soak hits, act on the summoner's side and show up in the lift diagnostic. The source decision is the summon and conjure spells report (ticket 081). This ADR covers the engine and live mode. Spell entries, the planner's valuation and the conjure zones are separate tickets.

- **Template.** `summon: {count, command, stat_block}` holds the stat block inline. A number in it, or the count, may be a `{calc}` formula over the cast level, spell attack bonus, spell save DC, spellcasting modifier and proficiency bonus, rounding division down. The loader refuses any other reference and any result that is not an integer. It resolves the template at the lowest and the highest inputs (proficiency bonus 9) and checks the highest count against the cap. The entry's fingerprint covers the template.
- **Cap.** At most 10 combatants per cast, clamped at cast time. The cap is per cast, not per fight, so a second cast adds its own. No hit point cap: the round cap bounds runtime.
- **Place.** A summon joins the summoner's side directly after the summoner in initiative order, after the summoner's existing summons, with the summoner's initiative and no roll. It is Near to everyone and engaged with nobody, and acts in the round it appears. `Summon.spell_id` is not part of the entry: it is a serde-skipped field the engine fills when the cast commits, and it lives on the combatant as `SummonLink.spell_id`.
- **Command.** `command: free` summons are always commanded. A `bonus_action` summon acts only after its summoner spends a Bonus Action on the built-in `command` action, which commands every summon of that cast and lasts one summon turn. An uncommanded summon may only take the built-in `dodge`. The engine refuses any other action with "command first or Dodge". The batch policy returns no plan for an uncommanded summon, so it dodges. Dodge is a logged no-op that spends the action: the engine has no Dodge condition to apply.
- **Vanished.** A summon at 0 HP, when its spell ends or concentration breaks, or when its summoner is down or removed, takes the terminal state `Vanished` at 0 HP, with its conditions and engagements cleared. It is never Dead or Unconscious, so it makes no death saves and is never a casualty. `EndState::is_gone` covers Dead and Vanished wherever a gone creature must not be reached.
- **Win check.** Batch ignores summons: a side with only summons standing has lost. `pc_deaths` needs no change, since a summon is never Dead, and role warnings skip summons so a summon cannot stand in for a party role.
- **RNG.** One stream. Placing a summon draws nothing, and a summon's own turns draw in turn order. A fight with no summon draws as it did before, which a test pins.
- **Control.** Batch: the policy plays a summon on the summoner's side. Live: the agent drives monster summons and the user drives party summons, who take the user's dice under `--pc-dice ask`. The public digest names each summon's summoner, spell and command state.
- **Credit.** A summon's damage and healing credit the spell that made it, per cast, in the lift diagnostic. Side totals include summons.

## Considered options

- **A damage rider** in place of a combatant. Rejected: hit point soak and the Dodge-when-uncommanded cost are the summon's value.
- **Referencing a monster file** for the creature. Rejected: the numbers scale with the cast, and the entry's fingerprint must cover what it summons.
- **Dead or Unconscious** at 0 HP. Rejected: a summon makes no death saves and must never count as a casualty.
- **A Dodge condition.** Rejected for now: nothing else in the engine applies one, so Dodge is a logged no-op that spends the action. A later ticket may give Dodge an effect.
- **A cap per fight.** Rejected: it would make a second cast fail for a reason the caster cannot see. The per-cast cap is checked at the largest inputs when the entry loads.
