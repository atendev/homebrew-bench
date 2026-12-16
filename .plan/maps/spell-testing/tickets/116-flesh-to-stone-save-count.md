---
id: 116
title: Flesh to Stone three-save count
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

Is a count of three failed saves that ends in Petrified worth adding to the closed effect vocabulary, and how would the effect express it?

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [078 Build save-or-suck condition spells](078-build-save-or-suck-condition-spells.md) (report: ../assets/078-build-save-or-suck-condition-spells-report.md, Surfaced). The piece is missing from the vocabulary; Flesh to Stone was left out of the six modelled spells and a test pins its absence.

## Resolution

Yes, add it. The effect vocabulary gains a **save count**: a `save_count` key on a saving throw that tallies the repeat saves of the group it lands and turns the group into other conditions when the failures reach a count. Resolved in auto mode, with two grilling rounds. Report: [../assets/116-flesh-to-stone-save-count-report.md](../assets/116-flesh-to-stone-save-count-report.md).

**Why.** Flesh to Stone needs it, and so do four SRD monster actions that are skipped or agent-claused today for the same gap: Cockatrice's Petrifying Bite, and the Gorgon, Basilisk and Medusa petrifying cones ("First Failure: Restrained ... Second Failure: Petrified instead"). An agent clause cannot keep a tally, and a flat expected value would misprice a spell whose worth is the chance of a permanent removal.

**Shape.**
- `saving_throw.save_count: { successes, failures, conditions }`. `successes` defaults to 1. `conditions` is a non-empty list of condition effects only, not a general Effect list, so ADR 0005 stays closed (as with 106's `repeat_damage` and 083's behavior table).
- It sits on the saving throw, beside `repeat_damage`, for 106's reasons: the save owns the roll group and writes the count once even when it lands several instances.
- `failures` counts the landing failure. Cockatrice calls the landing save "First Failure", and Flesh to Stone says "fails its saves three times". Flesh to Stone writes `failures: 3`; the monsters write `failures: 2`. `successes` counts repeat saves only, because a landing success never applies the instances. A user who reads the spell the other way writes 4. The ADR and the loader error both state "failures counts the landing save".

**Loader rules.** It refuses `save_count` when:
- the 106 one-group rule fails: the save's `on_failure` has no direct `until_save` element, or those elements mix save abilities or `source_ability`, name an empty one, or write their own `dc`;
- `failures` is below 2 (a count of 1 means "on landing": write the condition instead) or `successes` is below 1;
- `conditions` is empty, or a listed condition has an `until_save` duration (no DC binding there and no nested counts).

There is no cap on the counts and no duplicate refusal: the group's instances end before the listed conditions land, so listing Restrained again is harmless. Every existing load walk visits `save_count.conditions` as a nested effect list. Legacy `SavingThrow.two_stage` is never read by the engine; it gets a doc comment naming `save_count`, and the spell loader refuses a non-null `two_stage` in a spell entry. Fixture nulls stay.

**Engine.**
- The landing save stores the resolved count, with a tally of 1 failure and 0 successes, on each group instance (serde default, skipped when absent). All members update together.
- At the repeat-save moment every group rolls. A success adds to the success tally; below the count the group stays in place (the SRD target stays Restrained until its third success), and at the count the group ends as a success does today. Saved groups end, then failed groups deal `repeat_damage` (106), then each group whose failure tally reaches the count ends (a modifier's `on_end` fires as on any end) and its listed conditions land on the bearer with their written durations and the group's `source` and `source_ability`. This lands even if that turn's repeat damage dropped the bearer. A down bearer rolls nothing, so its tally freezes; the tally stays on the instances and counting resumes once the bearer is back up.
- No new settings flag. With `settings.repeat_saves` off the key is ignored and instances save per instance at DC 10 as today. The ADR says so; the loader has no warning channel.
- Live mode: no pending prompt. Each `repeat_save` event of a counted group states the tally ("failure 2 of 3, successes 1 of 3"), a new `save_count` event logs the conversion, and `bench show` shows the tally on the instance. The tally strings stay stable for golden logs.

**Batch planner.** Per target that fails the landing save, a DP walks the tally states (s, f) round by round over the existing buff horizon H, with p the chance to fail the repeat save against the stored DC with the bearer's real save bonus. Value = Σ_k [P(held at k) × per-round value of the group's instances + P(converted by k) × per-round value of the listed conditions]. A concentration-tied piece, held or converted, is also multiplied by the chance concentration holds; nothing is valued past that. Petrified takes the existing per-round value of a condition that stops acting. The policy version and `engine_version` bump.

**Flesh to Stone entry.** Level 6, concentration, Constitution save `dc: 0`, `creature_type_exclude: ["construct"]`, which stands in for "constructs automatically succeed": `reaches` is false for a construct, so the planner never picks one and the engine applies nothing to it, which matches an automatic success except the Speed 0 covered by the agent clause below. `on_failure`: Restrained, `until_save {con, concentration: true}`, `source_ability: "flesh-to-stone"`. `save_count: { successes: 3, failures: 3, conditions: [Petrified, duration concentration, source_ability "flesh-to-stone"] }`. Agent clauses name the two gaps: the success branch's Speed 0 until the caster's next turn (a save has no success effect list), and Petrified staying after a full minute of concentration (a fight rarely runs 10 rounds past the landing). The entry test asserts the `save_count` shape; no extra pin.

**Build tickets and blocking links.** This child does not edit map.md or create ticket files; the master numbers these.
1. **Build save counts**: task, AFK. Blocked by *Build repeat-save damage*, because both edit `grouped_repeat_saves` and the one-group loader rule. It reuses that rule as one shared function, refactoring it out if that build left it inline. Covers vocabulary, loader, engine, live, planner, an ADR 0005 subsection (no new ADR) and a CONTEXT term "Save count". No entries, no regen. Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
2. **Build Flesh to Stone entry**: task, AFK, regen ticket. Blocked by *Build save counts*. Adds the entry, takes `flesh-to-stone` out of the absence pin at `bench-core/src/spell.rs:1093` and updates that test, then regenerates the spell baseline once.
3. **Petrifying monster actions use save counts**: task, AFK, lower priority. Blocked by *Build save counts*. Cockatrice, Gorgon, Basilisk and Medusa fixtures: `successes: 1, failures: 2`, Restrained `until_save {con}` without concentration, Petrified `permanent` (2024: until removed), then a monster baseline regen. The map's destination is spell testing, so the master decides whether it stays a ticket or goes to Out of scope.

Timing: wall 7m, active 5m, user 0s, wait 1m, blocked 0s | grill 3m, audit 3m (2 rounds) | tools 49 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 123k | cost $2.14 opus-5-5 + $0.01 haiku-5-5 + $0.13 sonnet-5-5
