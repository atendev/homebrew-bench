# A spell entry may cap how many target ids a cast takes

Ticket 021 of the spell-testing map ([Target caps on non-attack spells](../../.plan/maps/spell-testing/tickets/021-target-caps-on-non-attack-spells.md)) decided this. Attack and Area effects state their own `target_count`. Every other effect took each id passed, so "up to three creatures" on Bless was left to the agent. A spell entry now has an optional `target_count`, and the engine enforces it on every cast path. The effect vocabulary does not change (ADR 0005).

## Considered options

- **A `target_count` on each effect that takes ids.** Rejected. The number belongs to the cast, not to one effect, and it would widen the effect vocabulary.
- **Enforce the cap in the live layer only.** Rejected. A stat block action in batch would still pass any number of ids.
- **Require every entry to name a cap.** Rejected. A homebrew file written before this stays valid.

## Consequences

- **Field.** `target_count: N` on the entry, with N at least 1. It caps the effects that take every id passed: saving throw, damage, condition, heal, forced move, counter spell, a timed modifier on a target, a teleport of a target, and temporary hit points when ids are passed. Attack and Area keep their own counts.
- **Parse.** The cap is checked at every cast level from the spell's level to 9. A cap below an Attack's count at any of those levels fails to parse. An entry with an Area effect takes no spell-level cap.
- **Absent cap.** With no `target_count` a cast takes every id passed, as before.
- **Refusal.** A cast whose id count is outside 1 to the cap at its cast level is refused with the cast card's sentence, on `bench action`, in batch and from any stat block action that casts. Nothing resolves and no slot or use is spent. In batch it is an error, not a skipped step. The cap counts the ids passed, never the caster.
- **Temporary hit points.** A temporary hit points cast with no ids lands on the caster. A capped cast needs at least 1 id, so that fallback cannot run on a capped entry.
- **Upcast.** `extra_targets` on an effect with no count of its own raises the cap by `count` for each slot above the spell's level. An entry with empty `effects` and `delayed` holds the rule with no index, since there is no effect to name; it is the only scaling rule that may name neither `effect_index` nor `delayed_index`, and it is refused on any entry with an effect or a delayed effect. An entry holds at most one cap-raising rule, whichever form, and the rule without a `target_count` fails to parse. Fly uses it (cap 1, one more target per slot above 3). Teleport stays uncapped: its caster-only cast passes no ids and a cap's floor is 1. Etherealness stays uncapped: it passes no ids at level 7 and its upcast targets scale 0, 2, 5 others, which is not linear. On an Attack or an Area it still raises that effect's own count. Cantrips get no target scaling.
- **Mixed entries.** When an Attack's own count is below the cap, the attack hits that many ids from the front of the list, and the card says so.
- **SRD entries.** Entries whose rules text names a creature count carry it. Magic Missile is capped at 1 because the engine applies every dart to every id; an agent clause covers splitting the darts with `bench override`.
- **Batch targeting is unchanged.** Tactics pass one id for every plan that is not an area, so a capped spell is under-targeted in batch as it was before.

This amends the **Targets** bullet of ADR 0022: a capped spell takes from 1 to its cap, whatever its effects.
