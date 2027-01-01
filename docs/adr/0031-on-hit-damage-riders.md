# A damage rider is a timed modifier that adds dice to a hit

Ticket 133 of the spell-testing map ([Build on-hit damage riders](../../.plan/maps/spell-testing/tickets/133-build-on-hit-damage-riders.md)) builds the vocabulary ticket 125 chose. Hex and Hunter's Mark add damage to every hit their caster lands on the marked creature. Before it, neither spell was modeled. The policy is v17 and the engine 0.1.84.

## Decision

- **The rider.** A timed modifier may target `extra_damage {dice, type, from, attack}` with change `none`. It holds its damage the way `extra_action` holds `only`. `from: source` is a **mark**: the modifier sits on the marked creature and fires when the modifier's `source` hits it. `from: bearer` sits on the attacker and fires on each of the attacker's hits. Endings come from the existing rules: the source's concentration ends, the bearer leaves the encounter, or the encounter ends. A mark follows its creature, because the engine has no positions.
- **When it fires.** Only on a hit with an attack roll that the rider's `attack` filter matches, unless the mark sets `spell_damage` (below). Saves and areas never trigger a rider without it. It fires on every hit. Its dice roll with the hit, double on a crit, and get their own `adjust_damage` call per damage type, so resistance reads each type. `Scaling::ExtraDice` with its `damage_type` reaches the rider's dice. A hit on a creature at 0 HP still carries the rider, because a dying creature takes the damage as death-save failures.
- **Spell damage (ticket 168, from 120).** A `from: source` mark may set `spell_damage: true` (Bestow Curse); `from: bearer` is refused. The mark then also fires when a spell of its source damages the bearer without an attack roll, whatever its `attack` filter. An attack roll's hit carries it once, as above. Other spell damage carries it once per target per resolution: one cast, one repeat, one zone moment, one delayed effect or one repeat-save tick. A repeat-save record stores whether a spell made it. The damage must be above 0 after halving and resistance. The mark's dice are never halved by a passed save and never trigger it again. A save that no spell makes, such as a breath weapon, never triggers it.
- **Order.** The attack's own damage rolls first, then marks, then `from: bearer` riders. The fixed order keeps rolls and log lines stable on replay (ADR 0007).
- **Filters.** `AttackFilter` gains `weapon` (an attack roll that no spell makes) and `melee_weapon` (a weapon attack that is a melee roll against its target). The engine passes whether a spell makes the roll (a cast, a repeat, a zone moment or a delayed effect), so an attack a spell makes never counts. Unarmed strikes and monster natural attacks count, and a thrown weapon at range matches `weapon` only. Hex and Hunter's Mark use `any`, so Fire Bolt and other spell attacks trigger them.
- **Entries.** `hex` is a Bonus Action concentration spell with a 1d6 Necrotic mark and Disadvantage on the target's Strength ability checks (Strength is fixed because escape checks read it; the ability choice is an agent clause). `hunters-mark` is the same shape with 1d6 Force; its Perception and Survival advantage is an agent clause. Longer durations from higher slots live in `upcast_clause` only.
- **Policy v17 (ADR 0012).** A mark cast is valued as the rider's average, crit-weighted and after resistance, times expected matching hits per round on the target, times min(buff horizon, rounds the target is expected to stand), times the chance concentration holds. A turn whose best Bonus plan casts a mark takes it before the Action. The policy holds back a concentration cast while the caster's concentration still holds a modifier on a creature above 0 HP, a condition concentration holds on a standing opponent (spell-testing ticket 237; before it, any condition the caster had put there), or an Invisibility concentration holds on the standing caster or ally (spell-testing ticket 280); otherwise it may cast. This last rule is general, for every concentration spell. The baselines and the standard caster blocks are regenerated.

## Known biases

- A `spell_damage` mark is valued on the casts of the caster's best Action only, so zone moments, delayed effects, repeats and repeat-save ticks read low (ADR 0012).

- A Hex or Hunter's Mark never moves after its target drops. The caster recasts under the recast rule, which costs a Bonus Action and a slot, so the pair reads low. Moving a mark reuses the repeat grant (ADR 0030) and is a follow-up build (ticket 094's follow-up).
- The policy values a `melee_weapon` rider by whether the attack has a reach, not by where the plan stands, so a thrown weapon at range that also has a reach reads as melee. No shipped entry uses `weapon` or `melee_weapon`, so no baseline reads it, but a homebrew entry that uses `melee_weapon` on a thrown weapon with a reach would be valued as melee.
- Divine Smite is not built here. It needs the own-hit window and stays a later build.

## Considered options

- A separate mark effect variant: rejected because the engine would have two readers for one idea.
- Reusing `damage_rolls`: rejected because it carries no damage type and nothing reads it.
- Free mark moves at a kill: rejected because they skip the Bonus Action.

**Ticket 150.** A mark is valued on any creature the caster's Action plan goes at, not only the top-ranked opponent. That plan is the ready Action whose strike does the most expected damage this round, the first listed on a tie (summon, zone and buff plans sum later rounds, so they are not read; when no strike reaches anyone it is the Action that would hurt the top-ranked opponent most, on that opponent), and the mark on one of its targets counts that Action's hits on that creature. A mark still sits on one creature, so hits on the other targets add nothing to it. A plan that reads a mark while this plan is being found reads it as worth nothing. The `marks` feature epoch is 1.

**Ticket 169.** One firing of a turn-start modifier that a spell made is one resolution, so a `spell_damage` mark fires once on it.
