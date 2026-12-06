---
id: 024
title: Casts before an encounter
type: grilling
mode: HITL
status: closed
blocked_by: []
claimed: false
---

## Question

A spell with `casting_time: long` reads "not measured" in batch, and live mode refuses it at start (ADR 0022). Can batch cast one before initiative, and how does that read against the buff horizon?

Decide:

- Whether a pre-encounter cast exists at all, or the refusal stays
- If it does: how the batch declares it, which spell effects carry into round 1, and for how long
- How the report reads a pre-cast buff against same-level spells that are cast in the fight

## Notes

- Grill with `grilling` and `domain-modeling`. Read `CONTEXT.md` and the ADRs named below first.
- Source: [Homebrew spell intake rules](002-homebrew-spell-intake-rules.md) (ADR 0021), [Live spell casting prompts](003-live-spell-casting-prompts.md) (ADR 0022) and [Spell lift report](017-spell-lift-report.md).
- [ADR 0020](../../../../docs/adr/0020-spell-lift-as-the-spell-value-metric.md): the spell lift metric and its rows.
- This ticket decides only. If the answer needs engine or skill changes, surface build tickets for them; write no engine code here.

## Resolution

Yes, in batch. A `casting_time: long` spell under `bench batch --test-spell` is pre-cast by the tested caster just before initiative, and its lasting effects on the caster's side start at round 1. Live mode gets a matching pre-cast at `bench start` in its own build ticket. Until that ships, the `bench start` refusal stays.

- **Scope.** Only `long` spells get a pre-cast. Action and bonus-action spells with long durations (Mage Armor, Aid, Death Ward) stay cast in the fight. Pre-casting them would move every committed baseline row and change ADR 0020's in-fight measure. A `long` spell has no in-fight row to lose, so this adds rows and moves none. Only the tested spell, in the lift runner and the SRD spell baseline run that shares it, is pre-cast. A `long` spell in a monster stat block in other batch or curve fights keeps today's behaviour, so the curve doesn't move.
- **Declaration.** Automatic. `casting_time: long` already declares it, and the spell has no other way to be cast. No flag.
- **Who and on whom.** Only the tested caster pre-casts, and only the tested spell. No enemy is present before initiative, so the pre-cast targets only the caster's side: a self-only entry lands on the caster alone; any other entry takes up to its target count, the ally the policy's buff valuation rates highest first, the caster included. An area entry covers the whole party. Effects aimed at enemies are dropped. An ambush was rejected, since the engine has no surprise or positioning model for it.
- **Slot.** The pre-cast spends one slot of the row's cast level from the tested caster, in the test arm only. The control keeps its slots and drops only the level-L spells, as now. So the pre-cast's price is one fewer slot in the fight.
- **What carries.** Every non-instant effect on a target carries into round 1: conditions, timed modifiers, roll modifiers, temp HP. An instant heal applies and does nothing at full HP. A homebrew clause plays as its written standing assumption (ticket 011). SRD clauses stay unrun, as everywhere in batch.
- **Clock.** The cast finishes just before initiative, and the fight's clock starts at round 1. `rounds: N` follows the source-anchored rule: the caster's first turn start in round 1 is the first after it landed, so the effect ends at the caster's Nth turn start in the fight, as the rules read "until the start of your next turn" for a cast just before it. Minutes and hours convert at 10 rounds per minute and usually outlast the fight. A concentration pre-cast holds the caster's concentration from round 1 under the normal break rules, and an in-fight concentration cast drops it as usual. Every `long` spell is pre-cast alike, whether it takes 1 minute or 1 hour. Ritual spells get no special case. Material costs are ignored, as everywhere in batch.
- **Nothing carries.** Before running, a static check reads a row "not measured" when the entry at that cast level has no non-instant effect and no temp HP that lands on the caster's side, and no homebrew clause with an assumption. Effects aimed at enemies don't count, since the pre-cast drops them. An entry that only debuffs enemies reads not measured rather than spending a slot for nothing. The new reason is "nothing it does lasts on its own side into a fight that starts at full health, with no enemy present before initiative". It covers both causes: healing or reviving that does nothing at full health, and effects aimed at enemies that the pre-cast drops. Upcast rows run the check at their own level. A run would report noise near zero, and ADR 0020 says such a row never reads zero. All seven SRD `long` spells read this way: Raise Dead, Resurrection and True Resurrection revive the dead, Prayer of Healing heals at full HP, and Foresight, Heroes' Feast and Regenerate's regeneration are SRD clauses. If a later ticket runs SRD clauses in batch, these rows are re-run. "SRD agent clauses on cast" covers live mode only, so none does yet.
- **Report.** A pre-cast row is placed among same-level SRD spells like any row, with a "pre-cast" label. The label says it is cast before every fight, costs no turn and is a best case (the party knew the fight was coming), and adds "holds concentration from round 1" when the entry needs concentration. The label warns the reader against comparing it with an in-fight spell's lift as if they were equal, since the in-fight spell paid a turn. Placing it only among pre-cast SRD spells was rejected (at most one per level, and today none measured), and so was dropping placement. The buff horizon is a policy heuristic, not part of lift. It does two jobs in a fight: it decides whether a buff is worth a turn, and it ranks the targets. A pre-cast drops the first job, since the spell is always cast. It keeps the second: targets are ranked by the same valuation, horizon included, so the pre-cast picks the targets an in-fight cast would. Lift never truncates to the horizon on either side. An in-fight buff's effect also runs its full duration once cast, and both rows measure the whole fight's outcome. So a pre-cast row and an in-fight row read on the same scale. The pre-cast row differs in three ways, which the label names: it costs no turn, it starts at round 1, and it is cast in every fight. The row can't read "never cast". Its casts count is one per fight, and the per-cast diagnostic reads over those casts. A `long` spell with an upcast rule gets its usual upcast rows, each pre-cast at that row's slot level.
- **Baseline.** The batch build regenerates `data/baseline/spell-lift.json`. Only the seven SRD `long` rows change their reason. No measured row may move, so no settings gate. The build checks that the diff touches only those rows. If any measured row moves, the pre-cast path has leaked into the in-fight run, and the build stops.
- **Docs.** The batch build adds a "Pre-cast" term to `CONTEXT.md` (_Avoid_: pre-buff, prep cast), pointing to the buff horizon entry to say a pre-cast skips the horizon's cast-or-not check but still ranks targets by it. It writes a new ADR and amends ADR 0020 and 0021. The live build amends ADR 0022. This ticket edits neither, since other tickets run in parallel.
- **Deferred.** The live ticket settles the monster declaration format and how PC targets are picked.

Decided in auto mode by a grilling subagent over four rounds and twenty questions. It accepted every recommendation, and added the leak check on the baseline, the upcast static check and the best-case and concentration label wording. The council's first round fixed the buff horizon reading, the enemy-aimed effects in the static check, the `rounds: N` clock and self-only targeting. The build tickets are Batch pre-cast for long spells, Live pre-cast at start (blocked by it) and Skill: pre-cast spells (blocked by both).

Timing: wall 9m, active 6m, user 0s, wait 2m, blocked 0s | grill 3m, audit 5m (3 rounds) | tools 72 (17 subagent) | limits 0, compactions 0, handoffs 0 | ctx peak 153k | cost $2.94 opus-5-5 + $0.02 haiku-5-5 + $0.12 sonnet-5-5
