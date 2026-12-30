---
id: 194
title: Speed 0 while Paralyzed, Petrified or Unconscious
type: task
mode: AFK
blocked_by: [193]
claimed_by: wayfinder-master
claimed_at: 2026-12-30T08:08:05Z
---

## Question

Give Paralyzed, Petrified and Unconscious creatures Speed 0. Batch currently walks them into melee.

## Notes

- Skills: `tdd`, `codebase-design`, `domain-modeling`, `code-review`.
- Source: [171 Dodge as an action any creature can take](171-dodge-as-an-action-any-creature-can-take.md) (decision in its Resolution; report: ../assets/171-dodge-as-an-action-any-creature-can-take-report.md).
- Needs a `RULES_EPOCH` bump and a `RulesVintage` step (ADR 0035, required by 171). This ticket does not regenerate: the one shared full regen is [223](223-regenerate-the-baselines-for-the-concentration-estimate.md). Name any test that reads committed rows and fails until then.

## After the engine overhaul

Change both `walk_speed` and the flyer branch of `speed_is_zero` (`engine/rolls.rs`). The source ticket (171) also requires a `RulesVintage` step, which this ticket had left out. The regen moved to [223](223-regenerate-the-baselines-for-the-concentration-estimate.md).

## Answer

**Paralyzed, Petrified, Unconscious and downed creatures now have Speed 0**, for walkers and flyers, so batch no longer walks them into melee. Stunned and Incapacitated don't, as their 2024 text sets no Speed. Downed counts because ADR 0017 already treats it as Unconscious. Gated by the new `HeldSpeedZero` rules vintage step (ADR 0035), with `RULES_EPOCH` 4 to 5. No regen here: [223](223-regenerate-the-baselines-for-the-concentration-estimate.md) does it. Report: [../assets/194-speed-0-while-paralyzed-petrified-or-unconscious-report.md](../assets/194-speed-0-while-paralyzed-petrified-or-unconscious-report.md).

**Tests that read committed rows and fail until 223.** They were already stale from ticket 183 and fail the same way with the epoch left at 4:

- `bench-core` lib: `baseline::tests::the_committed_curve_is_stamped_from_current_inputs`
- `bench-core/tests/spell_row_fingerprints.rs`: `a_panel_regen_that_picks_the_same_members_stales_no_lift_row`
- `bench/tests/cli.rs`: `baseline_check_fails_only_on_a_stale_row_and_a_fixture_selector_regenerates_just_that_row`, `spells_selector_merges_one_spell_into_the_committed_table_and_dry_run_runs_nothing`
- `bench/tests/verify.rs`: `a_doctored_panel_member_fails_verify_and_is_named`
