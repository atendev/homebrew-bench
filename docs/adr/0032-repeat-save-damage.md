# Repeat-save damage rides on the save's repeat-save group

Ticket 141 of the spell-testing map ([Build repeat-save damage](../../.plan/maps/spell-testing/tickets/141-build-repeat-save-damage.md)) builds the vocabulary ticket 106 chose. Weird, Phantasmal Killer and Conjure Elemental deal damage each time the target fails its repeat save. The policy is v18 and the engine 0.1.85. It adds no entries and moves no baseline.

## Decision

- **The key.** `SavingThrow.repeat_damage: [Damage]`. It is read only from the `RepeatSaves` rules vintage on (ADR 0005). The loader refuses an empty list, a written `repeat_save`, and a save with no direct `until_save` condition or timed modifier in `on_failure`. Those elements must take the save's DC (no written `dc`), share one save ability, and share one `source_ability`.
- **Once per group.** The damage is dealt once each time the group's repeat save fails, however many instances the group holds. A failed save leaves a `RepeatDamage` record on the bearer, keyed by bearer, source, `source_ability`, save ability and stored DC. A new cast of the same group replaces it. A record is dropped when its group ends (a passed save, or for a `save_count` group enough successes) or holds no instance.
- **Moment.** At the repeat-save moment, after every group has rolled and the passed groups have ended. Each failed group deals its damage in group order through the ordinary damage path: resistance, concentration saves, down states. A repeat save the bearer fails with no record deals nothing. A bearer that is down, or goes down on an earlier group, takes nothing from later groups. A `repeat_damage` event is logged first for each failed group, with no pending prompt.
- **Live dice.** The damage rolls through the source's dice: under `--pc-dice ask`, a player character or party summon source takes entered faces and marks the event; otherwise the engine's stream is used.
- **Upcast.** `extra_dice` reaches the repeat damage and the landing damage, each in its first entry of the rule's type (an untyped rule takes the first entry), when the die size matches (ADR 0014). An entry with no landing damage grows its repeat damage alone. The loader refuses extra dice that fit neither.
- **Planner (policy v18, ADR 0012).** A failed save is worth its landing value plus average repeat damage times the sum of p^k over the buff horizon, times the chance of failing the first save. p is the chance the repeat save fails, times the chance concentration holds when the direct `until_save` is concentration-tied. The horizon is cut to the rounds left. Before the `RepeatSaves` rules vintage the value is 0.
- **Not modeled.** Conjure Elemental's start-of-turn save is approximated by the same repeat-save moment (ticket 054). Hideous Laughter's damage-triggered repeat save (ticket 122) sees repeat damage as ordinary damage, with no cross-blocking.

## Known biases

- The planner prices the repeat damage at the first repeat-save moment of each round and ignores a bearer that dies before it.
- A condition that never lands (an immune target) leaves no record, but a record left by a condition ended some other way waits for the next repeat save to be dropped.

## Considered options

- Folding the expected dice into the landing damage: misprices the spells this tool exists to price.
- A key on `Duration::UntilSave` or a new Effect variant: deals the damage once per instance, or reopens ADR 0005.
- A general Effect list in place of a Damage list: no SRD case needs more.
