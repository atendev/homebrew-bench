---
id: 105
title: Sorcerous Burst exploding dice
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Are exploding dice (re-roll on the maximum die, capped by the spellcasting modifier) and a damage type the caster chooses worth adding to the closed effect vocabulary, and how would the effect express them?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [077 Build plain save-damage spells](077-build-plain-save-damage-spells.md) (report: ../assets/077-build-plain-save-damage-spells-report.md, Surfaced). Sorcerous Burst was left out of the eight modelled spells because the vocabulary cannot express it; a test pins its absence.

## Resolution

**Decision: add both to the closed vocabulary as two backward-compatible changes to `Damage` (a new optional `explode` field and a widened `type`), and model Sorcerous Burst with them.** Grilled in auto mode (main thread asks, sonnet grilling subagent decides); report: [../assets/105-sorcerous-burst-exploding-dice-report.md](../assets/105-sorcerous-burst-exploding-dice-report.md).

Why it is worth it:
- A caster-chosen damage type has four more offensive SRD uses (Chromatic Orb, Dragon's Breath, Glyph of Warding, Conjure Minor Elementals), and homebrew uses it often. The pick matters against Resistance and Immunity, which the tactics policy already scores per type. A fixed-type approximation is wrong against resistant targets.
- Without a cap, an exploding d8 averages 4.5 · 8/7 ≈ 5.14. Plain dice understate the cantrip by about 12%, and nothing in the vocabulary can add that back.
- The cost is small, and a per-die loop that `roll_dice` already has covers the rolling. The two changes:
  - `explode` is a new optional field, as `if_target` was.
  - `type` widens in place to accept either one type or a `choose` object. Every existing `"type": "fire"` still parses, and a fixed type still serializes the same way. Only the exported JSON schema shows the union.
  - No file that loads today changes meaning, so schema_version stays 1 under ADR 0005's additive exception. The engine gets a minor version bump.

**Chosen damage type.**
- Shape: `Damage.type` takes one type or `{"choose": [types...]}`. Load refuses an empty list or a duplicated type.
- One choice per cast. Every choice entry in one ability carries the same list (load refuses otherwise), and the chosen type applies to all of them and to every target.
- An `extra_dice` scaling rule that names a damage type may not point at a choice entry (load refuses). An unfiltered rule still finds the entry.
- Binding resolves the type first. Cantrip upgrade dice and `extra_dice` come next, then the exploding cap. After binding, everything sees a fixed type: resistance, scaling and logs. A test pins this order. It uses a level-5 caster whose cap differs from its dice count: upgrade dice join the pool the cap covers, but they do not raise the cap.
- Batch: the tactics policy picks one type per cast at plan time. It takes the type with the highest summed multiplier over the planned targets (Vulnerability 2, normal 1, Resistance 0.5, Immunity 0) and breaks ties by list order (ADR 0012 bullet).
- Live: `bench action ... --damage-type <type>` serves both sides, and monster stat-block actions with a choice too. Three cases are refused: a choice ability cast without the flag (the refusal lists the types), a type that is not in the list, and the flag on an ability with no choice. The cast card prints the list. There is no new prompt (ADR 0022 bullet).

**Exploding dice.**
- Shape: `Damage.explode: {cap: "spellcasting_modifier" | N}` with N ≥ 1. The trigger is always the die's maximum face. Load refuses a die with fewer than 2 sides, and `spellcasting_modifier` outside a spell entry. Homebrew with another trigger face or no cap is refused at intake (ADR 0021).
- Explosions chain: an explosion die that rolls the maximum explodes again, and counts against the cap.
- The cap is shared by every die of that entry in one damage roll: base dice, cantrip upgrade dice, `extra_dice` dice and a critical's doubled dice. A critical does not double explosion dice.
- Binding reads the cap from the caster's spellcasting modifier. A cap of 0 or less means no explosions.
- The SRD's "you can roll another d8" is optional, but the engine always takes it, and this is a disclosed simplification. An extra die adds at least 1 damage and costs nothing: no resource, no action and no risk. So taking it is the dominant choice for any caster, and no tactical line ever declines it.
- The ADR 0005 bullet and the cast card both state the rule. A live user who wants to decline an explosion has no flag for it. The agent applies that as an agent-side adjustment, the same as any narrative choice.
- The cap applies per damage roll the engine makes. For a single-target spell, that is the same as the SRD's per-cast wording. On a multi-target entry, each target's roll gets its own cap, and ADR 0005 discloses this. Any area spell with exploding dice comes back to design review before it is modelled.
- Each explosion is one more per-die draw from the actor's stream. With `pc_dice = ask`, it prompts as "<spell> explosion k of c (dN)", where k is the explosion about to be rolled and c is the resolved cap. The damage event carries `exploded: k`, the actual count. It is serialized only for an entry that has `explode`, where it can read 0, and it is skipped for every other entry, so logs without exploding dice are byte for byte unchanged. No extra draw is made without `explode` or a maximum roll. Two tests check this: a seeded Fire Bolt fight log stays byte-identical, and a cap-0 Sorcerous Burst draws exactly what a plain 1d8 draws.
- Tactics scoring uses the exact mean for n dice with s sides and cap c: (s+1)/2 · (n + Σ_{j=1..c} P(Binomial(n+j−1, 1/s) ≥ j)), plus the modifier. A pure function implements it, and a unit test checks it against brute-force enumeration at small n, s and c.

**Load-refusal tests**, one for each check:
- an empty or duplicated choose list;
- different lists on choice entries in one ability;
- a named `extra_dice` filter that points at a choice entry;
- `spellcasting_modifier` outside a spell entry;
- an exploding die with fewer than 2 sides;
- a literal `cap` below 1.

`dice` is always `NdM` already, so no flat-dice check is needed.

**Sorcerous Burst entry.**
- Level 0, action. One ranged attack, range 120, `target_count` 1. Damage is 1d8, magical, with `type: {"choose": [acid, cold, fire, lightning, poison, psychic, thunder]}` and `explode: {cap: "spellcasting_modifier"}`.
- The entry leaves the 077 absence test.
- The spell baseline is regenerated once, alone. The Sorcerous Burst cantrip-tier rows are reviewed after the regen. The monster baseline is untouched.

**Docs.**
- Engine minor version bump, schema_version 1.
- Two ADR 0005 bullets, one each in ADR 0012 and ADR 0022, and the CONTEXT.md terms "chosen damage type" and "exploding dice".
- No new ADR.

**Left out.**
- Chromatic Orb's leap on matching dice, surfaced as its own grilling ticket.
- Dragon's Breath, which waits on "Actions a spell grants while it lasts".

**Surfaced.**
- Build exploding dice, chosen damage type and Sorcerous Burst (task, regen; blocked by this ticket).
- Chromatic Orb leap on matching dice (grilling).

Timing: wall 8m, active 6m, user 0s, wait 2m, blocked 0s | setup 2m, grill 2m, audit 4m (2 rounds) | tools 63 (7 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 142k | cost $2.71 opus-5-5 + $0.12 sonnet-5-5 + $0.01 haiku-5-5
