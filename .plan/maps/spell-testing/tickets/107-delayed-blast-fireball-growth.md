---
id: 107
title: Delayed Blast Fireball growth
type: grilling
mode: HITL
status: open
blocked_by: []
claimed: true
---

## Question

Is damage that grows each turn the spell has not ended worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [077 Build plain save-damage spells](077-build-plain-save-damage-spells.md) (report: ../assets/077-build-plain-save-damage-spells-report.md, Surfaced). Delayed Blast Fireball was left out of the eight modelled spells because the vocabulary cannot express it; a test pins its absence.

## Resolution

No. Growth does not join the closed vocabulary now. Delayed Blast Fireball is modelled with the existing vocabulary by folding one growth step into its base dice, and that fold becomes a written rule in ADR 0005.

**The entry.** `delayed-blast-fireball`, level 7, action, `concentration: true`: one area effect, a 20-foot sphere from `target_point`, wrapping a Dex `saving_throw` with 13d6 magical fire and `half_on_success`, landing at cast. Scaling: `extra_dice 1d6` per slot above 7 on effect 0.

**Why 13d6.** RAW the bead grows 1d6 as the caster's turn ends, and the caster can end Concentration at any time with no action. The best play is to cast, let the cast turn end (12d6 becomes 13d6), and end Concentration immediately after that turn ends, before the next turn begins. That is a 13d6 explosion with no delay. Holding longer trades a full round's delay on the whole explosion for 1d6 more (about 3.5 of 45.5 average, 8% per target), and concentration loss or the caster going down detonates the bead anyway. This is reasoning, not a measured result: the batch policy (ADR 0012) has no voluntary end of concentration at all, so today it can neither hold nor detonate at will, and no run compares hold lengths. The fold picks the detonation the argument above favours; the build's lift row measures the folded spell, not the hold. The fold prices that best play; what it gives up is the hold-for-more option.

**Why `concentration: true`.** Casting it ends the caster's other concentration spell, a real RAW cost. Afterwards the caster concentrates on an entry that holds nothing: a failed save ends nothing and replacing it should cost 0. The build tests that; if the planner prices the empty hold above 0, the build stops and surfaces it instead of flipping the flag.

**Agent clauses** (disclose the fold, ADR 0005):
- The engine resolves the explosion at cast with one growth step folded in: the bead grows as the cast turn ends and the caster ends Concentration immediately after that turn ends, before the next turn begins. This relies on the reading that a no-action act can fall between two turns; a DM who rejects it should treat the fold as a house ruling.
- The damage lands during the cast action, slightly early; only the caster's leftover movement and Bonus Action that turn sit in the gap, and no other creature acts in it.
- In the folded case the bead has already exploded, so the touch-and-throw rule does not apply. If the DM rules a longer hold, the engine's 13d6 has already resolved: the DM adds 1d6 per held turn end through `bench override` and must not apply the explosion a second time. Touching or throwing the bead and igniting flammable objects are then DM rulings the engine does not track.

**ADR 0005 gains a short "Folded mechanics" section.** A mechanic the vocabulary cannot express may be folded into existing vocabulary only when (1) the fold prices the best play a deterministic policy would choose, (2) the fold and the option it gives up are disclosed in agent clauses, and (3) a human reviewer approves it, at homebrew intake too. Delayed Blast Fireball is the first such fold. A CHANGELOG line may sit beside it.

**Homebrew intake.** The intake skill may fold a growing homebrew spell the same way only when it matches the pattern exactly: it grows at the caster's turn end, it explodes only when the spell ends, and the caster can end it at will. One growth step is folded, the agent clauses are written, and the reviewer approves the fold. Any other growing spell is refused, citing this decision. This does not break the map's rule that homebrew never gets a default and an unmodellable entry is refused. A default is a value the engine supplies when the entry leaves it out. A fold is the entry itself, written by the agent, disclosed in agent clauses and approved by the human reviewer before any run, the same review every intake entry gets (ADR 0021) and the same kind of disclosed approximation 077 used for Fire Storm. A growing spell outside the pattern still cannot be modelled and is still refused.

**Rejected.** Full vocabulary (a placed zone with a new `end` moment, a `grow` key, a voluntary end-of-concentration command and batch detonation rule, and planner valuation of the `end` moment): about three build tickets plus ADR 0025 and 0028 sections, to model a hold the policy would almost never choose. Leaving the spell out: level 7 stays thinner for no gain.

**Build.** One regen task ticket, "Build Delayed Blast Fireball as a folded 13d6 sphere", blocked by nothing open: add the entry and its clauses; change `the_four_spells_the_vocabulary_cannot_express_stay_out` to the three remaining spells and add a shape, dice and upcast test; test that casting it ends the caster's prior concentration, that a failed concentration save on the empty hold does nothing, and that the policy values replacing the empty hold at exactly 0; add the ADR 0005 section and the intake fold rule to the homebrew-bench skill; regenerate the spell baseline once (regen tickets run alone). Its report lists the new row's lift and interval beside every other level-7 SRD row, says which it is level with, and stops and surfaces if any other level-7 row moved, since adding a row should not move the others.

**Fog.** Not yet specified gains: damage that grows while a spell is held, revisited when a homebrew spell's hold can't be priced by folding one growth step.
