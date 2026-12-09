---
id: 032
title: Batch targets up to a spell's cap
type: grilling
mode: HITL
status: closed
blocked_by: [031]
claimed: false
---

## Question

Should batch fill a spell's targets up to its cap, and how? Surfaced by [Target caps on non-attack spells](021-target-caps-on-non-attack-spells.md), which left batch plans at one id per open-effect spell. Blocked by Build spell target caps.

## Notes

- Skills: `domain-modeling`, `grilling`.
- Today `plan_for`, `modifier_plan` and `heal_plan` each put one id in `targets`, so a capped spell such as Bless or Haste is measured on one creature in batch. [Build spell target caps](031-build-spell-target-caps.md) enforces the cap but leaves that alone, so it changes no batch number.
- Filling targets up to the cap is a policy decision: who gets the extra targets, whether the best-valued ally comes first, and whether it moves the curve, the panel and the spell baseline. It needs its own gate and regeneration.
- Decision report of the source ticket: [../assets/021-target-caps-on-non-attack-spells-report.md](../assets/021-target-caps-on-non-attack-spells-report.md).

## Resolution

Batch fills a capped spell's targets up to its cap at the cast level, on every batch plan, through the one tactics policy.

- **Scope.** Every batch plan for every caster on both sides fills: the party, monsters, the panel and the tested caster in `bench batch --test-spell`. Filling only the tested spell would measure it under a different rule from the SRD rows it is placed among (ADR 0012, one policy).
- **Cap source.** The planner reads the cap through the same engine helper the refusal and the cast card use (`TargetCount::of` over `engine::cast_effects` at the plan's cast level), so a plan never passes an id count the engine refuses. Slot choice does not change: the planner never takes a higher slot to raise the cap, so an upcast row fills to its own higher cap and a base-level party cast to its base cap.
- **Who gets the extra ids.** No position or range model, as `area_plan` already assumes. A target that adds no value is never padded in, so a cast can take fewer ids than its cap.
  - `plan_for` (saves, damage and conditions on opponents): the first target is chosen as today. Then the next opponents in the same ranked order whose own value is above 0 join, up to the cap. The plan's value is the sum, with the kill bonus counted per target. A target the spell can't affect (value 0, such as Hold Person on a non-humanoid) is skipped.
  - `modifier_plan` (buffs and debuffs): candidates are ranked by their own score, ties to the actor, then allies, then opponents, each by lower id, as today. The best is taken, then each next candidate whose value is above 0, up to the cap. The resource cost counts once.
  - `heal_plan`: the revive branch fills with downed allies of positive revived threat, best first, then spills any cap left over into active allies missing HP, by HP restored descending, then id. The heal branch keeps today's trigger (at least one ally below `heal_threshold` and likely downed), then fills with other active allies missing HP in the same order. Every extra target restores more than 0 HP or it is not added. The plan's survival is the sum of each target's own term (twice the revived threat for a revive, HP restored for a heal), and its score stays `w.survival` times that sum. `heal_plan` carries no resource-cost term today and gains none, so a fuller heal outscores a single-target heal or attack only through the HP it restores.
- **Not filled.** An uncapped spell keeps one id. A homebrew ability that mixes an Attack with an open effect keeps one id in `plan_for`; this is a known limit, homebrew only, since no SRD entry mixes them. Counted spells with no effects stay with [Target caps on counted spells with no effects](049-target-caps-on-counted-spells-with-no-effects.md), and the pre-cast of `long` spells with [Batch pre-cast for long spells](039-batch-pre-cast-for-long-spells.md), which should plan its targets through the same fill.
- **Log and report.** The plan reason names every target and the count against the cap ("bless on pc-a, pc-b, pc-c (3 of 3)"). The spell lift per-cast diagnostic adds mean ids per cast for a capped spell. It is a diagnostic only and changes no verdict field. The build confirms whether reason strings reach any fingerprint.
- **Gate and versions.** No settings flag. It is a tactics policy change, so `POLICY_VERSION` goes from 5 to 6 and the build regenerates `curve.json`, `spell-panel.json` and `spell-lift.json`. A flag would leave two fingerprinted policies side by side.
- **Expected movement.** Rows are expected to move. The standard party casts chain-lightning (cap 4), mass-healing-word and mass-cure-wounds (cap 6) at base slots, so the curve and the panel move through them. Its hold-person, hold-monster and invisibility casts have a base cap of 1 and base slots, so they do not move. In the spell baseline, the base rows of bless, bane, chain-lightning and the mass heals move, and so do the upcast rows of every spell with `extra_targets`. There is no row-equality assertion. For each capped SRD spell the build reports mean ids per cast from the new diagnostic and, where it is below the cap, says why (no valid extra targets, or value 0). A row that did not move is named, not hidden.
- **Tests.** Per planner, a fill to the cap and a fill below it when fewer valid targets exist. A determinism test: the same seed gives the same ids and order. A test plans every capped SRD spell that the planners can plan today (it has effects and a casting time that is not `long`) at its base level and each upcast level, casts the plan through the engine and asserts no refusal. Effect-less counted spells and `long` spells join that test in their own tickets.
- **Records.** ADR 0023 gains a "Batch fill" section that replaces its "Batch targeting is unchanged" bullet. No new ADR and no glossary change. `spell-batch.md` notes that batch fills capped spells.

Surfaced tickets, for the master to number and add:

- Build batch target fill (build, blocked by none): the three planner fills, the cap read through the engine helper, the reason wording, the mean-ids diagnostic, the tests, `POLICY_VERSION` 6, the ADR 0023 section, the `spell-batch.md` note, and regeneration of the curve, panel and spell baseline with the per-spell fill report.

Why: a one-id Bless or Mass Healing Word measures a different spell from the SRD one, and the spell lift verdict compares spells of a level. One policy for every caster keeps the baseline and the tested spell measured alike.

Decided in auto mode by the grilling subagent over two rounds, with every recommendation accepted and three additions of its own (slot choice unchanged, zero-value targets skipped, the per-spell fill report). Council APPROVE at round 2; the heal rules, the expected movers and the test scope were fixed after round 1. Decision report: [../assets/032-batch-targets-up-to-a-spells-cap-report.md](../assets/032-batch-targets-up-to-a-spells-cap-report.md).

Timing: wall 8m, active 4m, user 0s, wait 3m, blocked 0s | grill 2m, audit 5m (2 rounds) | tools 58 (8 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 150k | cost $2.42 opus-5-5 + $0.01 haiku-5-5 + $0.13 sonnet-5-5
