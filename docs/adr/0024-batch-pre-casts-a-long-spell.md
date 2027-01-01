# Batch pre-casts a long spell

A spell with a casting time of a minute or more can't be cast during a fight, so the spell lift diagnostic read every `casting_time: long` entry "not measured". Under `bench batch --test-spell`, the tested caster now casts it just before initiative and its lasting effects start at round 1.

- **Scope.** Only the tested spell, in the lift runner and the SRD spell baseline run that shares it. No flag: `casting_time: long` declares the pre-cast. Action and bonus-action spells with long durations are still cast in the fight, and a `long` spell in a monster stat block behaves as before, so the curve does not move.
- **Cast.** One slot of the row's cast level, in the spell arm only. No action is spent, no spell-cast window opens, and material costs are ignored.
- **What carries.** Temp HP, heals, and non-instant timed modifiers on the caster's side. A target-borne modifier that only harms (a negative add, subtracted dice, disadvantage, halving, speed 0, no reactions) is an enemy effect and is dropped, unless the same entry also has a helpful modifier or temp HP, which makes it that buff's drawback. `invisible` is the only condition that carries. A `summon` listed directly in `effects` carries too (below). Everything else needs an enemy and is dropped. A homebrew clause plays as its written standing assumption.
- **Targets.** A self-only entry lands on the caster. An area entry covers the caster's side. Any other entry takes up to its target count, 1 when it has none, ranked by the policy's buff valuation, ties to the caster and then the lower id. Temp HP and conditions have no valuation, so they tie.
- **Summons** (spell-testing ticket 202). The creature is on the field from round 1: directly after its summoner in initiative, on the summoner's roll (ADR 0026), at the summoner's range band to each enemy in both directions, and uncommanded if its command is a bonus action. A summon takes no target, so the target rules read the other effects only. A summon anywhere else, other than the `on_end` of a modifier that carries, would be dropped, so the pre-cast is refused with that reason and the row is never "not measured".
- **Initiative** (spell-testing ticket 242). The casts land after the order is rolled. A creature whose Advantage or Disadvantage on Initiative they change rolls the second d20 then, and it moves, with its summons, to its new place.
- **Clock.** The fight's clock starts at round 1. The first creature in initiative order gets the turn start it would otherwise lack, so `rounds: N` ends at the caster's Nth turn start in either position. A concentration spell holds from round 1 under the normal break rules.
- **Not measured.** A row whose entry leaves nothing on the caster's side at its cast level, and has no homebrew clause, is "not measured". All seven SRD `long` spells read this way.
- **Report.** A measured pre-cast row is placed like any row and carries a label: it is cast before every fight, costs no turn and is a best case, so its lift is not comparable with an in-fight spell's.
- **Live.** `bench start --pre-cast` casts a `long` spell the same way, with the same effects carried and the same clock. Either side may declare one and the user names the targets (ADR 0022).

## Considered options

- **An ambush model** that decides whether the party had time to prepare. Rejected: nothing in the panel says when a fight is expected, and any rate chosen would be the result.
- **A flag** to turn the pre-cast on. Rejected: a `long` spell has no other way to be measured.
