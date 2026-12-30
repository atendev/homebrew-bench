---
id: 202
title: Pre-cast summons
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T17:59:07Z
---

## Question

Should a `long` summon be pre-cast, and how should its creature enter the fight? Today the pre-cast starts concentration and makes no creature, so intake refuses the spell.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [095 Skill: summon spells](095-skill-summon-spells.md) (report: ../assets/095-skill-summon-spells-report.md). See "Long-cast summon at intake".

## Answer

Yes. A `long` summon is pre-cast in batch and live, and its creature is on the field from round 1 (decided in auto mode, every point below).

**Why.** A pre-cast carries what stays on the caster's side, and a creature does. The rest of the engine path already works: a throwaway build that only added `summon` to the carried list ran a spell batch and a live start correctly (see the report). The Pre-cast label already calls the row a best case.

How the creature enters:

1. **Initiative.** Directly after its summoner, on the summoner's roll, as in ADR 0026. A roll of its own would draw from the dice stream and unpair the batch's paired fights.
2. **Distance.** It copies its summoner's band to each enemy, in both directions. Only pre-casts do this; a summon cast in a fight stays Near. Batch starts everyone Near, so only live changes.
3. **Command.** A `bonus_action` summon starts uncommanded. The summoner can command it on its own first turn, which comes just before the creature's.
4. **Ending.** Unchanged: 0 Hit Points, concentration loss, or the summoner going down.

Rules for the cast:

5. **What carries.** Only a `summon` that is a top-level effect of the spell, matched on the effect itself, because `inner()` looks through an area. A summon at the end of a carried modifier still fires later, as today. A pre-cast of an entry with a summon anywhere else is refused with a reason, never silently dropped. The refusal goes in `engine::pre_cast::ready`, beside the `choose_one` refusal, which live and batch share. It must not go in `check_homebrew_list`: loading a save runs that check, so an old save would stop loading. A batch asks `lasts` first (`unmeasured_reason`, `spell_lift.rs`), so `lasts` returns true for a misplaced summon, as it already does for effects it cannot scale. Without that, the batch would call the row "not measured" and never reach the refusal.
6. **Targets.** Summons are left out before the caster-only test and the target count. A spell with only summons, or summons and caster-only modifiers, takes no targets and refuses named ones. A mix with ally buffs takes targets for the buffs only. Batch's `targets()` ignores summons the same way.
7. **Buffing the creature.** Live declarations resolve in order, so a later `--pre-cast` may name a creature an earlier one made.
8. **Several casts.** Batch casts once per fight. Live may repeat the flag for a non-concentration spell, one slot each. Creatures raised on earlier days join as ordinary combatants at `bench start`.
9. **Higher slot in live.** The "no upcast rule" refusal uses the helper that [Build upcast rows for summon formulas](249-build-upcast-rows-for-summon-formulas.md) widens, so a formula naming `cast_level` counts. The build waits for that ticket.
10. **Old saves.** One rules vintage step covers 2, 5, 6 and the `lasts` warning together, so an old save replays with no creature and its old targets. No `RULES_EPOCH` bump and no regen: no SRD entry is both `long` and a summon.

Intake and docs, in the same commit as the code:

11. Drop the "Long summon" refusal from `spell-intake.md`. Until the build lands, intake keeps refusing.
12. Intake flags two things the engine does not follow: a non-concentration spell's own duration (`spell-summons.md` already says this), and a creature the text lets outlive its caster, as Animate Dead does.
13. Update `spell-batch.md`, `live-mode.md`, `spell-summons.md`, ADRs 0022, 0024 and 0026, and the Pre-cast entry in `CONTEXT.md`. The Pre-cast report label stays as it is. No new ADR.

**Tests the build needs.** The creature acts in round 1 in batch and live, and its damage credits the spell. It inherits a Far start in both directions, also when both sides pre-cast a summon. Concentration loss removes it. No target is needed and a named one is refused. A mixed entry counts only its buffs. An entry whose only effect is a nested summon is refused with the reason in a spell batch and in live, not reported as "not measured". A later declaration can buff it. A save at the step before loads and replays unchanged.

**Excluded.** Live only; keeping the refusal; an own initiative roll; a free first command; modeling an army built over days; tracking spell duration; a creature that stays after its summoner goes down.

Surfaced: "Build pre-cast summons" (task), blocked by Build upcast rows for summon formulas.

Report: [../assets/202-pre-cast-summons-report.md](../assets/202-pre-cast-summons-report.md).
