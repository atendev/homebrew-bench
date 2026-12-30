---
id: 201
title: Upcast rows for summon entries that scale only through `cast_level` formulas
type: grilling
mode: HITL
blocked_by: []
claimed_by: wayfinder-master
claimed_at: 2026-12-30T16:45:24Z
---

## Question

Should a summon entry whose numbers scale only through `cast_level` formulas get upcast rows in spell batch? Rows come from `has_upcast_rule` (`bench-core/src/spell_lift.rs`), and an `upcast_clause` added to force them would make the live agent apply the scaling twice.

## Notes

- Skills: `grilling`, `domain-modeling`.
- Source: [095 Skill: summon spells](095-skill-summon-spells.md) (report: ../assets/095-skill-summon-spells-report.md). See "Upcast on a summon whose numbers are formulas".

## Answer

Yes. A summon whose numbers grow only through `cast_level` formulas gets upcast rows, for homebrew and SRD entries alike. All choices were made in auto mode. Nothing is built yet. Report: [201 report](../assets/201-upcast-rows-for-summon-entries-that-scale-only-through-cast-level-report.md).

1. **Rows** (decided in auto mode). The engine already resolves the formulas at the slot level, so a higher slot changes the fight and a headline row alone hides that. Giant Insect gains rows at cast levels 5 to 9 and Summon Dragon at 6 to 9: 9 rows. Without the SRD rows, a homebrew summon's upcast rows would be placed without the two SRD summons that grow the same way.
2. **Detection** (decided in auto mode). An entry has an upcast rule when it has a `scaling` rule, an `upcast_clause`, or a summon with a `calc` formula that names `cast_level`. The check reads the `calc` strings of `count` and `stat_block` only, not other text, and walks nested effects (`Effect::children`). `delayed` and `zone` need no walk, because the loader refuses a summon there. The author marks nothing. A formula that names `cast_level` and never changes gets redundant rows, which do no harm.
3. **One definition** (decided in auto mode). `has_upcast_rule` (`bench-core/src/spell_lift.rs`) and the homebrew pre-cast check in `bench-core/src/engine/pre_cast.rs` hold the same test twice today. Both use one shared helper. A pre-cast still carries no summon, at any slot, so this lifts a refusal and makes no creature.
4. **Formulas plus an `upcast_clause`** (decided in auto mode). Today's rule stays: an SRD entry's upcast rows read "not measured", and a homebrew entry needs an assumption for the clause. The clause holds only growth that neither `scaling` nor a formula applies, or the live agent applies it twice.
5. **Rollout** (decided in auto mode). One build ticket holds the code, tests, docs and the 9-row regen. The test `committed_spell_baseline_covers_every_srd_spell_row` compares the table with `plan_rows`, so the code cannot land without the rows. No existing row's fight changes, so there is no `RULES_EPOCH` or `POLICY_VERSION` bump. No vintage step is expected either, because the pre-cast change only accepts a command that was refused; the builder confirms this against ADR 0035.

The build ticket:

- **Tests**: a formula naming `cast_level` in `count`, the same in `stat_block`, a summon nested under another effect, formulas that do not name `cast_level` (headline row only), a formula plus an `upcast_clause`, and a homebrew `long` formula summon pre-cast at a higher slot.
- **Docs**: ADR 0020 (Rows), the skill's `spell-summons.md` (the Upcast bullet and the last Flags row), `spell-batch.md` (the row table), `live-mode.md` (the `@<slot>` rule), and **Upcast rule** in `CONTEXT.md`.
- **Regen**: `bench baseline status` must name only the 9 missing rows first. Run through `scripts/regen.sh`, never beside another regen. Afterwards every other row is unchanged.

Excluded: homebrew rows only; keeping the stated limit; comparing the template resolved at two slot levels, which must invent caster numbers and can miss growth between them; and a field the author sets, which can disagree with the formulas.
