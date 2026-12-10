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
- **Batch fill.** Every batch plan fills a capped spell's targets up to its cap at the cast level (policy v11), for every caster on both sides, the tested spell and the panel alike, so the spell baseline and the tested spell are measured under one rule. The planners read the cap through `TargetCount::of` over `engine::cast_effects` at the plan's cast level, the same helper the refusal and the cast card use. Slot choice does not change: a base-level cast fills to its base cap and an upcast row to its own higher cap. A target that adds no value is never padded in, so a cast can take fewer ids than its cap.
  - `plan_for` (saves, damage and conditions on opponents) keeps its first target, then adds the next opponents in the same ranked order whose own value is above 0. The plan's value is the sum, with the kill bonus counted per target.
  - `modifier_plan` (buffs and debuffs) takes the best bearer as before, then each next bearer whose own score is above 0, in score order with ties to the actor, then allies, then opponents, each by lower id. The resource cost counts once.
  - `heal_plan` fills a revive with downed allies of positive revived threat, best first, then spills what cap is left into active allies missing HP, by HP restored descending, then id. A heal keeps its trigger (an ally below the heal threshold and likely downed) and fills with other active allies missing HP in the same order. A target that restores 0 HP is not added.
  - An uncapped spell keeps one id. A homebrew ability that mixes an Attack with an open effect also keeps one id in `plan_for`; no SRD entry does. Counted spells with no effects and the pre-cast of `long` spells are not filled by these planners.
  - The plan reason names every target and the count against the cap, as `bless on pc-a, pc-b, pc-c (3 of 3)`. A spell lift row for a capped spell reports target ids per cast as a diagnostic that changes no verdict.

This amends the **Targets** bullet of ADR 0022: a capped spell takes from 1 to its cap, whatever its effects.
